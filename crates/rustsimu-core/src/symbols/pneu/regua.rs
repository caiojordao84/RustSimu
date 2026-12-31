//! A régua de distâncias: as marcas dos sensores ao longo do curso de um cilindro.
//!
//! Uma régua é de um cilindro quando tem a TAG dele. A escala fica por cima do caminho do êmbolo, ou
//! à frente, por cima do caminho da ponta da haste, e tem sempre o comprimento que o desenho do
//! cilindro dá ao curso.

mod desenho;

pub use desenho::desenho_da_folha;
pub(crate) use desenho::{a_mexer, svg_da_chave};

use super::cilindro::{self, VARIAS_POSICOES};
use super::{giratorios, musculos, TerminalSimbolo};
use crate::model::{transform_offset, SchematicItem};
use crate::symbols::params::{self, air, ruler};

pub const REGUA: &str = "R_SCHALT";

/// A grelha da folha.
const PASSO: i32 = 3;

/// Um sensor na régua, e o troço do curso em que atua (mm).
#[derive(Debug, Clone, PartialEq)]
pub struct Marca {
    pub nome: String,
    pub de_mm: f64,
    pub ate_mm: f64,
}

/// Quanto o êmbolo pode estar fora de uma marca e contar como lá, em milésimos do curso. É o que dá
/// largura a uma marca num só ponto.
const FOLGA_PM: f64 = 5.0;

impl Marca {
    pub fn em(nome: &str, mm: f64) -> Self {
        Self {
            nome: nome.into(),
            de_mm: mm,
            ate_mm: mm,
        }
    }

    /// O troço em que atua, em milésimos do curso.
    pub fn zona_pm(&self, curso_mm: f64) -> [u16; 2] {
        let pm = |mm: f64, folga: f64| (mm / curso_mm * 1000.0 + folga).round();
        let dentro = |pm: f64| pm.clamp(0.0, 1000.0) as u16;
        [
            // Uma marca para lá do fim do curso fica no fim.
            dentro(pm(self.de_mm.min(curso_mm), -FOLGA_PM)),
            dentro(pm(self.ate_mm.min(curso_mm), FOLGA_PM)),
        ]
    }
}

pub fn e_regua(item: &SchematicItem) -> bool {
    item.symbol_id_or_slug() == Some(REGUA)
}

/// O curso que a régua mede (mm).
pub fn curso_mm(regua: &SchematicItem) -> f64 {
    let curso = params::number(regua, air::STROKE).unwrap_or(200.0);
    curso.max(1.0)
}

/// As marcas com nome, e o número da linha em que cada uma está escrita.
pub fn linhas(regua: &SchematicItem) -> Vec<(usize, Marca)> {
    let numero = |chave| params::number(regua, chave).unwrap_or_default();
    (0..ruler::NAME.len())
        .filter_map(|k| {
            let nome = regua.params.get(ruler::NAME[k])?.trim().to_string();
            let de_mm = numero(ruler::START[k]);
            // Quem escreve só o início quer um ponto.
            let ate_mm = numero(ruler::END[k]).max(de_mm);
            let marca = Marca {
                nome,
                de_mm,
                ate_mm,
            };
            (!marca.nome.is_empty()).then_some((k, marca))
        })
        .collect()
}

pub fn marcas(regua: &SchematicItem) -> Vec<Marca> {
    linhas(regua).into_iter().map(|(_, m)| m).collect()
}

/// Escreve as marcas na régua, no lugar das que lá estavam. As que não cabem ficam de fora.
pub fn poe_marcas(regua: &mut SchematicItem, marcas: &[Marca]) {
    for k in 0..ruler::NAME.len() {
        let marca = marcas.get(k);
        let mm = |de: fn(&Marca) -> f64| marca.map_or(String::new(), |m| de(m).to_string());
        params::set(regua, ruler::NAME[k], marca.map_or("", |m| m.nome.as_str()));
        params::set(regua, ruler::START[k], &mm(|m| m.de_mm));
        // Num ponto só se escreve o início: mudá-lo leva o ponto, e não faz um troço.
        let troco = marca.is_some_and(|m| m.ate_mm > m.de_mm);
        let fim = if troco {
            mm(|m| m.ate_mm)
        } else {
            String::new()
        };
        params::set(regua, ruler::END[k], &fim);
    }
}

/// Se uma régua pode ser desta classe: tem um êmbolo que anda a direito.
pub fn e_de(classe: &str) -> bool {
    cilindro::tem_curso(classe) && !giratorios::e_rotativo(classe) && !musculos::e_musculo(classe)
}

/// A TAG como se compara: sem o hífen e em maiúsculas.
fn tag(item: &SchematicItem) -> String {
    item.tag.trim().trim_start_matches('-').to_uppercase()
}

/// O cilindro da folha a que a régua pertence: o que tem a TAG dela e, se houver mais de um, aquele
/// em que está encaixada.
pub fn cilindro_de<'a>(
    items: &'a [SchematicItem],
    regua: &SchematicItem,
) -> Option<&'a SchematicItem> {
    let dela = tag(regua);
    let serve = |i: &&SchematicItem| {
        i.symbol_id_or_slug().is_some_and(e_de) && !dela.is_empty() && tag(i) == dela
    };
    let encaixada = |c: &&SchematicItem| {
        (LUGARES.iter()).any(|lugar| ancora(c, lugar) == Some((regua.x1, regua.y1)))
    };
    let mut com_a_tag = items.iter().filter(serve);
    let primeiro = com_a_tag.next()?;
    match com_a_tag.next() {
        None => Some(primeiro),
        Some(_) => items
            .iter()
            .filter(serve)
            .find(encaixada)
            .or(Some(primeiro)),
    }
}

/// As réguas da folha que pertencem a este cilindro.
pub fn reguas_de<'a>(
    items: &'a [SchematicItem],
    cilindro: &'a SchematicItem,
) -> impl Iterator<Item = &'a SchematicItem> {
    items
        .iter()
        .filter(|i| e_regua(i))
        .filter(|r| cilindro_de(items, r).is_some_and(|c| c.id == cilindro.id))
}

/// Os lugares da régua num cilindro.
pub const LUGARES: [&str; 2] = [ruler::BODY, ruler::FRONT];

/// Onde fica a âncora da régua na folha, com o cilindro como está. `None` se este não tem esse
/// lugar: um sem haste não tem frente, e num de várias posições os dois êmbolos andam pelo corpo.
pub fn ancora(item: &SchematicItem, lugar: &str) -> Option<(i32, i32)> {
    let classe = item.symbol_id_or_slug().filter(|c| e_de(c))?;
    let sem_haste = cilindro::Construcao::da_peca(item, classe).is_some_and(|c| {
        matches!(
            c.haste,
            cilindro::Haste::Magnetica | cilindro::Haste::Mecanica
        )
    }) || super::atuadores_oleo::e_simulador(classe);
    let x = match (classe, lugar) {
        (VARIAS_POSICOES, ruler::BODY) => return None,
        (VARIAS_POSICOES, _) => 27,
        (_, ruler::FRONT) if sem_haste => return None,
        // A âncora deste é a via do lado da haste.
        (cilindro::AVANCO_POR_MOLA, ruler::BODY) => -15,
        (cilindro::AVANCO_POR_MOLA, _) => 0,
        (_, ruler::BODY) => 0,
        _ => 15,
    };
    // Por cima da TAG, que está logo a seguir ao corpo.
    let direito = SchematicItem {
        orientation: 0,
        ..item.clone()
    };
    let (_, tag) = super::symbols::posicao_rotulo(&direito);
    let na_grelha = (tag - 2).div_euclid(PASSO) * PASSO;
    let (dx, dy) = transform_offset(x, na_grelha, item.orientation);
    Some((item.x1 + dx, item.y1 + dy))
}

/// O que a régua mostra na simulação, num só número: as marcas ligadas e a posição do cilindro.
pub(crate) fn junta(ligadas: u64, pos_pm: u64) -> u64 {
    ligadas * POSICOES + pos_pm.min(1000)
}

/// O inverso de [`junta`].
fn separa(estado: u64) -> (u64, u64) {
    (estado / POSICOES, estado % POSICOES)
}

const POSICOES: u64 = 10_000;

/// O desenho da biblioteca, com três sensores de exemplo.
pub(super) fn svg(classe: &str) -> Option<(String, Vec<TerminalSimbolo>)> {
    let exemplo = [
        Marca::em("1S1", 0.0),
        Marca {
            nome: "1S2".into(),
            de_mm: 80.0,
            ate_mm: 120.0,
        },
        Marca::em("1S3", 200.0),
    ];
    (classe == REGUA).then(|| (desenho::svg(200.0, &exemplo, None), Vec::new()))
}

#[cfg(test)]
mod tests;
