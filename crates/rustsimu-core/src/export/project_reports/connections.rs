//! Lista de ligações: de que borne a que borne vai cada fio.
//!
//! Uma rede com três bornes precisa de dois fios, não de três: em cada rede fica a árvore
//! mais curta que os une a todos, pelo caminho dos fios desenhados.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap, HashSet};

use crate::model::network::NetworkGraph;
use crate::model::{ProjectPage, SchematicItem};
use crate::project::numbering::Nets;
use crate::project::wires::{pin_name, Conductor, WireColors};
use crate::sim::graph::{build_network_graph, point_on_segment};
use crate::text::i18n::AppLanguage;

/// Uma ponta de uma ligação.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct End {
    pub item: i32,
    /// Índice do borne na peça; `None` numa referência a outra folha.
    pub pin: Option<usize>,
    pub at: (i32, i32),
    /// TAG da peça ou, sem ela, o nome.
    pub tag: String,
    pub label: String,
    /// Folha e quadrícula (`2.C4`).
    pub place: String,
}

/// Cor de um fio, com o nome por traduzir e a risca do terra.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ink {
    pub name: String,
    pub rgb: u32,
    pub stripe: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connection {
    pub page: usize,
    pub from: End,
    pub to: End,
    /// Um tubo de ar (`false`) ou de óleo (`true`); `None` num fio.
    pub oil: Option<bool>,
    pub conductor: Option<Conductor>,
    /// `None` se os bornes se tocam, sem fio.
    pub ink: Option<Ink>,
    /// Número do potencial, se o tem.
    pub number: String,
    /// Secções dos fios por onde passa.
    pub sections: Vec<String>,
    /// Em centímetros; `None` se algum dos fios não tem comprimento.
    pub length_cm: Option<u32>,
}

/// As ligações de todas as folhas, de cima para baixo em cada uma.
pub fn collect(lang: AppLanguage, pages: &[ProjectPage], colors: &WireColors) -> Vec<Connection> {
    let references = references(pages);
    let nets = Nets::of(pages);
    let mut out: Vec<Connection> = Vec::new();
    for (page, p) in pages.iter().enumerate() {
        let number = |w: &SchematicItem| match w.is_conductor() {
            true => nets.number(pages, page, w.id),
            false => w.tag.trim().to_string(),
        };
        out.extend(on_page(lang, page, p, colors, &references, number));
    }
    out
}

/// Onde está cada referência de fio (4013/4014), pela TAG.
fn references(pages: &[ProjectPage]) -> HashMap<String, Vec<(usize, i32, String)>> {
    let mut found: HashMap<String, Vec<_>> = HashMap::new();
    for (page, p) in pages.iter().enumerate() {
        for item in p.doc.items.iter().filter(|i| is_reference(i)) {
            found
                .entry(item.tag.trim().to_uppercase())
                .or_default()
                .push((page, item.id, place(page, item, p)));
        }
    }
    found
}

fn is_reference(item: &SchematicItem) -> bool {
    matches!(item.tipo, 4013 | 4014)
}

pub(super) fn place(page: usize, item: &SchematicItem, p: &ProjectPage) -> String {
    crate::project::xref::format_grid_ref_doc(page, item.x1 as f32, item.y1 as f32, &p.doc)
}

/// Um troço de fio entre dois pontos do grafo; sem fio, um canal de mangueira.
#[derive(Clone, Copy)]
struct Edge {
    a: usize,
    b: usize,
    length: i64,
    wire: Option<usize>,
}

fn edges(items: &[SchematicItem], graph: &NetworkGraph) -> Vec<Edge> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let key = |a: usize, b: usize| (a.min(b), a.max(b));
    for &(wire, n1, n2) in &graph.wire_nodes {
        if items[wire].is_hose_port() {
            continue;
        }
        let ((x1, y1), (x2, y2)) = (graph.all_points[n1], graph.all_points[n2]);
        let mut on_wire: Vec<usize> = (0..graph.num_nodes())
            .filter(|&n| {
                let (x, y) = graph.all_points[n];
                point_on_segment(x, y, x1, y1, x2, y2)
            })
            .collect();
        on_wire.sort_by_key(|&n| graph.all_points[n]);
        for pair in on_wire.windows(2) {
            let (p, q) = (graph.all_points[pair[0]], graph.all_points[pair[1]]);
            let (dx, dy) = (f64::from(p.0 - q.0), f64::from(p.1 - q.1));
            seen.insert(key(pair[0], pair[1]));
            out.push(Edge {
                a: pair[0],
                b: pair[1],
                length: (dx.hypot(dy) * 10.0).round() as i64,
                wire: Some(wire),
            });
        }
    }
    for (a, adj) in graph.base_adj.iter().enumerate() {
        for &b in adj {
            if seen.insert(key(a, b)) {
                out.push(Edge {
                    a,
                    b,
                    length: 0,
                    wire: None,
                });
            }
        }
    }
    out
}

fn root(parent: &mut [usize], mut n: usize) -> usize {
    while parent[n] != n {
        parent[n] = parent[parent[n]];
        n = parent[n];
    }
    n
}

/// O que há numa folha: os bornes em cada ponto e os troços de fio entre eles.
struct Site {
    graph: NetworkGraph,
    ends: HashMap<usize, Vec<End>>,
    edges: Vec<Edge>,
    /// Os troços que chegam a cada ponto.
    around: Vec<Vec<usize>>,
}

fn site(
    lang: AppLanguage,
    page: usize,
    p: &ProjectPage,
    references: &HashMap<String, Vec<(usize, i32, String)>>,
) -> Site {
    // As referências com a mesma TAG não são um fio: cada uma é uma ponta.
    let mut items = p.doc.items.clone();
    for item in items.iter_mut().filter(|i| is_reference(i)) {
        item.tag.clear();
    }
    let graph = build_network_graph(&items, 0);
    let mut ends: HashMap<usize, Vec<End>> = HashMap::new();
    for (k, item) in p.doc.items.iter().enumerate() {
        let nodes = graph.item_pin_nodes.get(&k);
        for (pin, &node) in nodes.into_iter().flatten().enumerate() {
            let tag = match item.tag.trim() {
                "" => lang.part_name(item),
                tag => tag.to_string(),
            };
            ends.entry(node).or_default().push(End {
                item: item.id,
                pin: Some(pin),
                at: graph.all_points[node],
                tag,
                label: pin_name(item, pin),
                place: place(page, item, p),
            });
        }
        if let (true, Some(node)) = (is_reference(item), graph.node_at(item.x1, item.y1)) {
            let others: Vec<&str> = references
                .get(&item.tag.trim().to_uppercase())
                .into_iter()
                .flatten()
                .filter(|r| (r.0, r.1) != (page, item.id))
                .map(|r| r.2.as_str())
                .collect();
            let name = lang.format("Referência {}", &[&item.tag.trim()]);
            ends.entry(node).or_default().push(End {
                item: item.id,
                pin: None,
                at: graph.all_points[node],
                tag: name.trim().to_string(),
                label: String::new(),
                place: others.join(", "),
            });
        }
    }

    // A que borne está cada ponto mais perto, e por que fios lá se chega.
    let edges = edges(&items, &graph);
    let mut around: Vec<Vec<usize>> = vec![Vec::new(); graph.num_nodes()];
    for (i, e) in edges.iter().enumerate() {
        around[e.a].push(i);
        around[e.b].push(i);
    }
    Site {
        graph,
        ends,
        edges,
        around,
    }
}

fn on_page(
    lang: AppLanguage,
    page: usize,
    p: &ProjectPage,
    colors: &WireColors,
    references: &HashMap<String, Vec<(usize, i32, String)>>,
    number: impl Fn(&SchematicItem) -> String,
) -> Vec<Connection> {
    let Site {
        graph,
        ends,
        edges,
        around,
    } = site(lang, page, p, references);
    let mut near: Vec<Option<(i64, usize)>> = vec![None; graph.num_nodes()];
    let mut back: Vec<Option<usize>> = vec![None; graph.num_nodes()];
    let mut queue = BinaryHeap::new();
    for &node in ends.keys() {
        near[node] = Some((0, node));
        queue.push(Reverse((0i64, graph.all_points[node], node)));
    }
    while let Some(Reverse((distance, _, node))) = queue.pop() {
        let Some((best, source)) = near[node] else {
            continue;
        };
        if distance > best {
            continue;
        }
        for &i in &around[node] {
            let e = edges[i];
            let next = if e.a == node { e.b } else { e.a };
            let far = distance + e.length;
            if near[next].is_none_or(|(d, _)| far < d) {
                near[next] = Some((far, source));
                back[next] = Some(i);
                queue.push(Reverse((far, graph.all_points[next], next)));
            }
        }
    }

    // Os troços onde se encontram dois bornes diferentes, do caminho mais curto ao mais longo.
    let mut meetings = Vec::new();
    for (i, e) in edges.iter().enumerate() {
        if let (Some((da, sa)), Some((db, sb))) = (near[e.a], near[e.b]) {
            if sa != sb {
                let (p, q) = (graph.all_points[sa], graph.all_points[sb]);
                meetings.push((da + e.length + db, p.min(q), p.max(q), i));
            }
        }
    }
    meetings.sort_unstable();
    let roles = crate::project::wires::roles(&p.doc.items);
    let mut parent: Vec<usize> = (0..graph.num_nodes()).collect();
    let mut out = Vec::new();
    for (_, _, _, i) in meetings {
        let e = edges[i];
        let (Some((_, sa)), Some((_, sb))) = (near[e.a], near[e.b]) else {
            continue;
        };
        let (ra, rb) = (root(&mut parent, sa), root(&mut parent, sb));
        if ra == rb {
            continue;
        }
        parent[ra] = rb;
        let mut path = vec![e];
        for mut node in [e.a, e.b] {
            while let Some(i) = back[node] {
                path.push(edges[i]);
                node = if edges[i].a == node {
                    edges[i].b
                } else {
                    edges[i].a
                };
            }
        }
        // Cada troço, com a parte dele por onde se passa.
        let wires: Vec<(&SchematicItem, i64)> = (path.iter())
            .filter_map(|e| Some((&p.doc.items[e.wire?], e.length)))
            .collect();
        let mut found = connection(
            page,
            &ends[&sa][0],
            &ends[&sb][0],
            &wires,
            |w| crate::project::wires::role_of(w, &roles),
            colors,
        );
        found.number = (wires.iter().map(|w| number(w.0)))
            .find(|n| !n.is_empty())
            .unwrap_or_default();
        out.push(found);
    }
    // Bornes encostados: estão ligados sem fio.
    for touching in ends.values() {
        for pair in touching.windows(2) {
            if pair[0].item != pair[1].item {
                out.push(connection(page, &pair[0], &pair[1], &[], |_| None, colors));
            }
        }
    }
    out.sort_by(|a, b| {
        let key = |c: &Connection| {
            (
                (c.oil, c.from.at.1, c.from.at.0, c.to.at.1, c.to.at.0),
                (c.from.item, c.from.pin, c.to.item, c.to.pin),
            )
        };
        key(a).cmp(&key(b))
    });
    out
}

/// Um corte num fio: a folha, o número do fio e onde.
pub(super) type Cut = (usize, i32, (i32, i32));

/// O borne mais perto de cada lado de cada corte: primeiro o lado de cima ou da esquerda. O que
/// está para lá de outro corte só conta se não houver mais nada.
pub(super) fn sides(
    lang: AppLanguage,
    pages: &[ProjectPage],
    cuts: &[Cut],
    flat: impl Fn(usize) -> bool,
) -> Vec<[Option<End>; 2]> {
    let references = references(pages);
    let mut out = vec![[None, None]; cuts.len()];
    for (page, p) in pages.iter().enumerate() {
        if !cuts.iter().any(|c| c.0 == page) {
            continue;
        }
        let site = site(lang, page, p, &references);
        let point = |n: usize| site.graph.all_points[n];
        // O troço de fio de cada corte.
        let edge_of = |&(_, wire, (x, y)): &Cut| {
            site.edges.iter().position(|e| {
                let within = |v: i32, a: i32, b: i32| a.min(b) - 1 <= v && v <= a.max(b) + 1;
                let ((x0, y0), (x1, y1)) = (point(e.a), point(e.b));
                e.wire.is_some_and(|w| p.doc.items[w].id == wire)
                    && within(x, x0, x1)
                    && within(y, y0, y1)
            })
        };
        let found: Vec<(usize, usize)> = (cuts.iter().enumerate())
            .filter(|(_, c)| c.0 == page)
            .filter_map(|(n, c)| Some((n, edge_of(c)?)))
            .collect();
        let closed: HashSet<usize> = found.iter().map(|f| f.1).collect();
        for &(n, edge) in &found {
            let Edge { a, b, .. } = site.edges[edge];
            let along = |n: usize, (x, y): (i32, i32)| if flat(n) { (y, x) } else { (x, y) };
            let (a, b) = match along(n, point(a)) <= along(n, point(b)) {
                true => (a, b),
                false => (b, a),
            };
            let own = HashSet::from([edge]);
            let nearest = |from: usize| {
                let found = site.nearest(from, &closed);
                found.or_else(|| site.nearest(from, &own)).cloned()
            };
            out[n] = [nearest(a), nearest(b)];
        }
    }
    out
}

impl Site {
    /// O borne mais perto do ponto `from`, sem passar pelos troços `closed`.
    fn nearest(&self, from: usize, closed: &HashSet<usize>) -> Option<&End> {
        let mut best = HashMap::from([(from, 0i64)]);
        let mut queue = BinaryHeap::from([Reverse((0i64, self.graph.all_points[from], from))]);
        while let Some(Reverse((distance, _, node))) = queue.pop() {
            if best[&node] < distance {
                continue;
            }
            if let Some(ends) = self.ends.get(&node) {
                return ends.first();
            }
            for &i in self.around[node].iter().filter(|i| !closed.contains(i)) {
                let e = self.edges[i];
                let next = if e.a == node { e.b } else { e.a };
                let far = distance + e.length;
                if best.get(&next).is_none_or(|d| far < *d) {
                    best.insert(next, far);
                    queue.push(Reverse((far, self.graph.all_points[next], next)));
                }
            }
        }
        None
    }
}

fn connection(
    page: usize,
    a: &End,
    b: &End,
    wires: &[(&SchematicItem, i64)],
    role: impl Fn(&SchematicItem) -> Option<Conductor>,
    colors: &WireColors,
) -> Connection {
    let upper = |e: &End| (e.at.1, e.at.0);
    let (from, to) = if upper(a) <= upper(b) { (a, b) } else { (b, a) };
    let drawn = |w: &SchematicItem| {
        let (dx, dy) = (f64::from(w.x2 - w.x1), f64::from(w.y2 - w.y1));
        (dx.hypot(dy) * 10.0).max(1.0)
    };
    let length = (wires.iter())
        .map(|(w, part)| Some(f64::from(w.length_cm?) * *part as f64 / drawn(w)))
        .sum::<Option<f64>>();
    let mut sections: Vec<String> = Vec::new();
    for section in wires
        .iter()
        .filter_map(|w| crate::project::numbering::section(w.0))
    {
        if !sections.iter().any(|s| s == section) {
            sections.push(section.to_string());
        }
    }
    let wires = || wires.iter().map(|w| w.0);
    let tube = wires().find(|w| w.is_tube());
    let conductor = wires().find_map(&role).filter(|_| tube.is_none());
    let painted = wires().find(|w| w.color != 0).map(|w| w.color as u32);
    let ink = match (painted, conductor) {
        (Some(rgb), _) => Some(ink(rgb, None)),
        (None, Some(c)) => Some(ink(
            colors.get(c),
            (c == Conductor::PE).then_some(colors.pe_stripe),
        )),
        _ => None,
    };
    Connection {
        page,
        from: from.clone(),
        to: to.clone(),
        oil: tube.map(|t| t.is_oil_tube()),
        conductor,
        ink,
        number: String::new(),
        sections,
        length_cm: length.map(|cm| cm.round() as u32).filter(|cm| *cm > 0),
    }
}

/// O nome de uma cor conhecida, ou o seu código.
fn ink(rgb: u32, stripe: Option<u32>) -> Ink {
    let rgb = rgb & 0xFF_FFFF;
    let name = (crate::project::wires::SWATCHES.iter())
        .find(|s| s.0 == rgb)
        .map_or_else(|| crate::project::wires::hex(rgb), |s| s.1.to_string());
    Ink { name, rgb, stripe }
}
