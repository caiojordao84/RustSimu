//! O que gira: os motores de ar e os atuadores rotativos de dois batentes.

use super::cilindro::{Atrito, Braco, Cilindro, Vazamentos, GRAVIDADE};
use crate::rede::{Meio, Rotor};

/// A parte do ar que sai pelo escape a meio da volta; o resto sai pela outra via.
pub(super) const PELO_MEIO: f64 = 0.8;
/// O binário em N·cm por N·m, e a massa a 1 cm do eixo por kg·m².
const N_CM: f64 = 100.0;
const KG_A_1_CM: f64 = 1e4;

/// Um motor de ar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MotorDeAr {
    /// O ar que enche em cada volta (l).
    pub litros_volta: f64,
    /// N·m·s/rad.
    pub atrito: f64,
    /// kg·m².
    pub inercia: f64,
    /// O binário de fora (N·m).
    pub externo: f64,
    /// Se o de fora só trava. Senão, empurra ao contrário do ar em 1.
    pub freia: bool,
}

impl MotorDeAr {
    /// Pelos números da placa: a pressão (kPa), a rotação (rpm) e o binário (N·m) nominais, e
    /// quantas vezes mais depressa gira sem carga.
    pub fn da_placa(kpa: f64, rpm: f64, binario: f64, razao: f64) -> Self {
        let vazio = rpm * razao / 60.0 * std::f64::consts::TAU;
        // O binário desce a direito até zero à velocidade em vazio.
        let parado = binario * razao / (razao - 1.0);
        Self {
            litros_volta: parado / kpa * std::f64::consts::TAU,
            atrito: parado / vazio,
            inercia: 0.0,
            externo: 0.0,
            freia: false,
        }
    }

    pub(super) fn rotor(&self, lados: [usize; 2], meio: Option<usize>, velocidade: f64) -> Rotor {
        let (externo, freio) = match self.freia {
            true => (0.0, self.externo.abs()),
            false => (self.externo, 0.0),
        };
        Rotor {
            lados,
            acoplado: None,
            meio: meio.map(|volume| Meio {
                volume,
                parte: PELO_MEIO,
            }),
            litros_rad: self.litros_volta / std::f64::consts::TAU,
            atrito: self.atrito,
            inercia: self.inercia,
            externo,
            freio,
            velocidade,
        }
    }
}

impl Cilindro {
    /// Um atuador que gira entre dois batentes: o que enche por volta (l), o ângulo todo (graus),
    /// o atrito (N·m·s/rad), a inércia (kg·m²) e o binário que se lhe opõe (N·m).
    pub fn rotativo(
        litros_volta: f64,
        graus: f64,
        atrito: f64,
        inercia: f64,
        externo: f64,
    ) -> Self {
        let cm3_rad = litros_volta * 1000.0 / std::f64::consts::TAU;
        Self {
            areas_cm2: [cm3_rad; 2],
            curso_cm: graus.to_radians(),
            mola_n: [0.0; 2],
            atrito: Atrito {
                viscoso: atrito * N_CM,
                ..Atrito::default()
            },
            massa_kg: inercia * KG_A_1_CM,
            carga_n: externo * N_CM,
            braco: None,
            amortecimento: None,
            vazamentos: Vazamentos::default(),
        }
    }

    /// Com uma massa (kg) na ponta de um braço (m). `inicio_graus` é o ângulo do braço no
    /// princípio, a contar da esquerda e para cima; sem ele, o eixo é vertical e o peso não conta.
    pub fn com_braco(mut self, kg: f64, metros: f64, inicio_graus: Option<f64>) -> Self {
        self.massa_kg += kg * metros * metros * KG_A_1_CM;
        self.braco = inicio_graus.map(|graus| Braco {
            maxima: kg * GRAVIDADE * metros * N_CM,
            inicio: graus.to_radians(),
        });
        self
    }
}
