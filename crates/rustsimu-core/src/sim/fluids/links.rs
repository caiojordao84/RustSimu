//! Que bobina comanda cada solenoide e que cilindro toca em cada válvula, pelas TAGs.

use crate::base::tables::{HashMap, HashSet};
use std::collections::{BTreeMap, BTreeSet};

use super::blocks::detectors;
use super::cylinders::{is_cylinder_class, is_pressure_switch_class, match_cylinder};
use crate::model::{Drive, Potential, SchematicItem, SimState};
use crate::sim::solver::volts_between;
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::global_concept_dictionary;
use crate::symbols::pneu::alimentacao_oleo;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::proporcionais::{e_proporcional, BOMBA};
use crate::symbols::pneu::regua;
use crate::symbols::pneu::valvulas_fixas::{corpos, Corpo, TERMINAL};
use crate::symbols::proportional::is_amplifier;

pub(super) fn tag_upper(item: &SchematicItem) -> String {
    item.tag.trim().to_uppercase()
}

#[derive(Debug, PartialEq, Eq)]
pub(super) struct DeviceTag<'a> {
    pub(super) prefix: &'a str,
    pub(super) letter: &'a str,
    pub(super) index: &'a str,
}

pub(super) fn parse_tag(tag: &str) -> Option<DeviceTag<'_>> {
    let s = tag.trim().trim_start_matches('-');
    if s.is_empty() {
        return None;
    }
    let letter_start = s.find(|c: char| c.is_ascii_alphabetic())?;
    let prefix = &s[..letter_start];
    let rest = &s[letter_start..];
    let letter_end = rest
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(rest.len());
    let letter = &rest[..letter_end];
    let index = &rest[letter_end..];
    Some(DeviceTag {
        prefix,
        letter,
        index,
    })
}

pub(super) fn coil_tag_matches(coils: &HashSet<String>, valve_tag: &str) -> bool {
    if valve_tag.is_empty() {
        return false;
    }
    let vt_clean = valve_tag.trim().trim_start_matches('-').to_uppercase();
    if coils.iter().any(|c| {
        c.trim()
            .trim_start_matches('-')
            .eq_ignore_ascii_case(&vt_clean)
    }) {
        return true;
    }
    let Some(vt) = parse_tag(&vt_clean) else {
        return false;
    };
    for coil in coils {
        let ct_clean = coil.trim().trim_start_matches('-').to_uppercase();
        if ct_clean == vt_clean {
            return true;
        }
        let Some(ct) = parse_tag(&ct_clean) else {
            continue;
        };
        // Bobinas geralmente usam letra Y, K ou mesma letra da válvula
        if !ct.letter.contains('Y') && !ct.letter.contains('K') && ct.letter != vt.letter {
            continue;
        }
        // Prefixo numérico do grupo (ex: 1V1 vs 1Y1) deve ser idêntico se ambos existirem
        if !vt.prefix.is_empty() && !ct.prefix.is_empty() && vt.prefix != ct.prefix {
            continue;
        }
        if !vt.index.is_empty() && !ct.index.is_empty() {
            if vt.index == ct.index || ct.index.starts_with(vt.index) {
                return true;
            }
        } else if (!vt.prefix.is_empty() && vt.prefix == ct.prefix)
            || (vt.prefix.is_empty()
                && ct.prefix.is_empty()
                && !vt.index.is_empty()
                && vt.index == ct.index)
        {
            return true;
        }
    }
    false
}

/// A tensão entre os bornes `A1` e `A2` de uma válvula que os tenha (V).
pub(super) fn coil_pins_volts(
    ports: &HashMap<String, u32>,
    sim: &SimState,
    potentials: &[Potential],
) -> f64 {
    let at = |pin: &str| ports.get(pin).map(|&n| n as usize);
    match (at("A1"), at("A2")) {
        (Some(a), Some(b)) if a.max(b) < potentials.len() => volts_between(sim, potentials, a, b),
        _ => 0.0,
    }
}

pub(super) fn normalized_tag(raw: &str) -> String {
    raw.trim().trim_start_matches('-').to_uppercase()
}

pub(super) fn has_tag<'a>(mut tags: impl Iterator<Item = &'a String>, wanted: &str) -> bool {
    let wanted = normalized_tag(wanted);
    !wanted.is_empty() && tags.any(|t| normalized_tag(t) == wanted)
}

/// Uma válvula de ar com rolete, apalpador ou íman, em que a haste de um cilindro toca.
pub(super) fn touched_by_rod(class: &str) -> bool {
    let sides = |b: &Corpo| [&b.cfg.esquerdo, &b.cfg.direito].map(|l| l.mecanico.is_some());
    corpos(class).iter().flat_map(sides).any(|touched| touched)
}

/// Se as réguas do cilindro já dizem que sensores ele aciona.
fn has_marks(items: &[SchematicItem], cylinder: &SchematicItem) -> bool {
    regua::reguas_de(items, cylinder).any(|ruler| !regua::marcas(ruler).is_empty())
}

/// O número e a TAG de um fim de curso.
pub(super) type Switch = (u32, String);

/// O cilindro de `named` que aciona o fim de curso `item`, pela TAG.
pub(super) fn deduced_switch(
    item: &SchematicItem,
    named: &[(i32, String)],
) -> Option<(u32, Switch)> {
    let is_limit_switch = global_concept_dictionary()
        .resolve_item(item)
        .is_some_and(|r| {
            r.concept.kind == CanonicalKind::LimitSwitch && r.concept.fluidsim_class.is_none()
        });
    let tag = tag_upper(item);
    // Uma válvula só é de um cilindro pela TAG se ela for a de um sensor: uma `1V1` não é.
    let is_sensor_valve = || {
        parse_tag(&tag).is_some_and(|t| t.letter.contains(['S', 'B']))
            && fluidsim_class_of(item).is_some_and(|c| touched_by_rod(&c))
    };
    if !is_limit_switch && !is_sensor_valve() {
        return None;
    }
    let cylinder = match_cylinder(named, &tag)?;
    let number = parse_tag(&normalized_tag(&tag))
        .and_then(|t| t.index.parse().ok())
        .unwrap_or(0);
    Some((cylinder, (number, tag)))
}

/// Se o fim de curso é o recuado (`0`) ou o avançado (`1`) entre os do mesmo cilindro.
pub(super) fn switch_side((number, tag): &Switch, all: &[Switch]) -> Option<usize> {
    let lowest = all.iter().map(|s| s.0).min();
    let highest = all.iter().map(|s| s.0).max();
    let retracted = if lowest == highest {
        tag.contains("R0")
            || tag.ends_with('R')
            || (*number == 0 && tag.ends_with(|ch: char| ch.is_ascii_digit()))
    } else {
        Some(*number) == lowest
    };
    match retracted {
        true => Some(0),
        false => (Some(*number) == highest).then_some(1),
    }
}

/// As ligações das peças de ar e de óleo da folha `page` que vêm só das TAGs, sem estarem
/// escritas nas propriedades: as bobinas de cada solenoide de uma válvula, ou os fins de curso
/// recuado e avançado de um cilindro. Procura em todas as folhas.
pub fn deduced_links(
    pages: &[crate::model::ProjectPage],
    page: usize,
) -> BTreeMap<i32, [BTreeSet<String>; 2]> {
    let mut out: BTreeMap<i32, [BTreeSet<String>; 2]> = BTreeMap::new();
    let Some(own) = pages.get(page).map(|p| &p.doc.items) else {
        return out;
    };
    let all = || pages.iter().flat_map(|p| &p.doc.items);
    let written = |i: &SchematicItem| i.fluid_links().iter().any(|l| !l.is_empty());

    let amplifiers = amplifiers(all());
    let coils: Vec<String> = all()
        .filter(|i| matches!(i.tipo, 9000..=9007 | 9014..=9016) || is_coil(i))
        .map(|i| normalized_tag(&i.tag))
        .filter(|t| !t.is_empty())
        .collect();
    for item in own.iter().filter(|i| !written(i)) {
        let Some(class) = fluidsim_class_of(item) else {
            continue;
        };
        for side in 0..solenoid_count(&class) {
            if e_proporcional(&class) {
                let wanted = normalized_tag(&expected_coil(item, &class, side));
                if amplifiers.iter().any(|(tag, _)| gives(tag, &wanted)) {
                    out.entry(item.id).or_default()[side].insert(wanted);
                }
                continue;
            }
            let moves = |coil: &&String| {
                solenoid_on(item, &class, side, &HashSet::from_iter([coil.to_string()]))
            };
            let found: BTreeSet<String> = coils.iter().filter(moves).cloned().collect();
            if !found.is_empty() {
                out.entry(item.id).or_default()[side] = found;
            }
        }
    }

    let is_cylinder =
        |i: &&SchematicItem| fluidsim_class_of(i).is_some_and(|c| is_cylinder_class(&c));
    let taken: HashSet<String> = all()
        .filter(is_cylinder)
        .flat_map(|i| i.fluid_links().map(normalized_tag))
        .chain(
            all()
                .filter(|i| regua::e_regua(i))
                .flat_map(regua::marcas)
                .map(|m| normalized_tag(&m.nome)),
        )
        .chain(
            all()
                .filter(|i| fluidsim_class_of(i).is_some_and(|c| is_pressure_switch_class(&c)))
                .map(|i| normalized_tag(&i.tag)),
        )
        .chain(
            all()
                .flat_map(detectors)
                .flatten()
                .map(|t| normalized_tag(&t)),
        )
        .collect();
    for (n, sheet) in pages.iter().enumerate() {
        // Primeiro os cilindros da folha dos fins de curso, como na simulação.
        let others = (pages.iter().enumerate()).filter(|(m, _)| *m != n);
        let order = std::iter::once((n, sheet)).chain(others);
        let cylinders: Vec<(usize, &SchematicItem)> = order
            .flat_map(|(m, p)| p.doc.items.iter().map(move |i| (m, i)))
            .filter(|(m, i)| is_cylinder(i) && !written(i) && !has_marks(&pages[*m].doc.items, i))
            .collect();
        let named: Vec<(i32, String)> = (0..)
            .zip(&cylinders)
            .map(|(k, (_, i))| (k, tag_upper(i)))
            .collect();
        let mut found: HashMap<u32, Vec<Switch>> = HashMap::default();
        for item in &sheet.doc.items {
            let plain = normalized_tag(&item.tag);
            if named.is_empty() || plain.is_empty() || taken.contains(&plain) {
                continue;
            }
            if let Some((c, switch)) = deduced_switch(item, &named) {
                found.entry(c).or_default().push(switch);
            }
        }
        for (c, switches) in found {
            let (home, cylinder) = cylinders[c as usize];
            for switch in switches.iter().filter(|_| home == page) {
                if let Some(side) = switch_side(switch, &switches) {
                    let links = out.entry(cylinder.id).or_default();
                    links[side].insert(normalized_tag(&switch.1));
                }
            }
        }
    }
    out
}

fn is_coil(item: &SchematicItem) -> bool {
    use crate::symbols::{classify_item_role, ApparatusRole};
    let role = matches!(item.tipo, 0 | 20000).then(|| classify_item_role(item));
    matches!(role, Some(ApparatusRole::Coil | ApparatusRole::Timer))
}

/// Quantos solenoides comandados pela TAG de uma bobina tem uma válvula desta classe.
pub fn solenoid_count(classe: &str) -> usize {
    if is_cylinder_class(classe) || alimentacao_oleo::tem_motor_eletrico(classe) {
        return 0;
    }
    match crate::symbols::pneu::vinculos_da_classe(classe) {
        Some((_, Some(_))) => 2,
        Some(_) => 1,
        None => 0,
    }
}

/// Uma bobina de `coils` comanda o solenoide `side` da válvula (`0` ou `1`, pela ordem de
/// [`crate::symbols::pneu::vinculos_da_classe`]): a que está escrita nas propriedades ou, sem ela, a que
/// se deduz da TAG.
pub fn solenoid_on(
    item: &SchematicItem,
    classe: &str,
    side: usize,
    coils: &HashSet<String>,
) -> bool {
    let link = item.fluid_links()[side];
    if !link.is_empty() {
        return has_tag(coils.iter(), link);
    }
    match classe {
        // Uma destas não abre toda de uma vez: é um amplificador que a comanda.
        c if e_proporcional(c) => false,
        "PVWE3" => {
            let named = |k| has_tag(coils.iter(), &expected_coil(item, classe, k));
            // Uma `1Y1` é a da esquerda; a da direita só se conhece por `1Y1B`.
            let right = expected_coil(item, classe, 1);
            let others = || {
                let not_right = |c: &&String| normalized_tag(c) != normalized_tag(&right);
                coils.iter().filter(not_right).cloned().collect()
            };
            match side {
                0 => {
                    named(0)
                        || coil_tag_matches(&others(), &item.tag)
                        || coil_tag_matches(&others(), &item.value)
                }
                _ => named(1),
            }
        }
        "PVWE1" | "PVWE2" | "PVWE4" | TERMINAL => {
            side == 0
                && (coil_tag_matches(coils, &item.tag) || coil_tag_matches(coils, &item.value))
        }
        _ if solenoid_count(classe) == 1 => coil_tag_matches(coils, &item.tag),
        _ => has_tag(coils.iter(), &expected_coil(item, classe, side)),
    }
}

/// A TAG da bobina de um solenoide: a escrita nas propriedades da válvula ou, sem ela, a do
/// costume (`1Y1` para a válvula `1V1`, ou `1Y1A` e `1Y1B` se tiver dois). Vazia se a TAG da
/// válvula não a deixar deduzir.
pub fn expected_coil(item: &SchematicItem, classe: &str, side: usize) -> String {
    let link = item.fluid_links()[side];
    if !link.is_empty() {
        return link.to_uppercase();
    }
    let tag = tag_upper(item);
    let letter = if classe == BOMBA { 'P' } else { 'V' };
    if !tag.contains(letter) {
        return String::new();
    }
    let suffix = match solenoid_count(classe) {
        2 => ["A", "B"][side],
        _ => "",
    };
    format!("{}{suffix}", tag.replacen(letter, "Y", 1))
}

/// Os amplificadores de umas peças: a TAG e o tipo de cada um.
pub fn amplifiers<'a>(items: impl Iterator<Item = &'a SchematicItem>) -> Vec<(String, i32)> {
    (items.filter(|item| is_amplifier(item.tipo)))
        .map(|item| (normalized_tag(&item.tag), item.tipo))
        .filter(|(tag, _)| !tag.is_empty())
        .collect()
}

/// O que os amplificadores desta folha e das outras pedem, pela TAG.
pub(super) type Drives<'a> = [Option<&'a HashMap<String, Drive>>; 2];

/// O solenoide que uma TAG diz, num amplificador de dois canais: `1Y1B` é o segundo do `1Y1`.
fn channel_of(wanted: &str) -> Option<(&str, usize)> {
    let channel = |suffix: &str| Some(wanted.strip_suffix(suffix)?).filter(|tag| !tag.is_empty());
    (channel("A").map(|tag| (tag, 0))).or_else(|| channel("B").map(|tag| (tag, 1)))
}

/// Se o amplificador com esta TAG é o que comanda o solenoide `wanted`.
pub(crate) fn gives(amplifier: &str, wanted: &str) -> bool {
    amplifier == wanted || channel_of(wanted).is_some_and(|(tag, _)| tag == amplifier)
}

/// Se o amplificador com esta TAG comanda a válvula.
pub(super) fn is_driven_by(item: &SchematicItem, class: &str, tag: &str) -> bool {
    let tag = normalized_tag(tag);
    (0..solenoid_count(class)).any(|side| {
        e_proporcional(class)
            && !tag.is_empty()
            && gives(&tag, &normalized_tag(&expected_coil(item, class, side)))
    })
}

/// O que se pede a uma válvula proporcional, pela TAG dos solenoides dela. Uma de dois solenoides
/// tem um amplificador de dois canais, ou um em cada um.
pub(super) fn drive_of(item: &SchematicItem, class: &str, from: Drives<'_>) -> Option<Drive> {
    if !e_proporcional(class) {
        return None;
    }
    let named = |wanted: &str| {
        let mut all = from.iter().flatten().flat_map(|drives| drives.iter());
        all.find(|(tag, _)| normalized_tag(tag) == wanted)
            .map(|(_, drive)| *drive)
    };
    let wanted = |side: usize| normalized_tag(&expected_coil(item, class, side));
    // A corrente num solenoide, do amplificador só dele ou de um dos canais de um de dois.
    let part = |side: usize| {
        let wanted = wanted(side);
        match named(&wanted) {
            Some(Drive::Current(part)) => return Some(part),
            Some(Drive::Pair(parts)) => return Some(parts[side]),
            _ => {}
        }
        let (tag, channel) = channel_of(&wanted)?;
        match named(tag)? {
            Drive::Pair(parts) => Some(parts[channel]),
            _ => None,
        }
    };
    match solenoid_count(class) {
        0 => None,
        1 => match named(&wanted(0)) {
            Some(position @ Drive::Position { .. }) => Some(position),
            _ => part(0).map(Drive::Current),
        },
        _ => {
            let parts = [part(0), part(1)];
            (parts != [None, None]).then(|| Drive::Pair(parts.map(|part| part.unwrap_or(0.0))))
        }
    }
}

/// A TAG do detector de posição da gaveta `side` de um bloco redundante: `1B1A` e `1B1B` para o
/// `1V1`.
pub(super) fn position_detector(item: &SchematicItem, side: usize) -> Option<String> {
    let tag = tag_upper(item);
    let named = tag.contains('V').then(|| tag.replacen('V', "B", 1))?;
    Some(format!("{named}{}", ["A", "B"][side]))
}
