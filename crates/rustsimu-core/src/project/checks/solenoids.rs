//! Os solenoides que nenhum circuito elétrico comanda.

use crate::base::tables::HashSet;

use super::sheet::{Part, Sheet};
use super::{Kind, Report};
use crate::model::SchematicItem;
use crate::sim::fluids::{amplifiers, expected_coil, gives, solenoid_count, solenoid_on};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::{atuadores, proporcionais};
use crate::symbols::proportional::POSITIONED;
use crate::symbols::ApparatusRole;

/// Válvulas com um solenoide que nenhum circuito elétrico comanda, em nenhuma folha.
pub(super) fn inspect(sheets: &[Sheet], out: &mut Report) {
    let coils: HashSet<String> = (sheets.iter())
        .flat_map(|sheet| {
            sheet
                .parts
                .iter()
                .map(|part| (part, &sheet.items[part.index]))
        })
        .filter(|(part, item)| {
            let role = part.role;
            let drives = role != ApparatusRole::Terminal && !role.is_subordinate_contact();
            drives
                && !crate::project::wires::is_supply(item.tipo)
                && fluidsim_class_of(item).is_none()
        })
        .map(|(_, item)| item.tag.trim().to_uppercase())
        .filter(|tag| !tag.is_empty())
        .collect();
    let amplifiers = amplifiers(sheets.iter().flat_map(|sheet| sheet.items));
    for (s, sheet) in sheets.iter().enumerate() {
        for part in sheet.parts.iter().filter(|p| p.linked.contains(&true)) {
            let item = &sheet.items[part.index];
            let detail = if atuadores::bornes_eletricos(item.tipo).is_some() {
                let open = built_in(item, part, &coils);
                (!open.is_empty()).then_some(("Por ligar: {}", open))
            } else {
                let Some(class) = fluidsim_class_of(item) else {
                    continue;
                };
                if proporcionais::e_proporcional(&class) {
                    if let Some(detail) = by_amplifier(out, item, &class, &amplifiers) {
                        out.add(Kind::IdleSolenoid, s, item, detail);
                    }
                    continue;
                }
                let idle: Vec<String> = (0..solenoid_count(&class))
                    .filter(|&side| !solenoid_on(item, &class, side, &coils))
                    .map(|side| expected_coil(item, &class, side))
                    .collect();
                (!idle.is_empty()).then_some(("Nenhuma bobina com a TAG {}", idle))
            };
            let Some((text, names)) = detail else {
                continue;
            };
            let detail = match names.iter().any(String::is_empty) {
                true => out.lang.tr("Sem bobina escolhida").to_string(),
                false => out.lang.format(text, &[&names.join(", ")]),
            };
            out.add(Kind::IdleSolenoid, s, item, detail);
        }
    }
}

/// O que falta a uma válvula proporcional para um amplificador a comandar.
fn by_amplifier(
    out: &Report,
    item: &SchematicItem,
    class: &str,
    amplifiers: &[(String, i32)],
) -> Option<String> {
    let mut idle = Vec::new();
    for side in 0..solenoid_count(class) {
        let wanted = expected_coil(item, class, side);
        let clean = wanted.trim_start_matches('-');
        let Some((tag, tipo)) = amplifiers.iter().find(|(tag, _)| gives(tag, clean)) else {
            idle.push(wanted);
            continue;
        };
        // As que comparam a posição do carretel têm o amplificador que a mede.
        if proporcionais::pede_posicao(class) != (*tipo == POSITIONED) {
            let text = "O amplificador {} não serve para esta válvula";
            return Some(out.lang.format(text, &[tag]));
        }
    }
    match () {
        () if idle.is_empty() => None,
        () if idle.iter().any(String::is_empty) => {
            Some(out.lang.tr("Sem bobina escolhida").to_string())
        }
        () => {
            let text = "Nenhum amplificador com a TAG {}";
            Some(out.lang.format(text, &[&idle.join(", ")]))
        }
    }
}

/// Os bornes dos solenoides de um atuador com eletroválvula que não têm fios nem bobina.
fn built_in(item: &SchematicItem, part: &Part, coils: &HashSet<String>) -> Vec<String> {
    let count = atuadores::bornes_eletricos(item.tipo).unwrap_or(0) / 2;
    let config = crate::symbols::config::parse_native_actuator_config(item);
    let used = if config.has_two_coils(item.tipo) {
        count
    } else {
        count.min(1)
    };
    let tags = [&config.coil_advance_tag, &config.coil_retract_tag];
    (0..used)
        .filter(|&side| !part.linked[2 * side] && !part.linked[2 * side + 1])
        .filter(|&side| !coils.contains(&tags[side].to_uppercase()))
        .flat_map(|side| part.names[2 * side..2 * side + 2].iter())
        .map(|name| name.trim().to_string())
        .collect()
}
