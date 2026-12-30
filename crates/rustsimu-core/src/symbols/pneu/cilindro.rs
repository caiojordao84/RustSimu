//! Cilindros de ar e de óleo: as peças, a posição do êmbolo e o ar nas câmaras.
//!
//! `pos ∈ [0, 1]` leva o êmbolo de recolhido a avançado.

mod construcao;
mod desenho;
mod oleo;

pub use construcao::{
    desenho, desenhos_do_configuravel, Acao, Amortecimento, Construcao, Haste, CONFIGURAVEL,
    CONFIGURAVEL_DE_OLEO,
};
pub(super) use desenho::{cilindro_do_musculo, porta};

use fluidos::contrato::NoFluido;
use fluidos::motor::Dispositivo;
use fluidos::oleo::PecaOleo;

use super::estados::{conceito, Peca};
use super::hidraulica as h;
use crate::model::network::LeituraTubo;
use crate::model::{SchematicItem, SimState};
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::pneu::pressao::{pintura, Pintura};
use crate::symbols::pneu::symbols::TerminalSimbolo;

/// Retorno por mola, só com a câmara de avanço.
pub const SIMPLES: &str = "PAL1";
/// Avanço por mola, só com a câmara do lado da haste.
pub const AVANCO_POR_MOLA: &str = "PALM";
/// Ar dos dois lados.
pub const DUPLO: &str = "PAL2";
pub const HASTE_PASSANTE: &str = "PAL2P";
pub const HASTES_GEMEAS: &str = "PALG";
pub const HASTES_GEMEAS_PASSANTES: &str = "PALGP";
/// Um êmbolo solto que leva o da haste até meio.
pub const VARIAS_POSICOES: &str = "PALMP";
pub const SEM_HASTE_MAGNETICO: &str = "PALSM";
pub const SEM_HASTE: &str = "PALS";
pub const SEM_HASTE_AMORTECIDO: &str = "PALSA";
/// Os de óleo com o desenho dos de ar. Os dois mais antigos estão em [`super::hidraulica`].
pub const AMORTECIDO_DE_OLEO: &str = "HCILA";
pub const PASSANTE_DE_OLEO: &str = "HCILP";

/// Os cilindros de ar, pela ordem da biblioteca.
pub const CLASSES: &[&str] = &[
    CONFIGURAVEL,
    SIMPLES,
    AVANCO_POR_MOLA,
    DUPLO,
    HASTE_PASSANTE,
    HASTES_GEMEAS,
    HASTES_GEMEAS_PASSANTES,
    VARIAS_POSICOES,
    SEM_HASTE_MAGNETICO,
    SEM_HASTE,
    SEM_HASTE_AMORTECIDO,
];

/// Os de óleo desta família.
pub const CLASSES_DE_OLEO: &[&str] = &[CONFIGURAVEL_DE_OLEO, AMORTECIDO_DE_OLEO, PASSANTE_DE_OLEO];

const DUAS: &[&str] = &["1", "2"];
const DE_OLEO: &[&str] = &["A", "B"];

/// As que não vêm do catálogo do FluidSIM.
const PECAS: &[Peca] = &[
    (
        CONFIGURAVEL,
        "pneu.cylinder.configurable",
        DUAS,
        ["Cilindro configurável", "Configurable cylinder"],
    ),
    (
        AVANCO_POR_MOLA,
        "pneu.cylinder.single.spring_extend",
        &["2"],
        [
            "Cilindro simples ação, avanço por mola",
            "Single-acting cylinder, spring extend",
        ],
    ),
    (
        HASTE_PASSANTE,
        "pneu.cylinder.double.through_rod",
        DUAS,
        [
            "Cilindro dupla ação, haste passante",
            "Double-acting cylinder, through rod",
        ],
    ),
    (
        HASTES_GEMEAS,
        "pneu.cylinder.double.twin_rod",
        DUAS,
        ["Cilindro de hastes gêmeas", "Twin-rod cylinder"],
    ),
    (
        HASTES_GEMEAS_PASSANTES,
        "pneu.cylinder.double.twin_through_rod",
        DUAS,
        [
            "Cilindro de hastes gêmeas passantes",
            "Twin through-rod cylinder",
        ],
    ),
    (
        VARIAS_POSICOES,
        "pneu.cylinder.multi_position",
        &["1", "2", "3"],
        ["Cilindro de várias posições", "Multi-position cylinder"],
    ),
    (
        SEM_HASTE_MAGNETICO,
        "pneu.cylinder.rodless.magnetic",
        DUAS,
        [
            "Cilindro sem haste, acoplamento magnético",
            "Rodless cylinder, magnetic coupling",
        ],
    ),
    (
        SEM_HASTE,
        "pneu.cylinder.rodless",
        DUAS,
        [
            "Cilindro sem haste, acoplamento mecânico",
            "Rodless cylinder, mechanical coupling",
        ],
    ),
    (
        SEM_HASTE_AMORTECIDO,
        "pneu.cylinder.rodless.cushioned",
        DUAS,
        [
            "Cilindro sem haste, com amortecimento",
            "Rodless cylinder, cushioned",
        ],
    ),
];

const PECAS_DE_OLEO: &[Peca] = &[
    (
        CONFIGURAVEL_DE_OLEO,
        "hyd.cylinder.configurable",
        DE_OLEO,
        [
            "Cilindro de óleo configurável",
            "Configurable hydraulic cylinder",
        ],
    ),
    (
        AMORTECIDO_DE_OLEO,
        "hyd.cylinder.double.cushioned",
        DE_OLEO,
        [
            "Cilindro de óleo de dupla ação, com amortecimento",
            "Double-acting hydraulic cylinder, cushioned",
        ],
    ),
    (
        PASSANTE_DE_OLEO,
        "hyd.cylinder.double.through_rod",
        DE_OLEO,
        [
            "Cilindro de óleo de haste passante, com amortecimento",
            "Double-acting hydraulic cylinder, through rod, cushioned",
        ],
    ),
];

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    let kind = CanonicalKind::PneumaticCylinder;
    let ar = PECAS.iter().map(|p| (p, SimulationDomain::Pneumatic));
    let oleo = PECAS_DE_OLEO
        .iter()
        .map(|p| (p, SimulationDomain::Hydraulic));
    ar.chain(oleo)
        .map(move |(peca, meio)| conceito(peca, meio, kind, "-A"))
}

/// Se a peça é de óleo: as classes delas começam todas por `H`.
pub fn de_oleo(classe: &str) -> bool {
    classe.starts_with('H')
}

/// Se é um cilindro com o desenho dos de ar, também pelo nome de um dos do configurável.
pub fn e_cilindro(classe: &str) -> bool {
    classe == VARIAS_POSICOES || Construcao::da_classe(classe).is_some()
}

/// Se é um atuador com um curso: um cilindro, um rotativo, um músculo ou um simulador de carga.
pub fn tem_curso(classe: &str) -> bool {
    e_cilindro(classe)
        || super::giratorios::e_rotativo(classe)
        || super::musculos::e_musculo(classe)
        || super::atuadores_oleo::e_simulador(classe)
        || matches!(classe, h::CILINDRO_DUPLO | h::CILINDRO_SIMPLES)
}

/// Onde está o êmbolo quando a simulação começa, em milésimos do curso.
pub fn inicio_pm(item: &SchematicItem) -> u16 {
    use crate::symbols::params::{actuators, air, number};
    let parte = |posicao, curso| match (number(item, posicao), number(item, curso)) {
        (Some(posicao), Some(curso)) => {
            (posicao / curso * 1000.0).round().clamp(0.0, 1000.0) as u16
        }
        _ => 0,
    };
    let classe = item.symbol_id_or_slug().unwrap_or_default();
    if super::giratorios::e_rotativo(classe) {
        return parte(actuators::START_ANGLE, actuators::MAX_ANGLE);
    }
    if super::musculos::e_musculo(classe) {
        return super::musculos::inicio_pm(item, classe);
    }
    let ajustado = parte(air::PISTON_POSITION, air::STROKE);
    let construcao = Construcao::da_peca(item, classe);
    if construcao.is_some_and(|c| c.acao == Acao::AvancoPorMola) {
        // A posição conta-se do repouso, que é avançado.
        return 1000 - ajustado;
    }
    match ajustado {
        // Os projetos antigos só dizem se começa avançado.
        0 if item.symbol_state == Some('1') => 1000,
        inicio => inicio,
    }
}

/// Canto da TAG em relação à âncora, por cima do corpo.
pub fn canto_da_tag(item: &SchematicItem, classe: &str) -> (i32, i32) {
    let y = match Construcao::da_peca(item, classe).map(|c| c.haste) {
        Some(Haste::Magnetica) => -17,
        Some(Haste::Mecanica) => -16,
        _ => -14,
    };
    // A âncora do que só avança por mola é a via 2.
    let x = if classe == AVANCO_POR_MOLA { -17 } else { -2 };
    (x, y)
}

/// Posição desenhada (`0` a `1`), em passos de 1 % do curso para o cache de desenhos.
pub fn posicao_desenhada(pos_permille: u64) -> u64 {
    pos_permille.min(1000) / 10 * 10
}

/// SVG e bornes de um cilindro de ar ou de óleo; `None` para as outras classes.
pub fn svg_cilindro(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let pos = pos.clamp(0.0, 1.0);
    if classe == VARIAS_POSICOES {
        return Some(desenho::svg_posicoes(pos));
    }
    match Construcao::da_classe(classe) {
        Some(construcao) => Some(desenho::svg(classe, construcao, pos)),
        None => oleo::svg(classe, pos),
    }
}

/// O corpo dos dois cilindros de óleo mais antigos.
const SEM_ESCOLHAS: Construcao = Construcao {
    acao: Acao::Dupla,
    haste: Haste::Uma,
    amortecimento: Amortecimento::Nenhum,
};

/// Zona de uma câmara com ar ou óleo, para pintar por baixo do desenho.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZonaCamara {
    /// `x, y, largura, altura` em unidades de folha, relativas à âncora e sem orientação.
    pub area: [f32; 4],
    /// Cor RGB da pressão, a mesma dos tubos.
    pub cor: [f32; 3],
}

/// Opacidade com que se pintam as câmaras, para o desenho continuar legível.
pub const OPACIDADE_CAMARA: f32 = 0.45;

/// Câmaras do cilindro com a cor da sua pressão no último passo. Sem pressão não há nada a pintar.
pub fn camaras(item: &SchematicItem, sim: &SimState) -> Vec<ZonaCamara> {
    use super::atuadores_oleo::{curso_do_estado, e_simulador};
    let Some(classe) = item.symbol_id_or_slug() else {
        return Vec::new();
    };
    let curso = curso_do_estado(sim.get(item.id).timer_elapsed_ms);
    let pos = posicao_desenhada(curso) as f64 / 1000.0;
    let zonas = match (classe, Construcao::da_peca(item, classe)) {
        (_, Some(construcao)) => desenho::zonas(classe, construcao, pos),
        (VARIAS_POSICOES, _) => desenho::zonas_das_posicoes(pos),
        (h::CILINDRO_DUPLO | h::CILINDRO_SIMPLES, _) => desenho::zonas(classe, SEM_ESCOLHAS, pos),
        (c, _) if e_simulador(c) => {
            desenho::zonas_do_simulador(super::atuadores_oleo::acima(c), pos)
        }
        _ => return Vec::new(),
    };
    let ar = cylinder_chambers(item, sim);
    (zonas.into_iter())
        .filter_map(|(via, area)| {
            let leitura = (*ar.get(via)?)?;
            let Pintura::Cor(cor, _) = pintura(leitura) else {
                return None;
            };
            Some(ZonaCamara {
                area: area.map(|v| (v / 8.0) as f32),
                cor,
            })
        })
        .collect()
}

/// O ar ou o óleo em cada câmara de um cilindro no último passo, pela ordem das vias. Falta a que não tem via.
pub fn cylinder_chambers(item: &SchematicItem, sim: &SimState) -> Vec<Option<LeituraTubo>> {
    let motor = &sim.fluids;
    let wanted = item.id as u32;
    let reading = |n: u32| LeituraTubo {
        oleo: motor.peca_oleo(wanted).is_some(),
        estado: motor.no(n),
        kpa: motor.pressao_kpa(n),
        vacuo: motor.no(n) != NoFluido::Suprimento && motor.nos_vacuo.contains(&n),
        misturado: motor.nos_misturados.contains(&n),
    };
    let vias = motor.dispositivos.iter().find_map(|d| match d {
        Dispositivo::Atuador { id, vias, .. } if *id == wanted => Some(vias),
        _ => None,
    });
    let vias = vias.or_else(|| {
        motor.pecas_oleo(wanted).find_map(|p| match p {
            PecaOleo::Atuador { vias, .. } => Some(vias),
            _ => None,
        })
    });
    (vias.into_iter().flatten())
        .map(|via| via.map(reading))
        .collect()
}

#[cfg(test)]
mod tests;
