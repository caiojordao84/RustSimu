//! Cabos: um traço que atravessa os fios e faz de cada um deles um condutor do cabo.
//!
//! O ficheiro guarda só o traço com o nome (`tag`), o tipo (`value`), o comprimento
//! (`length_cm`) e a marcação dos condutores (`extra_int2`). Os condutores saem sempre dos fios
//! que o traço cruza, sem guardar nada neles. Traços com o mesmo nome, mesmo noutra folha, são
//! o mesmo cabo: os condutores continuam de um para o outro.

use std::collections::{HashMap, HashSet};

use crate::base::order::natural_cmp;
use crate::model::{ProjectPage, SchematicItem};
use crate::project::numbering::runs;
use crate::project::parts::tag_key;
use crate::project::wires::{self, Conductor};

/// Verde e amarelo: o terra, em todas as marcações.
const EARTH: &str = "GNYE";

/// Como se distinguem os condutores de um cabo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Marking {
    /// 1, 2, 3…
    Numbers,
    /// As dos cabos de potência até cinco condutores (HD 308).
    Power,
    /// As dos cabos de comando e sinal (DIN 47100).
    Control,
}

/// As cores dos cabos de comando, pela ordem dos condutores.
const CONTROL: [&str; 44] = [
    "WH", "BN", "GN", "YE", "GY", "PK", "BU", "RD", "BK", "VT", "GYPK", "RDBU", "WHGN", "BNGN",
    "WHYE", "YEBN", "WHGY", "GYBN", "WHPK", "PKBN", "WHBU", "BNBU", "WHRD", "BNRD", "WHBK", "BNBK",
    "GYGN", "YEGY", "PKGN", "YEPK", "GNBU", "YEBU", "GNRD", "YERD", "GNBK", "YEBK", "GYBU", "PKBU",
    "GYRD", "PKRD", "GYBK", "PKBK", "BUBK", "RDBK",
];

impl Marking {
    pub const ALL: [Marking; 3] = [Marking::Numbers, Marking::Power, Marking::Control];

    pub fn of(item: &SchematicItem) -> Self {
        match item.extra_int2 {
            1 => Self::Power,
            2 => Self::Control,
            _ => Self::Numbers,
        }
    }

    /// Nome por traduzir.
    pub fn label(self) -> &'static str {
        match self {
            Self::Numbers => "Números",
            Self::Power => "Cores de potência",
            Self::Control => "Cores de comando",
        }
    }

    /// A marca de cada condutor, pela ordem deles; `roles` diz a linha a que cada um pertence.
    fn marks(self, roles: &[Option<Conductor>]) -> Vec<String> {
        let neutral = Some(Conductor::N);
        let live = |r: &&Option<Conductor>| !matches!(r, Some(Conductor::PE | Conductor::N));
        let colors: &[&str] = match self {
            Self::Numbers => &[],
            Self::Control => &CONTROL,
            Self::Power if roles.contains(&neutral) => &["BN", "BK", "GY"],
            Self::Power if roles.iter().filter(live).count() == 2 => &["BN", "BU"],
            Self::Power => &["BN", "BK", "GY", "BU"],
        };
        let (mut next, mut blue) = (0, self == Self::Power);
        let mark = |role: &Option<Conductor>| match role {
            Some(Conductor::PE) => EARTH.to_string(),
            Some(Conductor::N) if std::mem::take(&mut blue) => "BU".to_string(),
            _ => {
                next += 1;
                let color = colors.get(next - 1).map(|c| c.to_string());
                color.unwrap_or_else(|| next.to_string())
            }
        };
        roles.iter().map(mark).collect()
    }
}

/// A cor que uma marca diz e, se for de duas, a da risca; `None` num número.
pub fn mark_colors(mark: &str) -> Option<(u32, Option<u32>)> {
    let one = |code: &str| {
        let name = match code {
            "BN" => "Marrom",
            "BK" => "Preto",
            "GY" => "Cinza",
            "BU" => "Azul",
            "RD" => "Vermelho",
            "YE" => "Amarelo",
            "GN" => "Verde",
            "VT" => "Violeta",
            "PK" => "Rosa",
            "WH" => "Branco",
            _ => return None,
        };
        wires::SWATCHES.iter().find(|s| s.1 == name).map(|s| s.0)
    };
    let (first, second) = mark.split_at_checked(2)?;
    let stripe = match second {
        "" => None,
        code => Some(one(code)?),
    };
    Some((one(first)?, stripe))
}

/// Um condutor: o fio que o traço cruza, e onde.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Core {
    /// Número ou cor (`1`, `BN`, `GNYE`).
    pub mark: String,
    pub page: usize,
    /// O traço do cabo.
    pub line: i32,
    pub wire: i32,
    pub at: (i32, i32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Cable {
    pub name: String,
    /// `H07RV-F 4G2,5`; vazio se não foi escrito.
    pub kind: String,
    pub length_cm: Option<u32>,
    pub marking: Marking,
    /// Artigo do catálogo (ver [`crate::library::articles`]).
    pub article: Option<String>,
    /// Folha e número de cada traço.
    pub lines: Vec<(usize, i32)>,
    pub cores: Vec<Core>,
}

/// Os cabos de todas as folhas, por ordem de nome.
pub fn collect(pages: &[ProjectPage]) -> Vec<Cable> {
    struct Found {
        cable: Cable,
        roles: Vec<Option<Conductor>>,
        /// Os fios que já lá estão: passar duas vezes pelo mesmo não faz dois condutores.
        runs: HashSet<(usize, usize)>,
    }
    let mut found: Vec<Found> = Vec::new();
    let mut by_name: HashMap<String, usize> = HashMap::new();
    for (page, p) in pages.iter().enumerate() {
        let items = &p.doc.items;
        if !items.iter().any(SchematicItem::is_cable) {
            continue;
        }
        let mut run_of: HashMap<usize, usize> = HashMap::new();
        for (n, run) in runs(items).iter().enumerate() {
            run_of.extend(run.iter().map(|&k| (k, n)));
        }
        let roles = wires::roles(items);
        for line in items.iter().filter(|i| i.is_cable()) {
            let key = tag_key(&line.tag);
            let known = by_name.get(&key).copied().filter(|_| !key.is_empty());
            let slot = known.unwrap_or(found.len());
            if known.is_none() {
                by_name.insert(key, slot);
                found.push(Found {
                    cable: Cable {
                        name: line.tag.trim().to_string(),
                        kind: String::new(),
                        length_cm: None,
                        marking: Marking::of(line),
                        article: None,
                        lines: Vec::new(),
                        cores: Vec::new(),
                    },
                    roles: Vec::new(),
                    runs: HashSet::new(),
                });
            }
            let Found {
                cable,
                roles: lines_of,
                runs: seen,
            } = &mut found[slot];
            cable.lines.push((page, line.id));
            if cable.kind.is_empty() {
                cable.kind = line.value.trim().to_string();
            }
            cable.length_cm = cable.length_cm.or(line.length_cm);
            cable.article = cable.article.take().or_else(|| line.article.clone());
            for (k, at) in crossings(items, line) {
                let twin = |c: &Core| (c.line, c.at) == (line.id, at);
                if !seen.insert((page, run_of[&k])) || cable.cores.iter().any(twin) {
                    continue;
                }
                lines_of.push(wires::role_of(&items[k], &roles));
                cable.cores.push(Core {
                    mark: String::new(),
                    page,
                    line: line.id,
                    wire: items[k].id,
                    at,
                });
            }
        }
    }
    let mut out: Vec<Cable> = found
        .into_iter()
        .map(|mut f| {
            let marks = f.cable.marking.marks(&f.roles);
            for (core, mark) in f.cable.cores.iter_mut().zip(marks) {
                core.mark = mark;
            }
            f.cable
        })
        .collect();
    out.sort_by(|a, b| natural_cmp(&a.name, &b.name));
    out
}

/// O cabo a que pertence o traço `id` da folha `page`.
pub fn of_line(pages: &[ProjectPage], page: usize, id: i32) -> Option<Cable> {
    let mut all = collect(pages).into_iter();
    all.find(|c| c.lines.contains(&(page, id)))
}

/// Se o traço vai mais para o lado do que para baixo.
pub(crate) fn is_flat(line: &SchematicItem) -> bool {
    (line.x2 - line.x1).abs() >= (line.y2 - line.y1).abs()
}

/// Os fios que o traço cruza (índices em `items`) e onde, da esquerda para a direita ou de cima
/// para baixo.
fn crossings(items: &[SchematicItem], line: &SchematicItem) -> Vec<(usize, (i32, i32))> {
    let mut out: Vec<(usize, (i32, i32))> = (items.iter().enumerate())
        .filter(|(_, w)| w.is_conductor())
        .filter_map(|(k, w)| Some((k, crossing(line, w)?)))
        .collect();
    let flat = is_flat(line);
    out.sort_by_key(|&(k, (x, y))| if flat { (x, y, k) } else { (y, x, k) });
    out
}

/// Onde dois traços se cruzam; `None` se não se tocam ou se são paralelos.
pub(crate) fn crossing(a: &SchematicItem, b: &SchematicItem) -> Option<(i32, i32)> {
    let long = |v: i32| i64::from(v);
    let (ax, ay) = (long(a.x2 - a.x1), long(a.y2 - a.y1));
    let (bx, by) = (long(b.x2 - b.x1), long(b.y2 - b.y1));
    let (ox, oy) = (long(b.x1 - a.x1), long(b.y1 - a.y1));
    let det = ax * by - ay * bx;
    if det == 0 {
        return None;
    }
    let (t, u) = (ox * by - oy * bx, ox * ay - oy * ax);
    let inside = |v: i64| (0..=det.abs()).contains(&(v * det.signum()));
    let along = |from: i32, d: i64| from + (d as f64 * t as f64 / det as f64).round() as i32;
    (inside(t) && inside(u)).then(|| (along(a.x1, ax), along(a.y1, ay)))
}

// --- Nome e propriedades --------------------------------------------------------------------

/// Dá nome aos cabos que ainda não o têm: o primeiro `-W1`, `-W2`… livre no projeto. Diz se
/// algum mudou.
pub fn name_new(pages: &mut [ProjectPage]) -> bool {
    let unnamed = |i: &SchematicItem| i.is_cable() && i.tag.trim().is_empty();
    if !pages.iter().any(|p| p.doc.items.iter().any(unnamed)) {
        return false;
    }
    let mut used: HashSet<String> = (pages.iter().flat_map(|p| &p.doc.items))
        .filter(|i| !i.is_wire())
        .map(|i| tag_key(&i.tag))
        .collect();
    let mut next = 1;
    for item in pages.iter_mut().flat_map(|p| &mut p.doc.items) {
        if unnamed(item) {
            while !used.insert(format!("W{next}")) {
                next += 1;
            }
            item.tag = format!("-W{next}");
        }
    }
    true
}

/// O que se muda num cabo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CableChange {
    /// Só o traço escolhido: com o nome de outro cabo, passa a ser desse.
    Name(String),
    Kind(String),
    /// Em centímetros.
    Length(Option<u32>),
    Marking(Marking),
}

/// Muda o cabo do traço `id` da folha `page`. O tipo, o comprimento e a marcação são do cabo:
/// mudam em todos os traços com o mesmo nome.
pub fn change(pages: &mut [ProjectPage], page: usize, id: i32, change: &CableChange) {
    let line = (pages.get(page)).and_then(|p| p.doc.items.iter().find(|i| i.id == id));
    let Some(key) = line.filter(|i| i.is_cable()).map(|i| tag_key(&i.tag)) else {
        return;
    };
    for (n, p) in pages.iter_mut().enumerate() {
        for item in p.doc.items.iter_mut().filter(|i| i.is_cable()) {
            let own = (n, item.id) == (page, id);
            if !own && (key.is_empty() || tag_key(&item.tag) != key) {
                continue;
            }
            if own || !matches!(change, CableChange::Name(_)) {
                set(item, change);
            }
        }
    }
}

/// Muda só este traço.
pub(crate) fn set(item: &mut SchematicItem, change: &CableChange) {
    match change {
        // Sem nome deixava de se saber que cabo é.
        CableChange::Name(name) if name.trim().is_empty() => {}
        CableChange::Name(name) => item.tag = name.clone(),
        CableChange::Kind(kind) => item.value = kind.clone(),
        CableChange::Length(cm) => item.length_cm = *cm,
        CableChange::Marking(marking) => {
            item.extra_int2 = match marking {
                Marking::Numbers => 0,
                Marking::Power => 1,
                Marking::Control => 2,
            }
        }
    }
}

#[cfg(test)]
mod tests;
