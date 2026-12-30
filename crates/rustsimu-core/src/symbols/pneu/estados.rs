//! O que é comum às peças de ar desenhadas em ficheiros, um por estado: o conceito delas na
//! biblioteca, e o desenho a meio caminho entre dois estados.

use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};

/// Uma peça só nossa: classe, conceito, vias, nome em português e em inglês. As outras têm o
/// conceito em `fluidsim_kb`.
pub(super) type Peca = (
    &'static str,
    &'static str,
    &'static [&'static str],
    [&'static str; 2],
);

/// Lê os ficheiros de uma pasta de `desenhos/`.
macro_rules! desenhos {
    ($pasta:literal: $($nome:literal),+ $(,)?) => {
        &[$(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/desenhos/",
            $pasta,
            "/",
            $nome,
            ".svg"
        ))),+]
    };
}
pub(super) use desenhos;

pub(super) fn conceito(
    (classe, id, vias, [pt, en]): &Peca,
    domain: SimulationDomain,
    kind: CanonicalKind,
    tag: &str,
) -> CanonicalConcept {
    CanonicalConcept {
        concept_id: (*id).into(),
        domain,
        kind,
        contact_form: None,
        coil_behavior: None,
        poles: vias.len() as u8,
        default_symbol_id: None,
        variant_symbol_ids: Vec::new(),
        default_tag_prefix: tag.into(),
        canonical_pins: vias.iter().map(|v| (*v).to_string()).collect(),
        name_pt: (*pt).into(),
        name_en: (*en).into(),
        cade_tipo: None,
        qet_primary_path: None,
        qet_aliases: Vec::new(),
        fluidsim_class: Some((*classe).into()),
        simular: true,
    }
}

/// O desenho a `t` do caminho entre dois que só diferem nas medidas. Com `t` acima de 1, continua
/// para lá do segundo com o mesmo passo.
pub(super) fn entre(a: &str, b: &str, t: f64) -> String {
    if t <= 0.0 {
        return a.to_owned();
    }
    let linhas = a.lines().zip(b.lines()).map(|(a, b)| linha_entre(a, b, t));
    linhas.collect::<Vec<_>>().join("\n")
}

/// O desenho com duas partes que mudam cada uma por si: `estados` são o repouso, só a primeira
/// atuada e só a segunda, e `t` onde vai cada uma.
pub(super) fn entre_duas([repouso, a, b]: [&str; 3], t: [f64; 2]) -> String {
    let linhas = (repouso.lines().zip(a.lines()).zip(b.lines())).map(|((repouso, a), b)| {
        let (para, t) = if repouso == a { (b, t[1]) } else { (a, t[0]) };
        linha_entre(repouso, para, t)
    });
    linhas.collect::<Vec<_>>().join("\n")
}

fn linha_entre(a: &str, b: &str, t: f64) -> String {
    let (partes_a, partes_b) = (medidas(a), medidas(b));
    if partes_a.len() != partes_b.len() || a.contains("<title>") {
        return a.to_owned();
    }
    let misturadas =
        partes_a
            .iter()
            .zip(&partes_b)
            .map(|(a, b)| match (a.parse::<f64>(), b.parse::<f64>()) {
                (Ok(x), Ok(y)) if x != y => {
                    let z = x + (y - x) * t;
                    ((z * 1000.0).round() / 1000.0).to_string()
                }
                _ => (*a).to_string(),
            });
    misturadas.collect()
}

/// Uma linha do desenho partida em números e no que há entre eles.
fn medidas(linha: &str) -> Vec<&str> {
    let do_numero = |c: char| c.is_ascii_digit() || matches!(c, '.' | '-');
    let mut partes = Vec::new();
    let mut inicio = 0;
    let mut antes = None;
    for (i, c) in linha.char_indices() {
        let agora = do_numero(c);
        if antes.is_some_and(|a| a != agora) {
            partes.push(&linha[inicio..i]);
            inicio = i;
        }
        antes = Some(agora);
    }
    partes.push(&linha[inicio..]);
    partes
}

/// O desenho `svg` com os grupos deste nome como estão no `outro`, que tem as mesmas linhas.
pub(super) fn com_os_grupos(svg: &str, outro: &str, nome: &str) -> String {
    let abre = format!("<g id=\"{nome}\">");
    let mut dentro = false;
    let mut linhas = Vec::new();
    for (linha, do_outro) in svg.lines().zip(outro.lines()) {
        dentro = match linha.trim() {
            "</g>" => false,
            l => dentro || l == abre,
        };
        linhas.push(if dentro { do_outro } else { linha });
    }
    linhas.join("\n")
}

/// O `desenho`, que tem as linhas do `repouso`, com as que mudam em cada um dos `atuados`.
pub(super) fn juntos(repouso: &str, desenho: &str, atuados: &[&str]) -> String {
    let mut linhas: Vec<&str> = desenho.lines().collect();
    for atuado in atuados {
        let mudam = repouso.lines().zip(atuado.lines());
        for (linha, (antes, depois)) in linhas.iter_mut().zip(mudam) {
            if antes != depois && !depois.contains("<title>") {
                *linha = depois;
            }
        }
    }
    linhas.join("\n")
}
