//! O que se lê ao passar o rato por uma peça de ar ou de óleo.

use fluidos::contrato::EstadoCarretel;
use fluidos::oleo::{enchimento, PecaOleo};

use crate::model::{SchematicItem, SimState};

/// O curso, a pressão ou o estado de uma peça durante a simulação.
pub fn live_reading_in(
    lang: crate::text::i18n::AppLanguage,
    item: &SchematicItem,
    sim: &SimState,
) -> Option<String> {
    let id = item.id as u32;
    if let Some(p) = sim.fluids.pistao(id) {
        return Some(lang.format("Curso: {}%", &[&format_args!("{:.0}", p.pos() * 100.0)]));
    }
    if let Some(girando) = sim.fluids.motor_girando(id) {
        return Some(lang.tr(if girando { "girando" } else { "parado" }).into());
    }
    match sim.fluids.peca_oleo(id)? {
        PecaOleo::Bomba {
            sobrepressao: true, ..
        } => Some(
            lang.tr("Sem saída para o óleo: falta uma limitadora de pressão")
                .into(),
        ),
        PecaOleo::Bomba { ligada: false, .. } => Some(lang.tr("Motor elétrico parado").into()),
        PecaOleo::Bomba { pressao, .. } => Some(lang.format(
            "Pressão: {} bar",
            &[&format_args!(
                "{:.0}",
                f64::from(sim.fluids.pressao_kpa(*pressao)) / 100.0
            )],
        )),
        PecaOleo::Limitadora { aberta, .. } => Some(
            if *aberta {
                lang.tr("Descarregando")
            } else {
                lang.tr("Fechada")
            }
            .into(),
        ),
        PecaOleo::Acumulador {
            no,
            volume_cm3,
            oleo_mm3,
            ..
        } => Some(lang.format(
            "{} bar, {}% de óleo",
            &[
                &format_args!("{:.0}", f64::from(sim.fluids.pressao_kpa(*no)) / 100.0),
                &format_args!("{:.0}", enchimento(*volume_cm3, *oleo_mm3) * 100.0),
            ],
        )),
        PecaOleo::Direcional { valvula, .. } if !valvula.tem_centro() => Some(
            if valvula.estado == EstadoCarretel::Acionado {
                lang.tr("Acionada")
            } else {
                lang.tr("Em repouso")
            }
            .into(),
        ),
        PecaOleo::Motor { rpm, sentido, .. } => {
            let giro = match sentido {
                1 => lang.tr("Sentido horário"),
                -1 => lang.tr("Sentido anti-horário"),
                _ => lang.tr("parado"),
            };
            Some(format!("{rpm} rpm · {giro}"))
        }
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
