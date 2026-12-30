//! Bloqueio, caudal, pressão e comutação do ar: as peças, as vias e o desenho de cada estado.
//!
//! Os desenhos são os ficheiros de `desenhos/outras-valvulas-ar`, um por estado. A gaveta do contador
//! e dos temporizadores desliza de um para o outro. Os que têm bornes elétricos estão em
//! `svg_editaveis`.

use super::blocos;
use super::estados::{conceito, desenhos, entre, Peca};
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::pneu::symbols::TerminalSimbolo;

pub const ALTERNANCIA: &str = "PVS1";
pub const ESCAPE_RAPIDO: &str = "PVS2";
pub const DUAS_PRESSOES: &str = "PVS3";
pub const RETENCAO: &str = "PRET";
pub const RETENCAO_COM_MOLA: &str = "PRETM";
pub const PILOTADA_PARA_ABRIR: &str = "PRETA";
pub const PILOTADA_PARA_ABRIR_COM_MOLA: &str = "PRETAM";
pub const PILOTADA_PARA_FECHAR: &str = "PRETF";
pub const PILOTADA_PARA_FECHAR_COM_MOLA: &str = "PRETFM";
pub const BOCAL: &str = "PBOC";
pub const ESTRANGULADORA: &str = "PEST";
pub const ORIFICIO: &str = "PORI";
pub const ORIFICIO_VARIAVEL: &str = "PORV";
pub const REGULADORA: &str = "PVS4";
pub const REGULADORA_DUPLA: &str = "PVS4D";
pub const CONTADOR: &str = "PCNT";
pub const TEMPORIZADOR_NF: &str = "PTNF";
pub const TEMPORIZADOR_NA: &str = "PTNA";
pub const SENSOR_DE_ANEL: &str = "PANE";
pub const DUAS_VIAS_FIXA: &str = "PVR2F";
pub const DUAS_VIAS: &str = "PVR2";
pub const COM_MANOMETRO: &str = "PVRM";
pub const TRES_VIAS_FIXA: &str = "PVR3F";
pub const TRES_VIAS: &str = "PVP1";
pub const FECHAMENTO_FIXO: &str = "PCOF";
pub const FECHAMENTO: &str = "PCOFV";
pub const ABERTURA_FIXO: &str = "PCOA";
pub const ABERTURA: &str = "PCOAV";
pub const PRESSOSTATO: &str = "PSW1";
pub const VACUOSTATO: &str = "PVCS";
pub const CONVERSOR: &str = "PEW";

/// As peças só nossas. As outras têm o conceito em `fluidsim_kb`.
const PECAS: &[Peca] = &[
    (
        RETENCAO,
        "pneu.valve.check.simple",
        &["1", "2"],
        ["Válvula de retenção", "Check valve"],
    ),
    (
        RETENCAO_COM_MOLA,
        "pneu.valve.check.spring",
        &["1", "2"],
        ["Válvula de retenção com mola", "Spring-loaded check valve"],
    ),
    (
        PILOTADA_PARA_ABRIR,
        "pneu.valve.check.pilot_open",
        &["1", "2", "12"],
        [
            "Válvula de retenção pilotada para abrir",
            "Pilot-to-open check valve",
        ],
    ),
    (
        PILOTADA_PARA_ABRIR_COM_MOLA,
        "pneu.valve.check.pilot_open.spring",
        &["1", "2", "12"],
        [
            "Válvula de retenção pilotada para abrir, com mola",
            "Spring-loaded pilot-to-open check valve",
        ],
    ),
    (
        PILOTADA_PARA_FECHAR,
        "pneu.valve.check.pilot_close",
        &["1", "2", "10"],
        [
            "Válvula de retenção pilotada para fechar",
            "Pilot-to-close check valve",
        ],
    ),
    (
        PILOTADA_PARA_FECHAR_COM_MOLA,
        "pneu.valve.check.pilot_close.spring",
        &["1", "2", "10"],
        [
            "Válvula de retenção pilotada para fechar, com mola",
            "Spring-loaded pilot-to-close check valve",
        ],
    ),
    (BOCAL, "pneu.nozzle", &["1", "2"], ["Bocal", "Nozzle"]),
    (
        ESTRANGULADORA,
        "pneu.throttle",
        &["1", "2"],
        ["Válvula estranguladora", "Throttle valve"],
    ),
    (
        ORIFICIO,
        "pneu.orifice",
        &["1", "2"],
        ["Orifício", "Orifice"],
    ),
    (
        ORIFICIO_VARIAVEL,
        "pneu.orifice.variable",
        &["1", "2"],
        ["Orifício variável", "Variable orifice"],
    ),
    (
        REGULADORA_DUPLA,
        "pneu.valve.flow_control.double",
        &["1.1", "2.1", "1.2", "2.2"],
        [
            "Válvula reguladora de vazão com retenção, dupla",
            "Double one-way flow control valve",
        ],
    ),
    (
        CONTADOR,
        "pneu.counter.3_2",
        &["2", "1", "3", "12", "10"],
        ["Contador pneumático", "Pneumatic counter"],
    ),
    (
        TEMPORIZADOR_NF,
        "pneu.timer.nc",
        &["2", "1", "3"],
        [
            "Temporizador pneumático, NF",
            "Pneumatic timer, normally closed",
        ],
    ),
    (
        TEMPORIZADOR_NA,
        "pneu.timer.no",
        &["2", "1", "3", "10"],
        [
            "Temporizador pneumático, NA",
            "Pneumatic timer, normally open",
        ],
    ),
    (
        SENSOR_DE_ANEL,
        "pneu.sensor.ring",
        &["1", "2"],
        ["Sensor de anel", "Ring sensor"],
    ),
    (
        DUAS_VIAS_FIXA,
        "pneu.regulator.2way.fixed",
        &["2", "1"],
        [
            "Reguladora de pressão de 2 vias, fixa",
            "2-way pressure regulator, fixed",
        ],
    ),
    (
        DUAS_VIAS,
        "pneu.regulator.2way",
        &["2", "1"],
        [
            "Reguladora de pressão de 2 vias",
            "2-way pressure regulator",
        ],
    ),
    (
        COM_MANOMETRO,
        "pneu.regulator.2way.gauge",
        &["2", "1"],
        [
            "Reguladora de pressão com manômetro",
            "Pressure regulator with gauge",
        ],
    ),
    (
        TRES_VIAS_FIXA,
        "pneu.regulator.3way.fixed",
        &["2", "1", "3"],
        [
            "Reguladora de pressão de 3 vias, fixa",
            "3-way pressure regulator, fixed",
        ],
    ),
    (
        FECHAMENTO_FIXO,
        "pneu.compensator.closing.fixed",
        &["2", "1", "3", "4"],
        [
            "Compensador de pressão de fechamento, fixo",
            "Closing pressure compensator, fixed",
        ],
    ),
    (
        FECHAMENTO,
        "pneu.compensator.closing",
        &["2", "1", "3", "4"],
        [
            "Compensador de pressão de fechamento",
            "Closing pressure compensator",
        ],
    ),
    (
        ABERTURA_FIXO,
        "pneu.compensator.opening.fixed",
        &["2", "1", "3", "4"],
        [
            "Compensador de pressão de abertura, fixo",
            "Opening pressure compensator, fixed",
        ],
    ),
    (
        ABERTURA,
        "pneu.compensator.opening",
        &["2", "1", "3", "4"],
        [
            "Compensador de pressão de abertura",
            "Opening pressure compensator",
        ],
    ),
    (
        VACUOSTATO,
        "epneu.switch.vacuum",
        &["1", "13", "14"],
        ["Vacuostato", "Vacuum switch"],
    ),
];

/// As peças só nossas desta família, pela ordem da biblioteca.
pub const CLASSES: &[&str] = &[
    RETENCAO,
    RETENCAO_COM_MOLA,
    PILOTADA_PARA_ABRIR,
    PILOTADA_PARA_ABRIR_COM_MOLA,
    PILOTADA_PARA_FECHAR,
    PILOTADA_PARA_FECHAR_COM_MOLA,
    BOCAL,
    ESTRANGULADORA,
    ORIFICIO,
    ORIFICIO_VARIAVEL,
    REGULADORA_DUPLA,
    CONTADOR,
    TEMPORIZADOR_NF,
    TEMPORIZADOR_NA,
    SENSOR_DE_ANEL,
    DUAS_VIAS_FIXA,
    DUAS_VIAS,
    COM_MANOMETRO,
    TRES_VIAS_FIXA,
    FECHAMENTO_FIXO,
    FECHAMENTO,
    ABERTURA_FIXO,
    ABERTURA,
    VACUOSTATO,
];

/// A nossa peça em que entra uma classe do `.ct` com outro nome.
pub fn da_classe_do_ct(classe: &str) -> Option<&'static str> {
    Some(match classe {
        "CheckValvePilotOperatedP" => PILOTADA_PARA_ABRIR,
        "DV_P1" => ESTRANGULADORA,
        "TimerClosedP" => TEMPORIZADOR_NF,
        "PAZ1" => CONTADOR,
        _ => return None,
    })
}

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    PECAS.iter().map(|peca| {
        let (domain, kind, tag) = match peca.0 {
            VACUOSTATO => (
                SimulationDomain::Electropneumatic,
                CanonicalKind::PressureSwitch,
                "-B",
            ),
            SENSOR_DE_ANEL => (
                SimulationDomain::Pneumatic,
                CanonicalKind::PressureLogicValve,
                "-B",
            ),
            _ => (
                SimulationDomain::Pneumatic,
                CanonicalKind::PressureLogicValve,
                "-V",
            ),
        };
        conceito(peca, domain, kind, tag)
    })
}

/// Os desenhos de cada estado, do repouso ao mais atuado.
fn estados(classe: &str) -> Option<&'static [&'static str]> {
    Some(match classe {
        ALTERNANCIA => desenhos!("outras-valvulas-ar": "shuttle_valve_rest", "shuttle_valve_act"),
        ESCAPE_RAPIDO => {
            desenhos!("outras-valvulas-ar": "quick_exhaust_valve_rest", "quick_exhaust_valve_act")
        }
        DUAS_PRESSOES => desenhos!(
            "outras-valvulas-ar": "two_pressure_valve_rest",
            "two_pressure_valve_left",
            "two_pressure_valve_right"
        ),
        RETENCAO => desenhos!("outras-valvulas-ar": "check_valve_rest", "check_valve_act"),
        RETENCAO_COM_MOLA => {
            desenhos!("outras-valvulas-ar": "check_valve_spring_rest", "check_valve_spring_act")
        }
        PILOTADA_PARA_ABRIR => {
            desenhos!("outras-valvulas-ar": "check_valve_pilot_open_rest", "check_valve_pilot_open_act")
        }
        PILOTADA_PARA_ABRIR_COM_MOLA => desenhos!(
            "outras-valvulas-ar": "check_valve_pilot_open_spring_rest",
            "check_valve_pilot_open_spring_act"
        ),
        PILOTADA_PARA_FECHAR => desenhos!(
            "outras-valvulas-ar": "check_valve_pilot_close_rest",
            "check_valve_pilot_close_act"
        ),
        PILOTADA_PARA_FECHAR_COM_MOLA => desenhos!(
            "outras-valvulas-ar": "check_valve_pilot_close_spring_rest",
            "check_valve_pilot_close_spring_act"
        ),
        BOCAL => desenhos!("outras-valvulas-ar": "nozzle"),
        ESTRANGULADORA => desenhos!("outras-valvulas-ar": "throttle_valve"),
        ORIFICIO => desenhos!("outras-valvulas-ar": "orifice"),
        ORIFICIO_VARIAVEL => desenhos!("outras-valvulas-ar": "orifice_variable"),
        REGULADORA => {
            desenhos!("outras-valvulas-ar": "throttle_check_valve_rest", "throttle_check_valve_act")
        }
        REGULADORA_DUPLA => desenhos!(
            "outras-valvulas-ar": "throttle_check_valve_double_rest",
            "throttle_check_valve_double_act"
        ),
        CONTADOR => {
            desenhos!("outras-valvulas-ar": "pneumatic_counter_rest", "pneumatic_counter_act")
        }
        TEMPORIZADOR_NF => {
            desenhos!("outras-valvulas-ar": "pneumatic_timer_nc_rest", "pneumatic_timer_nc_act")
        }
        TEMPORIZADOR_NA => {
            desenhos!("outras-valvulas-ar": "pneumatic_timer_no_rest", "pneumatic_timer_no_act")
        }
        SENSOR_DE_ANEL => desenhos!("outras-valvulas-ar": "ring_sensor_rest", "ring_sensor_act"),
        DUAS_VIAS_FIXA => desenhos!(
            "outras-valvulas-ar": "pressure_regulator_2way_fixed_rest",
            "pressure_regulator_2way_fixed_act"
        ),
        DUAS_VIAS => desenhos!(
            "outras-valvulas-ar": "pressure_regulator_2way_rest",
            "pressure_regulator_2way_act"
        ),
        COM_MANOMETRO => desenhos!(
            "outras-valvulas-ar": "pressure_regulator_gauge_rest",
            "pressure_regulator_gauge_act"
        ),
        TRES_VIAS_FIXA => desenhos!(
            "outras-valvulas-ar": "pressure_regulator_3way_fixed_rest",
            "pressure_regulator_3way_fixed_closed",
            "pressure_regulator_3way_fixed_act"
        ),
        TRES_VIAS => desenhos!(
            "outras-valvulas-ar": "pressure_regulator_3way_rest",
            "pressure_regulator_3way_closed",
            "pressure_regulator_3way_act"
        ),
        FECHAMENTO_FIXO => desenhos!(
            "outras-valvulas-ar": "pressure_compensator_closing_fixed_rest",
            "pressure_compensator_closing_fixed_act"
        ),
        FECHAMENTO => desenhos!(
            "outras-valvulas-ar": "pressure_compensator_closing_rest",
            "pressure_compensator_closing_act"
        ),
        ABERTURA_FIXO => desenhos!(
            "outras-valvulas-ar": "pressure_compensator_opening_fixed_rest",
            "pressure_compensator_opening_fixed_act"
        ),
        ABERTURA => desenhos!(
            "outras-valvulas-ar": "pressure_compensator_opening_rest",
            "pressure_compensator_opening_act"
        ),
        _ => return None,
    })
}

/// As que regulam a pressão da saída, de duas e de três vias.
pub fn e_reguladora_de_pressao(classe: &str) -> bool {
    matches!(
        classe,
        DUAS_VIAS_FIXA | DUAS_VIAS | COM_MANOMETRO | TRES_VIAS_FIXA | TRES_VIAS
    )
}

pub fn e_compensador(classe: &str) -> bool {
    matches!(
        classe,
        FECHAMENTO_FIXO | FECHAMENTO | ABERTURA_FIXO | ABERTURA
    )
}

/// As que têm um parafuso ou um botão, que se roda com a simulação a correr.
pub fn e_regulavel(classe: &str) -> bool {
    e_abertura(classe)
        || blocos::e_comutada(classe)
        || matches!(
            classe,
            DUAS_VIAS | COM_MANOMETRO | TRES_VIAS | FECHAMENTO | ABERTURA
        )
}

/// As que se regulam pela abertura.
pub fn e_abertura(classe: &str) -> bool {
    matches!(
        classe,
        REGULADORA | REGULADORA_DUPLA | ESTRANGULADORA | ORIFICIO_VARIAVEL
    ) || blocos::e_temporizador(classe)
}

/// As que têm um contacto elétrico que a pressão muda.
pub fn e_pressostato(classe: &str) -> bool {
    matches!(classe, PRESSOSTATO | VACUOSTATO | CONVERSOR)
}

/// Uma via que pode ficar sem tubo: um escape, o lado de um bocal que sopra, um piloto que
/// então não faz nada, ou a pressão com que o conversor compara a outra.
pub fn via_opcional(classe: &str, via: &str) -> bool {
    match classe {
        ESCAPE_RAPIDO | TRES_VIAS_FIXA | TRES_VIAS | TEMPORIZADOR_NF | TEMPORIZADOR_NA => {
            via == "3"
        }
        CONTADOR => matches!(via, "3" | "10"),
        BOCAL => via == "2",
        CONVERSOR => matches!(via, "1" | "2"),
        c if e_compensador(c) => matches!(via, "3" | "4"),
        _ => false,
    }
}

/// As que têm uma gaveta que desliza de um estado para o outro.
pub fn com_gaveta(classe: &str) -> bool {
    matches!(classe, CONTADOR | TEMPORIZADOR_NF | TEMPORIZADOR_NA)
}

/// A gaveta anda de 0 a 1000, e o contador leva também o número que mostra.
const PASSO_DO_NUMERO: u64 = 1024;

/// O estado do desenho de um contador a que faltam `faltam` impulsos, com a gaveta a `permil`.
pub fn permil_do_contador(faltam: u32, permil: u64) -> u64 {
    u64::from(faltam) * PASSO_DO_NUMERO + permil.min(1000)
}

/// Onde vai a gaveta no estado `n` do desenho.
pub fn permil_da_gaveta(n: u64) -> u64 {
    n % PASSO_DO_NUMERO
}

/// O estado da reguladora com manómetro, que leva também a pressão que ele mostra.
pub fn estado_com_kpa(fechada: bool, kpa: u32) -> u64 {
    u64::from(kpa) * 2 + u64::from(fechada)
}

pub fn kpa_do_estado(n: u64) -> u64 {
    n / 2
}

/// O desenho com a peça a `pos` do estado de trabalho (de 0 a 1), e as vias dela.
pub fn svg(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let estados = estados(classe)?;
    let svg = match com_gaveta(classe) {
        true => entre(estados[0], estados[1], pos),
        false => estados[(pos * (estados.len() - 1) as f64).round() as usize].to_owned(),
    };
    let bornes = super::svg_editaveis::bornes(&svg, &[]);
    Some((svg, bornes))
}

/// A chave do desenho do estado `n` e como o fazer; `None` para as que só têm um. `n` é o que a
/// simulação deixa na peça: o número do estado, ou onde vai a gaveta.
pub fn estado(classe: &str, n: u64) -> Option<(String, impl FnOnce() -> String)> {
    let estados = estados(classe).filter(|e| e.len() > 1)?;
    let gaveta = com_gaveta(classe);
    let n = match gaveta {
        _ if classe == COM_MANOMETRO => n % 2,
        // Um bit por reguladora.
        _ if classe == REGULADORA_DUPLA => n.min(3),
        // Desenha-se de 20 em 20, para não guardar mais desenhos do que os que se distinguem.
        true => n - permil_da_gaveta(n) % 20,
        false => n.min(estados.len() as u64 - 1),
    };
    let conta = classe == CONTADOR;
    let dupla = classe == REGULADORA_DUPLA;
    let desenho = move || {
        if dupla {
            return metades(estados[(n & 1) as usize], estados[(n >> 1) as usize]);
        }
        if !gaveta {
            return estados[n as usize].to_owned();
        }
        let svg = entre(estados[0], estados[1], permil_da_gaveta(n) as f64 / 1000.0);
        match conta {
            true => com_o_numero(&svg, n / PASSO_DO_NUMERO),
            false => svg,
        }
    };
    Some((format!("{classe}_e{n}"), desenho))
}

/// O estado com que a peça se desenha com a simulação parada, se não for o de repouso: o contador
/// com a contagem dela, e o sensor de anel com o objeto.
pub fn estado_parado(item: &crate::model::SchematicItem, classe: &str) -> Option<u64> {
    use crate::symbols::params::{self, flow};
    match classe {
        CONTADOR => {
            let conta = params::number(item, flow::COUNT)?.round() as u32;
            Some(permil_do_contador(conta, 0))
        }
        SENSOR_DE_ANEL => params::is_on(item, flow::OCCUPIED).then_some(1),
        _ => None,
    }
}

/// A reguladora dupla com a primeira num estado e a segunda noutro.
fn metades(primeira: &str, segunda: &str) -> String {
    let corte = "<g id=\"Throttle\">";
    let ate = primeira.rfind(corte).unwrap_or(primeira.len());
    let de = segunda.rfind(corte).unwrap_or(segunda.len());
    format!("{}{}", &primeira[..ate], &segunda[de..])
}

/// Quanto ocupa meio algarismo do mostrador (px).
const MEIO_ALGARISMO: f64 = 3.0;

/// Escreve no mostrador do contador os impulsos que faltam, ao meio dele.
fn com_o_numero(svg: &str, faltam: u64) -> String {
    let muda = |linha: &str| {
        // O número é o único texto a meio da altura da caixa.
        let (Some(x), true) = (linha.find("x=\""), linha.contains(" y=\"40\"")) else {
            return linha.to_string();
        };
        let resto = &linha[x + 3..];
        let (Some(fim), Some(abre), Some(fecha)) =
            (resto.find('"'), linha.find('>'), linha.rfind("</text>"))
        else {
            return linha.to_string();
        };
        let numero = faltam.to_string();
        let meio = resto[..fim].parse::<f64>().unwrap_or(0.0) + MEIO_ALGARISMO;
        let novo_x = meio - MEIO_ALGARISMO * numero.len() as f64;
        format!(
            "{}{novo_x}{}{numero}{}",
            &linha[..x + 3],
            &linha[x + 3 + fim..=abre],
            &linha[fecha..]
        )
    };
    svg.lines().map(muda).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests;
