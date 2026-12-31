//! O que cada peça é para a conta da rede: uma resistência, uma carga, um condensador ou uma
//! bobina. Os semicondutores estão em [`chips`](super::chips), e quanto vale cada resistência em
//! [`passives`].
//!
//! Uma carga diz a tensão e a potência no valor dela («12 V»). Sem valor escrito, conta com a
//! tensão da rede em que está: o esquema não diz outra coisa.

use super::chips::{bridge_fault, BRIDGE};
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::sim::instruments::ToothedWheel;
use crate::sim::rules::regulated;
use crate::symbols::params::mains::{DD0, DY11, GROUP, YD11};
use crate::symbols::params::semiconductors::{OPEN, SHORTED};
use crate::symbols::params::{choice, has_fault, number, written_volts};
use crate::symbols::pneu::atuadores::bornes_eletricos;

pub(in crate::sim::solver) mod lamps;
pub(in crate::sim) mod meters;
pub(super) mod passives;

/// A menor resistência que a conta aceita, e a de um curto-circuito dentro de uma peça (Ω).
const LEAST_OHMS: f64 = 1e-6;
pub(super) const SHORT_OHMS: f64 = 1e-3;
/// Dois enrolamentos sem ligação nenhuma não têm relação.
const LEAST_COUPLING: f64 = 1e-6;
/// Uma lâmpada sem valor escrito é de 24 V, exceto numa rede de tensão maior.
const LAMP_VOLTS: f64 = 24.0;
const LAMP_WATTS: f64 = 6.0;
/// Bobinas de relé, de contactor e de solenoide, e sinais sonoros. Valor típico, até cada ficha
/// declarar o seu.
const COIL_WATTS: f64 = 3.0;
/// Abaixo de um décimo da tensão nominal, o filamento já não se vê.
const LAMP_LIT: f64 = 0.1;
/// Uma bobina atrai a 70 % da tensão nominal.
const COIL_PULLS: f64 = 0.7;

#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::sim::solver) enum Element {
    Resistor(f64),
    /// Uma carga, com a tensão nominal escrita nela, se houver.
    Load {
        rated: Option<f64>,
        lamp: bool,
        watts: f64,
        /// A resistência de um mau contacto, em série (Ω).
        series: f64,
    },
    /// O contacto de um sensor Hall, com os dentes a passar mais depressa do que o passo.
    Toothed(ToothedWheel),
    /// Com a resistência em série e a de fuga (Ω).
    Capacitor {
        farads: f64,
        series: f64,
        leak: f64,
        /// Carregado de início (V).
        start: f64,
    },
    /// Uma bobina sem carga mecânica, com a resistência do fio (Ω).
    Coil {
        henries: f64,
        ohms: f64,
        /// Percorrida de início por esta corrente (A).
        start: f64,
    },
}

/// Dois enrolamentos no mesmo núcleo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Windings {
    pub henries: f64,
    /// Espiras do primário por cada uma do secundário.
    pub ratio: f64,
    pub coupling: f64,
    /// A resistência do fio de cada um (Ω).
    pub ohms: [f64; 2],
}

/// O transformador trifásico: três núcleos iguais.
pub(super) const THREE_PHASE: i32 = 3017;

/// Entre que bornes está cada enrolamento, o primário e depois o secundário, e quanto a ligação
/// aumenta a tensão além das espiras. Num trifásico, a seguir aos seis bornes vêm os centros das
/// duas estrelas.
pub(super) fn cores(item: &SchematicItem) -> (&'static [[usize; 4]], f64) {
    if item.tipo != THREE_PHASE {
        return (&[[0, 1, 2, 3]], 1.0);
    }
    let root = 3f64.sqrt();
    match choice(item, GROUP) {
        Some(DD0) => (&[[0, 1, 3, 4], [1, 2, 4, 5], [2, 0, 5, 3]], 1.0),
        Some(DY11) => (&[[0, 1, 3, 7], [1, 2, 4, 7], [2, 0, 5, 7]], root),
        Some(YD11) => (&[[0, 6, 3, 5], [1, 6, 4, 3], [2, 6, 5, 4]], 1.0 / root),
        _ => (&[[0, 6, 3, 7], [1, 6, 4, 7], [2, 6, 5, 7]], 1.0),
    }
}

impl Windings {
    /// Os de um transformador monofásico (3012), ou de cada núcleo de um trifásico.
    pub fn of(item: &SchematicItem) -> Option<Self> {
        if !matches!(item.tipo, 3012 | THREE_PHASE) {
            return None;
        }
        let ratio = number(item, "turns_1")? / number(item, "turns_2")?;
        let ohms = number(item, "winding")?;
        Some(Self {
            henries: number(item, "henries")? / 1e3,
            ratio,
            coupling: number(item, "coupling")?.max(LEAST_COUPLING),
            // O mesmo peso de fio nos dois.
            ohms: [ohms, ohms / ratio.powi(2)].map(|r| r.max(LEAST_OHMS)),
        })
    }

    /// A tensão no secundário em vazio por cada volt no primário.
    pub fn open(&self) -> f64 {
        self.coupling / self.ratio
    }

    /// A indutância que não liga ao secundário e a que liga (H).
    pub fn split(&self) -> [f64; 2] {
        let shared = self.coupling.powi(2);
        [self.henries * (1.0 - shared), self.henries * shared]
    }
}

impl Element {
    /// Guarda energia: a conta segue-se no tempo.
    pub fn stores(self) -> bool {
        matches!(self, Self::Capacitor { .. } | Self::Coil { .. })
    }

    /// Muda dentro de um passo da simulação.
    pub fn switches(self) -> bool {
        matches!(self, Self::Toothed(_))
    }

    /// A condutância, com `supply` a tensão da rede em que a peça está.
    pub fn conductance(self, supply: f64) -> f64 {
        match self {
            Self::Resistor(ohms) => 1.0 / ohms.max(LEAST_OHMS),
            Self::Load {
                rated,
                lamp,
                watts,
                series,
            } => 1.0 / (nominal(rated, lamp, supply).powi(2) / watts + series),
            // Metade do tempo fechado.
            Self::Toothed(_) => 0.5 / SHORT_OHMS,
            Self::Capacitor { .. } | Self::Coil { .. } => 0.0,
        }
    }
}

fn nominal(rated: Option<f64>, lamp: bool, supply: f64) -> f64 {
    let assumed = if lamp && supply <= 2.0 * LAMP_VOLTS {
        LAMP_VOLTS
    } else {
        supply
    };
    rated.unwrap_or(assumed).max(1.0)
}

/// Resistências e bobinas: na leitura das cores deixam passar a tensão.
pub(in crate::sim::solver) fn is_resistive(item: &SchematicItem) -> bool {
    matches!(
        item.tipo,
        1050 | 1051 | 1082 | 1084 | 1108 | 1110 | 1111 | 1114..=1118 | 1120 | 1157
    ) || lamps::leaks(item)
        || (item.tipo == 3030 && has_fault(item, "changed"))
}

/// Os polos de uma resistência.
pub(in crate::sim::solver) fn resistive_pairs(
    item: &SchematicItem,
    state: &ItemSimState,
) -> &'static [(usize, usize)] {
    match item.tipo {
        1050 if !has_fault(item, "open") => &[(0, 1)],
        1108 if !has_fault(item, OPEN) => &[(0, 1)],
        1082 | 1117 | 1120 | 1157 => &[(0, 1)],
        1084 => &[(0, 2), (1, 2)],
        1114 | 1115 => &[(0, 2)],
        1116 => &[(0, 4), (1, 5), (2, 6)],
        1118 if state.active => &[(0, 2)],
        1122 if lamps::leaks(item) => &[(0, 2)],
        1110 => &[(0, 1), (1, 2)],
        1111 => &[(0, 1), (1, 2), (3, 4), (4, 5)],
        1051 => &[(0, 3), (1, 4), (2, 5)],
        3030 if state.active => &[(0, 3), (1, 4), (2, 5)],
        _ => &[],
    }
}

fn is_lamp(item: &SchematicItem) -> bool {
    matches!(item.tipo, 9008 | 9009)
}

/// Os ramos de uma peça: os dois bornes e o que está entre eles.
pub(super) fn elements(item: &SchematicItem, sim: &SimState) -> Vec<((usize, usize), Element)> {
    if let Some(all) = meters::elements(item, sim).or_else(|| lamps::elements(item)) {
        return all;
    }
    let state = &sim.get(item.id);
    match item.tipo {
        1050 | 1051 | 3030 => {
            if !is_resistive(item) {
                return Vec::new();
            }
            let key = if has_fault(item, "changed") {
                "fault_ohms"
            } else {
                "ohms"
            };
            let ohms = match key {
                "ohms" => passives::resistance(item),
                _ => number(item, key),
            };
            let ohms = ohms.unwrap_or(LEAST_OHMS);
            let pairs = resistive_pairs(item, state).iter();
            pairs.map(|&p| (p, Element::Resistor(ohms))).collect()
        }
        // Avariado, um semicondutor é um fio entre os bornes principais.
        1108 if has_fault(item, OPEN) => Vec::new(),
        1085..=1102 | 1105..=1109 | 3016 if has_fault(item, SHORTED) => {
            let ends = match item.tipo {
                3016 | 1087 | 1088 | 1090 | 1098..=1101 | 1105..=1108 => (0, 1),
                1086 | 1102 | 1109 => (2, 3),
                _ => (0, 2),
            };
            vec![(ends, Element::Resistor(SHORT_OHMS))]
        }
        1108 => {
            let light = regulated::now(item, state).unwrap_or_default() / 100.0;
            let siemens = passives::light_ohms(item).map(|part| part.siemens(light));
            let ohms = siemens.map_or(LEAST_OHMS, f64::recip);
            vec![((0, 1), Element::Resistor(ohms))]
        }
        1110 | 1111 => {
            let halves = (0..2).filter_map(|i| passives::halves(item, state, i));
            (halves.flatten().map(Element::Resistor))
                .zip([(0, 1), (1, 2), (3, 4), (4, 5)])
                .map(|(element, ends)| (ends, element))
                .collect()
        }
        3013 if has_fault(item, SHORTED) => {
            let ends = bridge_fault(item).map(|k| BRIDGE[k]);
            (ends
                .map(|ends| (ends, Element::Resistor(SHORT_OHMS)))
                .into_iter())
            .collect()
        }
        5000..=5009 => passives::links(item, state),
        1080 | 1081 => {
            let read = |key| number(item, key).unwrap_or_default();
            let capacitor = Element::Capacitor {
                farads: read("farads") / 1e6,
                series: read("series_ohms"),
                leak: read("leak_ohms"),
                start: read("start_volts"),
            };
            vec![((0, 1), capacitor)]
        }
        1082 => {
            let read = |key| number(item, key).unwrap_or_default();
            let coil = Element::Coil {
                henries: read("henries") / 1e3,
                ohms: read("winding"),
                start: read("start_amps"),
            };
            vec![((0, 1), coil)]
        }
        9000..=9016 => {
            let load = Element::Load {
                rated: written_volts(item),
                lamp: is_lamp(item),
                watts: if is_lamp(item) {
                    LAMP_WATTS
                } else {
                    COIL_WATTS
                },
                series: 0.0,
            };
            let mut all = vec![((0, 1), load)];
            // Biestável: a segunda bobina, A3-A4.
            if item.tipo == 9001 {
                all.push(((2, 3), load));
            }
            all
        }
        // Os solenoides de um atuador com a válvula embutida. O valor dele é o diâmetro.
        tipo => {
            let solenoid = Element::Load {
                rated: None,
                lamp: false,
                watts: COIL_WATTS,
                series: 0.0,
            };
            let pins = bornes_eletricos(tipo).unwrap_or(0);
            let pairs = (0..pins).step_by(2);
            pairs.map(|a| ((a, a + 1), solenoid)).collect()
        }
    }
}

/// Se a tensão chega para a carga trabalhar.
pub(in crate::sim::solver) fn is_on(item: &SchematicItem, volts: f64, supply: f64) -> bool {
    if let Some(on) = lamps::is_on(item, volts, supply) {
        return on;
    }
    let lamp = is_lamp(item);
    let least = if lamp { LAMP_LIT } else { COIL_PULLS };
    let nominal = nominal(written_volts(item), lamp, supply);
    volts.abs() >= least * nominal * (1.0 - 1e-6)
}
