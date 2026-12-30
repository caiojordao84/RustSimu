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
    pub(crate) fn from_supply_pin(name: &str) -> Option<Conductor> {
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
pub(crate) fn pass_through_pairs(labels: &[String]) -> Vec<(usize, usize)> {
    let norm: Vec<String> = labels.iter().map(|l| l.trim().to_uppercase()).collect();
    // Numa régua (1, 2, 3 em cima e em baixo) o 1 e o 2 são bornes diferentes, não um contacto.
    let twice = |a: &str| norm.iter().filter(|b| *b == a).count() > 1;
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
            } else if twice(a) || twice(b) {
                false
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

const TRANSFORMER: i32 = 3012;

/// Uma alimentação cujas linhas são sempre as mesmas: duas diferentes ligadas são um curto.
pub(crate) fn is_supply(tipo: i32) -> bool {
    matches!(tipo, 3000..=3011 | 3013..=3015 | 3025 | 3027..=3029)
}

/// O que dá cor aos fios pelo nome do borne: também as fontes que se podem pôr em série, como
/// uma bateria, onde o + de uma liga ao - da outra sem curto.
fn names_lines(tipo: i32) -> bool {
    is_supply(tipo) || matches!(tipo, 3018 | 3019 | 3021)
}

pub(crate) fn find(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

pub(crate) fn union(parent: &mut [usize], a: usize, b: usize) {
    let (ra, rb) = (find(parent, a), find(parent, b));
    if ra != rb {
        parent[ra] = rb;
    }
}

/// Uma linha que chega a uma rede através de uma peça.
struct Arrival<'a> {
    conductor: Conductor,
    part: usize,
    tag: &'a str,
}

/// A linha de uma rede a que chegaram várias ao mesmo tempo, ou `None` se não se sabe.
fn settle(arrivals: &[Arrival]) -> Option<Conductor> {
    let first = arrivals.first()?;
    if arrivals.iter().all(|a| a.conductor == first.conductor) {
        return Some(first.conductor);
    }
    // Um só aparelho a juntar linhas diferentes é o ponto de estrela, ou um curto. Os polos
    // podem estar desenhados em peças separadas, com a mesma TAG.
    let same_device = |a: &Arrival, b: &Arrival| match a.tag {
        "" => a.part == b.part,
        tag => tag.eq_ignore_ascii_case(b.tag),
    };
    let joined = |a: &Arrival| {
        let mut others = arrivals.iter().filter(|b| same_device(a, b));
        others.any(|b| b.conductor != a.conductor)
    };
    let phase = |c| matches!(c, Conductor::L1 | Conductor::L2 | Conductor::L3);
    if arrivals.iter().any(|a| joined(a) || !phase(a.conductor)) {
        return None;
    }
    // Inversão de sentido: o fio do motor tem uma só cor, a que lhe dá o primeiro contactor.
    let order = |a: &&Arrival, b: &&Arrival| {
        crate::base::order::natural_cmp(a.tag, b.tag).then(a.part.cmp(&b.part))
    };
    arrivals.iter().min_by(order).map(|a| a.conductor)
}

/// As redes elétricas de uma folha: o que está ligado por fios, referências e bornes de régua.
pub(crate) struct Netlist {
    pub graph: crate::model::network::NetworkGraph,
    /// Rede de cada nó do grafo.
    pub net: Vec<usize>,
    /// Bornes de alimentação: o nó e a linha.
    pub seeds: Vec<(usize, Conductor)>,
    /// Contactos e polos: a peça (índice em `items`) e os dois nós que ela pode ligar.
    pub passes: Vec<(usize, usize, usize)>,
}

pub(crate) fn netlist(items: &[SchematicItem]) -> Netlist {
    let graph = crate::sim::graph::build_network_graph(items, 0);
    let n = graph.num_nodes();
    let mut parent: Vec<usize> = (0..n).collect();
    for (u, adj) in graph.base_adj.iter().enumerate() {
        for &v in adj {
            union(&mut parent, u, v);
        }
    }

    let mut seeds: Vec<(usize, Conductor)> = Vec::new();
    let mut passes: Vec<(usize, usize, usize)> = Vec::new();
    for (idx, item) in items.iter().enumerate() {
        let Some(nodes) = graph.item_pin_nodes.get(&idx) else {
            continue;
        };
        // De um símbolo que é só desenho não se sabe que bornes liga.
        let known = crate::symbols::symbol_of(item);
        let Some(sym) = known.filter(|_| !crate::symbols::identity::is_drawing(item)) else {
            continue;
        };
        let labels: Vec<String> = sym.world_pins(item).into_iter().map(|p| p.1).collect();
        if names_lines(item.tipo) {
            for (k, label) in labels.iter().enumerate() {
                if let (Some(c), Some(&node)) = (Conductor::from_supply_pin(label), nodes.get(k)) {
                    seeds.push((node, c));
                }
            }
            continue;
        }
        // Os bornes 1 e 2 de um transformador são as pontas de um enrolamento, não um contacto.
        if item.tipo == TRANSFORMER {
            continue;
        }
        for (a, b) in pass_through_pairs(&labels) {
            if let (Some(&na), Some(&nb)) = (nodes.get(a), nodes.get(b)) {
                if labels[a].trim().eq_ignore_ascii_case(labels[b].trim()) {
                    // Um borne de régua é sempre o mesmo ponto.
                    union(&mut parent, na, nb);
                } else {
                    passes.push((idx, na, nb));
                }
            }
        }
    }
    let net: Vec<usize> = (0..n).map(|node| find(&mut parent, node)).collect();
    Netlist {
        graph,
        net,
        seeds,
        passes,
    }
}

/// Papel de cada fio e de cada nó de ligação, pelo id do item.
///
/// Cada linha segue da alimentação pelos fios e, a partir daí, uma peça de cada vez: uma rede
/// fica com a linha que lá chega primeiro. Assim, o que se junta mais à frente (um ponto de
/// estrela, dois contactores de inversão) não apaga a cor do que está para trás.
pub fn compute_roles(items: &[SchematicItem]) -> HashMap<i32, Conductor> {
    let Netlist {
        graph,
        net,
        seeds,
        passes,
    } = netlist(items);

    // Uma rede com duas linhas diferentes é um curto: fica sem papel, e não o passa adiante.
    let mut by_net: HashMap<usize, Option<Conductor>> = HashMap::new();
    for (node, c) in seeds {
        by_net
            .entry(net[node])
            .and_modify(|e| {
                if *e != Some(c) {
                    *e = None;
                }
            })
            .or_insert(Some(c));
    }
    loop {
        let mut reached: HashMap<usize, Vec<Arrival>> = HashMap::new();
        for &(part, a, b) in &passes {
            for (from, to) in [(net[a], net[b]), (net[b], net[a])] {
                if let (Some(Some(conductor)), false) =
                    (by_net.get(&from), by_net.contains_key(&to))
                {
                    reached.entry(to).or_default().push(Arrival {
                        conductor: *conductor,
                        part,
                        tag: items[part].tag.trim(),
                    });
                }
            }
        }
        if reached.is_empty() {
            break;
        }
        by_net.extend(reached.into_iter().map(|(to, a)| (to, settle(&a))));
    }

    let role = |node: usize| by_net.get(&net[node]).copied().flatten();
    let mut roles = HashMap::new();
    for &(item_idx, n1, _) in &graph.wire_nodes {
        if let Some(c) = role(n1) {
            roles.insert(items[item_idx].id, c);
        }
    }
    for item in items.iter().filter(|i| i.is_junction()) {
        if let Some(c) = graph.node_at(item.x1, item.y1).and_then(role) {
            roles.insert(item.id, c);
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
        // Continua a ser o mesmo fio; o número só se escreve num dos troços.
        tail.show_tag = 0;
        tail.show_value = 0;
        // Um condutor de um .qet continua a ser um só no ficheiro de origem: o troço novo
        // não se grava lá como condutor solto.
        tail.qet_uuid = item.qet_uuid.as_ref().map(|u| format!("{u}#canto"));
        (tail.x1, tail.y1) = corner;
        let head = &mut doc.items[k];
        (head.x2, head.y2) = corner;
        crate::project::numbering::share_length(head, &mut tail);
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

/// O nome de um borne: o de uma via de ar ou de óleo vem no desenho, e os outros das propriedades
/// da peça ou do símbolo.
pub(crate) fn pin_name(item: &SchematicItem, pin: usize) -> String {
    if let Some(sym) = crate::symbols::symbol_of(item) {
        return (sym.world_pins(item).into_iter().nth(pin)).map_or(String::new(), |p| p.1);
    }
    if let Some(port) = crate::symbols::pneu::classe::fluid_port_name(item, pin) {
        return port;
    }
    if let Some(name) = item.pins.get(pin).filter(|n| !n.trim().is_empty()) {
        return name.trim().to_string();
    }
    let ports = crate::symbols::pneu::classe::fluidsim_class_of(item)
        .and_then(|class| crate::symbols::pneu::svg_v1_classe(&class, false))
        .map(|(_, ports)| ports);
    if let Some(port) = ports.and_then(|p| p.into_iter().nth(pin)) {
        return port.nome;
    }
    item.symbol_id_or_slug()
        .and_then(|id| crate::symbols::canonical::global_dictionary()?.get(id))
        .and_then(|el| el.terminals.get(pin))
        .map(|t| t.name.trim().to_string())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| (pin + 1).to_string())
}

#[cfg(test)]
mod tests;
