//! Como é feito cada cilindro: o que o move, a haste e o amortecimento.
//!
//! O configurável (`PALC`, e `HCILC` no óleo) desenha-se conforme os ajustes da peça: cada combinação é um desenho com
//! o seu nome, de `PALC` (o de origem) a `PALC-321`.

use std::borrow::Cow;

use crate::model::SchematicItem;
use crate::symbols::params::{actuators as p, choice};

pub const CONFIGURAVEL: &str = "PALC";
pub const CONFIGURAVEL_DE_OLEO: &str = "HCILC";
const CONFIGURAVEIS: [&str; 2] = [CONFIGURAVEL, CONFIGURAVEL_DE_OLEO];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Acao {
    /// Ar dos dois lados.
    Dupla,
    /// Ar em 1, e uma mola que o recolhe.
    RecuoPorMola,
    /// Ar em 2, e uma mola que o avança.
    AvancoPorMola,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Haste {
    Uma,
    Passante,
    Gemeas,
    GemeasPassantes,
    /// Um carro por fora, preso por ímanes ou por uma ranhura no corpo.
    Magnetica,
    Mecanica,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Amortecimento {
    Nenhum,
    Fixo,
    Regulavel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Construcao {
    pub acao: Acao,
    pub haste: Haste,
    pub amortecimento: Amortecimento,
}

const ACOES: [Acao; 3] = [Acao::Dupla, Acao::RecuoPorMola, Acao::AvancoPorMola];
const HASTES: [Haste; 6] = [
    Haste::Uma,
    Haste::Passante,
    Haste::Gemeas,
    Haste::GemeasPassantes,
    Haste::Magnetica,
    Haste::Mecanica,
];
const AMORTECIMENTOS: [Amortecimento; 3] = [
    Amortecimento::Regulavel,
    Amortecimento::Fixo,
    Amortecimento::Nenhum,
];

impl Haste {
    pub fn passante(self) -> bool {
        matches!(self, Self::Passante | Self::GemeasPassantes)
    }

    pub fn gemeas(self) -> bool {
        matches!(self, Self::Gemeas | Self::GemeasPassantes)
    }

    /// Se é um carro por fora do corpo.
    pub fn carro(self) -> bool {
        matches!(self, Self::Magnetica | Self::Mecanica)
    }
}

impl Construcao {
    /// A de uma classe da biblioteca, ou de um dos desenhos do configurável.
    pub fn da_classe(classe: &str) -> Option<Self> {
        use Amortecimento::{Nenhum, Regulavel};
        let dupla = |haste, amortecimento| Self {
            acao: Acao::Dupla,
            haste,
            amortecimento,
        };
        Some(match classe {
            super::SIMPLES => Self {
                acao: Acao::RecuoPorMola,
                haste: Haste::Uma,
                amortecimento: Nenhum,
            },
            super::AVANCO_POR_MOLA => Self {
                acao: Acao::AvancoPorMola,
                haste: Haste::Uma,
                amortecimento: Regulavel,
            },
            super::DUPLO | CONFIGURAVEL | CONFIGURAVEL_DE_OLEO | super::AMORTECIDO_DE_OLEO => {
                dupla(Haste::Uma, Regulavel)
            }
            super::HASTE_PASSANTE | super::PASSANTE_DE_OLEO => dupla(Haste::Passante, Regulavel),
            super::HASTES_GEMEAS => dupla(Haste::Gemeas, Nenhum),
            super::HASTES_GEMEAS_PASSANTES => dupla(Haste::GemeasPassantes, Nenhum),
            super::SEM_HASTE_MAGNETICO => dupla(Haste::Magnetica, Nenhum),
            super::SEM_HASTE => dupla(Haste::Mecanica, Nenhum),
            super::SEM_HASTE_AMORTECIDO => dupla(Haste::Mecanica, Regulavel),
            _ => {
                let digitos = CONFIGURAVEIS.iter().find_map(|c| classe.strip_prefix(c))?;
                let digitos = digitos.strip_prefix('-')?;
                let [a, h, c] = <[u8; 3]>::try_from(digitos.as_bytes()).ok()?;
                let em = |b: u8| usize::from(b.wrapping_sub(b'0'));
                Self {
                    acao: *ACOES.get(em(a))?,
                    haste: *HASTES.get(em(h))?,
                    amortecimento: *AMORTECIMENTOS.get(em(c))?,
                }
            }
        })
    }

    /// A de um cilindro da folha.
    pub fn da_peca(item: &SchematicItem, classe: &str) -> Option<Self> {
        Self::da_classe(&desenho(item, classe))
    }
}

impl Construcao {
    /// Os ajustes do configurável que dão esta construção.
    pub fn escolhas(self) -> [(&'static str, &'static str); 3] {
        let da = |opcoes: &[(&'static str, _)], n: Option<usize>| opcoes[n.unwrap_or(0)].0;
        let acao = ACOES.iter().position(|a| *a == self.acao);
        let haste = HASTES.iter().position(|h| *h == self.haste);
        let amortecimento = AMORTECIMENTOS.iter().position(|a| *a == self.amortecimento);
        [
            (p::ACTION, da(p::ACTIONS, acao)),
            (p::ROD, da(p::RODS, haste)),
            (p::CUSHION, da(p::CUSHIONS, amortecimento)),
        ]
    }
}

/// O desenho que os ajustes de um cilindro configurável pedem; nas outras peças, a própria classe.
pub fn desenho<'a>(item: &SchematicItem, classe: &'a str) -> Cow<'a, str> {
    if !CONFIGURAVEIS.contains(&classe) {
        return Cow::Borrowed(classe);
    }
    let escolha = |chave, opcoes: &[(&str, &str)]| {
        let agora = choice(item, chave);
        opcoes
            .iter()
            .position(|(o, _)| Some(*o) == agora)
            .unwrap_or(0)
    };
    let [a, h, c] = [
        escolha(p::ACTION, p::ACTIONS),
        escolha(p::ROD, p::RODS),
        escolha(p::CUSHION, p::CUSHIONS),
    ];
    match [a, h, c] {
        [0, 0, 0] => Cow::Borrowed(classe),
        _ => Cow::Owned(format!("{classe}-{a}{h}{c}")),
    }
}

/// Todos os desenhos dos configuráveis.
pub fn desenhos_do_configuravel() -> impl Iterator<Item = String> {
    CONFIGURAVEIS.into_iter().flat_map(desenhos_de)
}

fn desenhos_de(classe: &'static str) -> impl Iterator<Item = String> {
    (0..ACOES.len()).flat_map(move |a| {
        (0..HASTES.len()).flat_map(move |h| {
            (0..AMORTECIMENTOS.len()).map(move |c| match [a, h, c] {
                [0, 0, 0] => classe.to_string(),
                _ => format!("{classe}-{a}{h}{c}"),
            })
        })
    })
}
