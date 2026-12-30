//! Os atuadores com a eletroválvula embutida (RS10500 a RS10509).
//!
//! As contas são as da peça desmontada: o ar passa pela válvula e pelo regulador, enche a câmara, e
//! as forças movem o êmbolo (`embutidos/contas.rs`). A posição de cada válvula vem da tabela dela.

mod circuito;
mod contas;
mod curso;
mod folha;
mod outros;
mod valvula;

use crate::atuadores::contas::{double, Kind};
use curso::Unit;
use rustsimu_core::symbols::params::actuators as p;
use rustsimu_core::symbols::params::air::STROKE;

const ONE_CHAMBER: &[&str] = &["3/2", "5/2B", "5/3C", "5/3E"];
const TWO_CHAMBERS: &[&str] = &["5/2B", "4/2", "5/2M", "5/3C", "5/3E"];

const fn unit(tipo: i32, kind: Kind, only: Option<usize>) -> Unit {
    Unit {
        tipo,
        valve: if only.is_some() { "3/2" } else { "5/2B" },
        kind,
        only,
        own: &[],
    }
}

/// Cada assunto num fio, que juntos demoram o que demora o maior. Uma falha não esconde as outras.
fn together(parts: &[&(dyn Fn() + Sync)]) {
    std::thread::scope(|s| {
        for part in parts {
            s.spawn(part);
        }
    });
}

fn proves(unit: &Unit) {
    let valves = match unit.only {
        Some(_) => ONE_CHAMBER,
        None => TWO_CHAMBERS,
    };
    together(&[
        &|| valvula::proves(unit.tipo, valves),
        &|| unit.speeds(),
        &|| unit.sizes_and_forces(),
        &|| unit.leaks(),
        &|| unit.switches(),
        &|| unit.everywhere(),
    ]);
}

/// RS10500.
#[test]
fn simples_efeito_retorno_por_mola() {
    proves(&unit(10500, double("", 1.0, [false, true]), Some(0)));
}

/// RS10501.
#[test]
fn simples_efeito_avanco_por_mola() {
    proves(&unit(10501, double("", 1.0, [false, true]), Some(1)));
}

/// RS10502.
#[test]
fn dupla_acao() {
    proves(&unit(10502, double("", 1.0, [false, true]), None));
}

/// RS10503. Sem haste, as duas áreas são iguais.
#[test]
fn sem_haste() {
    proves(&unit(10503, double("", 1.0, [false, false]), None));
}

/// RS10504.
#[test]
fn magnetico() {
    proves(&unit(10504, double("", 1.0, [false, true]), None));
}

/// RS10505. A haste ocupa os dois lados.
#[test]
fn haste_passante() {
    proves(&unit(10505, double("", 1.0, [true, true]), None));
}

/// RS10506. Os mordentes andam 60 mm com um êmbolo de 32, e fecham-se até à peça.
#[test]
fn garra() {
    let unit = Unit {
        valve: "5/2M",
        own: &[(p::BORE, 32.0), (STROKE, 60.0)],
        ..unit(10506, double("", 1.0, [false, true]), None)
    };
    let valves = ["5/2M", "4/2", "5/2B", "5/3C", "5/3E"];
    together(&[
        &|| valvula::proves(10506, &valves),
        &|| unit.speeds(),
        &|| unit.sizes_and_forces(),
        &|| unit.leaks(),
        &|| unit.switches(),
        &|| unit.everywhere(),
        &outros::grips,
    ]);
}

/// RS10507.
#[test]
fn ventosa_com_gerador() {
    together(&[
        &|| valvula::proves(10507, &["3/2", "5/2B"]),
        &outros::generator,
        &outros::cup,
        &outros::cup_everywhere,
    ]);
}

/// RS10508.
#[test]
fn rotativo() {
    together(&[
        &|| valvula::proves(10508, TWO_CHAMBERS),
        &outros::swings,
        &outros::rotary_limits,
        &|| outros::rotary_everywhere(),
    ]);
}

/// RS10509.
#[test]
fn motor_reversivel() {
    let valves = ["5/3C", "4/2", "5/2M", "5/2B", "5/3E"];
    together(&[
        &|| valvula::proves(10509, &valves),
        &outros::turns,
        &outros::motor_everywhere,
    ]);
}
