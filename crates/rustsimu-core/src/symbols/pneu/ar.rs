//! Peças de ar que a importação de um `.ct` não conhece: as direcionais nossas.

use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::pneu::valvulas_fixas::{AMPLIFICADOR, IMAN, SELETORA, TERMINAL};

pub const VALVULA_53_FECHADO: &str = "PVWE5";
pub const VALVULA_53_ESCAPE: &str = "PVWE5E";
pub const VALVULA_53_PRESSAO: &str = "PVWE5P";

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    let (air, electric) = (
        SimulationDomain::Pneumatic,
        SimulationDomain::Electropneumatic,
    );
    let tres: &[&str] = &["1", "2", "3"];
    let cinco: &[&str] = &["1", "2", "3", "4", "5"];
    [
        (
            VALVULA_53_ESCAPE,
            "pneu.valve.5_3.solenoid.exhaust",
            electric,
            cinco,
            "Válvula 5/3 solenoide, centro em escape",
            "5/3 solenoid valve, exhaust centre",
        ),
        (
            VALVULA_53_PRESSAO,
            "pneu.valve.5_3.solenoid.pressure",
            electric,
            cinco,
            "Válvula 5/3 solenoide, centro sob pressão",
            "5/3 solenoid valve, pressure centre",
        ),
        (
            IMAN,
            "pneu.valve.3_2.magnetic",
            air,
            tres,
            "Sensor de proximidade pneumático, magnético",
            "Pneumatic proximity sensor, magnetic",
        ),
        (
            SELETORA,
            "pneu.valve.3_2.selector",
            air,
            tres,
            "Válvula 3/2 seletora ou de cogumelo",
            "3/2 selector or mushroom valve",
        ),
        (
            TERMINAL,
            "pneu.valve.5_2.terminal",
            electric,
            &["1", "2", "3", "4", "5", "14"],
            "Válvula 5/2 solenoide para terminal de válvulas",
            "5/2 solenoid valve for valve terminals",
        ),
        (
            AMPLIFICADOR,
            "pneu.valve.amplifier",
            air,
            &["1.1", "2.1", "3.1", "12.1", "1.2", "2.2", "3.2", "12.2"],
            "Amplificador de baixa pressão, dois canais",
            "Low pressure amplifier, two channels",
        ),
    ]
    .into_iter()
    .map(|(classe, id, domain, vias, pt, en)| CanonicalConcept {
        concept_id: id.into(),
        domain,
        kind: CanonicalKind::DirectionalValve,
        contact_form: None,
        coil_behavior: None,
        poles: vias.len() as u8,
        default_symbol_id: None,
        variant_symbol_ids: Vec::new(),
        default_tag_prefix: "-V".into(),
        canonical_pins: vias.iter().map(|v| (*v).to_string()).collect(),
        name_pt: pt.into(),
        name_en: en.into(),
        cade_tipo: None,
        qet_primary_path: None,
        qet_aliases: Vec::new(),
        fluidsim_class: Some(classe.into()),
        simular: true,
    })
}
