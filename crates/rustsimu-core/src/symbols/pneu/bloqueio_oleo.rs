//! O bloqueio e a pressão do óleo: retenções, limitadoras, contrabalanço, sequência, prioridade,
//! redutoras, compensadores e cartuchos.
//!
//! A retenção simples, a limitadora e o pressostato são de antes desta família e estão em
//! [`super::hidraulica`].

mod tabela;

use super::estados::{juntos, Peca};
use super::hidraulica as h;
use crate::model::SchematicItem;
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::params::{self, oil_flow as p};
use crate::symbols::pneu::symbols::TerminalSimbolo;
use tabela::{estados, PECAS};

pub const CORTE: &str = "HCORT";
pub const RETENCAO_COM_MOLA: &str = "HRETM";
pub const PILOTADA_ABRE: &str = "HRPA";
pub const PILOTADA_ABRE_MOLA: &str = "HRPAM";
pub const PILOTADA_COM_DRENO: &str = "HRPAY";
pub const DUPLA: &str = "HRDP";
pub const DUPLA_MOLA: &str = "HRDPM";
pub const PILOTADA_FECHA: &str = "HRPF";
pub const PILOTADA_FECHA_MOLA: &str = "HRPFM";
pub const ALTERNANCIA: &str = "HALT";
pub const DUAS_PRESSOES: &str = "HDPR";
pub const LIMITADORA_COM_RETENCAO: &str = "HLIMD";
pub const LIMITADORA_BALANCEADA: &str = "HLIMB";
pub const LIMITADORA_DUPLA: &str = "HLIM2";
pub const LIMITADORA_PILOTADA: &str = "HLPT";
pub const LIMITADORA_COM_DRENO: &str = "HLPY";
pub const LIMITADORA_REMOTA: &str = "HLPX";
pub const ANTICHOQUE: &str = "HCHOQ";
pub const CONTRABALANCO: &str = "HCB1";
pub const CONTRABALANCO_SEM_T: &str = "HCB2";
pub const SEQUENCIA_COM_DRENO: &str = "HSEQ1";
pub const SEQUENCIA: &str = "HSEQ2";
pub const PRIORIDADE: &str = "HPRI";
pub const REDUTORA_FIXA: &str = "HRP2F";
pub const REDUTORA: &str = "HRP2";
pub const REDUTORA_3_VIAS: &str = "HRP3";
pub const REDUTORA_PILOTADA: &str = "HRP3P";
pub const COMANDO_MANUAL: &str = "HJOY";
pub const MONTANTE_DETALHADO: &str = "HCM1";
pub const MONTANTE: &str = "HCM2";
pub const JUSANTE_DETALHADO: &str = "HCJ1";
pub const JUSANTE: &str = "HCJ2";
pub const CENTRO_ABERTO_DETALHADO: &str = "HCA1";
pub const CENTRO_ABERTO: &str = "HCA2";
pub const FECHAMENTO_FIXO: &str = "HCOF";
pub const FECHAMENTO: &str = "HCOFV";
pub const ABERTURA_FIXO: &str = "HCOA";
pub const ABERTURA: &str = "HCOAV";
pub const CARTUCHO_ABRE: &str = "HCARA";
pub const CARTUCHO_FECHA: &str = "HCARF";

/// As peças desta família, pela ordem da biblioteca.
pub const CLASSES: &[&str] = &[
    CORTE,
    RETENCAO_COM_MOLA,
    PILOTADA_ABRE,
    PILOTADA_ABRE_MOLA,
    PILOTADA_COM_DRENO,
    DUPLA,
    DUPLA_MOLA,
    PILOTADA_FECHA,
    PILOTADA_FECHA_MOLA,
    ALTERNANCIA,
    DUAS_PRESSOES,
    LIMITADORA_COM_RETENCAO,
    LIMITADORA_BALANCEADA,
    LIMITADORA_DUPLA,
    LIMITADORA_PILOTADA,
    LIMITADORA_COM_DRENO,
    LIMITADORA_REMOTA,
    ANTICHOQUE,
    CONTRABALANCO,
    CONTRABALANCO_SEM_T,
    SEQUENCIA_COM_DRENO,
    SEQUENCIA,
    PRIORIDADE,
    REDUTORA_FIXA,
    REDUTORA,
    REDUTORA_3_VIAS,
    REDUTORA_PILOTADA,
    COMANDO_MANUAL,
    MONTANTE_DETALHADO,
    MONTANTE,
    JUSANTE_DETALHADO,
    JUSANTE,
    CENTRO_ABERTO_DETALHADO,
    CENTRO_ABERTO,
    FECHAMENTO_FIXO,
    FECHAMENTO,
    ABERTURA_FIXO,
    ABERTURA,
    CARTUCHO_ABRE,
    CARTUCHO_FECHA,
];

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    let (oleo, valvula) = (SimulationDomain::Hydraulic, CanonicalKind::DirectionalValve);
    (PECAS.iter()).map(move |peca| super::estados::conceito(peca, oleo, valvula, "-V"))
}

/// As que se abrem e fecham quando se carrega nelas.
pub fn a_mao(classe: &str) -> bool {
    classe == CORTE
}

/// As que se regulam com um cursor durante a simulação: a mola, que tem a seta no desenho, ou as
/// alavancas de um comando manual.
pub fn e_regulavel(classe: &str) -> bool {
    e_dupla(classe)
        || matches!(
            classe,
            h::LIMITADORA
                | LIMITADORA_COM_RETENCAO
                | LIMITADORA_BALANCEADA
                | LIMITADORA_DUPLA
                | LIMITADORA_PILOTADA
                | LIMITADORA_COM_DRENO
                | LIMITADORA_REMOTA
                | CONTRABALANCO
                | CONTRABALANCO_SEM_T
                | SEQUENCIA
                | SEQUENCIA_COM_DRENO
                | REDUTORA
                | REDUTORA_3_VIAS
                | REDUTORA_PILOTADA
                | FECHAMENTO
                | ABERTURA
        )
}

/// As que têm duas coisas para regular: uma mola em cada ramal, ou duas alavancas.
pub fn e_dupla(classe: &str) -> bool {
    matches!(classe, ANTICHOQUE | COMANDO_MANUAL)
}

/// Como se guardam juntos os dois números que se regulam: as pressões em passos de meio bar, e as
/// inclinações, que vão para os dois lados, a partir da alavanca toda à esquerda.
pub const PASSOS_POR_MPA: f64 = 20.0;
pub const TODA_INCLINADA: f64 = 100.0;

/// As saídas de um comando manual: a esquerda e a direita de cada canal.
pub const SAIDAS_DO_COMANDO: [&str; 4] = ["X11", "X12", "X21", "X22"];

/// As vias que podem ficar sem tubo.
pub fn via_opcional(classe: &str, via: &str) -> bool {
    match classe {
        LIMITADORA_REMOTA => via == "X",
        ANTICHOQUE => matches!(via, "A2" | "B2" | "A1" | "B1"),
        COMANDO_MANUAL => via.starts_with('X'),
        PRIORIDADE => via == "LS",
        // Um piloto sem tubo é um piloto sem pressão.
        FECHAMENTO_FIXO | FECHAMENTO | ABERTURA_FIXO | ABERTURA => via == "Y",
        PILOTADA_COM_DRENO => via == "Y",
        _ => false,
    }
}

/// O desenho com a peça a `pos` do último estado (de 0 a 1), e as vias dela.
pub fn svg(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let estados = estados(classe)?;
    // Nas que mudam em partes, com todas atuadas.
    let svg = match pos >= 0.5 {
        true if por_partes(classe) => todas(estados),
        true => estados[1].to_owned(),
        false => estados[0].to_owned(),
    };
    let bornes = super::svg_editaveis::bornes(&svg, &[]);
    Some((svg, bornes))
}

/// As que têm um desenho por cada coisa que muda, e se juntam: o estado tem um bit por cada uma.
fn por_partes(classe: &str) -> bool {
    matches!(classe, DUPLA | DUPLA_MOLA | ANTICHOQUE | COMANDO_MANUAL)
}

fn todas(estados: &[&str]) -> String {
    juntos(estados[0], estados[0], &estados[1..])
}

/// O estado de uma válvula de corte: se está fechada, e se a alavanca foi montada a 90°.
pub fn estado_do_corte(fechada: bool, alavanca_trocada: bool) -> u64 {
    u64::from(fechada) + 2 * u64::from(alavanca_trocada)
}

/// O estado de um cartucho: se já saiu do repouso, e se tem o limitador de curso.
pub fn estado_do_cartucho(atuado: bool, com_limitador: bool) -> u64 {
    u64::from(atuado) + 2 * u64::from(com_limitador)
}

/// A chave do desenho do estado `n` e como o fazer. `n` é o que a simulação deixa na peça: o número
/// do estado, ou um bit por cada parte que mudou.
pub fn estado(classe: &str, n: u64) -> Option<(String, impl FnOnce() -> String)> {
    let estados = estados(classe)?;
    let partes = por_partes(classe);
    let ultimo = match classe {
        _ if partes => (1 << (estados.len() - 1)) - 1,
        CORTE | CARTUCHO_ABRE | CARTUCHO_FECHA => 3,
        _ => estados.len() as u64 - 1,
    };
    let n = n.min(ultimo);
    let corte = classe == CORTE;
    let desenho = move || match n {
        n if partes => {
            let atuadas = (1..estados.len()).filter(|k| n >> (k - 1) & 1 == 1);
            let atuadas: Vec<&str> = atuadas.map(|k| estados[k]).collect();
            juntos(estados[0], estados[0], &atuadas)
        }
        // O corpo diz a verdade, e a alavanca o contrário.
        2 | 3 if corte => {
            let corpo = n as usize - 2;
            super::estados::com_os_grupos(estados[corpo], estados[1 - corpo], "Lever")
        }
        2 if estados.len() == 3 && ultimo == 3 => com_o_grupo(estados[0], estados[2], LIMITADOR),
        3 => estados[2].to_owned(),
        _ => estados[n as usize].to_owned(),
    };
    Some((format!("{classe}_e{n}"), desenho))
}

const LIMITADOR: &str = "Stroke_Limiter";

/// O desenho com mais um grupo, tirado de `outro`. Serve com qualquer fim de linha (`\n` ou `\r\n`).
fn com_o_grupo(svg: &str, outro: &str, nome: &str) -> String {
    let junta = || {
        let i = outro.find(&format!("    <g id=\"{nome}\">"))?;
        let fim = i + outro[i..].find("</g>")?;
        let fim = fim + outro[fim..].find('\n')? + 1;
        // Entra no fim da camada dos traços, a que vem antes dos nomes das vias.
        let nomes = svg.find("<g id=\"Port_Names\">")?;
        let fecho = svg[..nomes].rfind("</g>")?;
        let linha = svg[..fecho].rfind('\n')? + 1;
        Some([&svg[..linha], &outro[i..fim], &svg[linha..]].concat())
    };
    junta().unwrap_or_else(|| svg.to_owned())
}

/// O estado de uma destas com a simulação parada, se os ajustes dela o mudam.
pub(super) fn estado_parado(item: &SchematicItem, classe: &str) -> Option<u64> {
    match classe {
        CORTE => {
            let fechada = params::number(item, params::air::OPENING) == Some(0.0);
            Some(estado_do_corte(
                fechada,
                params::has_fault(item, p::LEVER_TURNED),
            ))
        }
        CARTUCHO_ABRE | CARTUCHO_FECHA => Some(estado_do_cartucho(false, p::has_limiter(item))),
        _ => None,
    }
}

/// Canto da TAG em relação à âncora, em unidades da folha: à direita do corpo.
pub(super) fn canto_da_tag(classe: &str) -> Option<(i32, i32)> {
    Some(match classe {
        CORTE => (3, 3),
        RETENCAO_COM_MOLA => (2, 3),
        PILOTADA_ABRE | PILOTADA_ABRE_MOLA | PILOTADA_COM_DRENO | PILOTADA_FECHA
        | PILOTADA_FECHA_MOLA => (5, 3),
        DUPLA | DUPLA_MOLA => (9, 5),
        ALTERNANCIA | DUAS_PRESSOES => (8, -6),
        LIMITADORA_COM_RETENCAO | LIMITADORA_BALANCEADA => (9, 3),
        LIMITADORA_DUPLA => (10, 3),
        LIMITADORA_PILOTADA | LIMITADORA_COM_DRENO | LIMITADORA_REMOTA => (11, 3),
        ANTICHOQUE => (27, 3),
        CONTRABALANCO | CONTRABALANCO_SEM_T | REDUTORA_PILOTADA => (12, 3),
        SEQUENCIA_COM_DRENO => (8, 3),
        MONTANTE_DETALHADO | JUSANTE_DETALHADO | CENTRO_ABERTO_DETALHADO => (13, 3),
        SEQUENCIA | REDUTORA_FIXA | REDUTORA => (6, 3),
        MONTANTE | JUSANTE | CENTRO_ABERTO => (6, 1),
        PRIORIDADE => (16, 3),
        REDUTORA_3_VIAS => (8, 3),
        COMANDO_MANUAL => (40, 3),
        FECHAMENTO_FIXO | FECHAMENTO | ABERTURA_FIXO | ABERTURA => (6, -3),
        CARTUCHO_ABRE | CARTUCHO_FECHA => (5, 3),
        _ => return None,
    })
}

#[cfg(test)]
mod tests;
