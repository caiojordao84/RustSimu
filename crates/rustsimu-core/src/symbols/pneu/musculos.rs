//! Os músculos pneumáticos: um tubo que alarga e encurta com o ar, sozinho ou com cilindros ao lado.

use super::cilindro::cilindro_do_musculo;
use super::estados::{conceito, Peca};
use super::tela::{Lado, Ponto, Tela};
use super::TerminalSimbolo;
use crate::model::SchematicItem;
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::params::{self, actuators, air};

pub const MUSCULO: &str = "PMUS1";
pub const COM_UM_CILINDRO: &str = "PMUS2";
pub const COM_DOIS_CILINDROS: &str = "PMUS3";

/// As peças desta família, pela ordem da biblioteca.
pub const CLASSES: &[&str] = &[MUSCULO, COM_UM_CILINDRO, COM_DOIS_CILINDROS];

/// A via do músculo é a 1; cada cilindro tem a do avanço e a do recuo.
pub const VIAS: &[&str] = &["1", "2", "3", "4", "5"];

const PECAS: &[Peca] = &[
    (
        MUSCULO,
        "pneu.muscle",
        &["1"],
        ["Músculo pneumático", "Pneumatic muscle"],
    ),
    (
        COM_UM_CILINDRO,
        "pneu.muscle.cylinder",
        &["1", "2", "3"],
        [
            "Músculo com um cilindro de dupla ação",
            "Pneumatic muscle with one double-acting cylinder",
        ],
    ),
    (
        COM_DOIS_CILINDROS,
        "pneu.muscle.two_cylinders",
        VIAS,
        [
            "Músculo com dois cilindros de dupla ação",
            "Pneumatic muscle with two double-acting cylinders",
        ],
    ),
];

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    PECAS.iter().map(|peca| {
        conceito(
            peca,
            SimulationDomain::Pneumatic,
            CanonicalKind::PneumaticCylinder,
            "-A",
        )
    })
}

pub fn e_musculo(classe: &str) -> bool {
    CLASSES.contains(&classe)
}

/// Quantos cilindros tem ao lado.
pub fn cilindros(classe: &str) -> usize {
    CLASSES.iter().position(|c| *c == classe).unwrap_or(0)
}

/// Canto da TAG em relação à âncora, por cima do corpo.
pub fn canto_da_tag(classe: &str) -> (i32, i32) {
    match classe {
        // Por cima do cilindro virado e das vias dele.
        COM_DOIS_CILINDROS => (-2, -19),
        _ => (4, -7),
    }
}

/// O que pode encurtar, em mm: um quarto do comprimento, ou o curso dos cilindros se for menos.
pub fn curso_mm(item: &SchematicItem, classe: &str) -> f64 {
    let mm = |key| params::number(item, key).unwrap_or_default();
    let todo = mm(actuators::LENGTH) * fluidos::motor::CONTRACAO_MAXIMA;
    match cilindros(classe) {
        0 => todo,
        _ => todo.min(mm(air::STROKE)),
    }
}

/// Quanto está contraído ao começar, em milésimos. A posição é a do êmbolo dos cilindros.
pub fn inicio_pm(item: &SchematicItem, classe: &str) -> u16 {
    let posicao = params::number(item, air::PISTON_POSITION).unwrap_or_default();
    (posicao / curso_mm(item, classe) * 1000.0)
        .round()
        .clamp(0.0, 1000.0) as u16
}

/// Quanto encurta no desenho, em px.
const ENCURTA: f64 = 40.0;
/// A meia largura sem ar, e quanto mais tem todo contraído.
const FINO: f64 = 10.0;
const ALARGA: f64 = 10.0;

/// O músculo entre `a` e `b`, com as fibras cruzadas.
fn membrana(t: &mut Tela, a: f64, b: f64, contraido: f64) {
    let meia = |x: f64| {
        let onda = (std::f64::consts::PI * (x - a) / (b - a)).sin().max(0.0);
        FINO + ALARGA * contraido * onda.powf(0.6)
    };
    let partes = |n: usize| (0..=n).map(move |i| (i, a + (b - a) * i as f64 / n as f64));
    let troco = if contraido > 0.0 { 36 } else { 1 };
    let borda = |s: f64| -> Vec<Ponto> { partes(troco).map(|(_, x)| (x, s * meia(x))).collect() };
    t.camada("Muscle").linha(&borda(-1.0)).linha(&borda(1.0));
    t.camada("Fibres");
    for lado in [1.0, -1.0] {
        let fibra: Vec<Ponto> = partes(12)
            .map(|(i, x)| (x, lado * if i % 2 == 1 { meia(x) } else { -meia(x) }))
            .collect();
        t.linha(&fibra);
    }
}

/// A seta da força, enquanto puxa.
fn forca(t: &mut Tela, (x, y): Ponto, comprimento: f64, contraido: f64) {
    if contraido > 0.0 {
        (t.camada("Force")).seta((x, y), (x - comprimento, y), [8.0, 2.8]);
    }
}

fn entrada(t: &mut Tela, [topo, h]: [f64; 2], camada: &'static str) {
    t.camada("Ports").linha(&[(4.0, 0.0), (12.0, 0.0)]);
    (t.camada(camada)).frente([12.0, topo, 16.0, h]).triangulo([
        (12.0, -4.0),
        (12.0, 4.0),
        (20.0, 0.0),
    ]);
}

/// O desenho com o músculo contraído a `pos` do que pode (de 0 a 1), e as vias dele.
pub fn svg(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    if !e_musculo(classe) {
        return None;
    }
    let mut t = Tela::default();
    let puxa = ENCURTA * pos;
    let cilindros = cilindros(classe);
    if cilindros == 0 {
        let fim = 188.0 - puxa;
        entrada(&mut t, [-14.0, 28.0], "Fitting");
        membrana(&mut t, 28.0, fim, pos);
        t.camada("Fitting").frente([fim, -14.0, 16.0, 28.0]);
        (t.camada("Rod"))
            .frente([fim + 16.0, -5.0, 32.0, 10.0])
            .frente([fim + 48.0, -14.0, 10.0, 28.0]);
        forca(&mut t, (fim + 42.0, -24.0), 26.0, pos);
    } else {
        let placa = 268.0 - puxa;
        let topo = if cilindros == 2 { -108.0 } else { -14.0 };
        entrada(&mut t, [topo, 108.0 - topo], "Frame");
        for (virada, y) in [(false, 120.0), (true, -120.0)].into_iter().take(cilindros) {
            t.origem = (48.0, y);
            t.virada = virada;
            cilindro_do_musculo(&mut t, 1.0 - 0.5 * pos);
        }
        t.origem = (0.0, 0.0);
        t.virada = false;
        membrana(&mut t, 28.0, placa - 16.0, pos);
        (t.camada("Fitting")).frente([placa - 16.0, -14.0, 16.0, 28.0]);
        let alto = if cilindros == 2 { -96.0 } else { -20.0 };
        t.camada("Yoke").frente([placa, alto, 12.0, 96.0 - alto]);
        forca(&mut t, (placa + 38.0, 0.0), 24.0, pos);
    }
    t.via("1", (0, 0), Lado::Oeste, (-2.0, -8.0));
    let dos_cilindros = [
        (48, 120, Lado::Sul, 122.5),
        (168, 120, Lado::Sul, 122.5),
        (48, -120, Lado::Norte, -117.5),
        (168, -120, Lado::Norte, -117.5),
    ];
    let vias = VIAS[1..].iter().zip(dos_cilindros).take(2 * cilindros);
    for (nome, (x, y, lado, texto)) in vias {
        t.via(nome, (x, y), lado, (f64::from(x) + 8.0, texto));
    }
    Some(t.fecha(match cilindros {
        0 => [-16, -40, 280, 64],
        1 => [-16, -40, 328, 176],
        _ => [-16, -136, 328, 272],
    }))
}

#[cfg(test)]
mod tests;
