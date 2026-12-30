//! Um músculo pneumático: com ar alarga e encurta. Só puxa.
//!
//! A força é a da malha cruzada que o envolve: a maior esticado, e nenhuma quando encurtou um
//! quarto. O volume que ganha é o trabalho que faz, a dividir pela pressão.

use super::cilindro::Cilindro;
use crate::rede::{Camara, Embolo};

/// Quanto encurta no máximo, em parte do comprimento.
pub const CONTRACAO_MAXIMA: f64 = 0.25;
/// A pressão a que se dá a força dele (kPa).
const ENSAIO_KPA: f64 = 600.0;
/// A borracha, que o volta a esticar: a pressão que a vence no princípio e no fim (kPa).
const BORRACHA_KPA: [f64; 2] = [10.0, 20.0];
/// A velocidade a que chega com a força toda e nada a travá-lo (cm/s).
const VELOCIDADE: f64 = 300.0;

#[derive(Debug, Clone, PartialEq)]
pub struct Musculo {
    pub diametro_mm: f64,
    pub comprimento_mm: f64,
    /// A força esticado, com 6 bar (N).
    pub forca_n: f64,
    pub massa_kg: f64,
    /// O que se opõe à contração (N).
    pub carga_n: f64,
    /// O atrito da carga para arrancar e a andar (N).
    pub atrito_n: [f64; 2],
    /// Quantos cilindros tem ao lado, e como é cada um. A haste está toda fora com ele esticado.
    pub cilindros: usize,
    pub cilindro: Cilindro,
}

impl Musculo {
    /// O que anda, do esticado ao mais curto (cm). Os cilindros podem não o deixar ir até ao fim.
    pub fn curso_cm(&self) -> f64 {
        let todo = self.comprimento_mm / 10.0 * CONTRACAO_MAXIMA;
        match self.cilindros {
            0 => todo,
            _ => todo.min(self.cilindro.curso_cm),
        }
    }

    /// A área que puxa (cm²), por potências da posição.
    fn area(&self) -> [f64; 3] {
        // (1 − ε)² − (1 − ε máx.)², a dividir pelo que dá esticado.
        let cheia = 10.0 * self.forca_n / ENSAIO_KPA;
        let fim = 1.0 - CONTRACAO_MAXIMA;
        let escala = cheia / (1.0 - fim * fim);
        let k = 10.0 * self.curso_cm() / self.comprimento_mm;
        [cheia, -2.0 * k * escala, k * k * escala]
    }

    pub(super) fn embolo(&self, volume: &dyn Fn(usize) -> Option<usize>, posicao: f64) -> Embolo {
        let curso = self.curso_cm();
        let raio = self.diametro_mm / 20.0;
        let dentro = std::f64::consts::PI * raio * raio * self.comprimento_mm / 10.0;
        let mut camaras: Vec<Camara> = (volume(0).into_iter())
            .map(|v| Camara {
                volume: v,
                area: self.area(),
                inicio: dentro,
            })
            .collect();
        let [a, b] = self.cilindro.areas_cm2;
        for n in 0..self.cilindros {
            // Ao contrair, a haste recolhe: a câmara de avanço despeja-se.
            camaras.extend(volume(1 + 2 * n).map(|v| Camara {
                inicio: a * self.cilindro.curso_cm,
                ..Camara::retorno(v, a, curso)
            }));
            camaras.extend(volume(2 + 2 * n).map(|v| Camara::avanco(v, b)));
        }
        let quantos = self.cilindros as f64;
        let c = &self.cilindro;
        let seco = quantos * c.atrito.arranque_n;
        let [preso, a_andar] = self.atrito_n;
        Embolo {
            camaras,
            curso,
            posicao,
            velocidade: 0.0,
            massa: self.massa_kg + quantos * c.massa_kg,
            mola: BORRACHA_KPA.map(|p| p / ENSAIO_KPA * self.forca_n),
            atrito: [
                self.forca_n / VELOCIDADE + quantos * c.atrito.viscoso,
                quantos * c.atrito.quadrado,
            ],
            arranque: a_andar + seco,
            preso: preso + seco,
            carga: self.carga_n,
            ..Embolo::default()
        }
    }
}
