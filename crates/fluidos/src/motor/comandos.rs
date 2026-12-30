//! Os contactos dos pressostatos, o tempo dos temporizadores e os impulsos dos contadores.

use super::{Comutacao, Dispositivo, MotorFluidos};
use crate::contrato::EstadoCarretel;

/// A pressão que vence a mola da válvula de um temporizador (kPa).
const PILOTO_KPA: f64 = 150.0;
/// A pressão a que o piloto de um contador tem de descer para o impulso acabar (kPa).
const SEM_PILOTO_KPA: f64 = 100.0;
/// O que uma pressão que se aproxima de outra ainda pode ter a menos para se dizer igual (kPa).
pub(super) const IGUAL_KPA: f64 = 0.5;

impl Comutacao {
    /// Se o contacto fica fechado com esta pressão, conforme o estava antes.
    fn fechado(&self, kpa: f64, antes: bool) -> bool {
        let sinal = if self.abaixo { -1.0 } else { 1.0 };
        let passa = sinal * (kpa - self.kpa) + IGUAL_KPA;
        passa >= if antes { -self.histerese_kpa } else { 0.0 }
    }
}

impl MotorFluidos {
    pub(super) fn atualiza_pressostatos(&mut self) {
        let mut dispositivos = std::mem::take(&mut self.dispositivos);
        for d in &mut dispositivos {
            if let Dispositivo::Pressostato {
                no_ar,
                contra,
                comuta,
                contato_fechado,
                ..
            } = d
            {
                let outra = contra.map_or(0.0, |no| self.manometrica_kpa(no));
                let kpa = self.manometrica_kpa(*no_ar) - outra;
                *contato_fechado = comuta.fechado(kpa, *contato_fechado);
            }
        }
        self.dispositivos = dispositivos;
    }

    pub(super) fn atualiza_contadores(&mut self) {
        let mut dispositivos = std::mem::take(&mut self.dispositivos);
        for d in &mut dispositivos {
            if let Dispositivo::Contador {
                valvula,
                sinal,
                rearme,
                a_mao,
                contagem,
                faltam,
                com_sinal,
                ..
            } = d
            {
                let piloto = self.manometrica_kpa(*sinal);
                let antes = *com_sinal;
                *com_sinal = piloto >= if antes { SEM_PILOTO_KPA } else { PILOTO_KPA };
                if *a_mao || self.da_sinal(*rearme) {
                    *faltam = *contagem;
                } else if *com_sinal && !antes {
                    *faltam = faltam.saturating_sub(1);
                }
                valvula.estado = match faltam {
                    0 => EstadoCarretel::Acionado,
                    _ => EstadoCarretel::Repouso,
                };
            }
        }
        self.dispositivos = dispositivos;
    }

    /// Se a pressão do nó chega para o temporizador começar a contar.
    fn da_sinal(&self, no: u32) -> bool {
        self.manometrica_kpa(no) >= PILOTO_KPA
    }

    pub(super) fn atualiza_temporizadores(&mut self, dt: f64) {
        let com_sinal: Vec<u32> = (self.dispositivos.iter())
            .filter_map(|d| match d {
                Dispositivo::Temporizador { sinal, .. } => Some(*sinal),
                _ => None,
            })
            .filter(|&n| self.da_sinal(n))
            .collect();
        for d in &mut self.dispositivos {
            if let Dispositivo::Temporizador {
                valvula,
                normalmente_aberto,
                atraso_ms,
                acumulado_ms,
                sinal,
                ..
            } = d
            {
                if com_sinal.contains(sinal) {
                    *acumulado_ms =
                        (*acumulado_ms + dt * 1000.0).min(f64::from(*atraso_ms) + 1000.0);
                } else {
                    *acumulado_ms = 0.0;
                }
                let disparou = *acumulado_ms >= f64::from(*atraso_ms) - 1e-6;
                // 3/2 NC: Repouso=2↔3, Acionado=1↔2. NF abre após atraso; NA fecha após.
                let acionado = if *normalmente_aberto {
                    !disparou
                } else {
                    disparou
                };
                valvula.estado = if acionado {
                    EstadoCarretel::Acionado
                } else {
                    EstadoCarretel::Repouso
                };
            }
        }
    }
}
