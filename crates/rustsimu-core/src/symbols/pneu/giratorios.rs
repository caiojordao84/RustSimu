//! Os motores de ar e os atuadores rotativos.
//!
//! O motor tem um desenho parado e um por sentido; o rotativo mostra o ângulo em que está, e o que
//! leva carga mostra também a massa na ponta do braço.

use super::cilindro::porta;
use super::estados::{conceito, desenhos, Peca};
use super::tela::{Lado, Ponto, Tela};
use super::TerminalSimbolo;
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};

pub const MOTOR: &str = "PAR2";
pub const MOTOR_COM_ESCAPE: &str = "PAR3";
pub const ROTATIVO: &str = "PARO";
pub const ROTATIVO_COM_CARGA: &str = "PAROC";
/// O de óleo, com o mesmo desenho; o resto dele está em [`super::atuadores_oleo`].
pub const ROTATIVO_DE_OLEO: &str = "HGIR";

/// As peças desta família, pela ordem da biblioteca.
pub const CLASSES: &[&str] = &[MOTOR, MOTOR_COM_ESCAPE, ROTATIVO, ROTATIVO_COM_CARGA];

const PECAS: &[Peca] = &[
    (
        MOTOR_COM_ESCAPE,
        "pneu.motor.mid_exhaust",
        &["1", "2", "3"],
        [
            "Motor pneumático com escape central",
            "Air motor with mid-exhaust",
        ],
    ),
    (
        ROTATIVO,
        "pneu.semi_rotary",
        &["1", "2"],
        ["Atuador rotativo", "Semi-rotary actuator"],
    ),
    (
        ROTATIVO_COM_CARGA,
        "pneu.semi_rotary.load",
        &["1", "2"],
        [
            "Atuador rotativo com carga",
            "Semi-rotary actuator with load",
        ],
    ),
];

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    PECAS.iter().map(|peca| {
        let (kind, tag) = match e_motor(peca.0) {
            true => (CanonicalKind::Motor, "-M"),
            false => (CanonicalKind::PneumaticCylinder, "-A"),
        };
        conceito(peca, SimulationDomain::Pneumatic, kind, tag)
    })
}

pub fn e_motor(classe: &str) -> bool {
    matches!(classe, MOTOR | MOTOR_COM_ESCAPE)
}

pub fn e_rotativo(classe: &str) -> bool {
    matches!(classe, ROTATIVO | ROTATIVO_COM_CARGA | ROTATIVO_DE_OLEO)
}

/// Parado, com ar em 1 e com ar em 2.
fn do_motor(classe: &str) -> Option<&'static [&'static str]> {
    Some(match classe {
        MOTOR => {
            desenhos!("cilindros-motores": "air_motor_rest", "air_motor_act", "air_motor_reverse")
        }
        MOTOR_COM_ESCAPE => desenhos!(
            "cilindros-motores":
            "air_motor_mid_exhaust_rest",
            "air_motor_mid_exhaust_act",
            "air_motor_mid_exhaust_reverse",
        ),
        _ => return None,
    })
}

/// O sentido em que um motor se desenha: 1 é o dos ponteiros do relógio.
pub fn svg_do_motor(classe: &str, sentido: i8) -> Option<String> {
    let estado = match sentido {
        0 => 0,
        1.. => 1,
        _ => 2,
    };
    Some(do_motor(classe)?[estado].to_owned())
}

/// O desenho com a peça a `pos` do curso (de 0 a 1), e as vias dela.
pub fn svg(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    if matches!(classe, ROTATIVO | ROTATIVO_COM_CARGA) {
        return Some(rotativo(pos, classe == ROTATIVO_COM_CARGA, ["1", "2"]));
    }
    let svg = svg_do_motor(classe, i8::from(pos >= 0.5))?;
    let bornes = super::svg_editaveis::bornes(&svg, &[]);
    Some((svg, bornes))
}

/// O eixo, com a caixa de folga igual à dos cilindros por baixo.
const EIXO: Ponto = (24.0, -40.0);

/// Uma volta de 180 graus no desenho, da esquerda para a direita e por cima.
pub(super) fn rotativo(
    pos: f64,
    carga: bool,
    vias: [&'static str; 2],
) -> (String, Vec<TerminalSimbolo>) {
    let mut t = Tela::default();
    let em = |graus: f64, raio: f64| {
        let (sen, cos) = graus.to_radians().sin_cos();
        (EIXO.0 + raio * cos, EIXO.1 - raio * sen)
    };
    (t.camada("Casing"))
        .arco((-8.0, -40.0), 32.0, (56.0, -40.0))
        .linha(&[(-8.0, -40.0), (-8.0, -12.0), (56.0, -12.0), (56.0, -40.0)]);
    porta(&mut t, 0.0);
    porta(&mut t, 48.0);
    (t.camada("Stops"))
        .linha(&[(-8.0, -34.0), (0.0, -34.0)])
        .linha(&[(48.0, -34.0), (56.0, -34.0)]);
    (t.camada("Rotation"))
        .arco(em(155.0, 40.0), 40.0, em(25.0, 40.0))
        .seta(em(35.0, 40.0), em(25.0, 40.0), [7.0, 2.8])
        .seta(em(145.0, 40.0), em(155.0, 40.0), [7.0, 2.8]);
    let angulo = 180.0 * (1.0 - pos);
    let ponta = if carga { 52.0 } else { 26.0 };
    (t.camada("Vane"))
        .linha(&[EIXO, em(angulo, ponta)])
        .disco(EIXO, 3.0);
    if carga {
        t.camada("Load").disco(em(angulo, ponta + 7.0), 7.0);
    } else {
        (t.camada("Shaft"))
            .linha(&[(56.0, -30.0), (76.0, -30.0)])
            .linha(&[(56.0, -24.0), (76.0, -24.0)]);
    }
    (t.camada("Ports"))
        .linha(&[(0.0, -4.0), (0.0, 0.0)])
        .linha(&[(48.0, -4.0), (48.0, 0.0)]);
    t.via(vias[0], (0, 0), Lado::Sul, (8.0, 2.5));
    t.via(vias[1], (48, 0), Lado::Sul, (56.0, 2.5));
    t.fecha(match carga {
        true => [-60, -120, 168, 136],
        false => [-36, -100, 128, 116],
    })
}

#[cfg(test)]
mod tests;
