//! O que segura a esfera de uma retenção: a mola e o piloto dela.

use super::{Dispositivo, MotorFluidos};
use crate::rede::{Comando, ATMOSFERA_KPA};

/// Quanto a pressão tem de crescer para a esfera se levantar toda, sem uma mola (kPa).
const SEM_MOLA_KPA: f64 = 2.0;
/// A folga com que se diz que a esfera se levantou (kPa).
const LEVANTADA_KPA: f64 = 0.5;

/// A mola: a diferença de pressão que a começa a vencer, e quanto falta daí até abrir toda.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Mola {
    pub abre_kpa: f64,
    pub faixa_kpa: f64,
}

/// O piloto, que empurra a esfera com uma área maior ou menor do que a dela.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piloto {
    pub no: u32,
    /// A área do êmbolo do piloto, a dividir pela da esfera.
    pub razao: f64,
    /// Levanta a esfera; senão, aperta-a.
    pub abre: bool,
}

/// Sem mola nem piloto, só a pressão mexe a esfera.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Assento {
    pub mola: Option<Mola>,
    pub piloto: Option<Piloto>,
}

impl MotorFluidos {
    /// Se a esfera da retenção `id` está levantada, com as pressões de agora.
    pub fn retencao_aberta(&self, id: u32) -> Option<bool> {
        self.dispositivos.iter().find_map(|d| match d {
            Dispositivo::Retencao {
                id: i,
                entrada,
                saida,
                assento,
                ..
            } if *i == id => {
                let kpa = |no: u32| self.pressoes.get(&no).copied().unwrap_or(ATMOSFERA_KPA);
                Some(match assento.comando(*entrada, *saida) {
                    Some(comando) => comando.excesso_kpa(&kpa) > LEVANTADA_KPA,
                    None => kpa(*entrada) - kpa(*saida) > LEVANTADA_KPA,
                })
            }
            _ => None,
        })
    }
}

impl Assento {
    /// O que levanta a esfera entre estes dois nós; `None` se for só a pressão deles.
    pub(super) fn comando(&self, entrada: u32, saida: u32) -> Option<Comando<u32>> {
        if *self == Self::default() {
            return None;
        }
        let mola = self.mola.unwrap_or(Mola {
            abre_kpa: 0.0,
            faixa_kpa: SEM_MOLA_KPA,
        });
        let mut comando = Comando {
            pesos: vec![(entrada, 1.0), (saida, -1.0)],
            limiar_kpa: mola.abre_kpa,
            faixa_kpa: mola.faixa_kpa.max(SEM_MOLA_KPA),
        };
        if let Some(piloto) = self.piloto {
            let peso = if piloto.abre {
                piloto.razao
            } else {
                -piloto.razao
            };
            comando.pesos.push((piloto.no, peso));
            // Do outro lado do êmbolo do piloto está a atmosfera.
            comando.limiar_kpa += peso * ATMOSFERA_KPA;
        }
        Some(comando)
    }
}
