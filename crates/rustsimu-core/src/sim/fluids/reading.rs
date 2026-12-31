//! O que se lê ao passar o rato por uma peça de ar ou de óleo.

use fluidos::contrato::EstadoCarretel;
use fluidos::oleo::PecaOleo;

use crate::model::{SchematicItem, SimState};
use crate::symbols::params::{self, actuators};
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::{giratorios, musculos};
use crate::text::i18n::AppLanguage;

/// O curso, a pressão ou o estado de uma peça durante a simulação.
pub fn live_reading_in(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    let id = item.id as u32;
    if let Some(reading) = super::proportional::reading(lang, item, sim) {
        return Some(reading);
    }
    if let Some(reading) = actuator_reading(lang, item, sim) {
        return Some(reading);
    }
    if let Some(reading) = super::oil_flow::reading(lang, item, sim) {
        return Some(reading);
    }
    let own = super::oil_actuators::reading(lang, item, sim)
        .or_else(|| super::oil_regulators::reading(lang, item, sim))
        .or_else(|| super::oil_meters::reading(item, sim));
    if own.is_some() {
        return own;
    }
    if let Some(reading) = super::oil_supply::reading(lang, item, sim) {
        return Some(reading);
    }
    if let Some(p) = sim.fluids.pistao(id) {
        return Some(lang.format("Curso: {}%", &[&format_args!("{:.0}", p.pos() * 100.0)]));
    }
    if let Some(rpm) = sim.fluids.motor_rpm(id) {
        return Some(turning(
            lang,
            format!("{:.0}", rpm.abs()),
            rpm.signum() as i8 * i8::from(rpm != 0.0),
        ));
    }
    match sim.fluids.peca_oleo(id)? {
        PecaOleo::Direcional { valvula, .. } if !valvula.tem_centro() => Some(
            if valvula.estado == EstadoCarretel::Acionado {
                lang.tr("Acionada")
            } else {
                lang.tr("Em repouso")
            }
            .into(),
        ),
        PecaOleo::Pressostato { fechado, no, .. } => Some(lang.format(
            "{} bar, contato {}",
            &[
                &format_args!("{:.0}", f64::from(sim.fluids.pressao_kpa(*no)) / 100.0),
                &if *fechado {
                    lang.tr("fechado")
                } else {
                    lang.tr("aberto")
                },
            ],
        )),
        _ => None,
    }
}

pub(super) fn turning(lang: AppLanguage, rpm: String, direction: i8) -> String {
    let way = match direction {
        1 => lang.tr("Sentido horário"),
        -1 => lang.tr("Sentido anti-horário"),
        _ => lang.tr("parado"),
    };
    format!("{rpm} rpm · {way}")
}

/// O ângulo de um rotativo e quanto encurtou um músculo.
fn actuator_reading(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    let class = fluidsim_class_of(item)?;
    let at = || Some(sim.fluids.pistao(item.id as u32)?.pos());
    if giratorios::e_rotativo(&class) {
        let whole = params::number(item, actuators::MAX_ANGLE)?;
        return Some(lang.format(
            "Ângulo: {}°",
            &[&format_args!("{:.0}", f64::from(at()?) * whole)],
        ));
    }
    if musculos::e_musculo(&class) {
        let shorter = f64::from(at()?) * musculos::curso_mm(item, &class);
        return Some(lang.format("Contração: {} mm", &[&format_args!("{shorter:.0}")]));
    }
    None
}
