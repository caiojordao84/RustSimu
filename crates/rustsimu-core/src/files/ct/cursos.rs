//! As réguas de fins de curso (`R_SCHALT`) e o cilindro a que cada uma pertence.
//!
//! No FluidSIM os contactos de um cilindro escrevem-se numa régua por cima dele: `label0=1S1` em
//! `pos0=0` é o que está acionado com a haste recolhida. Nós guardamos no cilindro os dois das
//! pontas do curso.

use std::collections::BTreeMap;

use ct_parser::{Objeto, Pagina};

/// Contactos de cada cilindro: o da haste recolhida e o da haste avançada.
pub(super) struct Cursos(BTreeMap<u32, [String; 2]>);

/// Quanto um contacto pode estar da ponta do curso e contar como dela.
const FOLGA: f64 = 0.05;

impl Cursos {
    pub(super) fn de(pagina: &Pagina) -> Self {
        let mut feitos: BTreeMap<u32, [String; 2]> = BTreeMap::new();
        let cilindros = || {
            pagina
                .objetos
                .values()
                .filter(|o| o.tipo.starts_with("Cyl"))
        };
        for regua in pagina.objetos.values().filter(|o| o.tipo == "R_SCHALT") {
            let Some(cilindro) = cilindros().min_by_key(|c| distancia(regua, c)) else {
                continue;
            };
            let curso = numero(cilindro, "HUB")
                .filter(|c| *c > 0.0)
                .unwrap_or(100.0);
            let pontas = feitos.entry(cilindro.id).or_default();
            // Pode trazer só o segundo: `label1` sem haver `label0`.
            let contactos = (regua.props.iter())
                .filter_map(|p| Some((p.nome.strip_prefix("label")?, p.valor.as_str())));
            for (n, contacto) in contactos.filter(|(n, _)| n.parse::<u32>().is_ok()) {
                let Some(posicao) = numero(regua, &format!("pos{n}")) else {
                    continue;
                };
                let ponta = match posicao / curso {
                    p if p <= FOLGA => 0,
                    p if p >= 1.0 - FOLGA => 1,
                    _ => continue,
                };
                if pontas[ponta].is_empty() {
                    pontas[ponta] = contacto.trim().to_string();
                }
            }
        }
        Self(feitos)
    }

    pub(super) fn do_cilindro(&self, id: u32) -> Option<[&str; 2]> {
        self.0.get(&id).map(|[r, a]| [r.as_str(), a.as_str()])
    }
}

fn numero(obj: &Objeto, nome: &str) -> Option<f64> {
    obj.prop(nome)?.trim().parse().ok()
}

fn distancia(a: &Objeto, b: &Objeto) -> i64 {
    let centro = |o: &Objeto| ((o.bbox[0] + o.bbox[2]) / 2, (o.bbox[1] + o.bbox[3]) / 2);
    let ((ax, ay), (bx, by)) = (centro(a), centro(b));
    (ax - bx).pow(2) + (ay - by).pow(2)
}

#[cfg(test)]
mod tests;
