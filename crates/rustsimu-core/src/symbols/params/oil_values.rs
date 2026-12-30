//! Os números que as peças de óleo tinham no valor («10 l/min», «40/25x200 30 bar») até haver
//! ajustes. Continuam a valer até se mudar um deles.

use std::fmt;

use super::actuators as a;
use super::air::{STROKE, VOLUME};
use super::flow::{CRACKING_PRESSURE, SWITCH_PRESSURE};
use super::oil_actuators::{LOAD_IN, LOAD_OUT, RETURN_FRICTION, VISCOUS_FRICTION};
use super::oil_regulators::{BY_FLOW, REGULATES, SET_FLOW};
use super::oil_supply::{MAX_PRESSURE, POLYTROPIC, ROTATION};
use super::supply::PRECHARGE;
use super::{oil_flow, SchematicItem};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::hidraulica as h;

/// A rotação com que se mostra uma bomba de que só se escreveu o caudal.
const ROTATION_IN_VALUE: f64 = 1320.0;
const MAX_PRESSURE_IN_VALUE: f64 = 25.0;
/// O que valia uma peça com o valor vazio até à 0.0.3.
const OLD_PUMP: &str = "10 l/min";
const OLD_ACCUMULATOR: &str = "1 l 30 bar";
const OLD_REGULATOR: &str = "5 l/min";
const OLD_CYLINDER: &str = "40/25x200 30 bar";
const OLD_MOTOR: &str = "10 cm3 30 bar";

/// O que então andava com a haste (kg), e o que a travava com a velocidade (N·s/m).
const OLD_MASS: f64 = 0.5;
const OLD_VISCOUS: f64 = 100.0;
/// A pressão para vencer o atrito no recuo de um de duplo efeito, e a da mola de um de simples
/// efeito no princípio e no fim do curso (kPa).
const OLD_RETURN_KPA: f64 = 500.0;
const OLD_SPRING_KPA: [f64; 2] = [100.0, 200.0];
/// O caudal com que essa mola o recolhia (l/min).
const OLD_RETURN_LPM: f64 = 10.0;
/// O atrito e a inércia de um motor.
const OLD_MOTOR_FRICTION: f64 = 0.001;
const OLD_MOTOR_INERTIA: f64 = 0.0001;

/// O que um ajuste valia: um número, ou a opção escolhida.
#[derive(Clone, Copy)]
pub(super) enum Value {
    Number(f64),
    Choice(&'static str),
}

impl fmt::Display for Value {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Number(number) => number.fmt(f),
            Self::Choice(option) => f.write_str(option),
        }
    }
}

type Settings = Vec<(&'static str, Value)>;

/// Os ajustes escritos num valor como «10 l/min» ou «1 l 30 bar».
fn from_text(class: &str, value: &str) -> Option<Settings> {
    let rounded = |x: f64| (x * 1e4).round() / 1e4;
    let lpm = || Some(f64::from(h::caudal(value)?) / 100.0);
    let numbers = match class {
        h::BOMBA => vec![
            (ROTATION, ROTATION_IN_VALUE),
            (
                a::DISPLACEMENT,
                rounded(lpm()? * 1000.0 / ROTATION_IN_VALUE),
            ),
            (MAX_PRESSURE, MAX_PRESSURE_IN_VALUE),
            (a::LEAKAGE, 0.0),
        ],
        h::ACUMULADOR => {
            let (cm3, kpa) = h::dados_do_acumulador(value)?;
            vec![
                (VOLUME, f64::from(cm3) / 1000.0),
                (PRECHARGE, f64::from(kpa) / 1000.0),
                (POLYTROPIC, 1.0),
            ]
        }
        h::REGULADORA | h::REGULADORA_RETENCAO => {
            return Some(vec![
                (REGULATES, Value::Choice(BY_FLOW)),
                (SET_FLOW, Value::Number(lpm()?)),
            ])
        }
        h::CILINDRO_DUPLO | h::CILINDRO_SIMPLES => cylinder(class, value)?,
        h::MOTOR => {
            let (cm3, kpa) = h::dados_motor(value)?;
            let litres = f64::from(cm3) / 1000.0;
            let torque = litres * f64::from(kpa) / std::f64::consts::TAU;
            vec![
                (a::DISPLACEMENT, litres),
                (a::EXTERNAL_TORQUE, rounded(torque)),
                (a::FRICTION, OLD_MOTOR_FRICTION),
                (a::INERTIA, OLD_MOTOR_INERTIA),
                (a::LEAKAGE, 0.0),
            ]
        }
        _ => oil_flow::from_text(class, value)?,
    };
    let numbers = numbers.into_iter();
    Some(numbers.map(|(k, x)| (k, Value::Number(x))).collect())
}

/// As medidas de um cilindro e a carga, que então se escrevia em bar.
fn cylinder(class: &str, value: &str) -> Option<Vec<(&'static str, f64)>> {
    let old = h::dados_cilindro(value)?;
    // N por kPa e por cm², aos centésimos.
    let force = |kpa: f64, area: f64| (0.1 * kpa * area * 100.0).round() / 100.0;
    let (bore, ring) = (old.area_embolo(), old.area_anular());
    let load = f64::from(old.carga_kpa);
    let mut settings = vec![
        (a::BORE, f64::from(old.embolo_mm)),
        (a::ROD_DIAMETER, f64::from(old.haste_mm)),
        (STROKE, f64::from(old.curso_mm)),
        (a::BREAKAWAY_FORCE, 0.0),
        (a::FRICTION_FORCE, 0.0),
        (VISCOUS_FRICTION, OLD_VISCOUS),
        (a::MASS, OLD_MASS),
    ];
    if class == h::CILINDRO_DUPLO {
        settings.push((LOAD_OUT, force(load, bore)));
        settings.push((LOAD_IN, force(OLD_RETURN_KPA, ring)));
        return Some(settings);
    }
    // A carga de um de simples efeito já incluía a mola.
    let [first, last] = OLD_SPRING_KPA;
    let spring = (first + last) / 2.0;
    let metres_per_second = OLD_RETURN_LPM / 6.0 / bore;
    let slows = 0.1 * spring * bore / metres_per_second;
    settings.push((LOAD_OUT, force((load - spring).max(0.0), bore)));
    settings.push((RETURN_FRICTION, slows.round()));
    settings.push((a::SPRING_START, first / 1000.0));
    settings.push((a::SPRING_END, last / 1000.0));
    Some(settings)
}

/// O ajuste que, escrito na peça, diz que o valor dela já não conta.
fn settles(class: &str) -> Option<&'static str> {
    match class {
        h::BOMBA | h::MOTOR => Some(a::DISPLACEMENT),
        h::ACUMULADOR => Some(VOLUME),
        h::LIMITADORA => Some(CRACKING_PRESSURE),
        h::PRESSOSTATO => Some(SWITCH_PRESSURE),
        h::REGULADORA | h::REGULADORA_RETENCAO => Some(REGULATES),
        h::CILINDRO_DUPLO | h::CILINDRO_SIMPLES => Some(a::BORE),
        _ => None,
    }
}

/// Um ajuste que ainda está no valor da peça.
#[derive(Clone, Copy)]
pub(super) struct InValue {
    key: &'static str,
    now: Value,
}

impl InValue {
    pub(super) fn of(item: &SchematicItem, key: &str) -> Option<Self> {
        let (key, now) = (written(item)?.into_iter()).find(|(k, _)| *k == key)?;
        Some(Self { key, now })
    }

    pub(super) fn read(self) -> String {
        self.now.to_string()
    }

    /// Passa todos para os ajustes, e tira-os do valor se ele só dizia isso.
    pub(super) fn write(self, item: &mut SchematicItem, value: String) {
        let all = written(item).unwrap_or_default();
        let texts = all.into_iter().map(|(k, x)| (k.to_string(), x.to_string()));
        item.params.extend(texts);
        item.params.insert(self.key.to_string(), value);
        let technical = |word: &str| {
            // Também «40/25x200».
            let of_number =
                |c: char| c.is_ascii_digit() || matches!(c, '.' | ',' | '/' | 'x' | '×');
            let unit = word.trim_start_matches(of_number);
            ["", "l/min", "lpm", "l", "cm3", "cm³", "bar", "mpa", "psi"]
                .contains(&unit.to_lowercase().as_str())
        };
        if item.value.split_whitespace().all(technical) {
            item.value.clear();
        }
    }
}

/// Se o valor da peça são estes números, e não um texto que alguém lhe pôs.
pub(super) fn is_technical(item: &SchematicItem) -> bool {
    written(item).is_some()
}

/// Os ajustes que a peça ainda tem no valor.
fn written(item: &SchematicItem) -> Option<Settings> {
    let class = fluidsim_class_of(item)?;
    let settled = item.params.contains_key(settles(&class)?);
    (!settled).then(|| from_text(&class, &item.value))?
}

/// O caudal escrito no valor de uma bomba, sem o arredondamento da cilindrada (l/min).
pub fn flow_in_value(item: &SchematicItem) -> Option<f64> {
    InValue::of(item, ROTATION)?;
    Some(f64::from(h::caudal(&item.value)?) / 100.0)
}

/// Se este ajuste se guarda mesmo no valor inicial, para o valor da peça não voltar a contar.
pub(super) fn always_kept(item: &SchematicItem, key: &str) -> bool {
    let class = fluidsim_class_of(item).unwrap_or_default();
    settles(&class) == Some(key) && from_text(&class, &item.value).is_some()
}

/// Uma bomba ou um acumulador de um projeto antigo, sem números no valor, fica com os que então
/// valiam.
pub(crate) fn keep_old_start(item: &mut SchematicItem) {
    let class = fluidsim_class_of(item).unwrap_or_default();
    let old = match class.as_str() {
        h::BOMBA => OLD_PUMP,
        h::ACUMULADOR => OLD_ACCUMULATOR,
        _ => return,
    };
    keep(item, &class, old);
}

/// O mesmo numa limitadora ou num pressostato.
pub(crate) fn keep_old_pressure(item: &mut SchematicItem) {
    let class = fluidsim_class_of(item).unwrap_or_default();
    let old = match class.as_str() {
        h::LIMITADORA => oil_flow::OLD_RELIEF,
        h::PRESSOSTATO => oil_flow::OLD_SWITCH,
        _ => return,
    };
    keep(item, &class, old);
}

/// O mesmo numa reguladora de caudal, num cilindro ou num motor.
pub(crate) fn keep_old_actuator(item: &mut SchematicItem) {
    let class = fluidsim_class_of(item).unwrap_or_default();
    let old = match class.as_str() {
        h::REGULADORA | h::REGULADORA_RETENCAO => OLD_REGULATOR,
        h::CILINDRO_DUPLO | h::CILINDRO_SIMPLES => OLD_CYLINDER,
        h::MOTOR => OLD_MOTOR,
        _ => return,
    };
    keep(item, &class, old);
}

/// Escreve os ajustes do valor `old`, se a peça não diz os dela.
fn keep(item: &mut SchematicItem, class: &str, old: &str) {
    let settled = settles(class).is_some_and(|key| item.params.contains_key(key));
    if settled {
        return;
    }
    if from_text(class, &item.value).is_none() {
        let settings = from_text(class, old).unwrap_or_default();
        let texts = settings
            .into_iter()
            .map(|(k, x)| (k.to_string(), x.to_string()));
        item.params.extend(texts);
    }
}
