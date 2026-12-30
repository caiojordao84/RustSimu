//! O que dá, guarda e trata o óleo: unidades, bombas, centrais com sensor de carga, direções,
//! acumuladores, filtros, permutadores, multiplicador e distribuidores.
//!
//! A bomba de vazão constante, o acumulador de gás e o reservatório são de antes desta família e
//! estão em [`super::hidraulica`].

use super::estados::{com_os_grupos, conceito, desenhos, entre, Peca};
use super::hidraulica as h;
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::pneu::symbols::TerminalSimbolo;

pub const UNIDADE: &str = "HUNID";
pub const UNIDADE_SIMPLES: &str = "HUNIS";
pub const BOMBA_VARIAVEL: &str = "HBOMV";
pub const BOMBA_MOTOR: &str = "HBMOT";
pub const BOMBA_DE_PALHETAS: &str = "HBPAL";
pub const BOMBA_A_AR: &str = "HBPNE";
/// Com corte de pressão na bomba, e com a limitadora no sinal de carga.
pub const CENTRAL_COM_CORTE: &str = "HCLS2";
pub const CENTRAL: &str = "HCLS1";
pub const DIRECAO_DETALHADA: &str = "HDIRD";
pub const DIRECAO: &str = "HDIRS";
pub const MANGUEIRA: &str = "HMANG";
pub const ACUMULADOR_GERAL: &str = "HACUG";
pub const ACUMULADOR_COM_BLOCO: &str = "HACBL";
pub const FILTRO: &str = "HFILT";
pub const RESFRIADOR: &str = "HARRE";
pub const AQUECEDOR: &str = "HAQUE";
pub const MULTIPLICADOR: &str = "HMULT";
pub const EM_T: &str = "HDIS3";
pub const DISTRIBUIDOR: &str = "HDIS4";
pub const DISTRIBUIDOR_COM_MANOMETRO: &str = "HDISM";

/// As peças desta família, pela ordem da biblioteca.
pub const CLASSES: &[&str] = &[
    UNIDADE,
    UNIDADE_SIMPLES,
    BOMBA_VARIAVEL,
    BOMBA_MOTOR,
    BOMBA_DE_PALHETAS,
    BOMBA_A_AR,
    CENTRAL_COM_CORTE,
    CENTRAL,
    DIRECAO_DETALHADA,
    DIRECAO,
    MANGUEIRA,
    ACUMULADOR_GERAL,
    ACUMULADOR_COM_BLOCO,
    FILTRO,
    RESFRIADOR,
    AQUECEDOR,
    MULTIPLICADOR,
    EM_T,
    DISTRIBUIDOR,
    DISTRIBUIDOR_COM_MANOMETRO,
];

const DA_CENTRAL: &[&str] = &["LS", "P1", "P2", "T1", "T2", "L1", "L2", "LA1", "LA2"];
const DA_DIRECAO: &[&str] = &["L", "R", "P", "LS", "T"];
const CINCO: &[&str] = &["1", "2", "3", "4", "5"];

/// Cada peça, com o prefixo da TAG dela.
#[rustfmt::skip]
const PECAS: &[(Peca, &str)] = &[
    ((UNIDADE, "hyd.power_unit", &["P", "T"], ["Unidade hidráulica", "Hydraulic power unit"]), "-P"),
    ((UNIDADE_SIMPLES, "hyd.power_unit.simple", &["P"], ["Unidade hidráulica, representação simples", "Hydraulic power unit, simplified"]), "-P"),
    ((BOMBA_VARIAVEL, "hyd.pump.variable", &["P", "S"], ["Bomba de vazão variável", "Variable displacement pump"]), "-P"),
    ((BOMBA_MOTOR, "hyd.pump_motor", &["A", "B", "L"], ["Bomba-motor reversível de cilindrada variável", "Reversible variable displacement pump-motor"]), "-P"),
    ((BOMBA_DE_PALHETAS, "hyd.pump.vane_pilot", &["P", "S", "L"], ["Bomba de palhetas com regulagem por piloto", "Vane pump, pilot controlled"]), "-P"),
    ((BOMBA_A_AR, "hyd.pump.air_driven", &["P", "S", "1", "3"], ["Bomba de pistão acionada a ar", "Air-driven piston pump"]), "-P"),
    ((CENTRAL_COM_CORTE, "hyd.power_pack.load_sensing_cutoff", DA_CENTRAL, ["Central com sensor de carga e corte de pressão", "Load-sensing power pack with pressure cut-off"]), "-P"),
    ((CENTRAL, "hyd.power_pack.load_sensing", DA_CENTRAL, ["Central com sensor de carga", "Load-sensing power pack"]), "-P"),
    ((DIRECAO_DETALHADA, "hyd.steering_unit.detailed", DA_DIRECAO, ["Unidade de direção hidrostática, detalhada", "Hydrostatic steering unit, detailed"]), "-V"),
    ((DIRECAO, "hyd.steering_unit", DA_DIRECAO, ["Unidade de direção hidrostática", "Hydrostatic steering unit"]), "-V"),
    ((MANGUEIRA, "hyd.hose.quick_coupling", &["1", "2"], ["Mangueira com engates rápidos", "Hose with quick couplings"]), "-Z"),
    ((ACUMULADOR_GERAL, "hyd.accumulator.general", &["1"], ["Acumulador, símbolo geral", "Accumulator, general symbol"]), "-Z"),
    ((ACUMULADOR_COM_BLOCO, "hyd.accumulator.safety_block", &["P", "T"], ["Acumulador de membrana com bloco de segurança", "Diaphragm accumulator with shut-off block"]), "-Z"),
    ((FILTRO, "hyd.filter", &["1", "2"], ["Filtro de óleo", "Oil filter"]), "-Z"),
    ((RESFRIADOR, "hyd.cooler", &["1", "2"], ["Resfriador de óleo", "Oil cooler"]), "-Z"),
    ((AQUECEDOR, "hyd.heater", &["1", "2"], ["Aquecedor de óleo", "Oil heater"]), "-Z"),
    ((MULTIPLICADOR, "hyd.pressure_intensifier", &["H", "IN", "R"], ["Multiplicador de pressão", "Pressure intensifier"]), "-Z"),
    ((EM_T, "hyd.distributor.tee", &["1", "2", "3"], ["Distribuidor em T", "T-junction"]), "-Z"),
    ((DISTRIBUIDOR, "hyd.distributor.four", CINCO, ["Distribuidor de 4 saídas", "4-outlet distributor"]), "-Z"),
    ((DISTRIBUIDOR_COM_MANOMETRO, "hyd.distributor.four_gauge", CINCO, ["Distribuidor de 4 saídas, com manômetro", "4-outlet distributor with pressure gauge"]), "-Z"),
];

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    PECAS.iter().map(|(peca, tag)| {
        let kind = match *tag {
            "-P" => CanonicalKind::PneumaticSource,
            "-V" => CanonicalKind::DirectionalValve,
            _ => CanonicalKind::Passive,
        };
        conceito(peca, SimulationDomain::Hydraulic, kind, tag)
    })
}

pub fn e_central(classe: &str) -> bool {
    matches!(classe, CENTRAL | CENTRAL_COM_CORTE)
}

pub fn e_direcao(classe: &str) -> bool {
    matches!(classe, DIRECAO | DIRECAO_DETALHADA)
}

/// As que já trazem o reservatório: não precisam de outra peça que lhes dê óleo.
pub fn tem_reservatorio(classe: &str) -> bool {
    matches!(classe, UNIDADE | UNIDADE_SIMPLES) || e_central(classe)
}

/// As que rodam com um motor elétrico, que pode estar desenhado à parte.
pub fn tem_motor_eletrico(classe: &str) -> bool {
    matches!(
        classe,
        h::BOMBA | UNIDADE | UNIDADE_SIMPLES | BOMBA_VARIAVEL | BOMBA_MOTOR | BOMBA_DE_PALHETAS
    ) || e_central(classe)
}

/// As que se regulam com um cursor durante a simulação: a cilindrada de uma bomba, o volante de uma
/// direção.
pub fn e_regulavel(classe: &str) -> bool {
    matches!(classe, BOMBA_VARIAVEL | BOMBA_MOTOR) || e_direcao(classe)
}

/// As que mudam de estado quando se carrega nelas.
pub fn a_mao(classe: &str) -> bool {
    matches!(classe, MANGUEIRA | ACUMULADOR_COM_BLOCO)
}

/// As vias que podem ficar sem tubo.
pub fn via_opcional(classe: &str, via: &str) -> bool {
    match classe {
        BOMBA_A_AR => via == "3",
        EM_T | DISTRIBUIDOR | DISTRIBUIDOR_COM_MANOMETRO => !matches!(via, "1" | "2"),
        c if e_central(c) => !matches!(via, "P1" | "LS"),
        c if e_direcao(c) => via == "LS",
        _ => false,
    }
}

/// Os desenhos de cada estado, pela ordem em que [`estado`] os conta.
fn estados(classe: &str) -> Option<&'static [&'static str]> {
    Some(match classe {
        UNIDADE => desenhos!(
            "hidraulica":
            "hydraulic_power_unit_rest",
            "hydraulic_power_unit_act",
            "hydraulic_power_unit_relief",
        ),
        UNIDADE_SIMPLES => desenhos!("hidraulica": "hydraulic_power_unit_simple_rest"),
        BOMBA_VARIAVEL => desenhos!(
            "hidraulica": "hydraulic_pump_variable_rest", "hydraulic_pump_variable_act"
        ),
        BOMBA_MOTOR => desenhos!(
            "hidraulica":
            "hydraulic_pump_motor_rest",
            "hydraulic_pump_motor_act",
            "hydraulic_pump_motor_reverse",
        ),
        BOMBA_DE_PALHETAS => desenhos!(
            "hidraulica": "hydraulic_pump_vane_pilot_rest", "hydraulic_pump_vane_pilot_act"
        ),
        BOMBA_A_AR => desenhos!(
            "hidraulica": "hydraulic_pump_air_driven_rest", "hydraulic_pump_air_driven_act"
        ),
        CENTRAL_COM_CORTE => desenhos!(
            "hidraulica":
            "hydraulic_power_pack_ls_cutoff_rest",
            "hydraulic_power_pack_ls_cutoff_act",
            "hydraulic_power_pack_ls_cutoff_reduced",
        ),
        CENTRAL => desenhos!(
            "hidraulica":
            "hydraulic_power_pack_ls_rest",
            "hydraulic_power_pack_ls_act",
            "hydraulic_power_pack_ls_reduced",
        ),
        DIRECAO_DETALHADA => desenhos!(
            "hidraulica":
            "hydraulic_steering_unit_detailed_rest",
            "hydraulic_steering_unit_detailed_left",
            "hydraulic_steering_unit_detailed_right",
        ),
        DIRECAO => desenhos!(
            "hidraulica":
            "hydraulic_steering_unit_rest",
            "hydraulic_steering_unit_left",
            "hydraulic_steering_unit_right",
        ),
        MANGUEIRA => desenhos!(
            "hidraulica": "hydraulic_hose_quick_coupling_rest", "hydraulic_hose_quick_coupling_open"
        ),
        ACUMULADOR_GERAL => desenhos!(
            "hidraulica": "hydraulic_accumulator_general_rest", "hydraulic_accumulator_general_act"
        ),
        ACUMULADOR_COM_BLOCO => desenhos!(
            "hidraulica":
            "hydraulic_accumulator_block_rest",
            "hydraulic_accumulator_block_act",
            "hydraulic_accumulator_block_discharge",
        ),
        FILTRO => desenhos!("hidraulica": "hydraulic_filter_rest", "hydraulic_filter_clogged"),
        RESFRIADOR => desenhos!("hidraulica": "hydraulic_cooler_rest"),
        AQUECEDOR => desenhos!("hidraulica": "hydraulic_heater_rest"),
        MULTIPLICADOR => desenhos!(
            "hidraulica":
            "hydraulic_pressure_intensifier_rest", "hydraulic_pressure_intensifier_act"
        ),
        EM_T => desenhos!("hidraulica": "hydraulic_distributor_t_rest"),
        DISTRIBUIDOR => desenhos!("hidraulica": "hydraulic_distributor_4_rest"),
        DISTRIBUIDOR_COM_MANOMETRO => desenhos!(
            "hidraulica":
            "hydraulic_distributor_4_gauge_rest", "hydraulic_distributor_4_gauge_act"
        ),
        _ => return None,
    })
}

/// O desenho com a peça a `pos` do último estado (de 0 a 1), e as vias dela.
pub fn svg(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let estados = estados(classe)?;
    let svg = estados[(pos * (estados.len() - 1) as f64).round() as usize].to_owned();
    let bornes = super::svg_editaveis::bornes(&svg, &[]);
    Some((svg, bornes))
}

/// O estado de uma central ligada: a bomba variável reduzida ou não, e a limitadora da outra.
pub fn estado_da_central(reduzida: bool, a_descarregar: bool) -> u64 {
    1 + u64::from(reduzida) + 2 * u64::from(reduzida == a_descarregar)
}

/// O estado de uma bomba a ar: onde vai o pistão (de 0 a 1), e se está a mandar óleo.
pub fn estado_da_bomba_a_ar(curso: f64, a_bombear: bool) -> u64 {
    (curso.clamp(0.0, 1.0) * 50.0).round() as u64 * 2 + u64::from(a_bombear)
}

/// A chave do desenho do estado `n` e como o fazer. `n` é o que a simulação deixa na peça: o número
/// do estado, ou o de [`estado_da_central`] ou de [`estado_da_bomba_a_ar`].
pub fn estado(classe: &str, n: u64) -> Option<(String, impl FnOnce() -> String)> {
    let estados = estados(classe)?;
    // O do manómetro leva a pressão no estado, e só tem um desenho enquanto se simula.
    if estados.len() < 2 || classe == DISTRIBUIDOR_COM_MANOMETRO {
        return None;
    }
    let n = match classe {
        BOMBA_A_AR => n.min(101),
        c if e_central(c) => n.min(4),
        _ => n.min(estados.len() as u64 - 1),
    };
    let desenho = move || match (estados, n) {
        ([recolhido, avancado], n) if recolhido.contains(BOMBA_A_AR) => {
            let a_meio = entre(recolhido, avancado, (n / 2) as f64 / 50.0);
            let valvulas = if n % 2 == 1 { avancado } else { recolhido };
            com_os_grupos(&a_meio, valvulas, "Check")
        }
        ([_, toda, reduzida], 3) => com_os_grupos(toda, reduzida, "Relief"),
        ([_, toda, reduzida], 4) => com_os_grupos(reduzida, toda, "Relief"),
        _ => estados[n as usize].to_owned(),
    };
    Some((format!("{classe}_e{n}"), desenho))
}

/// Canto da TAG em relação à âncora, em unidades da folha.
pub(super) fn canto_da_tag(classe: &str) -> Option<(i32, i32)> {
    Some(match classe {
        // Por cima da moldura, à esquerda dos tubos.
        UNIDADE => (-13, -3),
        BOMBA_DE_PALHETAS => (-16, -3),
        BOMBA_A_AR => (-16, -3),
        DIRECAO_DETALHADA => (-21, -3),
        ACUMULADOR_COM_BLOCO => (-18, -28),
        CENTRAL | CENTRAL_COM_CORTE => (5, -3),
        FILTRO | RESFRIADOR | AQUECEDOR => (3, -8),
        MANGUEIRA => (6, -6),
        // Ao lado.
        UNIDADE_SIMPLES => (3, 0),
        BOMBA_VARIAVEL => (6, 5),
        BOMBA_MOTOR => (6, 2),
        DIRECAO => (16, 2),
        ACUMULADOR_GERAL => (3, -8),
        MULTIPLICADOR => (9, 2),
        // Por baixo.
        EM_T | DISTRIBUIDOR => (3, 4),
        DISTRIBUIDOR_COM_MANOMETRO => (3, 8),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
