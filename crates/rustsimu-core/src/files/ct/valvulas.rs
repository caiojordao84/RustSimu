//! As válvulas direcionais do FluidSIM, com os acionamentos que o ficheiro lhes dá.
//!
//! Cada `WV_n` traz a configuração inteira nas propriedades: as casas em `VALUECLASS`, a de
//! repouso em `POS_RESET`, e de cada lado as molas e os acionamentos. É o modelo da nossa válvula
//! configurável, e é nela que se traduz.

use ct_parser::Objeto;

use crate::symbols::pneu::valvula::{
    ConfigValvula, Eletro, Lado, LadoId, Ligacao, Manual, Mecanico, Meio, VIAS,
};

/// Quantas vias tem uma válvula que traz a configuração nas propriedades: as `WV_n` e a `PVWM_DXF`,
/// que é uma `WV_3` com outro desenho. `None` nas outras peças.
pub fn vias_do_tipo(tipo: &str) -> Option<u8> {
    match tipo {
        "PVWM_DXF" => Some(3),
        _ => tipo.strip_prefix("WV_")?.parse().ok(),
    }
}

/// A nossa válvula com a configuração de um `WV_n`; `None` se o ficheiro não a disser toda.
pub(super) fn configuracao(obj: &Objeto) -> Option<ConfigValvula> {
    let vias = vias_do_tipo(&obj.tipo)?;
    let codigos = casas_do_ficheiro(obj.prop("VALUECLASS")?);
    let casas: Vec<Vec<Ligacao>> = codigos
        .iter()
        .map(|c| casa(vias, c.trim_end_matches("-R")))
        .collect::<Option<_>>()?;
    let repouso = primeiro_numero(obj.prop("POS_RESET")?)?;
    let config = ConfigValvula {
        meio: Meio::Ar,
        vias,
        casas,
        inicial: repouso.checked_sub(1)?,
        reversivel: codigos.iter().any(|c| c.ends_with("-R")),
        esquerdo: lado(obj, LadoId::Esquerdo),
        direito: lado(obj, LadoId::Direito),
        dominante: None,
        caudal_lpm: 360,
        descricao: None,
    };
    (VIAS.contains(&vias) && config.valida()).then_some(config)
}

/// Nome da nossa via em cada porta do ficheiro: primeiro as de cima, da esquerda para a direita,
/// depois as de baixo, e por fim a pilotagem da esquerda e a da direita.
pub(super) fn via_da_porta(
    tipo: &str,
    config: Option<&ConfigValvula>,
    porta: u32,
) -> Option<String> {
    let principais: &[&str] = match vias_do_tipo(tipo)? {
        2 => &["2", "1"],
        3 => &["2", "1", "3"],
        4 => &["4", "2", "1", "3"],
        5 => &["4", "2", "5", "1", "3"],
        _ => return None,
    };
    let k = (porta as usize).checked_sub(1)?;
    if let Some(via) = principais.get(k) {
        return Some((*via).to_string());
    }
    let config = config?;
    match k - principais.len() {
        0 if config.esquerdo.piloto() => Some(config.via_piloto(LadoId::Esquerdo)),
        1 if config.direito.piloto() => Some(config.via_piloto(LadoId::Direito)),
        _ => None,
    }
}

/// `(1\tC5CPB) (2\tC5PCB)` → `["C5CPB", "C5PCB"]`.
fn casas_do_ficheiro(texto: &str) -> Vec<&str> {
    texto
        .split('(')
        .filter_map(|p| p.split(')').next()?.split_whitespace().nth(1))
        .collect()
}

fn primeiro_numero(texto: &str) -> Option<usize> {
    let texto = texto.trim_start_matches(|c: char| !c.is_ascii_digit());
    let fim = texto.find(|c: char| !c.is_ascii_digit());
    texto[..fim.unwrap_or(texto.len())].parse().ok()
}

/// As ligações de uma casa. O FluidSIM dá-lhes o nome pelo que liga a pressão e o que descarrega.
fn casa(vias: u8, codigo: &str) -> Option<Vec<Ligacao>> {
    Some(match (vias, codigo) {
        (2, "C2B") | (3, "C3B") | (4, "C4B") | (5, "C5B") => Vec::new(),
        (2, "C2O") | (3, "C3P") => vec![(1, 2)],
        (3, "C3C") => vec![(2, 3)],
        (4, "C4P") | (5, "C5CPB") => vec![(1, 4), (2, 3)],
        (4, "C4C") => vec![(1, 2), (4, 3)],
        (5, "C5PCB") => vec![(1, 2), (4, 5)],
        _ => return None,
    })
}

fn lado(obj: &Objeto, l: LadoId) -> Lado {
    let l = if l == LadoId::Esquerdo { "L" } else { "R" };
    let sim = |nome: String| {
        let valor = obj.prop(&nome).unwrap_or_default().trim();
        matches!(valor, "T" | "TRUE")
    };
    // `AL_MA1`: o prefixo diz o lado e o resto o acionamento; `ALN` é nenhum.
    let acionamento = |familia: &str| {
        let valor = obj.prop(&format!("ACTUATION_{l}_{familia}"));
        valor.and_then(|v| v.trim().split_once('_')).map(|v| v.1)
    };
    Lado {
        mola: sim(format!("SPRING_{l}")),
        pilotada: sim(format!("PILOT_{l}")),
        pilotada_externa: false,
        mola_pneumatica: sim(format!("PNEU_SPRING_{l}")),
        mola_pneumatica_externa: false,
        // Pela ordem da ISO 1219: geral, botão, alavanca, pedal. O `F` é com retenção.
        manual: acionamento("MA").map(|a| match a {
            _ if a.ends_with('F') => Manual::AlavancaRetencao,
            "MA2" => Manual::Botao,
            "MA3" => Manual::Alavanca,
            "MA4" => Manual::Pedal,
            _ => Manual::Geral,
        }),
        mecanico: acionamento("ME").map(|a| match a {
            "ME1" => Mecanico::Apalpador,
            "ME3" | "ME3B" => Mecanico::RoleteEscamoteavel,
            "ME4" | "ME5" => Mecanico::Iman,
            _ => Mecanico::Rolete,
        }),
        eletro: acionamento("EL_PN").and_then(|a| match a {
            "PE1" => Some(Eletro::Solenoide),
            "PE2" => Some(Eletro::Piloto),
            _ => None,
        }),
    }
}

#[cfg(test)]
mod tests;
