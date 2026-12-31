//! TAGs em falta, referências sem par e bornes por numerar.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::sheet::Sheet;
use super::{is_part, is_reference, Kind, Report};
use crate::model::SchematicItem;
use crate::project::wires::pin_name;
use crate::sim::fluids::is_cylinder_class;
use crate::symbols::config::parse_native_actuator_config;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::regua;
use crate::symbols::{classify_item_role, ApparatusRole};

/// Bornes por ligar, peças sem ligações e peças em curto.
pub(super) fn parts(page: usize, sheet: &Sheet, out: &mut Report) {
    for part in &sheet.parts {
        let (item, layout, linked) = (&sheet.items[part.index], &part.layout, &part.linked);
        if !linked.contains(&true) {
            out.add(Kind::Unlinked, page, item, String::new());
            continue;
        }
        let list = |pins: &BTreeSet<usize>| {
            let names: Vec<&str> = pins.iter().map(|&i| part.names[i].trim()).collect();
            names.join(", ")
        };
        let open = layout.open(linked);
        if !open.is_empty() {
            let detail = out.lang.format("Por ligar: {}", &[&list(&open)]);
            out.add(Kind::OpenPins, page, item, detail);
        }
        if fluidsim_class_of(item).is_some() {
            continue;
        }
        let load = (part.nodes.len() == 2 && layout.needed.len() == 2).then_some((0, 1));
        let throws = (layout.changeovers.iter()).flat_map(|(c, t)| [(*c, t[0]), (*c, t[1])]);
        let net = |pin: usize| sheet.list.net[part.nodes[pin]];
        let name = |pin: usize| part.names[pin].trim();
        let bridged: BTreeSet<usize> = (layout.pairs.iter().copied())
            .chain(load)
            .chain(throws)
            .filter(|&(a, b)| linked[a] && linked[b] && net(a) == net(b))
            .filter(|&(a, b)| !name(a).eq_ignore_ascii_case(name(b)))
            .flat_map(|(a, b)| [a, b])
            .collect();
        if !bridged.is_empty() {
            let detail = out.lang.format("No mesmo fio: {}", &[&list(&bridged)]);
            out.add(Kind::Bridged, page, item, detail);
        }
    }
}

/// A mesma peça duas vezes no mesmo sítio: só se vê uma, e conta duas na lista de peças.
pub(super) fn stacked(page: usize, items: &[SchematicItem], out: &mut Report) {
    let mut seen: HashMap<_, usize> = HashMap::new();
    for item in items.iter().filter(|i| is_part(i)) {
        let key = (item.tipo, item.symbol_id_or_slug(), item.x1, item.y1);
        let times = seen.entry(key).or_default();
        *times += 1;
        if *times == 2 {
            out.add(Kind::Stacked, page, item, String::new());
        }
    }
}

/// As TAGs dos contactos que o curso de um atuador aciona.
fn limit_switches(item: &SchematicItem) -> Vec<String> {
    let tags = if matches!(item.tipo, 10500..=10509 | 10550) {
        let config = parse_native_actuator_config(item);
        vec![
            config.fc_retracted_tag,
            config.fc_mid_tag,
            config.fc_extended_tag,
        ]
    } else if regua::e_regua(item) {
        regua::marcas(item).into_iter().map(|m| m.nome).collect()
    } else if fluidsim_class_of(item).is_some_and(|class| is_cylinder_class(&class)) {
        item.fluid_links().map(str::to_string).into()
    } else {
        return Vec::new();
    };
    let tags = tags.iter().map(|tag| tag.trim().to_uppercase());
    tags.filter(|tag| !tag.is_empty()).collect()
}

/// Peças sem TAG, contactos sem bobina e bobinas sem contactos.
pub(super) fn tags(sheets: &[Sheet], out: &mut Report) {
    #[derive(Default)]
    struct Device {
        contacts: Vec<(usize, usize)>,
        coils: Vec<(usize, usize)>,
        /// Tem uma peça que não é um contacto.
        driven: bool,
    }
    let mut devices: BTreeMap<String, Device> = BTreeMap::new();
    for (s, sheet) in sheets.iter().enumerate() {
        for (index, item) in sheet.items.iter().enumerate() {
            if !is_part(item) || item.tipo == 2009 {
                continue;
            }
            if regua::e_regua(item) && regua::cilindro_de(sheet.items, item).is_none() {
                out.add(Kind::LoneRuler, s, item, String::new());
            }
            for tag in limit_switches(item) {
                devices.entry(tag).or_default().driven = true;
            }
            let role = classify_item_role(item);
            let tag = item.tag.trim();
            if tag.is_empty() {
                if !matches!(role, ApparatusRole::Terminal | ApparatusRole::Other) {
                    out.add(Kind::NoTag, s, item, String::new());
                }
                continue;
            }
            let device = devices.entry(tag.to_uppercase()).or_default();
            if role.is_subordinate_contact() {
                device.contacts.push((s, index));
            } else {
                device.driven = true;
            }
            // Um solenoide aciona uma válvula, não contactos.
            let coil = matches!(role, ApparatusRole::Coil | ApparatusRole::Timer);
            let solenoid = item.tipo == 9003 || tag.to_uppercase().contains('Y');
            if coil && !solenoid {
                device.coils.push((s, index));
            }
        }
    }
    for device in devices.values() {
        let (kind, all) = if !device.driven {
            (Kind::OrphanContact, &device.contacts)
        } else if device.contacts.is_empty() {
            (Kind::IdleCoil, &device.coils)
        } else {
            continue;
        };
        let Some(&(s, index)) = all.first() else {
            continue;
        };
        let item = &sheets[s].items[index];
        let missing = match kind {
            Kind::IdleCoil => "Nenhum contato tem esta TAG",
            _ => classify_item_role(item).missing_parent(),
        };
        let detail = out.lang.tr(missing).to_string();
        let detail = match all.len() {
            1 => detail,
            n => format!("{detail} · {}", out.lang.format("{} vezes", &[&n])),
        };
        out.add(kind, s, item, detail);
    }
}

/// Referências de fio sem outra com o mesmo nome. Devolve os nós delas: o que lá falta já tem
/// aviso.
pub(super) fn references(sheets: &[Sheet], out: &mut Report) -> Vec<(usize, usize)> {
    let mut alone = Vec::new();
    let mut names: BTreeMap<String, Vec<(usize, &SchematicItem)>> = BTreeMap::new();
    for (s, sheet) in sheets.iter().enumerate() {
        for item in sheet.items.iter().filter(|i| is_reference(i)) {
            let name = item.tag.trim().to_uppercase();
            names.entry(name).or_default().push((s, item));
        }
    }
    for (name, all) in names {
        if name.is_empty() || all.len() == 1 {
            for (s, item) in all {
                let detail = if name.is_empty() { "Sem nome" } else { "" };
                out.add(
                    Kind::LoneReference,
                    s,
                    item,
                    out.lang.tr(detail).to_string(),
                );
                let node = sheets[s].list.graph.node_at(item.x1, item.y1);
                alone.extend(node.map(|n| (s, n)));
            }
        }
    }
    alone
}

/// O mesmo número em dois bornes da mesma régua.
pub(super) fn terminals(sheets: &[Sheet], out: &mut Report) {
    let mut numbers: BTreeMap<(String, String), Vec<(usize, &SchematicItem)>> = BTreeMap::new();
    for (s, sheet) in sheets.iter().enumerate() {
        for (index, item) in sheet.items.iter().enumerate() {
            let supply = matches!(item.tipo, 3000..=3037);
            if !is_part(item) || supply || classify_item_role(item) != ApparatusRole::Terminal {
                continue;
            }
            let pins = sheet.list.graph.item_pin_nodes.get(&index);
            let count = pins.map_or(0, Vec::len);
            let own: BTreeSet<String> = (0..count).map(|p| pin_name(item, p)).collect();
            for number in own.into_iter().filter(|n| !n.trim().is_empty()) {
                let key = (item.tag.trim().to_uppercase(), number);
                numbers.entry(key).or_default().push((s, item));
            }
        }
    }
    for ((_, number), all) in numbers {
        if let [_, (s, item), ..] = all[..] {
            let detail = out
                .lang
                .format("Borne {}: {} vezes", &[&number, &all.len()]);
            out.add(Kind::RepeatedTerminal, s, item, detail);
        }
    }
}
