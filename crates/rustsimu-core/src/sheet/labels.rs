//! Sítio dos textos de uma peça na folha: nomes dos bornes, etiqueta, valor e estado.
//!
//! Com a peça em pé, os textos ficam onde cada símbolo os quer (`SymbolDef::label_offset`,
//! `crate::sheet::tag::tag_position`, `crate::sheet::tag::value_label`, `pneu::symbols::posicao_rotulo`). Numa peça
//! rodada ou espelhada os textos continuam na horizontal, por isso não basta rodar-lhes o canto:
//! os nomes ficam do mesmo lado do condutor, a crescer para fora do corpo, a etiqueta passa para
//! cima (ou para a esquerda) do desenho e o valor para baixo (ou para a direita).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use crate::base::scene::{Horizontal, Place, Vertical, CHAR_WIDTH};
use crate::model::symbol::{SymbolDef, SymbolPin};
use crate::model::{transform_offset_f32, ItemSimState, SchematicItem};
use crate::symbols::svg_symbol::{get_parsed_svg, ParsedSvgSymbol, SvgShape};
use crate::symbols::{pneu, shaft_ports, symbol_of, VectorPrimitive};

/// Altura das letras dos nomes dos bornes, em unidades da folha.
pub const PIN_TEXT: f32 = 2.4;
/// A dos nomes de bornes a 3 u uns dos outros, quando os condutores ficam na vertical: cada nome tem
/// de caber entre dois condutores.
const NARROW_PIN_TEXT: f32 = 1.7;
/// Altura das letras da etiqueta.
pub const TAG_TEXT: f32 = 3.0;
/// Altura das letras do valor de uma peça e do que ela mostra durante a simulação.
pub const VALUE_TEXT: f32 = 2.7;
/// Altura das letras da leitura, dentro de um manómetro.
const READING_TEXT: f32 = 2.6;

/// A letra de uma leitura de pressão: num reservatório tem de caber na largura do corpo, e com o
/// sinal menos do vácuo tem de caber no mostrador.
pub fn reading_text(class: &str, reading: &str) -> f32 {
    let size = match crate::symbols::pneu::tratamento::e_reservatorio(class) {
        true => 2.0,
        false => (pneu::medidores::letra_da_leitura(class))
            .or_else(|| pneu::medida_oleo::letra_da_leitura(class))
            .or_else(|| pneu::sensores::letra_da_leitura(class))
            .unwrap_or(READING_TEXT),
    };
    match reading.starts_with('-') {
        true => size * 0.8,
        false => size,
    }
}

/// Meia altura de uma maiúscula em relação à altura da letra.
const HALF_CAP: f32 = 0.36;
/// Folga entre um texto e o desenho.
const GAP: f32 = 0.8;

/// Retângulo `(x0, y0, x1, y1)` em unidades.
#[derive(Debug, Clone, Copy)]
struct Area(f32, f32, f32, f32);

impl Area {
    const EMPTY: Self = Self(f32::MAX, f32::MAX, f32::MIN, f32::MIN);

    fn add(&mut self, (x, y): (f32, f32)) {
        *self = Self(self.0.min(x), self.1.min(y), self.2.max(x), self.3.max(y));
    }

    fn join(&mut self, o: Self) {
        if o.0 <= o.2 {
            self.add((o.0, o.1));
            self.add((o.2, o.3));
        }
    }

    fn turned(self, orientation: i32) -> Self {
        let mut out = Self::EMPTY;
        out.add(transform_offset_f32(self.0, self.1, orientation));
        out.add(transform_offset_f32(self.2, self.3, orientation));
        out
    }

    /// Lado por onde sai o condutor de um borne: o mais perto dele.
    fn side_of(&self, (x, y): (f32, f32)) -> Side {
        [
            (y - self.1, Side::Up),
            (self.3 - y, Side::Down),
            (x - self.0, Side::Left),
            (self.2 - x, Side::Right),
        ]
        .into_iter()
        // Num canto, o condutor é vertical.
        .reduce(|a, b| if b.0 < a.0 - 0.01 { b } else { a })
        .map_or(Side::Up, |s| s.1)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Side {
    Up,
    Down,
    Left,
    Right,
}

/// Rodada de um quarto de volta: os condutores que eram verticais ficam horizontais.
fn sideways(orientation: i32) -> bool {
    matches!(orientation.rem_euclid(8), 1 | 3 | 6 | 7)
}

fn upright(item: &SchematicItem) -> bool {
    item.orientation.rem_euclid(8) == 0
}

/// Traço de `(x0, y0)` a `(x1, y1)`, em unidades a partir da âncora.
type Segment = ((f32, f32), (f32, f32));

/// Os traços de um desenho e a caixa que os contém.
#[derive(Debug)]
struct Outline {
    area: Area,
    segments: Vec<Segment>,
}

impl Outline {
    fn new(segments: Vec<Segment>) -> Rc<Self> {
        let mut area = Area::EMPTY;
        for (a, b) in &segments {
            area.add(*a);
            area.add(*b);
        }
        Rc::new(Self { area, segments })
    }

    /// O ponto mais à esquerda entre as alturas `top` e `bottom`.
    fn left_between(&self, top: f32, bottom: f32) -> Option<f32> {
        self.segments
            .iter()
            .filter_map(|&((x0, y0), (x1, y1))| {
                if y0.max(y1) < top || y0.min(y1) > bottom {
                    return None;
                }
                if (y1 - y0).abs() < 0.001 {
                    return Some(x0.min(x1));
                }
                let at = |y: f32| x0 + (x1 - x0) * ((y - y0) / (y1 - y0)).clamp(0.0, 1.0);
                Some(at(top).min(at(bottom)))
            })
            .reduce(f32::min)
    }
}

thread_local! {
    /// Traços de cada desenho: a folha pede-os a cada imagem.
    static OUTLINES: RefCell<HashMap<(String, u32), Rc<Outline>>> = RefCell::new(HashMap::new());
}

fn svg_outline(key: &str, target_span: f32) -> Rc<Outline> {
    let id = (key.to_string(), target_span.to_bits());
    if let Some(o) = OUTLINES.with_borrow(|c| c.get(&id).cloned()) {
        return o;
    }
    let Some(svg) = get_parsed_svg(key) else {
        return Outline::new(Vec::new());
    };
    let outline = Outline::new(svg_segments(&svg, target_span));
    OUTLINES.with_borrow_mut(|c| c.insert(id, outline.clone()));
    outline
}

fn chain(points: &[(f32, f32)], closed: bool) -> Vec<Segment> {
    let mut out: Vec<Segment> = points.windows(2).map(|p| (p[0], p[1])).collect();
    if let (true, Some(first), Some(last)) = (closed, points.first(), points.last()) {
        out.push((*last, *first));
    }
    out
}

/// Os 24 vértices de uma elipse, com os quatro extremos.
fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32) -> Vec<(f32, f32)> {
    (0..24)
        .map(|i| {
            let (sin, cos) = (i as f32 * std::f32::consts::TAU / 24.0).sin_cos();
            (cx + rx * cos, cy + ry * sin)
        })
        .collect()
}

fn svg_segments(svg: &ParsedSvgSymbol, target_span: f32) -> Vec<Segment> {
    let mut out = Vec::new();
    for s in &svg.shapes {
        let (points, closed) = match s {
            SvgShape::Line { x1, y1, x2, y2, .. } => (vec![(*x1, *y1), (*x2, *y2)], false),
            SvgShape::Polyline { points } => (points.clone(), false),
            SvgShape::Polygon { points, .. } => (points.clone(), true),
            // De um borne conta só o centro: o círculo é da folha.
            SvgShape::Circle {
                cx,
                cy,
                is_terminal: true,
                ..
            } => (vec![(*cx, *cy)], true),
            SvgShape::Circle { cx, cy, r, .. } => (ellipse(*cx, *cy, *r, *r), true),
            SvgShape::Ellipse { cx, cy, rx, ry, .. } => (ellipse(*cx, *cy, *rx, *ry), true),
            SvgShape::Rect { x, y, w, h, .. } => (
                vec![(*x, *y), (x + w, *y), (x + w, y + h), (*x, y + h)],
                true,
            ),
            SvgShape::Text { x, y, .. } => (vec![(*x, *y)], true),
        };
        let points: Vec<_> = points
            .into_iter()
            .map(|(x, y)| svg.map_point(x, y, target_span))
            .collect();
        out.extend(chain(&points, closed));
    }
    out
}

/// Traços dos comandos vetoriais das peças sem SVG.
fn command_segments(cmds: &[&str]) -> Vec<Segment> {
    let mut out = Vec::new();
    for p in cmds
        .iter()
        .filter_map(|c| crate::symbols::parse_vector_cmd(c))
    {
        let (points, closed) = match p {
            VectorPrimitive::Line { x1, y1, x2, y2 } => {
                (vec![(x1 as f32, y1 as f32), (x2 as f32, y2 as f32)], false)
            }
            VectorPrimitive::Ellipse { x1, y1, x2, y2 }
            | VectorPrimitive::Arc { x1, y1, x2, y2, .. } => {
                let (rx, ry) = ((x2 - x1).abs() as f32 / 2.0, (y2 - y1).abs() as f32 / 2.0);
                let centre = ((x1 + x2) as f32 / 2.0, (y1 + y2) as f32 / 2.0);
                (ellipse(centre.0, centre.1, rx, ry), true)
            }
            VectorPrimitive::Polygon { pts } => {
                (pts.map(|p| (p.0 as f32, p.1 as f32)).to_vec(), true)
            }
            VectorPrimitive::Text { x, y, .. } => (vec![(x as f32, y as f32)], true),
        };
        let points: Vec<_> = points.iter().map(|p| (p.0 / 5.0, p.1 / 5.0)).collect();
        out.extend(chain(&points, closed));
    }
    out
}

/// Os desenhos de uma peça nativa: em repouso e acionada, no fim do movimento.
fn native_outlines(sym: &SymbolDef, item: &SchematicItem) -> [Rc<Outline>; 2] {
    let span = sym.pins.iter().map(|p| p.conn_pos.1).fold(0, i32::max) as f32;
    let span = if span > 0.0 { span } else { 12.0 };
    let end = ItemSimState {
        active: true,
        actuator_pos_permille: 1000,
        ..Default::default()
    };
    [(false, ItemSimState::default()), (true, end)].map(|(running, state)| {
        match sym.svg_for_item(item, running, &state, running) {
            Some(key) => svg_outline(&key, span),
            None => Outline::new(command_segments(if running {
                sym.active_cmds
            } else {
                sym.idle_cmds
            })),
        }
    })
}

/// Largura de uma etiqueta escrita na folha, em unidades.
pub fn tag_width(tag: &str) -> f32 {
    tag.chars().count() as f32 * TAG_TEXT * CHAR_WIDTH
}

/// Canto da etiqueta de uma peça nativa em pé: `corner`, a não ser que o texto chegasse ao desenho.
/// Nesse caso desliza para a esquerda até acabar antes dele, em repouso e acionado.
pub fn tag_clear_of_drawing(item: &SchematicItem, corner: (f32, f32)) -> (f32, f32) {
    const MARGIN: f32 = 0.45;
    let Some(sym) = symbol_of(item) else {
        return corner;
    };
    let (x, y) = (corner.0 - item.x1 as f32, corner.1 - item.y1 as f32);
    let width = tag_width(&item.tag);
    let left = native_outlines(sym, item)
        .iter()
        .filter_map(|o| o.left_between(y + 0.4, y + TAG_TEXT))
        .reduce(f32::min);
    match left {
        Some(left) if x < left && x + width > left - MARGIN => {
            (item.x1 as f32 + left - MARGIN - width, corner.1)
        }
        _ => corner,
    }
}

/// O desenho de uma peça sem rotação, em unidades a partir da âncora: a caixa, com os extremos do
/// movimento, e os bornes.
fn drawing(item: &SchematicItem) -> (Area, Vec<(f32, f32)>) {
    let mut area = Area::EMPTY;
    if let Some(sym) = symbol_of(item) {
        let pins: Vec<_> = sym
            .pins
            .iter()
            .map(|p| (p.conn_pos.0 as f32, p.conn_pos.1 as f32))
            .collect();
        pins.iter().for_each(|&p| area.add(p));
        for o in native_outlines(sym, item) {
            area.join(o.area);
        }
        return (area, pins);
    }
    let Some(class) = item.symbol_id_or_slug() else {
        return (area, Vec::new());
    };
    crate::symbols::pneu::palette::ensure_svg_registrados();
    let class = &*crate::symbols::pneu::valvulas_fixas::desenho_da_peca(item, class);
    area.join(svg_outline(class, 1.0).area);
    for end in [0, 1000] {
        if let Some(key) = crate::symbols::pneu::symbols::chave_animada(class, end) {
            area.join(svg_outline(&key, 1.0).area);
        }
    }
    for turn in [1, -1] {
        area.join(
            svg_outline(
                &crate::symbols::pneu::symbols::chave_ativa(class, turn),
                1.0,
            )
            .area,
        );
    }
    let pins = get_parsed_svg(class).map_or(Vec::new(), |svg| svg.terminals());
    (area, pins)
}

/// Onde está cada borne na folha e para que lado sai o condutor: `(0, -1)` é para cima.
pub(crate) fn pin_directions(item: &SchematicItem) -> Vec<((i32, i32), (i32, i32))> {
    let (area, pins) = drawing(item);
    pins.into_iter()
        .map(|p| {
            let (dx, dy) = match area.side_of(p) {
                Side::Up => (0, -1),
                Side::Down => (0, 1),
                Side::Left => (-1, 0),
                Side::Right => (1, 0),
            };
            (
                crate::sim::graph::terminal_world_point(item, p.0, p.1),
                crate::model::transform_offset(dx, dy, item.orientation),
            )
        })
        .collect()
}

/// Indica se o ponto `at` é de um dos bornes `range` da peça.
fn is_pin(item: &SchematicItem, range: std::ops::Range<usize>, at: (f32, f32)) -> bool {
    symbol_of(item).is_some_and(|s| {
        let mut pins = s.pins.iter().enumerate();
        pins.any(|(i, p)| range.contains(&i) && at_pin(p, at))
    })
}

fn at_pin(pin: &SymbolPin, at: (f32, f32)) -> bool {
    (pin.conn_pos.0 as f32, pin.conn_pos.1 as f32) == at
}

/// Indica se há outro borne ao lado do que está em `at`, a menos de um módulo.
fn tight(item: &SchematicItem, at: (f32, f32)) -> bool {
    symbol_of(item).is_some_and(|s| {
        s.pins.iter().any(|p| {
            let dx = (p.conn_pos.0 as f32 - at.0).abs();
            p.conn_pos.1 as f32 == at.1 && dx > 0.0 && dx < 6.0
        })
    })
}

/// Se há um borne por cima ou por baixo deste, com a peça em pé, a menos de um módulo. Só nas partes
/// elétricas dos sensores: as outras peças assim já não estão na biblioteca, e ficam como eram.
fn stacked(sym: &SymbolDef, idx: usize) -> bool {
    if !(1124..=1160).contains(&sym.tipo) {
        return false;
    }
    let (x, y) = sym.pins[idx].conn_pos;
    let near = |p: &SymbolPin| p.conn_pos.0 == x && (1..6).contains(&(p.conn_pos.1 - y).abs());
    sym.pins.iter().any(near)
}

/// Altura das letras do nome do borne `idx`.
pub fn pin_text(sym: &SymbolDef, item: &SchematicItem, idx: usize) -> f32 {
    match sideways(item.orientation) && stacked(sym, idx) {
        true => NARROW_PIN_TEXT,
        false => PIN_TEXT,
    }
}

/// Nome de um borne em `pin` cujo canto, com a peça em pé, é `corner`.
fn turned_pin_label(
    item: &SchematicItem,
    area: Area,
    pin: (f32, f32),
    corner: (f32, f32),
    chars: usize,
) -> Place {
    let turn = |x, y| {
        let (x, y) = transform_offset_f32(x, y, item.orientation);
        (item.x1 as f32 + x, item.y1 as f32 + y)
    };
    let towards = |from: f32, to: f32| {
        if to >= from {
            Horizontal::Left
        } else {
            Horizontal::Right
        }
    };
    let half_h = HALF_CAP * PIN_TEXT;
    let width = chars as f32 * PIN_TEXT * CHAR_WIDTH;
    let side = match item.tipo {
        // O contacto do termóstato: o condutor desce, mas o borne fica mais perto do lado direito.
        1014 if pin.1 > 0.0 => Side::Down,
        _ => area.side_of(pin),
    };
    let mut corner = corner;
    let mut beside_pin = false;
    if matches!(side, Side::Up | Side::Down) {
        let mid = corner.1 + 0.6 * PIN_TEXT;
        let via = crate::symbols::first_fluid_port(item.tipo)
            .is_some_and(|n| is_pin(item, n..usize::MAX, pin));
        beside_pin = matches!(item.tipo, 7576 | 7588 | 10500..=10509 | 10550) && !via;
        if beside_pin {
            // Solenoides, vacuostato e régua do atuador linear: o corpo começa logo a seguir ao
            // borne, e o nome fica à altura deste, ao lado.
            let left = corner.0 + width / 2.0 < pin.0 - 1.0;
            corner = (
                pin.0 + if left { -1.0 - width } else { 1.0 },
                pin.1 - 0.6 * PIN_TEXT,
            );
        } else if (side == Side::Down && mid < area.1 + 1.0)
            || (side == Side::Up && mid > area.3 - 1.0)
        {
            // Alimentações: o nome fica na ponta oposta ao borne, para lá do círculo.
            let (edge, out) = if side == Side::Down {
                (area.1, -1.0)
            } else {
                (area.3, 1.0)
            };
            let (x, y) = turn(pin.0, edge + out * 0.5);
            let (fx, fy) = turn(pin.0, edge + out);
            return if sideways(item.orientation) {
                Place::level(x, y, towards(x, fx))
            } else {
                let y = y + (fy - y).signum() * half_h;
                Place::level(x, y, Horizontal::Center)
            };
        }
    }
    let mid = (corner.0 + width / 2.0, corner.1 + 0.6 * PIN_TEXT);
    if !sideways(item.orientation) {
        // Espelho ou meia volta: o mesmo retângulo, do outro lado.
        let (x, y) = turn(corner.0, mid.1);
        let (far, _) = turn(corner.0 + width, mid.1);
        return Place::level(x, y, towards(x, far));
    }
    let right = if mid.0 >= pin.0 { 1.0 } else { -1.0 };
    let below = if mid.1 >= pin.1 { 1.0 } else { -1.0 };
    match side {
        // O condutor fica horizontal: o nome por cima ou por baixo dele, a acabar onde acabava do
        // lado do corpo e a crescer para fora.
        side @ (Side::Up | Side::Down) => {
            let inwards = if side == Side::Up { 1.0 } else { -1.0 };
            let (gap, inner) = if tight(item, pin) {
                // Bornes juntos: o nome encosta ao seu condutor, já por fora dos círculos.
                (0.4, pin.1 - inwards * GAP)
            } else if beside_pin {
                (GAP, pin.1)
            } else {
                (GAP + 0.25, mid.1 + inwards * half_h)
            };
            let across = pin.0 + right * (gap + half_h);
            let (x, y) = turn(across, inner);
            let (out, _) = turn(across, inner - inwards);
            Place::level(x, y, towards(x, out))
        }
        // O condutor fica vertical: o nome ao lado, junto do borne.
        side => {
            let inwards = if side == Side::Left { 1.0 } else { -1.0 };
            let narrow = symbol_of(item)
                .and_then(|s| Some((s, s.pins.iter().position(|p| at_pin(p, pin))?)))
                .is_some_and(|(s, idx)| stacked(s, idx));
            let gap = if narrow { 0.45 } else { GAP + 0.2 };
            let (x, y) = turn(pin.0 + inwards * half_h, pin.1 + below * gap);
            let (line, _) = turn(pin.0, pin.1);
            Place::level(x, y, towards(line, x))
        }
    }
}

/// Nome do borne `idx` de uma peça nativa.
pub fn pin_label(sym: &SymbolDef, item: &SchematicItem, idx: usize, text: &str) -> Place {
    let (ax, ay) = (item.x1 as f32, item.y1 as f32);
    // O sinal de um polo CC fica centrado no círculo.
    if let Some((x, y)) = sym.sign_center(idx, text) {
        let (x, y) = transform_offset_f32(x as f32, y as f32, item.orientation);
        return Place::level(ax + x, ay + y, Horizontal::Center);
    }
    let (x, y) = sym.label_offset(idx);
    let corner = (x as f32 + 0.4, y as f32 - 0.5);
    let pin = sym.pins[idx].conn_pos;
    let pin = (pin.0 as f32, pin.1 as f32);
    if upright(item) {
        // Peças cujo corpo começa logo a seguir ao borne: o nome fica ao lado do condutor que chega,
        // para lá do círculo do borne.
        let electric = crate::symbols::first_fluid_port(sym.tipo).is_none_or(|n| idx < n);
        let (px, py) = (ax + pin.0, ay + pin.1);
        match sym.tipo {
            10500..=10509 if electric => {
                return Place::level(px - GAP, py - 1.2, Horizontal::Right)
            }
            7576 | 7588 if electric => return Place::level(px + GAP, py - 1.2, Horizontal::Left),
            10550 => return Place::level(px + GAP, py + 1.2, Horizontal::Left),
            _ => {}
        }
        return Place::corner(ax + corner.0, ay + corner.1);
    }
    turned_pin_label(item, drawing(item).0, pin, corner, text.chars().count())
}

/// Bornes elétricos de uma peça de fluidos: o nome vem das propriedades.
pub fn fluid_pin_labels(item: &SchematicItem) -> Vec<(String, Place)> {
    let names = crate::symbols::pneu::svg_editaveis::rotulos_eletricos_da_peca(item);
    if names.is_empty() {
        return Vec::new();
    }
    let area = drawing(item).0;
    names
        .into_iter()
        .map(|(name, (x, y))| {
            let corner = (x as f32 + 0.4, y as f32 - 0.5);
            let place = if upright(item) {
                Place::corner(item.x1 as f32 + corner.0, item.y1 as f32 + corner.1)
            } else {
                // O canto do nome fica uma unidade à direita e acima do borne.
                let pin = (x as f32 - 1.0, y as f32 + 1.0);
                turned_pin_label(item, area, pin, corner, name.chars().count())
            };
            (name, place)
        })
        .collect()
}

/// Lugar de um texto encostado a um lado de uma peça rodada, por fora do desenho e dos nomes dos
/// bornes, e afastado dos condutores que saem por esse lado.
fn beside(item: &SchematicItem, side: Side, chars: usize) -> Place {
    let (ax, ay) = (item.x1 as f32, item.y1 as f32);
    let (local, pins) = drawing(item);
    let drawn = local.turned(item.orientation);
    let mut area = drawn;
    let mut keep = |place: Place, chars: usize| {
        let (x, y) = place.top_left(chars, PIN_TEXT);
        let (x, y) = (x - ax, y - ay);
        area.add((x, y));
        area.add((x + chars as f32 * PIN_TEXT * CHAR_WIDTH, y + PIN_TEXT));
    };
    if let Some(sym) = symbol_of(item) {
        for (idx, name, _) in sym.world_pins(item) {
            if item.pin_visibility.get(idx).copied().unwrap_or(1) == 1 {
                keep(pin_label(sym, item, idx, &name), name.chars().count());
            }
        }
    } else {
        for (name, place) in fluid_pin_labels(item) {
            keep(place, name.chars().count());
        }
    }
    // Condutores que saem por este lado.
    let exits = || {
        pins.iter()
            .filter(|p| local.side_of(**p) == side_before(side, item.orientation))
            .map(|p| transform_offset_f32(p.0, p.1, item.orientation))
    };
    let width = chars as f32 * TAG_TEXT * CHAR_WIDTH;
    match side {
        Side::Up | Side::Down => {
            let crossed = exits().any(|p| p.0 > drawn.0 - GAP && p.0 < drawn.0 + width + GAP);
            let (x, h) = if crossed {
                let first = exits().map(|p| p.0).fold(f32::MAX, f32::min);
                (first - GAP, Horizontal::Right)
            } else {
                (drawn.0, Horizontal::Left)
            };
            let (y, v) = if side == Side::Up {
                (area.1 - 0.6, Vertical::Bottom)
            } else {
                (area.3 + 0.4, Vertical::Top)
            };
            Place {
                x: ax + x,
                y: ay + y,
                h,
                v,
            }
        }
        Side::Left | Side::Right => {
            let middle = (drawn.1 + drawn.3) / 2.0;
            let y = [0.0, 3.0, -3.0, 6.0, -6.0]
                .into_iter()
                .map(|d| middle + d)
                .find(|y| exits().all(|p| (p.1 - y).abs() > TAG_TEXT * HALF_CAP + 0.6))
                .unwrap_or(area.1 - TAG_TEXT);
            if side == Side::Left {
                Place::level(ax + area.0 - GAP, ay + y, Horizontal::Right)
            } else {
                Place::level(ax + area.2 + GAP, ay + y, Horizontal::Left)
            }
        }
    }
}

/// O lado do desenho em pé que a rotação leva para `side`.
fn side_before(side: Side, orientation: i32) -> Side {
    [
        (Side::Up, (0.0, -1.0)),
        (Side::Down, (0.0, 1.0)),
        (Side::Left, (-1.0, 0.0)),
        (Side::Right, (1.0, 0.0)),
    ]
    .into_iter()
    .find(|(_, (x, y))| {
        let (x, y) = transform_offset_f32(*x, *y, orientation);
        side == match (x as i32, y as i32) {
            (0, -1) => Side::Up,
            (0, 1) => Side::Down,
            (-1, 0) => Side::Left,
            _ => Side::Right,
        }
    })
    .map_or(side, |s| s.0)
}

/// Centro e ângulo, em graus, das letras do próprio símbolo (`M 3~`, o número de uma via) numa peça
/// rodada ou espelhada: ocupam o mesmo espaço do desenho e nunca ficam de pernas para o ar.
///
/// `at` é o ponto do texto já rodado, `top` a distância dele ao topo das letras sem rotação e
/// `size` a altura da letra, na mesma medida.
pub fn symbol_text(
    at: (f32, f32),
    top: f32,
    size: f32,
    chars: usize,
    rotation: f32,
    orientation: i32,
) -> ((f32, f32), f32) {
    let (sin, cos) = rotation.to_radians().sin_cos();
    let (cx, cy) = (chars as f32 * size * CHAR_WIDTH / 2.0, top + 0.42 * size);
    let (dx, dy) = transform_offset_f32(cx * cos - cy * sin, cx * sin + cy * cos, orientation);
    let (ux, uy) = transform_offset_f32(cos, sin, orientation);
    let angle = uy.atan2(ux).to_degrees().round();
    // De baixo para cima, ou da esquerda para a direita.
    let angle = (angle + 90.0).rem_euclid(180.0) - 90.0;
    ((at.0 + dx, at.1 + dy), angle)
}

/// Altura das letras de um comando `TEXT`, em unidades.
pub const COMMAND_TEXT: f32 = 3.2;

/// Centro das letras de um comando `TEXT`, em unidades a partir da âncora, já rodado.
pub fn command_text(x: i32, y: i32, chars: usize, orientation: i32) -> (f32, f32) {
    transform_offset_f32(
        x as f32 / 5.0 - 1.2 + chars as f32 * COMMAND_TEXT * CHAR_WIDTH / 2.0,
        y as f32 / 5.0 - 1.0 + 0.6 * COMMAND_TEXT,
        orientation,
    )
}

/// Etiqueta (`-KM1`) de uma peça nativa ou de fluidos. `text` é o que se escreve.
pub fn tag(item: &SchematicItem, text: &str) -> Place {
    if upright(item) {
        let (x, y) = if symbol_of(item).is_some() {
            crate::sheet::tag::tag_position(item)
        } else {
            let (x, y) = crate::symbols::pneu::symbols::posicao_rotulo(item);
            ((item.x1 + x) as f32, (item.y1 + y) as f32)
        };
        return Place::corner(x, y);
    }
    let side = match sideways(item.orientation) {
        true => off_shaft(item, [Side::Up, Side::Left]),
        false => off_shaft(item, [Side::Left, Side::Up]),
    };
    beside(item, side, text.chars().count())
}

/// O primeiro destes lados por onde não sai o veio da peça, onde está outra encostada.
fn off_shaft(item: &SchematicItem, sides: [Side; 2]) -> Side {
    let taken = |side: Side| {
        let area = drawing(item).0.turned(item.orientation);
        shaft_ports(item).iter().any(|&(x, y)| {
            let (x, y) = transform_offset_f32(x as f32, y as f32, item.orientation);
            area.side_of((x, y)) == side
        })
    };
    sides[usize::from(taken(sides[0]))]
}

/// Valor da peça, e o sítio onde se escreve.
pub fn value(item: &SchematicItem) -> (Place, String) {
    let (x, y, text) = crate::sheet::tag::value_label(item);
    (status(item, (x, y), &text), text)
}

/// Texto do estado na simulação (tempo, sentido do motor, posição), que toma o lugar do valor.
/// `corner` é o canto com a peça em pé.
pub fn status(item: &SchematicItem, corner: (f32, f32), text: &str) -> Place {
    if upright(item) {
        return Place::corner(corner.0, corner.1);
    }
    let side = match sideways(item.orientation) {
        true => off_shaft(item, [Side::Down, Side::Right]),
        false => off_shaft(item, [Side::Right, Side::Down]),
    };
    beside(item, side, text.chars().count())
}

/// Alturas das letras que se escolhem com um toque (unidades do mundo).
pub const TEXT_SIZES: [f32; 4] = [2.4, 3.2, 4.8, 6.4];
