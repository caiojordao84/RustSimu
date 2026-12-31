//! As réguas de distâncias (`R_SCHALT`) e o cilindro a que cada uma pertence.
//!
//! No FluidSIM os sensores de um cilindro escrevem-se numa régua por cima do corpo ou à frente da
//! haste: `label0=1S1` em `pos0=0` é o que está atuado com a haste recolhida. Um que atua entre
//! dois sítios traz os dois em `pos_l_0` e `pos_r_0`.

use ct_parser::{Objeto, Pagina};

use crate::model::SchematicItem;
use crate::project::rulers;
use crate::symbols::params::ruler::{BODY, FRONT, NAME};
use crate::symbols::pneu::regua::{self, Marca};

/// Uma régua do ficheiro: os números são os dos objetos, que são também os das nossas peças.
#[derive(Debug, PartialEq)]
struct Regua {
    id: u32,
    cilindro: u32,
    lugar: &'static str,
    marcas: Vec<Marca>,
}

pub(super) struct Cursos(Vec<Regua>);

/// Quanto um sensor pode estar da ponta do curso e contar como dela.
const FOLGA: f64 = 0.05;

/// Do meio do cilindro ao meio da régua, em unidades do ficheiro: daqui para cima está à frente da
/// haste. Por cima do corpo são uns 13 000, e à frente uns 80 000.
const A_FRENTE: i64 = 45_000;

impl Cursos {
    pub(super) fn de(pagina: &Pagina) -> Self {
        let cilindros = || {
            let todos = pagina.objetos.values();
            todos.filter(|o| o.tipo.starts_with("Cyl"))
        };
        let reguas = pagina.objetos.values().filter(|o| o.tipo == regua::REGUA);
        let feitas = reguas.filter_map(|regua| {
            let cilindro = cilindros().min_by_key(|c| distancia(regua, c))?;
            let curso = numero(cilindro, "HUB")
                .filter(|c| *c > 0.0)
                .unwrap_or(100.0);
            let [(ax, ay), (bx, by)] = [centro(regua), centro(cilindro)];
            // O desvio ao longo da haste.
            let [x0, y0, x1, y1] = cilindro.bbox;
            let deitado = (x1 - x0).abs() >= (y1 - y0).abs();
            let longe = if deitado { ax - bx } else { ay - by }.abs();
            Some(Regua {
                id: regua.id,
                cilindro: cilindro.id,
                lugar: if longe > A_FRENTE { FRONT } else { BODY },
                marcas: marcas(regua, curso),
            })
        });
        Self(feitas.collect())
    }

    /// Põe os sensores nas réguas e encaixa-as nos cilindros já colocados. As de um cilindro sem
    /// TAG ou sem lugar para elas ficam soltas, e os sensores das pontas vão para o cilindro.
    pub(super) fn encaixa(&self, items: &mut Vec<SchematicItem>) {
        for r in &self.0 {
            let (id, cilindro) = (r.id as i32, r.cilindro as i32);
            let Some(nossa) = items.iter_mut().find(|i| i.id == id) else {
                continue;
            };
            regua::poe_marcas(nossa, &r.marcas);
            if rulers::seat(items, id, cilindro, r.lugar) || junta(items, r) {
                continue;
            }
            let Some(cilindro) = items.iter_mut().find(|i| i.id == cilindro) else {
                continue;
            };
            let curso = r.curso_das_marcas(cilindro);
            let [mut recuado, mut avancado] = cilindro.fluid_links().map(str::to_string);
            for m in &r.marcas {
                if m.de_mm <= 0.0 && recuado.is_empty() {
                    recuado.clone_from(&m.nome);
                } else if m.ate_mm >= curso && avancado.is_empty() {
                    avancado.clone_from(&m.nome);
                }
            }
            cilindro.set_fluid_links(&recuado, &avancado);
        }
    }
}

impl Regua {
    fn curso_das_marcas(&self, cilindro: &SchematicItem) -> f64 {
        use crate::symbols::params::{air, number};
        number(cilindro, air::STROKE).unwrap_or(100.0)
    }
}

/// Uma régua a mais no mesmo cilindro: os sensores dela passam para uma das que lá estão.
fn junta(items: &mut Vec<SchematicItem>, r: &Regua) -> bool {
    let Some(cilindro) = items.iter().find(|i| i.id == r.cilindro as i32) else {
        return false;
    };
    let com_lugar = |i: &&SchematicItem| regua::marcas(i).len() + r.marcas.len() <= NAME.len();
    let Some(outra) = regua::reguas_de(items, cilindro)
        .find(com_lugar)
        .map(|i| i.id)
    else {
        return false;
    };
    for item in items.iter_mut().filter(|i| i.id == outra) {
        let mut todas = regua::marcas(item);
        todas.extend(r.marcas.iter().cloned());
        regua::poe_marcas(item, &todas);
    }
    items.retain(|i| i.id != r.id as i32);
    true
}

/// Os sensores da régua, pela ordem do ficheiro. Pode trazer só o segundo: `label1` sem `label0`.
fn marcas(regua: &Objeto, curso: f64) -> Vec<Marca> {
    let nomes = (regua.props.iter())
        .filter_map(|p| Some((p.nome.strip_prefix("label")?, p.valor.trim())))
        .filter(|(n, nome)| n.parse::<u32>().is_ok() && !nome.is_empty());
    let todas = nomes.filter_map(|(n, nome)| {
        let em = numero(regua, &format!("pos{n}"))?;
        let borda = |lado| numero(regua, &format!("pos_{lado}_{n}")).unwrap_or(em);
        let (a, b) = (borda("l"), borda("r"));
        // Num ponto as duas bordas ficam a zero, ou no próprio ponto.
        let (mut de, mut ate) = match (a, b) {
            (0.0, 0.0) => (em, em),
            _ => (a.min(b), a.max(b)),
        };
        if de == ate && de <= curso * FOLGA {
            de = 0.0;
        }
        if de == ate && ate >= curso * (1.0 - FOLGA) {
            ate = ate.max(curso);
        }
        Some(Marca {
            nome: nome.to_string(),
            de_mm: de.clamp(0.0, curso),
            ate_mm: ate.clamp(0.0, curso),
        })
    });
    todas.take(NAME.len()).collect()
}

fn numero(obj: &Objeto, nome: &str) -> Option<f64> {
    obj.prop(nome)?.trim().parse().ok()
}

fn centro(o: &Objeto) -> (i64, i64) {
    ((o.bbox[0] + o.bbox[2]) / 2, (o.bbox[1] + o.bbox[3]) / 2)
}

fn distancia(a: &Objeto, b: &Objeto) -> i64 {
    let ((ax, ay), (bx, by)) = (centro(a), centro(b));
    (ax - bx).pow(2) + (ay - by).pow(2)
}

#[cfg(test)]
mod tests;
