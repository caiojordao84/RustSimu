//! Os bornes de um elemento e o nome que cada um tem.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};

use rustsimu_core::symbols::canonical::CanonicalKind;

/// Um borne, nas medidas do desenho. `orientation`: para que lado sai o cabo (`n`, `s`, `e`, `w`).
pub struct Terminal {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub orientation: String,
}

/// Normaliza e garante a unicidade e preenchimento de nomes de terminais em elementos canônicos (P3-#17).
/// Segue as normas IEC 60947-1, IEC 60204-1, EN 50005 e IEC 81346:
/// - Bobinas (relay_coil): A1, A2 (e B1, B2 se dupla)
/// - Sinalizadores (lamp): X1, X2...
/// - Contatos térmicos (thermal_contact): 95, 96 (NF) ou 97, 98 (NA)
/// - Aparelhos de proteção e polos (circuit_breaker, fuse, disconnector, contactor_contact):
///   Polo 1: 1, 2; Polo 2: 3, 4; Polo 3: 5, 6; Polo 4: 7, 8
/// - Motores (motor): U, V, W, PE ou U1, V1, W1, U2, V2, W2
/// - Botoeiras e chaves: 11, 12 (NF) ou 13, 14 (NA)
/// - Fontes (source): L1, L2, L3, N, PE ou +, -
/// - Passivos, bornes e conectores: numeração sequencial 1, 2, 3...
/// - Desduplicação: qualquer duplicata restante recebe sufixo _2, _3...
pub fn normalize_canonical_terminals(
    kind: CanonicalKind,
    slug: &str,
    name_pt: &str,
    name_en: &str,
    terminals: &mut [Terminal],
) {
    if terminals.is_empty() || !kind.is_wireable() {
        return;
    }
    // Se todos os terminais já possuem nomes não-vazios e todos são mutuamente exclusivos, preserva.
    let mut seen = HashSet::new();
    let mut names = terminals.iter().map(|t| t.name.trim());
    if names.all(|name| !name.is_empty() && seen.insert(name.to_string())) {
        return;
    }
    let words = format!("{slug} {name_pt} {name_en}").to_ascii_lowercase();
    let mut names = names_by_kind(kind, &words, terminals);
    keep_own_names(&mut names, terminals);
    number_the_rest(&mut names, terminals);

    // Passo final de garantia estrita de unicidade: disambigua duplicatas com _2, _3...
    let mut times: HashMap<String, usize> = HashMap::new();
    for (terminal, name) in terminals.iter_mut().zip(names.into_iter().flatten()) {
        let count = times.entry(name.clone()).or_insert(0);
        *count += 1;
        terminal.name = match *count {
            1 => name,
            n => format!("{name}_{n}"),
        };
    }
}

type Names = Vec<Option<String>>;

fn compare(a: f64, b: f64) -> Ordering {
    a.partial_cmp(&b).unwrap_or(Ordering::Equal)
}

/// Os bornes de cima para baixo; na mesma linha, da esquerda para a direita.
fn downwards(terminals: &[Terminal]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..terminals.len()).collect();
    order.sort_by(|&a, &b| {
        let (a, b) = (&terminals[a], &terminals[b]);
        compare(a.y, b.y).then(compare(a.x, b.x))
    });
    order
}

/// Os bornes da esquerda para a direita; na mesma coluna, de cima para baixo.
fn across(terminals: &[Terminal]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..terminals.len()).collect();
    order.sort_by(|&a, &b| {
        let (a, b) = (&terminals[a], &terminals[b]);
        compare(a.x, b.x).then(compare(a.y, b.y))
    });
    order
}

/// Os nomes da norma para a espécie de peça. Fica vazio o borne que ela não diz qual é.
fn names_by_kind(kind: CanonicalKind, words: &str, terminals: &[Terminal]) -> Names {
    use CanonicalKind as K;
    let has = |list: &[&str]| list.iter().any(|word| words.contains(word));
    let opens = has(&[
        "nc",
        "nf",
        "fechado",
        "ferme",
        "geschlossen",
        "break",
        "emergency",
        "parada",
        "desarme",
    ]);
    let closes = has(&[
        "no",
        "na",
        "aberto",
        "ouvert",
        "schliesser",
        "make",
        "partida",
    ]);
    let earth = has(&["pe", "terra", "earth"]);
    let n = terminals.len();

    // Dois ou três bornes contam-se de cima para baixo; mais, da esquerda para a direita.
    let (down, right) = (downwards(terminals), across(terminals));
    let (order, given): (_, &[&str]) = match (kind, n) {
        (K::RelayCoil, 2) => (down, &["A1", "A2"]),
        (K::RelayCoil, 3) => (down, &["A1", "A2", "A3"]),
        (K::RelayCoil, 4) => (right, &["A1", "A2", "B1", "B2"]),
        (K::Lamp, 2) => (down, &["X1", "X2"]),
        (K::Lamp, _) => return numbered("X", &right),
        (K::ThermalContact, 2) if closes && !opens => (down, &["97", "98"]),
        (K::ThermalContact, 2) => (down, &["95", "96"]),
        (K::ThermalContact, 3) => (down, &["95", "96", "98"]),
        (K::ThermalContact, 4) => (right, &["95", "96", "97", "98"]),
        (K::Motor, 2) => (down, &["U1", "U2"]),
        (K::Motor, 3) => (right, &["U", "V", "W"]),
        (K::Motor, 4) => (right, &["U", "V", "W", "PE"]),
        (K::Motor, 6) => {
            // Três em cima e três em baixo, cada linha da esquerda para a direita.
            let mut rows = down;
            for row in rows.chunks_mut(3) {
                row.sort_by(|&a, &b| compare(terminals[a].x, terminals[b].x));
            }
            (rows, &["U1", "V1", "W1", "U2", "V2", "W2"])
        }
        (K::EmergencyStop, 2) => (down, &["11", "12"]),
        (K::MomentaryButton | K::LatchingSwitch | K::LimitSwitch | K::SelectorSwitch, 2) => {
            if opens && !closes {
                (down, &["11", "12"])
            } else {
                (down, &["13", "14"])
            }
        }
        (
            K::MomentaryButton
            | K::LatchingSwitch
            | K::LimitSwitch
            | K::EmergencyStop
            | K::SelectorSwitch,
            3,
        ) => (down, &["11", "12", "14"]),
        (
            K::MomentaryButton
            | K::LatchingSwitch
            | K::LimitSwitch
            | K::EmergencyStop
            | K::SelectorSwitch,
            4,
        ) => (right, &["13", "14", "21", "22"]),
        (K::CircuitBreaker | K::Fuse | K::Disconnector | K::ContactorContact, _) => {
            // As entradas em cima e as saídas em baixo, ou deitado: à esquerda e à direita.
            let poles =
                halves(terminals, |t| t.y, |t| t.x).or_else(|| halves(terminals, |t| t.x, |t| t.y));
            return poles.map_or_else(|| vec![None; n], |order| numbered("", &order));
        }
        (K::Source, 1) if earth => (down, &["PE"]),
        (K::Source, 1) if has(&["neutro", "neutral"]) => (down, &["N"]),
        (K::Source, 1) if has(&["-", "negativo"]) => (down, &["-"]),
        (K::Source, 1) if has(&["+", "positivo"]) => (down, &["+"]),
        (K::Source, 1) => (down, &["L"]),
        (K::Source, 2) if has(&["+", "-", "cc", "dc"]) => (right, &["+", "-"]),
        (K::Source, 2) => (right, &["L", "N"]),
        (K::Source, 3) => (right, &["L1", "L2", "L3"]),
        (K::Source, 4) if earth => (right, &["L1", "L2", "L3", "PE"]),
        (K::Source, 4) => (right, &["L1", "L2", "L3", "N"]),
        (K::Source, 5) => (right, &["L1", "L2", "L3", "N", "PE"]),
        (K::Terminal, _) => return numbered("", &down),
        _ => (down, &[]),
    };
    let mut names = vec![None; n];
    for (idx, name) in order.into_iter().zip(given) {
        names[idx] = Some(name.to_string());
    }
    names
}

/// `1`, `2`, `3`… pela ordem dada, com um prefixo.
fn numbered(prefix: &str, order: &[usize]) -> Names {
    let mut names = vec![None; order.len()];
    for (i, &idx) in order.iter().enumerate() {
        names[idx] = Some(format!("{prefix}{}", i + 1));
    }
    names
}

/// As entradas e as saídas dos polos, alternadas: a de um polo e logo a saída dele. `None` se
/// os bornes não se partem ao meio por esse eixo.
fn halves(
    terminals: &[Terminal],
    across: fn(&Terminal) -> f64,
    along: fn(&Terminal) -> f64,
) -> Option<Vec<usize>> {
    let n = terminals.len();
    let mut places: Vec<f64> = terminals.iter().map(across).collect();
    places.sort_by(|a, b| compare(*a, *b));
    let median = places[n / 2];
    let (mut first, mut second): (Vec<usize>, Vec<usize>) =
        (0..n).partition(|&i| across(&terminals[i]) < median);
    for half in [&mut first, &mut second] {
        half.sort_by(|&a, &b| compare(along(&terminals[a]), along(&terminals[b])));
    }
    let pairs = first.iter().zip(&second).flat_map(|(a, b)| [*a, *b]);
    (first.len() == second.len()).then(|| pairs.collect())
}

/// Preserva e desambigua nomes existentes válidos (não vazios)
fn keep_own_names(names: &mut Names, terminals: &[Terminal]) {
    let mut used: HashSet<String> = names.iter().flatten().cloned().collect();
    let mut times: HashMap<&str, usize> = HashMap::new();
    for (name, terminal) in names.iter_mut().zip(terminals) {
        let own = terminal.name.trim();
        if name.is_some() || own.is_empty() {
            continue;
        }
        let count = times.entry(own).or_insert(0);
        *count += 1;
        let mut free = own.to_string();
        if *count > 1 || used.contains(own) {
            let mut suffixes = (*count..).map(|n| format!("{own}_{n}"));
            free = suffixes.find(|s| !used.contains(s)).unwrap_or(free);
        }
        used.insert(free.clone());
        *name = Some(free);
    }
}

/// Para qualquer terminal ainda não preenchido, atribui numeração sequencial 1, 2, 3...
fn number_the_rest(names: &mut Names, terminals: &[Terminal]) {
    let used: HashSet<String> = names.iter().flatten().cloned().collect();
    let mut free = (1..)
        .map(|n: usize| n.to_string())
        .filter(|n| !used.contains(n));
    for idx in downwards(terminals) {
        if names[idx].is_none() {
            names[idx] = free.next();
        }
    }
}

#[cfg(test)]
mod tests;
