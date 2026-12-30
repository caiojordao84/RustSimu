//! As válvulas que a pressão comuta sozinha, o sequenciador e o bloco de duas válvulas em série.

use super::comandos::IGUAL_KPA;
use super::passagens::Abre;
use super::{Dispositivo, MotorFluidos};
use crate::contrato::{EstadoCarretel, Valvula};
use crate::rede::{Comando, Regra};

/// A pressão que faz trabalhar um piloto (kPa).
const PILOTO_KPA: f64 = 150.0;
/// A que um piloto tem de descer para o impulso acabar (kPa).
const SEM_PILOTO_KPA: f64 = 100.0;
/// As vias de um sequenciador (caudal nominal, l/min).
const SEQUENCIADOR_LPM: f64 = 60.0;

/// Doze passos, ou menos: só a saída do passo atual tem ar.
#[derive(Debug, Clone, PartialEq)]
pub struct Sequencia {
    pub alimentacao: u32,
    /// A saída e a confirmação de cada passo.
    pub passos: Vec<[u32; 2]>,
    /// Um impulso avança um passo.
    pub manual: u32,
    /// Com ar, avança quando chega a confirmação do passo.
    pub automatico: u32,
    /// Volta ao primeiro.
    pub rearme: u32,
    pub passo: usize,
    /// O manual ainda tem a pressão do último impulso.
    pub com_manual: bool,
}

impl Sequencia {
    fn avanca(&mut self, kpa: &dyn Fn(u32) -> f64) {
        let tem = |no: u32| kpa(no) >= PILOTO_KPA;
        let antes = self.com_manual;
        self.com_manual = kpa(self.manual) >= if antes { SEM_PILOTO_KPA } else { PILOTO_KPA };
        if tem(self.rearme) {
            self.passo = 0;
            return;
        }
        let Some(&[saida, confirma]) = self.passos.get(self.passo) else {
            return;
        };
        // A confirmação só conta depois de o passo ter dado ar: a de um passo que ainda não
        // trabalhou não salta por cima dele.
        let confirmado = tem(self.automatico) && tem(saida) && tem(confirma);
        if confirmado || (self.com_manual && !antes) {
            self.passo = (self.passo + 1) % self.passos.len();
        }
    }
}

impl Abre<'_> {
    pub(super) fn sequencia(&mut self, s: &Sequencia) {
        for (n, &[saida, _]) in s.passos.iter().enumerate() {
            if n == s.passo {
                self.livre(s.alimentacao, saida, SEQUENCIADOR_LPM);
            } else {
                self.regra(Some(saida), None, SEQUENCIADOR_LPM, Regra::Livre);
            }
        }
    }
}

/// Em que posição fica uma válvula que a soma destas pressões empurra. Volta atrás quando a soma
/// desce a faixa toda abaixo do limiar.
fn comuta(valvula: &mut Valvula, sinal: &Comando<u32>, kpa: &dyn Fn(u32) -> f64) {
    let antes = valvula.estado == EstadoCarretel::Acionado;
    let excesso = sinal.excesso_kpa(kpa);
    let agora = excesso + IGUAL_KPA >= if antes { -sinal.faixa_kpa } else { 0.0 };
    valvula.estado = match agora {
        true => EstadoCarretel::Acionado,
        false => EstadoCarretel::Repouso,
    };
}

impl MotorFluidos {
    pub(super) fn atualiza_blocos(&mut self) {
        let mut dispositivos = std::mem::take(&mut self.dispositivos);
        let kpa = |no: u32| self.manometrica_kpa(no);
        for d in &mut dispositivos {
            match d {
                Dispositivo::Comutada {
                    valvula,
                    sinal,
                    servo,
                    ..
                } => {
                    if servo.is_none_or(|no| kpa(no) >= PILOTO_KPA) {
                        comuta(valvula, sinal, &kpa);
                    } else {
                        valvula.estado = EstadoCarretel::Repouso;
                    }
                }
                Dispositivo::Sequenciador { sequencia, .. } => sequencia.avanca(&kpa),
                _ => {}
            }
        }
        self.dispositivos = dispositivos;
    }

    /// Se todas as direcionais da peça `id` estão atuadas.
    pub(super) fn todas_atuadas(&self, id: u32) -> bool {
        let mut gavetas = (self.dispositivos.iter()).filter_map(|d| match d {
            Dispositivo::Direcional { id: i, valvula, .. } if *i == id => Some(valvula.estado),
            _ => None,
        });
        gavetas.all(|estado| estado == EstadoCarretel::Acionado)
    }
}
