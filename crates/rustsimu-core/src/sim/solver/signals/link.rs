//! A ligação pela TAG entre a parte que mede e a parte elétrica de um sensor.
//!
//! Uma TAG vale no âmbito em que está escrita. Para usar um sensor de outro âmbito escreve-se a TAG
//! inteira, com o âmbito à frente: `=A2-LT01`.

use super::Unit;

/// A parte de um sensor que mede: o número da peça, o âmbito, a TAG e a unidade do que ela mede.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Body<'a> {
    pub id: usize,
    pub scope: &'a str,
    pub tag: &'a str,
    pub unit: Unit,
}

/// Porque é que uma parte elétrica não tem leitura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LinkFault {
    /// Nenhum sensor tem esta TAG, dita com o âmbito.
    Missing(String),
    /// As peças que têm todas a mesma TAG, pela ordem do número delas.
    Ambiguous(Vec<usize>),
    /// O sensor existe, mas mede outra grandeza.
    Unlike(usize),
    /// Já há outra peça com a TAG nova.
    Taken(usize),
}

/// Uma TAG partida no âmbito que traz escrito, se o trouxer, e no nome.
fn split(tag: &str) -> (Option<&str>, &str) {
    let tag = tag.trim();
    match tag.split_once('-') {
        Some((place, name)) if tag.starts_with(['=', '+']) => (Some(place), name),
        _ => (None, tag.trim_start_matches('-')),
    }
}

/// O âmbito e o nome de uma TAG escrita em `scope`, sem diferença entre maiúsculas e minúsculas.
fn full(scope: &str, tag: &str) -> (String, String) {
    let (place, name) = split(tag);
    let place = place.unwrap_or(scope).trim();
    (place.to_uppercase(), name.to_uppercase())
}

/// A peça que mede para a TAG `wanted`, escrita em `scope`. Nunca escolhe entre duas: a leitura
/// dependeria da ordem em que foram colocadas.
pub fn link(bodies: &[Body], scope: &str, wanted: &str, unit: Unit) -> Result<usize, LinkFault> {
    let wanted = full(scope, wanted);
    let same = |b: &&Body| !wanted.1.is_empty() && full(b.scope, b.tag) == wanted;
    let mut found: Vec<&Body> = bodies.iter().filter(same).collect();
    found.sort_by_key(|b| b.id);
    match found[..] {
        [] => Err(LinkFault::Missing(format!("{}-{}", wanted.0, wanted.1))),
        [one] if one.unit.kind() == unit.kind() => Ok(one.id),
        [one] => Err(LinkFault::Unlike(one.id)),
        _ => Err(LinkFault::Ambiguous(found.iter().map(|b| b.id).collect())),
    }
}

/// Uma das metades de um sensor, com a TAG que tem escrita.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Half {
    pub id: usize,
    pub scope: String,
    pub tag: String,
}

/// A TAG `before` com o nome de `to`: fica com o traço e com o âmbito que tinha escritos.
pub fn named(before: &str, to: &str) -> String {
    let name = split(to).1;
    match split(before).0 {
        _ if name.is_empty() => String::new(),
        Some(place) => format!("{place}-{name}"),
        None if before.trim().starts_with('-') => format!("-{name}"),
        None => name.to_string(),
    }
}

/// Dá outro nome a um sensor, em todas as metades dele ao mesmo tempo. Uma TAG escrita com o âmbito
/// continua a tê-lo. Se o nome novo já for de outra peça, nada muda.
pub fn rename(halves: &mut [Half], scope: &str, from: &str, to: &str) -> Result<(), LinkFault> {
    let (old, new) = (full(scope, from), full(scope, to));
    if old == new {
        return Ok(());
    }
    if let Some(other) = halves.iter().find(|h| full(&h.scope, &h.tag) == new) {
        return Err(LinkFault::Taken(other.id));
    }
    for half in halves {
        if full(&half.scope, &half.tag) == old {
            half.tag = named(&half.tag, to);
        }
    }
    Ok(())
}
