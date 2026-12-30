//! Os cilindros: das medidas de cada um ao êmbolo que se calcula.

use crate::motor::passagens::Abre;
use crate::rede::{Camara, Embolo, Regra, ATMOSFERA_KPA};

pub(super) const GRAVIDADE: f64 = 9.81;
/// N por kPa·cm².
const N_POR_KPA_CM2: f64 = 0.1;
/// A entrada de uma câmara fora do amortecimento: larga, para não contar.
const ENTRADA_LPM: f64 = 5000.0;

/// O que trava um êmbolo.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Atrito {
    /// N·s/cm.
    pub viscoso: f64,
    /// N·s²/cm².
    pub quadrado: f64,
    /// O atrito seco (N).
    pub arranque_n: f64,
}

/// Uma massa na ponta de um braço, num eixo horizontal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Braco {
    /// A força com o braço na horizontal.
    pub maxima: f64,
    /// O ângulo dele com a horizontal no princípio do curso (rad), a contar da esquerda.
    pub inicio: f64,
}

/// O que fecha a saída do ar perto do fim do curso.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Amortecimento {
    pub comprimento_cm: f64,
    /// Se amortece a chegar ao recuo e ao avanço.
    pub lados: [bool; 2],
    /// O caudal da agulha por cm² de êmbolo e pela pressão da câmara: é a velocidade a que o
    /// deixa ir (cm/s).
    pub velocidade_cm_s: f64,
    /// A área do lado que cada fim de curso despeja (cm²).
    pub areas: [f64; 2],
}

impl Amortecimento {
    /// A condutância da agulha que fica aberta, para uma câmara com esta área (cm²).
    pub(super) fn agulha(&self, area: f64) -> f64 {
        // cm³/s à pressão da câmara são 0,06 l/min, e em ar livre tantas vezes mais quanta a
        // pressão absoluta.
        self.velocidade_cm_s * area * 0.06 / ATMOSFERA_KPA
    }
}

/// Fugas em l/min por bar de pressão absoluta.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Vazamentos {
    /// De uma câmara para a outra; num de simples ação, para fora.
    pub interno: f64,
    pub via_a: f64,
    pub via_b: f64,
}

/// As medidas de um cilindro, como as traz a ficha dele.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Medidas {
    pub embolo_mm: f64,
    /// A haste do lado da tampa de trás e a da frente. Zero, se não a houver.
    pub hastes_mm: [f64; 2],
    /// Quantos êmbolos iguais, lado a lado.
    pub embolos: f64,
    pub curso_mm: f64,
    /// A pressão e a velocidade a que se mediram os atritos.
    pub referencia_kpa: f64,
    pub velocidade_m_s: f64,
    pub atrito_n: f64,
    pub arranque_n: f64,
    pub massa_kg: f64,
    /// Zero na horizontal, 90 com a haste para cima.
    pub angulo_graus: f64,
    /// O atrito a mais de um cilindro avariado (N·s/m).
    pub atrito_a_mais: f64,
}

impl Default for Medidas {
    fn default() -> Self {
        Self {
            embolo_mm: 20.0,
            hastes_mm: [0.0, 8.0],
            embolos: 1.0,
            curso_mm: 200.0,
            referencia_kpa: 600.0,
            velocidade_m_s: 1.0,
            atrito_n: 120.0,
            arranque_n: 12.0,
            massa_kg: 0.3,
            angulo_graus: 0.0,
            atrito_a_mais: 0.0,
        }
    }
}

impl Medidas {
    /// A área útil do lado de trás e a do lado da frente (cm²).
    pub fn areas_cm2(&self) -> [f64; 2] {
        let circulo = |mm: f64| std::f64::consts::PI * mm * mm / 400.0;
        (self.hastes_mm).map(|haste| {
            self.embolos * (circulo(self.embolo_mm) - circulo(haste.min(self.embolo_mm)))
        })
    }

    /// O cilindro sem mola, amortecimento nem fugas.
    pub fn cilindro(&self) -> Cilindro {
        let areas = self.areas_cm2();
        let referencia = self.velocidade_m_s * 100.0;
        let forca = N_POR_KPA_CM2 * self.referencia_kpa * areas[0].max(areas[1]);
        // O que sobra à velocidade de referência gasta-se nas entradas do cilindro.
        let sobra = (forca - self.arranque_n - self.atrito_n).max(0.0);
        let peso = self.massa_kg * GRAVIDADE;
        Cilindro {
            areas_cm2: areas,
            curso_cm: self.curso_mm / 10.0,
            mola_n: [0.0; 2],
            atrito: Atrito {
                viscoso: self.atrito_n / referencia + self.atrito_a_mais / 100.0,
                quadrado: sobra / (referencia * referencia),
                arranque_n: self.arranque_n,
            },
            massa_kg: self.massa_kg,
            carga_n: peso * self.angulo_graus.to_radians().sin(),
            braco: None,
            amortecimento: None,
            vazamentos: Vazamentos::default(),
        }
    }
}

/// Um cilindro, ou um atuador rotativo com o eixo a 1 cm.
#[derive(Debug, Clone, PartialEq)]
pub struct Cilindro {
    /// A do avanço e a do retorno (cm²; num rotativo, cm³ por radiano).
    pub areas_cm2: [f64; 2],
    /// Num rotativo, em radianos.
    pub curso_cm: f64,
    /// A força da mola recolhido e avançado, positiva se recolhe.
    pub mola_n: [f64; 2],
    pub atrito: Atrito,
    pub massa_kg: f64,
    /// O que se opõe ao avanço, além do ar (N).
    pub carga_n: f64,
    pub braco: Option<Braco>,
    pub amortecimento: Option<Amortecimento>,
    pub vazamentos: Vazamentos,
}

impl Cilindro {
    /// Com uma mola que o recolhe: as pressões que a vencem no princípio e no fim do curso.
    pub fn recolhe_com_mola(mut self, kpa: [f64; 2]) -> Self {
        self.mola_n = kpa.map(|p| p * N_POR_KPA_CM2 * self.areas_cm2[0]);
        self
    }

    /// Com uma mola que o avança. A primeira pressão é a da mola solta, com ele avançado.
    pub fn avanca_com_mola(mut self, [solta, apertada]: [f64; 2]) -> Self {
        self.mola_n = [apertada, solta].map(|p| -p * N_POR_KPA_CM2 * self.areas_cm2[1]);
        self
    }

    /// Com amortecimento nos lados que se dizem, que o deixa ir a esta velocidade.
    pub fn amortecido(mut self, comprimento_mm: f64, lados: [bool; 2], m_s: f64) -> Self {
        self.amortecimento = Some(Amortecimento {
            comprimento_cm: (comprimento_mm / 10.0).min(self.curso_cm),
            lados,
            velocidade_cm_s: m_s * 100.0,
            areas: self.areas_cm2,
        });
        self
    }

    pub(super) fn embolo(&self, volume: &dyn Fn(usize) -> Option<usize>, posicao: f64) -> Embolo {
        let [a, b] = self.areas_cm2;
        let avanco = volume(0).map(|v| Camara::avanco(v, a));
        let retorno = volume(1).map(|v| Camara::retorno(v, b, self.curso_cm));
        let do_braco = |b: Braco| b.maxima * (b.inicio + posicao * self.curso_cm).cos();
        let carga = self.carga_n + self.braco.map_or(0.0, do_braco);
        Embolo {
            camaras: avanco.into_iter().chain(retorno).collect(),
            curso: self.curso_cm,
            posicao,
            velocidade: 0.0,
            massa: self.massa_kg,
            mola: self.mola_n,
            atrito: [self.atrito.viscoso, self.atrito.quadrado],
            arranque: self.atrito.arranque_n,
            preso: self.atrito.arranque_n,
            carga,
            ..Embolo::default()
        }
    }
}

/// Um cilindro de várias posições: um êmbolo solto anda até meio e empurra o da haste.
///
/// As vias são a de trás, a do meio e a da frente.
#[derive(Debug, Clone, PartialEq)]
pub struct Posicoes {
    /// O da haste, com o curso todo.
    pub cilindro: Cilindro,
    /// Até onde vai o de trás (cm).
    pub intermediaria_cm: f64,
}

impl Posicoes {
    pub(super) fn embolos(
        &self,
        volume: &dyn Fn(usize) -> Option<usize>,
        posicao: f64,
    ) -> Vec<Embolo> {
        let [a, b] = self.cilindro.areas_cm2;
        let curto = self.intermediaria_cm.clamp(0.01, self.cilindro.curso_cm);
        let da_haste = Embolo {
            camaras: [
                volume(1).map(|v| Camara::avanco(v, a)),
                volume(2).map(|v| Camara::retorno(v, b, self.cilindro.curso_cm)),
            ]
            .into_iter()
            .flatten()
            .collect(),
            ..self.cilindro.embolo(&|_| None, posicao)
        };
        // Entre os dois só fica o que um se afasta do outro.
        let no_meio = volume(1).map(|v| Camara {
            inicio: 0.0,
            ..Camara::retorno(v, a, curto)
        });
        let de_tras = Embolo {
            camaras: (volume(0).map(|v| Camara::avanco(v, a)).into_iter())
                .chain(no_meio)
                .collect(),
            curso: curto,
            posicao: (posicao * self.cilindro.curso_cm / curto).min(1.0),
            carga: 0.0,
            massa: 0.0,
            ..da_haste.clone()
        };
        vec![de_tras, da_haste]
    }
}

impl Abre<'_> {
    /// A entrada de uma câmara: larga, ou, perto do fim do curso, só para encher e com a agulha.
    pub(super) fn entrada(&mut self, via: u32, camara: u32, agulha: Option<f64>) {
        match agulha {
            None => self.livre(via, camara, ENTRADA_LPM),
            Some(condutancia) => {
                let regra = Regra::Retencao { abre_kpa: 0.0 };
                self.regra(Some(via), Some(camara), ENTRADA_LPM, regra);
                if condutancia > 0.0 {
                    self.com_condutancia(camara, Some(via), condutancia);
                }
            }
        }
    }
}
