//! As peças de óleo da folha, no cálculo e de volta.

use std::collections::{HashMap, HashSet};

use fluidos::contrato::{EstadoCarretel, Valvula};
use fluidos::motor::{MotorFluidos, Porta};
use fluidos::oleo::{enchimento, valvula_4_2, valvula_4_3, PecaOleo, PistaoOleo};

use super::links::solenoid_on;
use super::motor::internal_node;
use super::readback::mirror_spool;
use crate::model::SchematicItem;
use crate::symbols::pneu::valvula::{self, ConfigValvula};
use crate::symbols::pneu::{hidraulica, qet_hidraulico};

/// Peças de óleo de um item; nada se a classe não for hidráulica.
///
/// Um borne em falta fica num nó só dele, para não ligar peças por engano.
pub(super) fn oil_part(
    item: &SchematicItem,
    classe: &str,
    mapa: &HashMap<String, u32>,
    previous: &MotorFluidos,
) -> Option<PecaOleo> {
    let id = item.id as u32;
    let no = |nome: &str| {
        mapa.get(nome)
            .copied()
            .unwrap_or_else(|| internal_node(id, nome))
    };
    if let Some(cfg) = ConfigValvula::de_codigo(classe).filter(|c| c.meio == valvula::Meio::Oleo) {
        let estado = match previous.peca_oleo(id) {
            Some(PecaOleo::Direcional { valvula, .. }) => valvula.estado,
            _ => cfg.estado_da_posicao(cfg.inicial),
        };
        let portas = cfg
            .disposicao()
            .1
            .into_iter()
            .map(|(num, _, _)| {
                let nome = cfg.nome_via(num);
                Porta::nova(nome.clone(), no(&nome))
            })
            .collect();
        return Some(PecaOleo::Direcional {
            id,
            valvula: Valvula::nova(estado, cfg.tabela(), Vec::new()),
            portas,
        });
    }
    if let Some(valvula) = qet_hidraulico::valvula(classe) {
        let portas = ["P", "T", "A", "B"]
            .iter()
            .map(|n| Porta::nova(*n, no(n)))
            .collect();
        return Some(PecaOleo::Direcional {
            id,
            valvula,
            portas,
        });
    }
    let peca = hidraulica::peca_da_classe(classe)?;
    let before = previous.peca_oleo(id);
    let piston = || match before {
        Some(PecaOleo::CilindroDuplo { pistao, .. } | PecaOleo::CilindroSimples { pistao, .. }) => {
            *pistao
        }
        _ if item.symbol_state == Some('1') => PistaoOleo::avancado(),
        _ => PistaoOleo::default(),
    };
    let ports = || {
        ["P", "T", "A", "B"]
            .iter()
            .map(|n| Porta::nova(*n, no(n)))
            .collect()
    };
    Some(match classe {
        hidraulica::RESERVATORIO => PecaOleo::Reservatorio { id, no: no("T") },
        hidraulica::BOMBA => PecaOleo::Bomba {
            id,
            succao: no("S"),
            pressao: no("P"),
            caudal: hidraulica::caudal_ou(&item.value, peca.valor_inicial),
            maxima_kpa: 25_000,
            ligada: true,
            sobrepressao: false,
        },
        hidraulica::LIMITADORA => PecaOleo::Limitadora {
            id,
            p: no("P"),
            t: no("T"),
            ajuste_kpa: hidraulica::pressao_ou(&item.value, peca.valor_inicial),
            aberta: false,
        },
        hidraulica::VALVULA_42_SOLENOIDE | hidraulica::VALVULA_42_ALAVANCA => {
            PecaOleo::Direcional {
                id,
                valvula: valvula_4_2(EstadoCarretel::Repouso),
                portas: ports(),
            }
        }
        hidraulica::VALVULA_43_FECHADO | hidraulica::VALVULA_43_CIRCULACAO => {
            PecaOleo::Direcional {
                id,
                valvula: valvula_4_3(EstadoCarretel::Centro, hidraulica::centro_43(classe)?),
                portas: ports(),
            }
        }
        hidraulica::RETENCAO => PecaOleo::Retencao {
            id,
            entrada: no("1"),
            saida: no("2"),
        },
        hidraulica::REGULADORA | hidraulica::REGULADORA_RETENCAO => PecaOleo::Reguladora {
            id,
            a: no("1"),
            b: no("2"),
            caudal: hidraulica::caudal_ou(&item.value, peca.valor_inicial),
            retorno_livre: classe == hidraulica::REGULADORA_RETENCAO,
        },
        hidraulica::CILINDRO_DUPLO => PecaOleo::CilindroDuplo {
            id,
            a: no("A"),
            b: no("B"),
            dados: hidraulica::dados_cilindro(&item.value),
            pistao: piston(),
        },
        hidraulica::CILINDRO_SIMPLES => PecaOleo::CilindroSimples {
            id,
            a: no("A"),
            dados: hidraulica::dados_cilindro(&item.value),
            pistao: piston(),
        },
        hidraulica::MOTOR => {
            let (cilindrada_cm3, carga_kpa) = hidraulica::dados_motor(&item.value);
            PecaOleo::Motor {
                id,
                a: no("A"),
                b: no("B"),
                cilindrada_cm3,
                carga_kpa,
                sentido: 0,
                rpm: 0,
            }
        }
        hidraulica::PRESSOSTATO => PecaOleo::Pressostato {
            id,
            no: no("1"),
            ajuste_kpa: hidraulica::pressao_ou(&item.value, peca.valor_inicial),
            fechado: matches!(before, Some(PecaOleo::Pressostato { fechado: true, .. })),
        },
        hidraulica::ACUMULADOR => {
            let (volume_cm3, precarga_kpa) = hidraulica::dados_acumulador(&item.value);
            PecaOleo::Acumulador {
                id,
                no: no("1"),
                volume_cm3,
                precarga_kpa,
                oleo_mm3: match before {
                    Some(PecaOleo::Acumulador { oleo_mm3, .. }) => *oleo_mm3,
                    _ => 0,
                },
            }
        }
        // O manómetro só lê o nó.
        _ => return None,
    })
}

/// Posição de uma válvula de óleo a partir dos solenoides ou da alavanca.
pub(super) fn oil_spool(
    item: &SchematicItem,
    classe: &str,
    latched: bool,
    coils: &HashSet<String>,
) -> EstadoCarretel {
    if qet_hidraulico::valvula(classe).is_some() {
        let on = if qet_hidraulico::manual(classe) {
            latched
        } else {
            solenoid_on(item, classe, 0, coils)
        };
        return if on {
            EstadoCarretel::Acionado
        } else {
            EstadoCarretel::Repouso
        };
    }
    match classe {
        hidraulica::VALVULA_42_ALAVANCA if latched => EstadoCarretel::Acionado,
        hidraulica::VALVULA_42_SOLENOIDE if solenoid_on(item, classe, 0, coils) => {
            EstadoCarretel::Acionado
        }
        hidraulica::VALVULA_42_ALAVANCA | hidraulica::VALVULA_42_SOLENOIDE => {
            EstadoCarretel::Repouso
        }
        _ => centred_spool(item, classe, coils),
    }
}

/// Posição de uma válvula de três posições com dois solenoides e centrada por molas.
pub(super) fn centred_spool(
    item: &SchematicItem,
    classe: &str,
    coils: &HashSet<String>,
) -> EstadoCarretel {
    let on = |side| solenoid_on(item, classe, side, coils);
    // Com os dois solenoides ligados as forças anulam-se e as molas mantêm o centro.
    match (on(0), on(1)) {
        (true, false) => EstadoCarretel::Acionado,
        (false, true) => EstadoCarretel::Repouso,
        _ => EstadoCarretel::Centro,
    }
}

/// Espelha uma peça de óleo no estado visível do item.
pub(super) fn mirror_oil_part(
    s: &mut crate::model::ItemSimState,
    part: Option<&PecaOleo>,
    dt_ms: u64,
) {
    match part {
        Some(PecaOleo::Direcional { valvula, .. }) => mirror_spool(s, valvula, dt_ms),
        Some(PecaOleo::Limitadora { aberta, .. }) => {
            s.active = *aberta;
            s.timer_elapsed_ms = u64::from(*aberta) * 1000;
        }
        Some(PecaOleo::Bomba {
            ligada,
            sobrepressao,
            ..
        }) => {
            s.active = *ligada;
            s.fault = *sobrepressao;
        }
        Some(PecaOleo::Motor { sentido, .. }) => {
            s.active = *sentido != 0;
            s.motor_dir = *sentido;
        }
        Some(PecaOleo::Acumulador {
            volume_cm3,
            oleo_mm3,
            ..
        }) => {
            s.active = *oleo_mm3 > 0;
            s.timer_elapsed_ms = (enchimento(*volume_cm3, *oleo_mm3) * 1000.0) as u64;
        }
        Some(PecaOleo::Pressostato { fechado, .. }) => {
            s.active = *fechado;
            s.timer_elapsed_ms = u64::from(*fechado) * 1000;
        }
        _ => {}
    }
}
