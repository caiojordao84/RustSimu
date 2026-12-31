//! As peças proporcionais de ar e de óleo: válvulas, reguladores e bomba que abrem à medida do
//! comando, e as duas de alavanca.
//!
//! A régua de cada desenho diz onde está o carretel ou, nas que não o mostram, o comando
//! ([`Mostra`]). A casa ligada é a que o carretel já começou a abrir.

use super::estados::{com_os_grupos, conceito, desenhos, entre, Peca};
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::pneu::symbols::TerminalSimbolo;

pub const VALVULA_5_3: &str = "PVPR";
pub const REGULADORA_DE_AR: &str = "PREGE";
pub const BOMBA: &str = "HBPR";
/// As de quatro vias: a de resposta rápida, a de centro fechado e a que descarrega A e B no centro.
pub const RAPIDA_4_3: &str = "HPR43S";
pub const FECHADA_4_3: &str = "HPR43F";
pub const FLUTUANTE_4_3: &str = "HPR43T";
pub const ESTRANGULADORA: &str = "HPRE";
pub const LIMITADORA: &str = "HPRL";
pub const LIMITADORA_PILOTADA: &str = "HPRLP";
pub const REDUTORA_3_VIAS: &str = "HPRR3";
pub const REDUTORA_PILOTADA: &str = "HPRR2";
pub const DE_ALAVANCA: &str = "HPRM";
/// Duas secções com alavanca, compensador e sinal de carga.
pub const BLOCO: &str = "HPRLS";

/// As de ar e as de óleo, pela ordem da biblioteca.
pub const DE_AR: &[&str] = &[VALVULA_5_3, REGULADORA_DE_AR];
pub const DE_OLEO: &[&str] = &[
    BOMBA,
    RAPIDA_4_3,
    FECHADA_4_3,
    FLUTUANTE_4_3,
    ESTRANGULADORA,
    LIMITADORA,
    LIMITADORA_PILOTADA,
    REDUTORA_3_VIAS,
    REDUTORA_PILOTADA,
    DE_ALAVANCA,
    BLOCO,
];

/// O nome do borne elétrico da reguladora de ar.
pub const SINAL: &str = "w";

const PECAS: &[Peca] = &[
    (
        VALVULA_5_3,
        "pneu.valve.proportional.5_3",
        &["4", "2", "5", "1", "3"],
        [
            "Válvula proporcional 5/3 vias",
            "5/3-way proportional valve",
        ],
    ),
    (
        REGULADORA_DE_AR,
        "pneu.regulator.proportional",
        &["2", "1", "3", SINAL],
        [
            "Reguladora de pressão proporcional",
            "Proportional pressure regulator",
        ],
    ),
    (
        BOMBA,
        "hyd.pump.proportional",
        &["P", "S"],
        ["Bomba proporcional", "Proportional pump"],
    ),
    (
        RAPIDA_4_3,
        "hyd.valve.proportional.4_3.servo",
        &["A", "B", "P", "T"],
        [
            "Válvula proporcional 4/3 de resposta rápida",
            "Fast 4/3-way proportional valve",
        ],
    ),
    (
        FECHADA_4_3,
        "hyd.valve.proportional.4_3.closed",
        &["A", "B", "P", "T"],
        [
            "Válvula proporcional 4/3 de centro fechado",
            "4/3-way proportional valve, closed centre",
        ],
    ),
    (
        FLUTUANTE_4_3,
        "hyd.valve.proportional.4_3.floating",
        &["A", "B", "P", "T"],
        [
            "Válvula proporcional 4/3 de centro flutuante",
            "4/3-way proportional valve, floating centre",
        ],
    ),
    (
        ESTRANGULADORA,
        "hyd.valve.proportional.throttle",
        &["B", "A"],
        [
            "Estranguladora proporcional de óleo",
            "Proportional throttle valve",
        ],
    ),
    (
        LIMITADORA,
        "hyd.valve.proportional.relief",
        &["P", "T"],
        [
            "Limitadora de pressão proporcional",
            "Proportional relief valve",
        ],
    ),
    (
        LIMITADORA_PILOTADA,
        "hyd.valve.proportional.relief.piloted",
        &["P", "T", "Y"],
        [
            "Limitadora de pressão proporcional pilotada",
            "Pilot-operated proportional relief valve",
        ],
    ),
    (
        REDUTORA_3_VIAS,
        "hyd.valve.proportional.reducer.3way",
        &["A", "P", "T"],
        [
            "Redutora de pressão proporcional de três vias",
            "3-way proportional reducing valve",
        ],
    ),
    (
        REDUTORA_PILOTADA,
        "hyd.valve.proportional.reducer.piloted",
        &["A", "P", "Y"],
        [
            "Redutora de pressão proporcional pilotada",
            "Pilot-operated proportional reducing valve",
        ],
    ),
    (
        DE_ALAVANCA,
        "hyd.valve.proportional.lever",
        &["A", "T1", "B", "P2", "P1", "T2"],
        [
            "Válvula proporcional de alavanca",
            "Hand-lever proportional valve",
        ],
    ),
    (
        BLOCO,
        "hyd.valve.proportional.load_sensing_block",
        &[
            "X12", "X11", "A1", "B1", "X22", "X21", "A2", "B2", "P", "T", "LS",
        ],
        [
            "Bloco proporcional com sinal de carga",
            "Load-sensing proportional block",
        ],
    ),
];

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    PECAS.iter().map(|peca| {
        let meio = match (peca.0, e_de_oleo(peca.0)) {
            (_, true) => SimulationDomain::Hydraulic,
            _ => SimulationDomain::Electropneumatic,
        };
        let tag = if peca.0 == BOMBA { "0P" } else { "1V" };
        conceito(peca, meio, CanonicalKind::Passive, tag)
    })
}

pub fn e_proporcional(classe: &str) -> bool {
    DE_AR.contains(&classe) || e_de_oleo(classe)
}

pub fn e_de_oleo(classe: &str) -> bool {
    DE_OLEO.contains(&classe)
}

/// As que se movem com a mão, pelo cursor.
pub fn e_de_alavanca(classe: &str) -> bool {
    matches!(classe, DE_ALAVANCA | BLOCO)
}

/// Quantos amplificadores comandam a peça, pela TAG.
pub fn canais(classe: &str) -> usize {
    match classe {
        c if !e_proporcional(c) || e_de_alavanca(c) || c == REGULADORA_DE_AR => 0,
        FECHADA_4_3 | FLUTUANTE_4_3 => 2,
        _ => 1,
    }
}

/// As que levam o carretel a uma posição medida, e não à que a corrente dá.
pub fn pede_posicao(classe: &str) -> bool {
    matches!(classe, VALVULA_5_3 | RAPIDA_4_3)
}

/// As que obedecem a um sinal elétrico, e não a uma alavanca.
pub fn e_comandada(classe: &str) -> bool {
    e_proporcional(classe) && !matches!(classe, DE_ALAVANCA | BLOCO)
}

/// Se o comando dela tem dois sentidos, à volta do centro.
pub fn e_de_dois_sentidos(classe: &str) -> bool {
    matches!(
        classe,
        VALVULA_5_3 | RAPIDA_4_3 | FECHADA_4_3 | FLUTUANTE_4_3 | DE_ALAVANCA | BLOCO
    )
}

/// As vias que podem ficar sem tubo.
pub fn via_opcional(classe: &str, via: &str) -> bool {
    match classe {
        VALVULA_5_3 => matches!(via, "3" | "5"),
        REGULADORA_DE_AR => via == "3",
        BLOCO => via.starts_with('X') || via == "LS",
        _ => false,
    }
}

/// O que o desenho mostra.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mostra {
    /// Onde está a marca da régua, de −1 a 1.
    pub marca: f64,
    /// No bloco, a da segunda secção; nas de pressão, quanto está aberta (de 0 a 1).
    pub outra: f64,
    /// A casa: 0 em repouso, 1 a meio, 2 atuada. No bloco, a secção que dá o sinal de carga.
    pub casa: u8,
}

/// Em quantas partes se divide meia régua.
const PARTES: f64 = 20.0;

fn guarda(valor: f64) -> u64 {
    let partes = (valor.clamp(-1.0, 1.0) * PARTES).round();
    // Um carretel que já saiu do centro não se mostra no centro.
    let partes = if partes == 0.0 && valor.abs() > 1e-3 {
        valor.signum()
    } else {
        partes
    };
    partes.abs() as u64 | u64::from(partes < 0.0) << 5
}

fn tira(n: u64) -> f64 {
    let valor = (n & 31) as f64 / PARTES;
    if n & 32 != 0 {
        -valor
    } else {
        valor
    }
}

impl Mostra {
    pub fn num_numero(self) -> u64 {
        guarda(self.marca) | guarda(self.outra) << 6 | u64::from(self.casa & 3) << 12
    }

    pub fn do_numero(n: u64) -> Self {
        Self {
            marca: tira(n),
            outra: tira(n >> 6),
            casa: (n >> 12 & 3) as u8,
        }
    }
}

/// Os desenhos de uma peça. As de dois sentidos têm o repouso, um lado e o outro; as de alavanca,
/// cada lado também no princípio do curso; as outras, o repouso, talvez o meio, e o fim.
fn ficheiros(classe: &str) -> Option<&'static [&'static str]> {
    Some(match classe {
        VALVULA_5_3 => desenhos!("proporcionais":
            "air_proportional_5-3_rest",
            "air_proportional_5-3_left",
            "air_proportional_5-3_right",
        ),
        REGULADORA_DE_AR => desenhos!("proporcionais":
            "air_pressure_regulator_proportional_rest",
            "air_pressure_regulator_proportional_mid",
            "air_pressure_regulator_proportional_act",
        ),
        BOMBA => desenhos!("proporcionais":
            "hydraulic_pump_proportional_rest",
            "hydraulic_pump_proportional_act",
        ),
        RAPIDA_4_3 => desenhos!("proporcionais":
            "hydraulic_proportional_4-3_servo_rest",
            "hydraulic_proportional_4-3_servo_left",
            "hydraulic_proportional_4-3_servo_right",
        ),
        FECHADA_4_3 => desenhos!("proporcionais":
            "hydraulic_proportional_4-3_closed_center_rest",
            "hydraulic_proportional_4-3_closed_center_left",
            "hydraulic_proportional_4-3_closed_center_right",
        ),
        FLUTUANTE_4_3 => desenhos!("proporcionais":
            "hydraulic_proportional_4-3_floating_center_rest",
            "hydraulic_proportional_4-3_floating_center_left",
            "hydraulic_proportional_4-3_floating_center_right",
        ),
        ESTRANGULADORA => desenhos!("proporcionais":
            "hydraulic_proportional_throttle_rest",
            "hydraulic_proportional_throttle_act",
        ),
        LIMITADORA => desenhos!("proporcionais":
            "hydraulic_proportional_relief_rest",
            "hydraulic_proportional_relief_act",
        ),
        LIMITADORA_PILOTADA => desenhos!("proporcionais":
            "hydraulic_proportional_relief_piloted_rest",
            "hydraulic_proportional_relief_piloted_act",
        ),
        REDUTORA_3_VIAS => desenhos!("proporcionais":
            "hydraulic_proportional_reducer_3way_rest",
            "hydraulic_proportional_reducer_3way_mid",
            "hydraulic_proportional_reducer_3way_act",
        ),
        REDUTORA_PILOTADA => desenhos!("proporcionais":
            "hydraulic_proportional_reducer_piloted_rest",
            "hydraulic_proportional_reducer_piloted_act",
        ),
        DE_ALAVANCA => desenhos!("proporcionais":
            "hydraulic_proportional_hand_lever_rest",
            "hydraulic_proportional_hand_lever_left_start",
            "hydraulic_proportional_hand_lever_left",
            "hydraulic_proportional_hand_lever_right_start",
            "hydraulic_proportional_hand_lever_right",
        ),
        BLOCO => desenhos!("proporcionais":
            "hydraulic_proportional_block_load_sensing_rest",
            "hydraulic_proportional_block_load_sensing_1_left_start",
            "hydraulic_proportional_block_load_sensing_1_left",
            "hydraulic_proportional_block_load_sensing_1_right_start",
            "hydraulic_proportional_block_load_sensing_1_right",
            "hydraulic_proportional_block_load_sensing_2_left_start",
            "hydraulic_proportional_block_load_sensing_2_left",
            "hydraulic_proportional_block_load_sensing_2_right_start",
            "hydraulic_proportional_block_load_sensing_2_right",
        ),
        _ => return None,
    })
}

const REGUA: &str = "Ruler";

/// O desenho com a alavanca a meio curso, dos quatro ficheiros dos dois lados.
fn da_alavanca(lados: &[&str], valor: f64) -> String {
    let lado = if valor < 0.0 {
        &lados[..2]
    } else {
        &lados[2..]
    };
    entre(lado[0], lado[1], valor.abs())
}

fn composto(classe: &str, mostra: Mostra) -> Option<String> {
    let todos = ficheiros(classe)?;
    let repouso = todos[0];
    let Mostra { marca, outra, casa } = mostra;
    if mostra == Mostra::default() {
        return Some(repouso.to_owned());
    }
    let ultimo = todos[todos.len() - 1];
    let com_regua = |desenho: &str| {
        let regua = entre(repouso, ultimo, marca);
        com_os_grupos(desenho, &regua, REGUA)
    };
    Some(match classe {
        DE_ALAVANCA if marca == 0.0 => repouso.to_owned(),
        DE_ALAVANCA => da_alavanca(&todos[1..], marca),
        BLOCO => {
            let mut desenho = repouso.to_owned();
            for (k, valor) in [marca, outra].into_iter().enumerate() {
                let lados = &todos[1 + 4 * k..][..4];
                if valor != 0.0 {
                    let grupo = format!("Section_{}", k + 1);
                    desenho = com_os_grupos(&desenho, &da_alavanca(lados, valor), &grupo);
                }
                if usize::from(casa) == k + 1 {
                    desenho = com_os_grupos(&desenho, lados[1], "Load_Sense");
                }
            }
            desenho
        }
        c if e_de_dois_sentidos(c) => {
            let lado = match marca {
                m if m < 0.0 => todos[1],
                m if m > 0.0 => todos[2],
                _ => repouso,
            };
            com_os_grupos(lado, &entre(repouso, lado, marca.abs()), REGUA)
        }
        REGULADORA_DE_AR | REDUTORA_3_VIAS => com_regua(todos[usize::from(casa.min(2))]),
        LIMITADORA | LIMITADORA_PILOTADA | REDUTORA_PILOTADA => {
            let seta = entre(repouso, ultimo, outra);
            com_regua(&com_os_grupos(repouso, &seta, "Flow"))
        }
        _ => com_regua(if outra > 0.0 { ultimo } else { repouso }),
    })
}

/// O desenho com o comando em `pos` (de 0 a 1), e as vias dele.
pub fn svg(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let atuada = pos >= 0.5;
    let mostra = Mostra {
        marca: pos,
        outra: if classe == BLOCO { 0.0 } else { pos },
        casa: match classe {
            REGULADORA_DE_AR | REDUTORA_3_VIAS if atuada => 2,
            BLOCO if atuada => 1,
            _ => 0,
        },
    };
    let svg = composto(classe, mostra)?;
    let bornes = super::svg_editaveis::bornes(&svg, super::svg_editaveis::nomes_eletricos(classe));
    Some((svg, bornes))
}

/// A chave do desenho neste estado, e como o fazer.
pub fn estado(classe: &str, n: u64) -> Option<(String, impl FnOnce() -> String)> {
    let classe = PECAS.iter().find(|peca| peca.0 == classe)?.0;
    Some((format!("{classe}_v{n}"), move || {
        composto(classe, Mostra::do_numero(n)).unwrap_or_default()
    }))
}

/// A nossa peça em que entra uma classe do `.ct` com outro nome.
pub fn da_classe_do_ct(classe: &str) -> Option<&'static str> {
    (classe == "PropValve").then_some(VALVULA_5_3)
}

/// Canto da TAG em relação à âncora, em unidades da folha.
pub(super) fn canto_da_tag(classe: &str) -> Option<(i32, i32)> {
    Some(match classe {
        VALVULA_5_3 => (-9, 12),
        REGULADORA_DE_AR => (-9, 12),
        BOMBA => (8, 5),
        DE_ALAVANCA => (-9, 13),
        BLOCO => (-9, -4),
        c if e_proporcional(c) => (-9, 12),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
