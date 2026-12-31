//! As peças de óleo da folha, no cálculo e de volta. As direcionais estão em `valves.rs`.

use crate::base::tables::{HashMap, HashSet};

use fluidos::contrato::EstadoCarretel;
use fluidos::motor::Porta;
use fluidos::oleo::{PecaOleo, RESISTENCIA};

use super::links::solenoid_on;
use super::motor::internal_node;
use super::readback::mirror_spool;
use crate::model::SchematicItem;
use crate::symbols::pneu::{hidraulica, qet_hidraulico};

/// Peças de óleo de um item; nada se a classe não for hidráulica.
///
/// Um borne em falta fica num nó só dele, para não ligar peças por engano.
pub(super) fn oil_part(
    item: &SchematicItem,
    classe: &str,
    mapa: &HashMap<String, u32>,
) -> Option<PecaOleo> {
    let id = item.id as u32;
    let no = |nome: &str| {
        mapa.get(nome)
            .copied()
            .unwrap_or_else(|| internal_node(id, nome))
    };
    if let Some(valvula) = qet_hidraulico::valvula(classe) {
        let portas = ["P", "T", "A", "B"]
            .iter()
            .map(|n| Porta::nova(*n, no(n)))
            .collect();
        return Some(PecaOleo::Direcional {
            id,
            valvula,
            portas,
            resistencia: RESISTENCIA,
            carretel: None,
        });
    }
    match classe {
        hidraulica::RESERVATORIO => Some(PecaOleo::Reservatorio { id, no: no("T") }),
        // O manómetro só lê o nó.
        _ => None,
    }
}

/// Posição de uma válvula de óleo do QElectroTech: muda logo, com o solenoide ou à mão.
pub(super) fn library_spool(
    item: &SchematicItem,
    classe: &str,
    latched: bool,
    coils: &HashSet<String>,
) -> EstadoCarretel {
    let on = if qet_hidraulico::manual(classe) {
        latched
    } else {
        solenoid_on(item, classe, 0, coils)
    };
    if on {
        EstadoCarretel::Acionado
    } else {
        EstadoCarretel::Repouso
    }
}

/// Espelha uma peça de óleo no estado visível do item.
pub(super) fn mirror_oil_part(
    s: &mut crate::model::ItemSimState,
    part: Option<&PecaOleo>,
    dt_ms: u64,
) {
    match part {
        Some(PecaOleo::Direcional { valvula, .. }) => mirror_spool(s, valvula, dt_ms),
        Some(PecaOleo::Pressostato { fechado, .. }) => {
            s.active = *fechado;
            s.timer_elapsed_ms = u64::from(*fechado) * 1000;
        }
        _ => {}
    }
}
