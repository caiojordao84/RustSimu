//! As peças de ar da folha, no cálculo.

use std::collections::HashMap;

use fluidos::contrato::{Acionamento, CursoCilindro, EstadoCarretel, EstadoPistao, Valvula};
use fluidos::motor::{
    valvula_3_2_nc, valvula_5_2, valvula_5_3, ComandoEletrico, Dispositivo, MotorFluidos, Piloto,
    Porta,
};

use super::cylinders::match_cylinder;
use super::links::tag_upper;
use super::motor::internal_node;
use crate::model::SchematicItem;
use crate::symbols::pneu::ar::{abertura, centro_53};
use crate::symbols::pneu::classe::drawn_from_library;
use crate::symbols::pneu::valvula::{self, ConfigValvula};

fn portas_de(mapa: &HashMap<String, u32>, nomes: &[&str]) -> Vec<Porta> {
    nomes
        .iter()
        .filter_map(|n| mapa.get(*n).map(|&no| Porta::nova(*n, no)))
        .collect()
}

/// Vias de uma válvula de ar. Os escapes descarregam sempre na atmosfera; os que o símbolo não
/// traz como borne ficam num nó interno.
fn valve_ports(
    m: &mut MotorFluidos,
    id: u32,
    mapa: &HashMap<String, u32>,
    nomes: &[&str],
) -> Vec<Porta> {
    let mut portas = portas_de(mapa, nomes);
    for escape in ["3", "5"].into_iter().filter(|e| nomes.contains(e)) {
        let no = match mapa.get(escape) {
            Some(&no) => no,
            None => {
                let no = internal_node(id, escape);
                portas.push(Porta::nova(escape, no));
                no
            }
        };
        m.dispositivos.push(Dispositivo::Escape { id, no });
    }
    portas
}

/// Posição do carretel de uma direcional de ar no passo anterior.
fn previous_spool(previous: &MotorFluidos, id: u32) -> Option<EstadoCarretel> {
    previous.dispositivos.iter().find_map(|d| match d {
        Dispositivo::Direcional { id: i, valvula, .. } if *i == id => Some(valvula.estado),
        _ => None,
    })
}

/// Um item de ar a caminho do cálculo.
pub(super) struct AirPart<'a> {
    pub item: &'a SchematicItem,
    pub class: &'a str,
    /// O nó de cada via, pelo nome.
    pub ports: &'a HashMap<String, u32>,
    /// O cálculo do passo anterior, de onde vêm as posições.
    pub previous: &'a MotorFluidos,
}

impl AirPart<'_> {
    fn id(&self) -> u32 {
        self.item.id as u32
    }

    fn port(&self, via: &str) -> Option<u32> {
        self.ports.get(via).copied()
    }

    /// O nó de uma via ou, se o símbolo não a traz, um só desta peça.
    fn port_or_own(&self, via: &str) -> u32 {
        self.port(via)
            .unwrap_or_else(|| internal_node(self.id(), via))
    }

    /// Junta a peça ao cálculo, e aos `cylinders` se for um cilindro.
    pub(super) fn add(&self, m: &mut MotorFluidos, cylinders: &mut Vec<(i32, String)>) {
        let id = self.id();
        let or_zero = |via| self.port(via).unwrap_or(0);
        let (a, b, saida) = (or_zero("1"), or_zero("2"), or_zero("3"));
        let device = match self.class {
            c if valvula::e_configuravel(c) => self.configurable_valve(m),
            "PPE1" | "PRV" | "PVP1" | "PPE2" => self.source(m),
            "PAV1" => self.ejector(),
            "PVS4" => self.throttle(),
            "PAR2" => {
                let girando = self.previous.motor_girando(id).unwrap_or(false);
                Some(Dispositivo::MotorPneumatico { id, a, b, girando })
            }
            "PVG2" | "PVG3" => Some(self.timer(m)),
            "PVS2" => self.quick_exhaust(m),
            "PAL1" | "PAL2" => {
                cylinders.push((self.item.id, tag_upper(self.item)));
                Some(self.cylinder(m))
            }
            "PVS1" => Some(Dispositivo::Alternancia { id, a, b, saida }),
            "PVS3" => Some(Dispositivo::DuasPressoes { id, a, b, saida }),
            "PSW1" | "PEW" => Some(Dispositivo::Pressostato {
                id,
                no_ar: a,
                contato_fechado: self.previous.contato_fechado(id).unwrap_or(false),
            }),
            "PSG1" => Some(self.limit_switch(m, cylinders)),
            c if c.starts_with("PVW") => Some(self.fixed_valve(m)),
            _ => None,
        };
        m.dispositivos.extend(device);
    }

    fn configurable_valve(&self, m: &mut MotorFluidos) -> Option<Dispositivo> {
        let id = self.id();
        let cfg = ConfigValvula::de_codigo(self.class)?;
        let state =
            previous_spool(self.previous, id).unwrap_or_else(|| cfg.estado_da_posicao(cfg.inicial));
        let mut portas = Vec::new();
        for (num, _, _) in cfg.disposicao().1 {
            let via = cfg.nome_via(num);
            let no = self.port_or_own(&via);
            if cfg.escape(num) {
                m.dispositivos.push(Dispositivo::Escape { id, no });
            }
            portas.push(Porta::nova(via, no));
        }
        Some(Dispositivo::Direcional {
            id,
            valvula: Valvula::nova(state, cfg.tabela(), Vec::new()),
            portas,
            comando: ComandoEletrico::Nenhum,
        })
    }

    fn source(&self, m: &mut MotorFluidos) -> Option<Dispositivo> {
        let (id, item) = (self.id(), self.item);
        // A unidade de conservação entrega na saída a pressão que regula.
        let outlet = (self.class == "PRV").then(|| self.port("2")).flatten();
        let no = outlet
            .or_else(|| self.port("1"))
            .or_else(|| self.ports.values().next().copied())?;
        m.set_fonte_config(id, item.pneu_pressure_kpa(), item.pneu_flow_lpm_u32());
        Some(Dispositivo::Fonte { id, no })
    }

    fn ejector(&self) -> Option<Dispositivo> {
        Some(Dispositivo::Ejetor {
            id: self.id(),
            alimentacao: self.port("1")?,
            succao: self.port("2")?,
            escape: self.port_or_own("3"),
        })
    }

    fn throttle(&self) -> Option<Dispositivo> {
        let (id, a, b) = (self.id(), self.port("1")?, self.port("2")?);
        // Os símbolos da biblioteca com este conceito são retenções simples.
        Some(if drawn_from_library(self.item) {
            Dispositivo::Retencao {
                id,
                entrada: a,
                saida: b,
            }
        } else {
            Dispositivo::Estrangulamento {
                id,
                a,
                b,
                abertura: abertura(&self.item.value),
                retorno_livre: true,
            }
        })
    }

    fn timer(&self, m: &mut MotorFluidos) -> Dispositivo {
        let id = self.id();
        let portas = valve_ports(m, id, self.ports, &["1", "2", "3"]);
        let before = self.previous.dispositivos.iter().find_map(|d| match d {
            Dispositivo::Temporizador {
                id: i,
                atraso_ms,
                acumulado_ms,
                valvula,
                ..
            } if *i == id => Some((*atraso_ms, *acumulado_ms, valvula.estado)),
            _ => None,
        });
        let (atraso_ms, acumulado_ms, state) = before.unwrap_or((500, 0, EstadoCarretel::Repouso));
        Dispositivo::Temporizador {
            id,
            valvula: valvula_3_2_nc(state, vec![Acionamento::Piloto]),
            portas,
            normalmente_aberto: self.class == "PVG3",
            atraso_ms,
            acumulado_ms,
            sinal: self.port("12").unwrap_or(0),
        }
    }

    /// Alimentada, passa de 1 para 2; sem pressão, o ar de 2 sai logo ali.
    fn quick_exhaust(&self, m: &mut MotorFluidos) -> Option<Dispositivo> {
        let (id, entrada, no) = (self.id(), self.port("1")?, self.port("2")?);
        m.dispositivos.push(Dispositivo::Escape { id, no });
        Some(Dispositivo::Retencao {
            id,
            entrada,
            saida: no,
        })
    }

    fn cylinder(&self, m: &mut MotorFluidos) -> Dispositivo {
        let id = self.id();
        let pistao = self.previous.pistao(id).unwrap_or_else(|| {
            if self.item.symbol_state == Some('1') {
                EstadoPistao::avancado()
            } else {
                EstadoPistao::recolhido()
            }
        });
        let advance = self.port_or_own("1");
        m.garante_no(advance);
        if self.class == "PAL1" {
            return Dispositivo::CilindroSimples {
                id,
                camara: advance,
                pistao,
            };
        }
        let retorno = self.port_or_own("2");
        m.garante_no(retorno);
        Dispositivo::CilindroDuplo {
            id,
            avanco: advance,
            retorno,
            pistao,
        }
    }

    /// Um fim de curso de ar, ligado ao cilindro que a TAG indica.
    fn limit_switch(&self, m: &mut MotorFluidos, cylinders: &[(i32, String)]) -> Dispositivo {
        let id = self.id();
        let cilindro = match_cylinder(cylinders, &tag_upper(self.item))
            .or_else(|| cylinders.first().map(|(i, _)| *i as u32))
            .unwrap_or(0);
        Dispositivo::FimDeCurso {
            id,
            cilindro,
            ativo_em: CursoCilindro::Avancado,
            ativo: false,
            valvula: valvula_3_2_nc(EstadoCarretel::Repouso, vec![Acionamento::Mecanico]),
            portas: valve_ports(m, id, self.ports, &["1", "2", "3"]),
        }
    }

    /// Uma direcional das fixas (`PVW…`): 3/2, 5/2 ou 5/3.
    fn fixed_valve(&self, m: &mut MotorFluidos) -> Dispositivo {
        let (id, class) = (self.id(), self.class);
        let centre = centro_53(class);
        let five_ports =
            centre.is_some() || matches!(class, "PVWM8" | "PVWP3" | "PVWP4" | "PVWE3" | "PVWE4");
        let electric = matches!(class, "PVWE1" | "PVWE2" | "PVWE3" | "PVWE4");
        let control = if electric {
            Acionamento::Eletrico
        } else if matches!(class, "PVWM1" | "PVWM3" | "PVWM8") {
            Acionamento::Manual
        } else {
            Acionamento::Piloto
        };
        let state = previous_spool(self.previous, id).unwrap_or(EstadoCarretel::Repouso);
        let valvula = match centre {
            Some(centre) => valvula_5_3(state, centre),
            None if five_ports => valvula_5_2(state, vec![control]),
            None => valvula_3_2_nc(state, vec![control]),
        };
        let vias = ["1", "2", "3", "4", "5"];
        let vias = &vias[..if five_ports { 5 } else { 3 }];
        let portas = valve_ports(m, id, self.ports, vias);
        if matches!(class, "PVWP1" | "PVWP3" | "PVWP4") {
            if let Some(aciona) = self.port("14").or_else(|| self.port("12")) {
                m.pilotos.push(Piloto {
                    valvula: id,
                    aciona,
                    retorna: self.port("12").filter(|&no| no != aciona),
                });
            }
        }
        let comando = if class == "PVWE3" {
            self.previous_impulse()
        } else if electric {
            ComandoEletrico::Monoestavel { energizado: false }
        } else {
            ComandoEletrico::Nenhum
        };
        Dispositivo::Direcional {
            id,
            valvula,
            portas,
            comando,
        }
    }

    /// O comando por impulso, com o que já trazia do passo anterior.
    fn previous_impulse(&self) -> ComandoEletrico {
        let before = self.previous.dispositivos.iter().find_map(|d| match d {
            Dispositivo::Direcional {
                id,
                comando: comando @ ComandoEletrico::Impulso { .. },
                ..
            } if *id == self.id() => Some(comando.clone()),
            _ => None,
        });
        before.unwrap_or(ComandoEletrico::Impulso {
            energizado: false,
            anterior: false,
        })
    }
}
