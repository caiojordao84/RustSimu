//! O compressor, que para e arranca com a pressão, e a água dos copos, que os drenos deitam fora.

use super::{Dispositivo, MotorFluidos};
use crate::rede::ATMOSFERA_KPA;

/// O que uma peça faz ao ar que passa por ela.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Trata {
    /// Retém partículas: no cálculo, só o caudal nominal dele conta.
    Filtra,
    /// Deita a água líquida no copo. A que vai em vapor segue com o ar.
    Separa,
    /// Tira-lhe o calor da compressão: o vapor a mais passa a água.
    Arrefece,
    /// Tira-lhe a água, até ao ponto de orvalho do secador.
    Seca,
    /// Junta-lhe uma névoa de óleo.
    Lubrifica,
    /// Aquece-o, por o comprimir.
    Comprime,
}

/// A água que cabe num copo (ml). Cheio, já não separa mais.
pub const COPO_ML: f64 = 10.0;
/// O nível a que um dreno automático abre, e a que volta a fechar (ml). O que fica tapa a saída ao
/// ar.
const BOIA_ML: (f64, f64) = (5.0, 0.5);
/// A água que sai por um dreno com 6 bar no copo (ml/s), e a que cai só pelo peso.
const DRENO_ML_S: (f64, f64) = (5.0, 0.5);
/// A pressão a que se mediu.
const DRENO_KPA: f64 = 600.0;
/// Um compressor volta a arrancar quando perde esta parte da pressão a que parou.
const REARRANQUE: f64 = 0.1;
/// Quando falta menos do que isto (kPa), chegou à pressão.
const CHEGOU_KPA: f64 = 0.5;

impl MotorFluidos {
    pub(super) fn liga_compressores_e_drenos(&mut self) {
        for d in &self.dispositivos {
            let (abre, fecha) = match d {
                Dispositivo::Compressor {
                    saida, ajuste_kpa, ..
                } => {
                    let kpa = self.manometrica_kpa(*saida);
                    let chegou = kpa >= ajuste_kpa - CHEGOU_KPA;
                    (kpa < ajuste_kpa * (1.0 - REARRANQUE), chegou)
                }
                Dispositivo::Dreno {
                    id,
                    automatico: true,
                    ..
                } => {
                    let agua = self.condensado.get(id).copied().unwrap_or(0.0);
                    (agua >= BOIA_ML.0, agua <= BOIA_ML.1)
                }
                _ => continue,
            };
            if fecha {
                self.a_trabalhar.remove(&d.id());
            } else if abre {
                self.a_trabalhar.insert(d.id());
            }
        }
    }

    /// Se este dreno está aberto, à mão ou pelo nível.
    pub(super) fn dreno_aberto(&self, dreno: &Dispositivo) -> bool {
        match dreno {
            Dispositivo::Dreno {
                automatico: true,
                id,
                ..
            } => self.a_trabalhar.contains(id),
            Dispositivo::Dreno { aberto, .. } => *aberto,
            _ => false,
        }
    }

    /// Deita fora a água dos copos com o dreno aberto.
    pub(super) fn esvazia_copos(&mut self, dt: f64) {
        let mut sai: Vec<(u32, f64)> = Vec::new();
        for d in &self.dispositivos {
            if let Dispositivo::Dreno { id, copo, fora, .. } = d {
                if self.dreno_aberto(d) {
                    let absoluta = |n| self.pressoes.get(n).copied().unwrap_or(ATMOSFERA_KPA);
                    let empurra = (absoluta(copo) - absoluta(fora)).max(0.0);
                    let com_ar = DRENO_ML_S.0 * (empurra / DRENO_KPA).sqrt();
                    sai.push((*id, com_ar.max(DRENO_ML_S.1) * dt));
                }
            }
        }
        for (id, ml) in sai {
            if let Some(agua) = self.condensado.get_mut(&id) {
                *agua -= ml;
                if *agua <= 0.0 {
                    self.condensado.remove(&id);
                }
            }
        }
    }
}
