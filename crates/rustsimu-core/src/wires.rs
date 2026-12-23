//! Condutores: de que linha é cada fio (L1, L2, L3, N, PE, CC) e com que cor se desenha.
//!
//! O papel de um fio deduz-se da alimentação a que está ligado. A ligação atravessa os
//! bornes e os contactos de passagem de uma peça (`1`-`2`, `3`-`4`, `13`-`14`, `L1`-`T1`,
//! bornes com o mesmo nome em cima e em baixo), mas não as cargas: uma bobina `A1`-`A2`
//! ou um motor separam os dois lados. Assim o fio entre um botão e a bobina é da mesma
//! linha que o alimenta, mesmo com o contacto aberto.

use std::collections::HashMap;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::model::SchematicItem;

/// Linha a que um fio pertence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Conductor {
    L1,
    L2,
    L3,
    N,
    PE,
    DcPos,
    DcNeg,
}

impl Conductor {
    pub const ALL: [Conductor; 7] = [
        Conductor::L1,
        Conductor::L2,
        Conductor::L3,
        Conductor::N,
        Conductor::PE,
        Conductor::DcPos,
        Conductor::DcNeg,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Conductor::L1 => "Fase L1 (ou L)",
            Conductor::L2 => "Fase L2",
            Conductor::L3 => "Fase L3",
            Conductor::N => "Neutro",
            Conductor::PE => "Terra",
            Conductor::DcPos => "CC positivo (+)",
            Conductor::DcNeg => "CC negativo (−)",
        }
    }

    /// Nome curto, como nos bornes.
    pub fn short(self) -> &'static str {
        match self {
            Conductor::L1 => "L1",
            Conductor::L2 => "L2",
            Conductor::L3 => "L3",
            Conductor::N => "N",
            Conductor::PE => "PE",
            Conductor::DcPos => "+",
            Conductor::DcNeg => "−",
        }
    }

    /// Linha que o nome de um borne de alimentação representa.
    fn from_supply_pin(name: &str) -> Option<Conductor> {
        match name.trim().to_ascii_uppercase().as_str() {
            "L" | "L1" => Some(Conductor::L1),
            "L2" => Some(Conductor::L2),
            "L3" => Some(Conductor::L3),
            "N" => Some(Conductor::N),
            "PE" => Some(Conductor::PE),
            "+" | "L+" => Some(Conductor::DcPos),
            "-" | "L-" | "M" => Some(Conductor::DcNeg),
            _ => None,
        }
    }

    /// Papel que o tipo do fio indica, quando a ligação não diz nada.
    fn from_wire_tipo(tipo: i32) -> Option<Conductor> {
        match tipo {
            4009 | 4019 => Some(Conductor::N),
            4002 | 4010 => Some(Conductor::PE),
            4003 => Some(Conductor::DcPos),
            4004 => Some(Conductor::DcNeg),
            _ => None,
        }
    }
}

/// Cores escolhidas pelo utilizador, em `0xRRGGBB`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct WireColors {
    pub l1: u32,
    pub l2: u32,
    pub l3: u32,
    pub n: u32,
    pub pe: u32,
    /// Segunda cor do tracejado da terra.
    pub pe_stripe: u32,
    pub dc_pos: u32,
    pub dc_neg: u32,
}

/// Cores de partida, decididas pelo utilizador em 18/12/2026 (CC propostas por nós).
pub const DEFAULT_WIRE_COLORS: WireColors = WireColors {
    l1: 0x8B5A2B,
    l2: 0x262B31,
    l3: 0x808890,
    n: 0x2B95D6,
    pe: 0x2E9E44,
    pe_stripe: 0xF2C900,
    dc_pos: 0xC62828,
    dc_neg: 0x1E4FA3,
};

impl Default for WireColors {
    fn default() -> Self {
        DEFAULT_WIRE_COLORS
    }
}

impl WireColors {
    pub fn get(&self, c: Conductor) -> u32 {
        match c {
            Conductor::L1 => self.l1,
            Conductor::L2 => self.l2,
            Conductor::L3 => self.l3,
            Conductor::N => self.n,
            Conductor::PE => self.pe,
            Conductor::DcPos => self.dc_pos,
            Conductor::DcNeg => self.dc_neg,
        }
    }

    pub fn set(&mut self, c: Conductor, rgb: u32) {
        let rgb = rgb & 0xFF_FFFF;
        match c {
            Conductor::L1 => self.l1 = rgb,
            Conductor::L2 => self.l2 = rgb,
            Conductor::L3 => self.l3 = rgb,
            Conductor::N => self.n = rgb,
            Conductor::PE => self.pe = rgb,
            Conductor::DcPos => self.dc_pos = rgb,
            Conductor::DcNeg => self.dc_neg = rgb,
        }
    }

    /// O que se escreveu no campo da cor: só muda quando o código tem os seis algarismos
    /// (`#RRGGBB` ou `RRGGBB`), para não mudar a cada tecla. Diz se mudou.
    pub fn set_hex(&mut self, c: Conductor, text: &str) -> bool {
        if text.trim().trim_start_matches('#').len() != 6 {
            return false;
        }
        match parse_hex(text) {
            Some(rgb) => {
                self.set(c, rgb);
                true
            }
            None => false,
        }
    }

    /// Troca as duas cores do terra (a do fio e a da risca).
    pub fn swap_pe_stripe(&mut self) {
        std::mem::swap(&mut self.pe, &mut self.pe_stripe);
    }

    /// Uma linha por cor (`L1=#8B5A2B`; a risca do terra é `PE2`), para guardar num ficheiro.
    pub fn to_text(&self) -> String {
        let mut text: String = Conductor::ALL
            .iter()
            .map(|c| format!("{}={}\n", c.short(), hex(self.get(*c))))
            .collect();
        text.push_str(&format!("PE2={}\n", hex(self.pe_stripe)));
        text
    }

    /// Lê o que [`to_text`](Self::to_text) escreveu; o que falta ou não se percebe fica
    /// com a cor de partida.
    pub fn from_text(text: &str) -> Self {
        let mut colors = Self::default();
        for line in text.lines() {
            let Some((name, value)) = line.split_once('=') else {
                continue;
            };
            let Some(rgb) = parse_hex(value) else {
                continue;
            };
            let name = name.trim();
            if name == "PE2" {
                colors.pe_stripe = rgb;
            } else if let Some(c) = Conductor::ALL.iter().find(|c| c.short() == name) {
                colors.set(*c, rgb);
            }
        }
        colors
    }
}

/// Cores para escolher com um clique (as habituais dos condutores e mais algumas).
pub const SWATCHES: [(u32, &str); 12] = [
    (0x8B5A2B, "Marrom"),
    (0x262B31, "Preto"),
    (0x808890, "Cinza"),
    (0x2B95D6, "Azul-claro"),
    (0x1E4FA3, "Azul"),
    (0xC62828, "Vermelho"),
    (0xEF6C00, "Laranja"),
    (0xF2C900, "Amarelo"),
    (0x2E9E44, "Verde"),
    (0x7B3FA0, "Violeta"),
    (0xE91E8C, "Rosa"),
    (0xFFFFFF, "Branco"),
];

/// Luminância relativa (WCAG) de `0xRRGGBB`.
/// Espessuras dos fios que o menu Exibir oferece: o nível guardado no projeto
/// (`settings.line_thickness`) e o nome. O 4 é o de um projeto novo.
pub const WIRE_THICKNESSES: [(i32, &str); 3] = [(1, "Fino"), (2, "Médio"), (4, "Largo")];

/// Largura do traço de um fio, em píxeis a 100 %: a do próprio fio (`extra_int1`, 1 a 4)
/// se a tiver, senão a do projeto.
pub fn base_width(project_level: i32, wire_level: i32) -> f32 {
    if (1..=4).contains(&wire_level) {
        match wire_level {
            1 => 1.0,
            2 => 1.4,
            3 => 1.9,
            _ => 2.6,
        }
    } else {
        match project_level.clamp(1, 4) {
            1 => 1.0,
            2 => 1.3,
            3 => 1.6,
            _ => 1.8,
        }
    }
}

pub fn luminance(rgb: u32) -> f32 {
    let channel = |shift: u32| {
        let c = ((rgb >> shift) & 0xFF) as f32 / 255.0;
        if c <= 0.03928 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    0.2126 * channel(16) + 0.7152 * channel(8) + 0.0722 * channel(0)
}

/// Contraste entre duas cores (1 a 21, WCAG).
pub fn contrast(a: u32, b: u32) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Contraste mínimo de um fio com a folha; abaixo disto ganha contorno.
pub const MIN_CONTRAST: f32 = 3.0;

/// Contorno para um fio que se confunde com o fundo, ou `None` se se vê bem.
pub fn halo_for(wire: u32, sheet: u32) -> Option<u32> {
    if contrast(wire, sheet) >= MIN_CONTRAST {
        return None;
    }
    Some(if luminance(sheet) < 0.2 {
        0xCBD5E1
    } else {
        0x121417
    })
}

pub fn hex(rgb: u32) -> String {
    format!("#{:06X}", rgb & 0xFF_FFFF)
}

/// Lê `#RRGGBB`, `RRGGBB` ou `#RGB`.
pub fn parse_hex(s: &str) -> Option<u32> {
    let s = s.trim().trim_start_matches('#');
    match s.len() {
        6 => u32::from_str_radix(s, 16).ok(),
        3 => {
            let v = u32::from_str_radix(s, 16).ok()?;
            let (r, g, b) = ((v >> 8) & 0xF, (v >> 4) & 0xF, v & 0xF);
            Some((r * 17) << 16 | (g * 17) << 8 | (b * 17))
        }
        _ => None,
    }
}

/// Pares de bornes de uma peça que deixam passar a linha (contactos, bornes, polos).
fn pass_through_pairs(labels: &[String]) -> Vec<(usize, usize)> {
    let norm: Vec<String> = labels.iter().map(|l| l.trim().to_uppercase()).collect();
    let mut pairs = Vec::new();
    for (i, a) in norm.iter().enumerate() {
        if a.is_empty() {
            continue;
        }
        for (j, b) in norm.iter().enumerate().skip(i + 1) {
            if b.is_empty() {
                continue;
            }
            let linked = if a == b {
                // Borne com o mesmo nome em cima e em baixo.
                true
            } else if let (Ok(x), Ok(y)) = (a.parse::<u32>(), b.parse::<u32>()) {
                // Contacto: ímpar com o par seguinte (1-2, 13-14, 95-96).
                let (lo, hi) = (x.min(y), x.max(y));
                lo % 2 == 1 && hi == lo + 1
            } else {
                let lt = |p: &str, q: &str| {
                    p.strip_prefix('L')
                        .zip(q.strip_prefix('T'))
                        .is_some_and(|(m, n)| m == n && !m.is_empty())
                };
                lt(a, b) || lt(b, a)
            };
            if linked {
                pairs.push((i, j));
            }
        }
    }
    pairs
}

fn is_supply(tipo: i32) -> bool {
    matches!(tipo, 3000..=3011 | 3013..=3015)
}

fn find(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

fn union(parent: &mut [usize], a: usize, b: usize) {
    let (ra, rb) = (find(parent, a), find(parent, b));
    if ra != rb {
        parent[ra] = rb;
    }
}

/// Papel de cada fio e de cada nó de ligação, pelo id do item.
pub fn compute_roles(items: &[SchematicItem]) -> HashMap<i32, Conductor> {
    let graph = crate::sim::graph::build_network_graph(items, 0);
    let n = graph.num_nodes();
    let mut parent: Vec<usize> = (0..n).collect();
    for (u, adj) in graph.base_adj.iter().enumerate() {
        for &v in adj {
            union(&mut parent, u, v);
        }
    }

    let mut seeds: Vec<(usize, Conductor)> = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        let Some(nodes) = graph.item_pin_nodes.get(&idx) else {
            continue;
        };
        let Some(sym) = crate::symbols::find_symbol_ref(item.tipo) else {
            continue;
        };
        let labels: Vec<String> = sym.world_pins(item).into_iter().map(|p| p.1).collect();
        if is_supply(item.tipo) {
            for (k, label) in labels.iter().enumerate() {
                if let (Some(c), Some(&node)) = (Conductor::from_supply_pin(label), nodes.get(k)) {
                    seeds.push((node, c));
                }
            }
            continue;
        }
        for (a, b) in pass_through_pairs(&labels) {
            if let (Some(&na), Some(&nb)) = (nodes.get(a), nodes.get(b)) {
                union(&mut parent, na, nb);
            }
        }
    }

    // Uma rede com duas linhas diferentes é um curto: fica sem papel.
    let mut by_root: HashMap<usize, Option<Conductor>> = HashMap::new();
    for (node, c) in seeds {
        let root = find(&mut parent, node);
        by_root
            .entry(root)
            .and_modify(|e| {
                if *e != Some(c) {
                    *e = None;
                }
            })
            .or_insert(Some(c));
    }

    let mut roles = HashMap::new();
    for &(item_idx, n1, _) in &graph.wire_nodes {
        let root = find(&mut parent, n1);
        if let Some(Some(c)) = by_root.get(&root) {
            roles.insert(items[item_idx].id, *c);
        }
    }
    for item in items.iter().filter(|i| i.is_junction()) {
        if let Some(node) = graph.node_at(item.x1, item.y1) {
            let root = find(&mut parent, node);
            if let Some(Some(c)) = by_root.get(&root) {
                roles.insert(item.id, *c);
            }
        }
    }
    roles
}

type RoleCache = Option<(u64, Arc<HashMap<i32, Conductor>>)>;

thread_local! {
    static ROLE_CACHE: std::cell::RefCell<RoleCache> =
        const { std::cell::RefCell::new(None) };
}

/// Como [`compute_roles`], guardado enquanto a geometria e os nomes dos bornes não mudam.
pub fn roles(items: &[SchematicItem]) -> Arc<HashMap<i32, Conductor>> {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    crate::sim::cache::NetworkCache::compute_topology_hash(items).hash(&mut h);
    for item in items {
        item.pins.hash(&mut h);
    }
    let key = h.finish();
    ROLE_CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((k, r)) = cache.as_ref() {
            if *k == key {
                return r.clone();
            }
        }
        let r = Arc::new(compute_roles(items));
        *cache = Some((key, r.clone()));
        r
    })
}

/// Papel de um fio: o da ligação, senão o do tipo do fio.
pub fn role_of(item: &SchematicItem, roles: &HashMap<i32, Conductor>) -> Option<Conductor> {
    roles
        .get(&item.id)
        .copied()
        .or_else(|| Conductor::from_wire_tipo(item.tipo))
}

/// Troço a direito, de um ponto a outro.
pub type Segment = ((i32, i32), (i32, i32));

/// Caminho a 90° entre dois pontos: um segmento, ou dois com um canto.
/// O primeiro troço segue a direção em que o cursor andou mais.
pub fn orthogonal_route(from: (i32, i32), to: (i32, i32)) -> Vec<Segment> {
    if from == to {
        return Vec::new();
    }
    if from.0 == to.0 || from.1 == to.1 {
        return vec![(from, to)];
    }
    let corner = if (to.0 - from.0).abs() >= (to.1 - from.1).abs() {
        (to.0, from.1)
    } else {
        (from.0, to.1)
    };
    vec![(from, corner), (corner, to)]
}

/// Parte cada fio diagonal em dois troços a 90°. Devolve quantos endireitou.
pub fn straighten(doc: &mut crate::model::SchematicDocument) -> usize {
    let diagonal: Vec<usize> = doc
        .items
        .iter()
        .enumerate()
        .filter(|(_, i)| i.is_wire() && !i.is_hose_trunk() && i.x1 != i.x2 && i.y1 != i.y2)
        .map(|(k, _)| k)
        .collect();
    for &k in &diagonal {
        let item = &doc.items[k];
        let route = orthogonal_route((item.x1, item.y1), (item.x2, item.y2));
        let (_, mut corner) = route[0];
        // Um canto em cima de outro fio ou borne ligaria o que não estava ligado:
        // nesse caso, o outro canto.
        let other = if corner == (item.x2, item.y1) {
            (item.x1, item.y2)
        } else {
            (item.x2, item.y1)
        };
        let lands = |p: (i32, i32)| {
            let rest: Vec<SchematicItem> = doc
                .items
                .iter()
                .enumerate()
                .filter(|(j, _)| *j != k)
                .map(|(_, i)| i.clone())
                .collect();
            is_connection_point(&rest, p.0, p.1)
        };
        if lands(corner) && !lands(other) {
            corner = other;
        }
        let mut tail = item.clone();
        tail.id = doc.next_id();
        tail.tag.clear();
        // Um condutor de um .qet continua a ser um só no ficheiro de origem: o troço novo
        // não se grava lá como condutor solto.
        tail.qet_uuid = item.qet_uuid.as_ref().map(|u| format!("{u}#canto"));
        (tail.x1, tail.y1) = corner;
        let head = &mut doc.items[k];
        (head.x2, head.y2) = corner;
        doc.items.push(tail);
    }
    if !diagonal.is_empty() {
        doc.sim.invalidate_cache();
    }
    diagonal.len()
}

/// `true` se o ponto cai num fio (pontas ou meio), num nó ou num borne: um fio que
/// chega ali fica ligado.
pub fn is_connection_point(items: &[SchematicItem], x: i32, y: i32) -> bool {
    items.iter().any(|i| {
        if i.is_wire() {
            crate::sim::graph::point_on_segment(x, y, i.x1, i.y1, i.x2, i.y2)
        } else if i.is_junction() {
            (i.x1, i.y1) == (x, y)
        } else if i.is_graphic() {
            false
        } else {
            crate::sim::graph::item_pin_points(i).contains(&(x, y))
        }
    })
}

/// `true` se o ponto está no meio de um fio (não numa ponta) e ainda não há nó ali.
pub fn needs_junction(items: &[SchematicItem], x: i32, y: i32) -> bool {
    let mid_of_wire = items.iter().any(|i| {
        i.is_wire()
            && (i.x1, i.y1) != (x, y)
            && (i.x2, i.y2) != (x, y)
            && crate::sim::graph::point_on_segment(x, y, i.x1, i.y1, i.x2, i.y2)
    });
    mid_of_wire
        && !items
            .iter()
            .any(|i| i.is_junction() && (i.x1, i.y1) == (x, y))
}

#[cfg(test)]
mod tests {
    #[test]
    fn cores_dos_condutores_pelo_campo_e_num_ficheiro() {
        let mut colors = WireColors::default();
        assert!(!colors.set_hex(Conductor::L1, "#12"), "por acabar não muda");
        assert!(!colors.set_hex(Conductor::L1, "#12345G"));
        assert_eq!(colors.l1, DEFAULT_WIRE_COLORS.l1);
        assert!(colors.set_hex(Conductor::L1, " 123abc "));
        assert_eq!(colors.l1, 0x123ABC);
        colors.swap_pe_stripe();
        assert_eq!(
            (colors.pe, colors.pe_stripe),
            (DEFAULT_WIRE_COLORS.pe_stripe, DEFAULT_WIRE_COLORS.pe)
        );
        let text = colors.to_text();
        assert!(text.contains("L1=#123ABC\n"), "{text}");
        assert_eq!(WireColors::from_text(&text), colors);
        assert_eq!(WireColors::from_text("N=xyz\nlixo"), WireColors::default());
    }

    use super::*;

    #[test]
    fn espessura_do_fio_ou_do_projeto() {
        assert_eq!(base_width(4, 0), 1.8);
        assert_eq!(base_width(1, 0), 1.0);
        assert_eq!(base_width(1, 4), 2.6);
        assert_eq!(base_width(9, -1), 1.8);
        assert!(WIRE_THICKNESSES.iter().any(|(l, _)| *l == 4));
    }

    #[test]
    fn contraste_e_contorno() {
        let (white, dark) = (0xFFFFFF, 0x121417);
        // L2 preto: lê-se no claro, precisa de contorno no escuro.
        assert!(halo_for(0x262B31, white).is_none());
        assert!(halo_for(0x262B31, dark).is_some());
        // Um fio branco no tema claro ganha contorno escuro.
        assert!(luminance(halo_for(white, white).unwrap()) < 0.1);
    }

    #[test]
    fn contactos_e_bornes_deixam_passar() {
        let l = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(
            pass_through_pairs(&l(&["1", "3", "5", "2", "4", "6"])),
            vec![(0, 3), (1, 4), (2, 5)]
        );
        assert_eq!(pass_through_pairs(&l(&["13", "14"])), vec![(0, 1)]);
        assert_eq!(pass_through_pairs(&l(&["A1", "A2"])), vec![]);
        assert_eq!(pass_through_pairs(&l(&["L1", "T1"])), vec![(0, 1)]);
        assert_eq!(pass_through_pairs(&l(&["2", "3"])), vec![]);
        assert_eq!(pass_through_pairs(&l(&["PE", "PE"])), vec![(0, 1)]);
    }

    #[test]
    fn hex_de_cores() {
        assert_eq!(parse_hex("#8b5a2b"), Some(0x8B5A2B));
        assert_eq!(parse_hex("fff"), Some(0xFFFFFF));
        assert_eq!(parse_hex("12"), None);
        assert_eq!(hex(0x2B95D6), "#2B95D6");
    }

    #[test]
    fn caminho_a_noventa_graus() {
        assert_eq!(orthogonal_route((0, 0), (30, 0)), vec![((0, 0), (30, 0))]);
        assert_eq!(
            orthogonal_route((0, 0), (30, 9)),
            vec![((0, 0), (30, 0)), ((30, 0), (30, 9))]
        );
        assert_eq!(
            orthogonal_route((0, 0), (6, 30)),
            vec![((0, 0), (0, 30)), ((0, 30), (6, 30))]
        );
        assert!(orthogonal_route((3, 3), (3, 3)).is_empty());
    }

    #[test]
    fn endireita_fios_diagonais() {
        let mut doc = crate::model::SchematicDocument::default();
        doc.items
            .push(SchematicItem::new_wire(1, 4000, 0, 0, 30, 12));
        doc.items[0].tag = "7".into();
        assert_eq!(straighten(&mut doc), 1);
        assert_eq!(doc.items.len(), 2);
        for w in &doc.items {
            assert!(w.x1 == w.x2 || w.y1 == w.y2);
        }
        assert_eq!((doc.items[0].x2, doc.items[0].y2), (30, 0));
        assert_eq!((doc.items[1].x1, doc.items[1].y1), (30, 0));
        assert_eq!((doc.items[1].x2, doc.items[1].y2), (30, 12));
        assert_eq!(doc.items[0].tag, "7");
        assert!(doc.items[1].tag.is_empty());
        assert_eq!(straighten(&mut doc), 0);
    }

    #[test]
    fn canto_nao_cai_noutro_fio() {
        // O canto habitual (30, 0) cai no meio de um fio vertical que passa ali:
        // escolhe-se o outro, (0, 12).
        let mut doc = crate::model::SchematicDocument::default();
        doc.items
            .push(SchematicItem::new_wire(1, 4000, 0, 0, 30, 12));
        doc.items
            .push(SchematicItem::new_wire(2, 4000, 30, -30, 30, 6));
        straighten(&mut doc);
        assert_eq!((doc.items[0].x2, doc.items[0].y2), (0, 12));
    }
}
