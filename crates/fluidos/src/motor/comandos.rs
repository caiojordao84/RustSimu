//! O que faz comutar uma válvula: a bobina, o piloto, o fim de curso e o tempo.

use std::collections::BTreeMap;

use super::{ComandoEletrico, Dispositivo, MotorFluidos};
use crate::contrato::{CursoCilindro, EstadoCarretel, EstadoPistao, NoFluido};

impl MotorFluidos {
    pub(super) fn aplica_comando_eletrico(&mut self) {
        for d in &mut self.dispositivos {
            if let Dispositivo::Direcional {
                valvula, comando, ..
            } = d
            {
                match comando {
                    ComandoEletrico::Nenhum => {}
                    ComandoEletrico::Monoestavel { energizado } => {
                        valvula.estado = if *energizado {
                            EstadoCarretel::Acionado
                        } else {
                            EstadoCarretel::Repouso
                        };
                    }
                    ComandoEletrico::Impulso {
                        energizado,
                        anterior,
                    } => {
                        if *energizado && !*anterior {
                            valvula.estado = match valvula.estado {
                                EstadoCarretel::Repouso
                                | EstadoCarretel::Centro
                                | EstadoCarretel::Quarta => EstadoCarretel::Acionado,
                                EstadoCarretel::Acionado => EstadoCarretel::Repouso,
                            };
                        }
                        *anterior = *energizado;
                    }
                }
            }
        }
    }

    pub(super) fn atualiza_pressostatos(&mut self) {
        let nos = self.nos.clone();
        for d in &mut self.dispositivos {
            if let Dispositivo::Pressostato {
                no_ar,
                contato_fechado,
                ..
            } = d
            {
                let ar = nos.get(no_ar).copied().unwrap_or(NoFluido::SemPressao);
                *contato_fechado = ar == NoFluido::Suprimento;
            }
        }
    }

    pub(super) fn sincroniza_fins_de_curso(&mut self) {
        let pistoes: BTreeMap<u32, EstadoPistao> = self
            .dispositivos
            .iter()
            .filter_map(|d| match d {
                Dispositivo::CilindroDuplo { id, pistao, .. }
                | Dispositivo::CilindroSimples { id, pistao, .. } => Some((*id, *pistao)),
                _ => None,
            })
            .collect();

        for d in &mut self.dispositivos {
            if let Dispositivo::FimDeCurso {
                cilindro,
                ativo_em,
                ativo,
                valvula,
                ..
            } = d
            {
                let no_fim = pistoes.get(cilindro).is_some_and(|p| match *ativo_em {
                    CursoCilindro::Avancado => p.no_avancado(),
                    CursoCilindro::Recolhido => p.no_recolhido(),
                });
                *ativo = no_fim;
                valvula.estado = if no_fim {
                    EstadoCarretel::Acionado
                } else {
                    EstadoCarretel::Repouso
                };
            }
        }
    }

    /// Propaga o ar e comuta as válvulas pilotadas até deixarem de mudar (cadeias curtas).
    pub(super) fn propaga_com_pilotos(&mut self) {
        self.propaga_ar();
        for _ in 0..8 {
            if !self.aplica_pilotos() {
                break;
            }
            self.propaga_ar();
        }
    }

    fn aplica_pilotos(&mut self) -> bool {
        let mut mudou = false;
        for p in &self.pilotos {
            let sob_pressao = |no: u32| self.nos.get(&no) == Some(&NoFluido::Suprimento);
            let novo = match (sob_pressao(p.aciona), p.retorna.map(sob_pressao)) {
                (true, None | Some(false)) => EstadoCarretel::Acionado,
                (false, None | Some(true)) => EstadoCarretel::Repouso,
                // Biestável sem sinal, ou com os dois: fica onde está.
                _ => continue,
            };
            for d in &mut self.dispositivos {
                if let Dispositivo::Direcional { id, valvula, .. } = d {
                    if *id == p.valvula && valvula.estado != novo {
                        valvula.estado = novo;
                        mudou = true;
                    }
                }
            }
        }
        mudou
    }

    pub(super) fn atualiza_temporizadores(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let dt_ms = (dt * 1000.0).round().max(0.0) as u32;
        let nos = self.nos.clone();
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
                let sinal_ok =
                    nos.get(sinal).copied().unwrap_or(NoFluido::SemPressao) == NoFluido::Suprimento;
                if sinal_ok {
                    *acumulado_ms = (*acumulado_ms).saturating_add(dt_ms).min(*atraso_ms + 1000);
                } else {
                    *acumulado_ms = 0;
                }
                let disparou = *acumulado_ms >= *atraso_ms;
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
