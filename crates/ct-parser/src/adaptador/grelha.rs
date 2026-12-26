//! A grelha em que o FluidSIM pousa as peças e os tubos.
//!
//! Tudo o que se liga está em múltiplos de 6144 unidades do ficheiro: uma válvula 5/2 tem as vias
//! a 2 passos umas das outras, um contacto tem 5 de altura. Um passo passa a meio módulo nosso,
//! que é a nossa subgrelha, e assim nada se arredonda: dois tubos que passam perto não se juntam.

use crate::esquema::GRADE_PX;
use crate::{eh_conexao, Objeto, Pagina};
use std::collections::BTreeMap;

/// Passo da grelha do FluidSIM, nas unidades do ficheiro.
const PASSO_UN: i64 = 6144;
/// O mesmo passo na folha, em px.
pub const PASSO_PX: i32 = GRADE_PX / 2;

/// Onde começa a grelha de uma página: o ficheiro não a põe sempre no zero.
pub(super) struct Grelha {
    x: i64,
    y: i64,
}

impl Grelha {
    pub(super) fn de(pagina: &Pagina) -> Self {
        let portas: Vec<(i64, i64)> = pagina
            .objetos
            .values()
            .filter(|o| eh_conexao(&o.tipo))
            .map(centro)
            .collect();
        Self {
            x: resto_mais_comum(portas.iter().map(|p| p.0)),
            y: resto_mais_comum(portas.iter().map(|p| p.1)),
        }
    }

    /// Um ponto do ficheiro na folha, em px.
    pub(super) fn px(&self, x: f64, y: f64) -> (i32, i32) {
        let eixo =
            |v: f64, origem: i64| ((v - origem as f64) / PASSO_UN as f64).round() as i32 * PASSO_PX;
        (eixo(x, self.x), eixo(y, self.y))
    }

    /// O centro de um objeto na folha, em px.
    pub(super) fn centro(&self, obj: &Objeto) -> (i32, i32) {
        let (x, y) = centro(obj);
        self.px(x as f64, y as f64)
    }
}

fn centro(obj: &Objeto) -> (i64, i64) {
    let [x0, y0, x1, y1] = obj.bbox;
    ((x0 + x1).div_euclid(2), (y0 + y1).div_euclid(2))
}

fn resto_mais_comum(posicoes: impl Iterator<Item = i64>) -> i64 {
    let mut restos: BTreeMap<i64, usize> = BTreeMap::new();
    for p in posicoes {
        *restos.entry(p.rem_euclid(PASSO_UN)).or_default() += 1;
    }
    restos
        .into_iter()
        .max_by_key(|&(resto, vezes)| (vezes, -resto))
        .map_or(0, |(resto, _)| resto)
}

#[cfg(test)]
mod tests;
