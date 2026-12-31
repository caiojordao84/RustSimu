//! Edição da folha sem interface: o que está debaixo do dedo, encaixe nos bornes,
//! colocação de peças e traçado de fios.

pub mod align;
pub mod circuits;
pub mod drag;
pub mod properties;
pub mod selection;
pub mod splice;
mod tags;
pub mod transform;

use crate::model::{
    transform_offset, transform_offset_f32, SchematicDocument, SchematicItem, SheetImage, SINAL,
};
use crate::symbols::identity::item_bounds;
use crate::symbols::params::{self, supply::PRESSURE};
use crate::symbols::{
    classify_apparatus_role, detect_contact_kind, find_occupied_sequences_for_tag, find_symbol,
    next_sequential_tag_for_prefix, next_sequential_tag_for_role, symbol_of,
};

/// Ponto da grelha de 3 u mais próximo.
pub fn snap_to_grid(wx: f32, wy: f32) -> (i32, i32) {
    let sx = ((wx / 3.0).round() as i32) * 3;
    let sy = ((wy / 3.0).round() as i32) * 3;
    (sx, sy)
}

/// Com "Ajustar à grade" ligado, o ponto da grelha mais próximo; desligado, a unidade mais
/// próxima.
pub fn snap_point(wx: f32, wy: f32, on: bool) -> (i32, i32) {
    if on {
        snap_to_grid(wx, wy)
    } else {
        (wx.round() as i32, wy.round() as i32)
    }
}

/// Ponto de ligação mais próximo (borne, ponta de cabo ou nó) a menos de `reach`.
pub fn nearest_connection(
    items: &[SchematicItem],
    wx: f32,
    wy: f32,
    reach: f32,
) -> Option<(i32, i32)> {
    let (cx, cy) = (wx.round() as i32, wy.round() as i32);
    let margin = 6.max(reach.ceil() as i32);
    let mut points = Vec::new();
    for item in items.iter().filter(|i| !i.is_graphic()) {
        if item.is_wire() {
            points.extend([(item.x1, item.y1), (item.x2, item.y2)]);
        } else if item.is_junction() {
            points.push((item.x1, item.y1));
        } else {
            let (x1, y1, x2, y2) = item_bounds(item);
            if (x1 - margin..=x2 + margin).contains(&cx)
                && (y1 - margin..=y2 + margin).contains(&cy)
            {
                points.extend(crate::sim::graph::item_pin_points(item));
            }
        }
    }
    points
        .into_iter()
        .map(|p| ((p.0 as f32 - wx).hypot(p.1 as f32 - wy), p))
        .filter(|(distance, _)| *distance <= reach)
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, p)| p)
}

fn point_near_segment(x1: i32, y1: i32, x2: i32, y2: i32, wx: i32, wy: i32, tol: f32) -> bool {
    let dx = (x2 - x1) as f32;
    let dy = (y2 - y1) as f32;
    let len_sq = dx * dx + dy * dy;
    if len_sq >= 1.0 {
        let t = (((wx - x1) as f32) * dx + ((wy - y1) as f32) * dy) / len_sq;
        if (0.0..=1.0).contains(&t) {
            let px = x1 as f32 + t * dx;
            let py = y1 as f32 + t * dy;
            return ((wx as f32 - px).powi(2) + (wy as f32 - py).powi(2)).sqrt() <= tol;
        }
        false
    } else {
        (wx - x1).abs() <= tol as i32 && (wy - y1).abs() <= tol as i32
    }
}

pub fn item_hits_point(item: &SchematicItem, wx: i32, wy: i32) -> bool {
    if item.is_wire() || item.tipo == 1 || item.is_cable() {
        return point_near_segment(item.x1, item.y1, item.x2, item.y2, wx, wy, 3.0);
    }
    if let Some(sym) = symbol_of(item) {
        let (bx1, by1, bx2, by2) = (
            sym.bounds.0 / 5,
            sym.bounds.1 / 5,
            sym.bounds.2 / 5,
            sym.bounds.3 / 5,
        );
        let (p1x, p1y) = transform_offset(bx1, by1, item.orientation);
        let (p2x, p2y) = transform_offset(bx2, by2, item.orientation);
        let min_x = (item.x1 + p1x.min(p2x)) - 3;
        let max_x = (item.x1 + p1x.max(p2x)) + 3;
        let min_y = (item.y1 + p1y.min(p2y)) - 3;
        let max_y = (item.y1 + p1y.max(p2y)) + 3;
        return wx >= min_x && wx <= max_x && wy >= min_y && wy <= max_y;
    }
    if let Some(qet_type) = item.symbol_id_or_slug() {
        crate::symbols::pneu::palette::ensure_svg_registrados();
        let drawing = crate::symbols::pneu::valvulas_fixas::desenho_da_peca(item, qet_type);
        if let Some(parsed) = crate::symbols::svg_symbol::get_parsed_svg(&drawing) {
            let (vx, vy, vw, vh) = parsed.view_box;
            let s = parsed.scale_factor();
            let (scale_vx, scale_vy, scale_vw, scale_vh) = (vx * s, vy * s, vw * s, vh * s);
            let (p1x, p1y) = transform_offset_f32(scale_vx, scale_vy, item.orientation);
            let (p2x, p2y) =
                transform_offset_f32(scale_vx + scale_vw, scale_vy + scale_vh, item.orientation);
            let min_x = item.x1 + p1x.min(p2x).round() as i32 - 4;
            let max_x = item.x1 + p1x.max(p2x).round() as i32 + 4;
            let min_y = item.y1 + p1y.min(p2y).round() as i32 - 4;
            let max_y = item.y1 + p1y.max(p2y).round() as i32 + 4;
            return wx >= min_x && wx <= max_x && wy >= min_y && wy <= max_y;
        }
        return (wx - item.x1).abs() <= 6 && (wy - item.y1).abs() <= 6;
    }
    if item.is_junction() {
        return (wx - item.x1).abs() <= 3 && (wy - item.y1).abs() <= 3;
    }
    if item.is_graphic_object() || item.tipo == 8 {
        let (min_x, min_y, max_x, max_y) = item_bounds(item);
        return wx >= min_x && wx <= max_x && wy >= min_y && wy <= max_y;
    }
    (wx - item.x1).abs() <= 6 && (wy - item.y1).abs() <= 6
}

/// Lista todos os itens sob `(wx, wy)` na ordem visual de cima para baixo:
/// elementos/textos -> cabos -> objetos vetoriais de fundo.
pub fn hit_test_all(items: &[SchematicItem], wx: i32, wy: i32) -> Vec<i32> {
    let mut hits = Vec::new();
    for item in items.iter().rev() {
        if item.in_front() && item_hits_point(item, wx, wy) {
            hits.push(item.id);
        }
    }
    for item in items.iter().rev() {
        if !item.is_wire() && !item.is_graphic_object() && item_hits_point(item, wx, wy) {
            hits.push(item.id);
        }
    }
    for item in items.iter().rev() {
        if item.is_wire() && item_hits_point(item, wx, wy) {
            hits.push(item.id);
        }
    }
    for item in items.iter().rev() {
        if item.is_graphic_object() && !item.in_front() && item_hits_point(item, wx, wy) {
            hits.push(item.id);
        }
    }
    hits
}

/// Alt + clique: o que está debaixo de `(wx, wy)` a seguir ao selecionado, para chegar a
/// uma peça tapada por outra; sem seleção ali, a segunda de cima.
pub fn cycle_hit(items: &[SchematicItem], selected: Option<i32>, wx: i32, wy: i32) -> Option<i32> {
    let hits = hit_test_all(items, wx, wy);
    match hits.len() {
        0 => None,
        1 => Some(hits[0]),
        n => {
            let next = selected
                .and_then(|sel| hits.iter().position(|&id| id == sel))
                .map_or(1, |pos| (pos + 1) % n);
            Some(hits[next])
        }
    }
}

/// Shift ao desenhar uma forma: a linha fica horizontal, vertical ou a 45°, e o retângulo
/// ou o círculo ficam quadrados. Devolve o ponto final.
pub fn constrain_shape(line: bool, from: (i32, i32), to: (i32, i32), shift: bool) -> (i32, i32) {
    let ((sx, sy), (tx, ty)) = (from, to);
    if !shift {
        return (tx, ty);
    }
    let (dx, dy) = (tx - sx, ty - sy);
    if line {
        let (adx, ady) = (dx.abs(), dy.abs());
        if adx >= ady * 2 {
            (tx, sy)
        } else if ady >= adx * 2 {
            (sx, ty)
        } else {
            let d = adx.max(ady);
            (sx + dx.signum() * d, sy + dy.signum() * d)
        }
    } else {
        let side = dx.abs().max(dy.abs());
        (
            sx + if dx >= 0 { side } else { -side },
            sy + if dy >= 0 { side } else { -side },
        )
    }
}

/// Para onde vai a ponta de `item` levada a `to`, com a outra em `from`: como em
/// [`constrain_shape`] e, numa imagem, na proporção dela.
pub fn stretched_end(
    item: &SchematicItem,
    from: (i32, i32),
    to: (i32, i32),
    shift: bool,
) -> (i32, i32) {
    let ratio = item.image_box_ratio().filter(|_| item.keeps_ratio());
    let Some(ratio) = ratio else {
        let line = item.tipo == 1 || item.is_cable();
        return constrain_shape(line, from, to, shift && !item.is_image());
    };
    let (dx, dy) = ((to.0 - from.0) as f32, (to.1 - from.1) as f32);
    let least = crate::symbols::grid_norm::GRID_STEP as f32 * 2.0;
    let width = dx.abs().max(dy.abs() * ratio).max(least);
    let side = |d: f32, size: f32| (size * if d < 0.0 { -1.0 } else { 1.0 }).round() as i32;
    (from.0 + side(dx, width), from.1 + side(dy, width / ratio))
}

/// As figuras, as imagens, os cabos e os fios esticam-se por uma ponta.
pub fn can_stretch(item: &SchematicItem) -> bool {
    let wire = item.is_wire() && !item.is_hose_trunk() && !item.is_hose_port();
    item.is_vector_graphic() || item.is_image() || item.is_cable() || wire
}

/// A ponta da figura, do cabo ou do fio `item` a menos de `reach` de `(x, y)`: 0 a primeira, 1 a
/// segunda. Numa figura pequena as pontas não se separam do resto: pega-se nela inteira.
pub fn held_end(item: &SchematicItem, x: f32, y: f32, reach: f32) -> Option<usize> {
    if !can_stretch(item) {
        return None;
    }
    let far = |(ex, ey): (i32, i32)| (ex as f32 - x).hypot(ey as f32 - y);
    let ends = [(item.x1, item.y1), (item.x2, item.y2)];
    let size = (item.x2 - item.x1) as f32;
    let size = size.hypot((item.y2 - item.y1) as f32);
    let near = usize::from(far(ends[1]) < far(ends[0]));
    (far(ends[near]) <= reach && size > 3.0 * reach).then_some(near)
}

/// O elemento, cabo ou objeto vetorial mais acima sob `(wx, wy)`.
pub fn hit_test(items: &[SchematicItem], wx: i32, wy: i32) -> Option<i32> {
    hit_test_all(items, wx, wy).into_iter().next()
}

/// Coloca uma peça da biblioteca nativa e devolve o seu id. Um aparelho recebe a TAG
/// seguinte; um contacto fica com a do aparelho a que pertence.
pub fn place_native(
    doc: &mut SchematicDocument,
    tipo: i32,
    (x, y): (i32, i32),
    orientation: i32,
    auto_connect: bool,
) -> Option<i32> {
    let sym = find_symbol(tipo)?;
    let item = sym.instantiate(0, x, y, orientation);
    place_symbol(doc, &sym, item, auto_connect)
}

/// Coloca um símbolo de uma biblioteca do utilizador, com as regras da peça nossa que ele é.
fn place_user(
    doc: &mut SchematicDocument,
    id: &str,
    (x, y): (i32, i32),
    orientation: i32,
    auto_connect: bool,
) -> Option<i32> {
    let definition = crate::library::libraries::known(id)?;
    let mut item = definition.def().instantiate(0, x, y, orientation);
    item.library = Some(definition.link());
    place_symbol(doc, definition.def(), item, auto_connect)
}

fn place_symbol(
    doc: &mut SchematicDocument,
    sym: &crate::model::symbol::SymbolDef,
    mut item: SchematicItem,
    auto_connect: bool,
) -> Option<i32> {
    let new_id = doc.next_id();
    item.id = new_id;
    let role = classify_apparatus_role(item.tipo);

    if role.is_independent_apparatus() {
        // Aparelhos primários (bobinas, disjuntores, botões, motores, sinaleiros...)
        // recebem tag sequencial automática entre elementos do mesmo tipo: -KM1, -KM2, -S1, -S2, etc.
        let prefix = if sym.default_tag.is_empty() {
            "-K"
        } else {
            sym.default_tag
        };
        item.tag = next_sequential_tag_for_role(&doc.items, role, prefix);
    } else if role.is_subordinate_contact() {
        // Contatos subordinados (contatores de força, contatos auxiliares NA/NF, temporizados, térmicos)
        // Devem se vincular ao aparelho pai correspondente existente no esquema, se houver
        if let Some(parent_role) = role.required_parent_role() {
            let parent_item = doc.items.iter().rfind(|i| {
                classify_apparatus_role(i.tipo) == parent_role && !i.tag.trim().is_empty()
            });
            if let Some(parent) = parent_item {
                item.tag = parent.tag.clone();
            } else if !sym.default_tag.is_empty() {
                item.tag = format!("{}1", sym.default_tag.trim());
            }
        }

        // Para contatos auxiliares NA/NF com numeração sequencial de bornes IEC:
        if let Some(kind) = detect_contact_kind(item.tipo, &sym.pins) {
            let occupied = find_occupied_sequences_for_tag(&doc.items, &item.tag, None);
            if !occupied.is_empty() {
                let next_seq = (1..=9).find(|d| !occupied.contains(d)).unwrap_or(1);
                let new_pins = kind.generate_pins(next_seq);
                for (idx, p_val) in new_pins.into_iter().enumerate() {
                    if idx < item.pins.len() {
                        item.pins[idx] = p_val;
                    }
                }
            }
        }
    } else if crate::symbols::identity::is_drawing(&item) {
        item.tag = next_sequential_tag_for_prefix(&doc.items, sym.default_tag);
    }

    // Autoconectar terminais alinhados (padrão ativado)
    if auto_connect {
        let pins = sym.world_pins(&item);
        for (_, _, (px, py)) in pins {
            let hits_wire = doc.items.iter().any(|other| {
                if other.is_wire() {
                    (other.x1 == px && other.y1 == py) || (other.x2 == px && other.y2 == py)
                } else {
                    false
                }
            });
            if hits_wire {
                // A peça ainda não está na folha: o seu número não pode ir para o nó.
                let junc_id = doc.next_id().max(new_id + 1);
                doc.items.push(SchematicItem::new_junction(junc_id, px, py));
            }
        }
    }

    doc.items.push(item);
    if auto_connect {
        crate::editing::splice::settle_part(doc, new_id);
    }
    Some(new_id)
}

/// Coloca uma peça da biblioteca, venha de onde vier, e devolve o seu id. Com `auto_connect` desligado, uma peça nativa posta sobre bornes
/// não fica ligada a eles nem corta os fios por baixo ("Autoconectar fios ao posicionar sobre terminais").
pub fn place_part_wired(
    doc: &mut SchematicDocument,
    part: &crate::library::LibraryPart,
    at: (i32, i32),
    orientation: i32,
    auto_connect: bool,
) -> Option<i32> {
    use crate::library::LibraryPart as P;
    match part {
        P::Native(tipo) => place_native(doc, *tipo, at, orientation, auto_connect),
        P::User(id) => place_user(doc, id, at, orientation, auto_connect),
        P::Fluid(id) | P::Qet(id) => {
            let (id, _) = place_by_id(doc, id, at, orientation)?;
            if auto_connect {
                crate::editing::splice::settle_part(doc, id);
            }
            Some(id)
        }
    }
}

/// O que [`place_by_id`] colocou.
pub enum Placed {
    /// Válvula configurável: a configuração vai no `qet_type` (ver [`crate::symbols::pneu::valvula`]).
    Valve(crate::symbols::pneu::valvula::ConfigValvula),
    Fluid(&'static crate::symbols::dictionary::CanonicalConcept),
    Qet(&'static crate::symbols::canonical::CanonicalElement),
}

/// Coloca uma válvula configurável, uma peça de fluidos ou um símbolo do QElectroTech.
pub fn place_by_id(
    doc: &mut SchematicDocument,
    symbol_id: &str,
    at: (i32, i32),
    orientation: i32,
) -> Option<(i32, Placed)> {
    let (mut item, placed) = if crate::symbols::pneu::valvula::e_configuravel(symbol_id) {
        configurable_valve(symbol_id)?
    } else {
        // FluidSIM v1: symbol_id é a classe (PVWM8, PAL1, …).
        let dict = crate::symbols::dictionary::global_concept_dictionary();
        match dict.get_by_fluidsim_class(symbol_id) {
            Some(concept) => fluid_part(symbol_id, concept),
            None => library_part(symbol_id)?,
        }
    };
    let prefix = std::mem::take(&mut item.tag);
    let same = doc.items.iter().filter(|i| i.tag.starts_with(&prefix));
    item.tag = format!("{prefix}{}", same.count() + 1);
    item.id = doc.next_id();
    (item.x1, item.y1) = at;
    if matches!(placed, Placed::Fluid(_)) {
        (item.x2, item.y2) = at;
    }
    item.orientation = orientation;
    item.symbol_state = Some('0');
    let id = item.id;
    doc.items.push(item);
    Some((id, placed))
}

/// Uma peça na origem, com os bornes sem nome. Em `tag` fica só o prefixo.
fn blank_part(tipo: i32, prefix: &str) -> SchematicItem {
    let mut item = SchematicItem::new_symbol(0, tipo, 0, 0, prefix);
    item.pins = Default::default();
    item
}

fn name_pins<'a>(item: &mut SchematicItem, names: impl Iterator<Item = &'a String>) {
    for (pin, name) in item.pins.iter_mut().zip(names) {
        pin.clone_from(name);
    }
}

fn configurable_valve(code: &str) -> Option<(SchematicItem, Placed)> {
    let cfg = crate::symbols::pneu::valvula::ConfigValvula::de_codigo(code)?;
    let mut item = blank_part(20000, "1V");
    item.qet_type = Some(code.to_string());
    item.symbol_id = Some(code.to_string());
    // As casas 7 e 8 dos pinos guardam os vínculos elétricos.
    name_pins(&mut item, cfg.bornes().iter().take(7));
    Some((item, Placed::Valve(cfg)))
}

fn fluid_part(
    class: &str,
    concept: &'static crate::symbols::dictionary::CanonicalConcept,
) -> (SchematicItem, Placed) {
    crate::symbols::pneu::palette::ensure_svg_registrados();
    // As peças de comando elétrico do FluidSIM têm equivalente nativo, que é
    // o que o simulador elétrico conhece.
    let native = concept.cade_tipo;
    let mut item = blank_part(native.unwrap_or(20000), &concept.default_tag_prefix);
    item.value = crate::symbols::pneu::valor_inicial(class).to_string();
    // As casas 7 e 8 dos pinos guardam os vínculos elétricos de quem os tem.
    let links = crate::symbols::pneu::vinculos_da_classe(class).is_some();
    let named = if links { 7 } else { item.pins.len() };
    name_pins(&mut item, concept.canonical_pins.iter().take(named));
    item.qet_type = native.is_none().then(|| class.to_string());
    item.symbol_id = item.qet_type.clone();
    item.concept_id = Some(concept.concept_id.clone());
    // Sem pressão escrita, uma peça vale 0,6 MPa: as que começam noutra têm de a levar.
    let pressure = params::of_part(class).and_then(|p| p.param(PRESSURE));
    if pressure.is_some_and(|p| params::text(&item, p) != p.start()) {
        params::set(&mut item, PRESSURE, "");
    }
    (item, Placed::Fluid(concept))
}

fn library_part(symbol_id: &str) -> Option<(SchematicItem, Placed)> {
    use crate::symbols::pneu;
    let el = crate::symbols::canonical::global_dictionary()?.get_by_id(symbol_id)?;
    // Uma peça nossa tem o tipo no princípio do nome: `9000_…`.
    let number = el
        .slug
        .split('_')
        .next()
        .filter(|_| el.family == "cade_native");
    let tipo = number.and_then(|n| n.parse().ok()).unwrap_or(0);
    let prefix =
        pneu::qet_hidraulico::prefixo_tag(&el.slug).unwrap_or_else(|| el.kind.default_tag_prefix());
    let mut item = blank_part(tipo, prefix);
    name_pins(&mut item, el.terminals.iter().map(|t| &t.name));
    item.qet_type = Some(el.slug.clone());
    item.symbol_id = Some(el.id.clone());
    let dict = crate::symbols::dictionary::global_concept_dictionary();
    item.concept_id = dict
        .resolve_item(&item)
        .or_else(|| dict.resolve_external_qet(&el.slug, Some(&el.name_en), &item.pins))
        .map(|r| r.concept.concept_id.clone());
    Some((item, Placed::Qet(el)))
}

/// Desenha um troço de fio (um ou dois segmentos a 90°) de `from` a `to`, com os nós que
/// fizerem falta nas derivações. `first` diz se é o início do traçado. O número dos fios
/// novos dá-o depois [`crate::project::numbering::settle`].
pub fn draw_wire(
    doc: &mut SchematicDocument,
    tipo: i32,
    from: (i32, i32),
    to: (i32, i32),
    first: bool,
) {
    let several = bundle_route(tipo, from, to);
    if !several.is_empty() {
        for (kind, (a, b)) in several {
            draw_wire(doc, kind, a, b, true);
        }
        return;
    }
    let tipo = match bears_signal(&doc.items, from) || bears_signal(&doc.items, to) {
        true => SINAL,
        false => tipo,
    };
    // Começar a meio de um fio liga-o: o nó só se desenha no primeiro troço.
    if first && crate::project::wires::needs_junction(&doc.items, from.0, from.1) {
        let id = doc.next_id();
        doc.items
            .push(SchematicItem::new_junction(id, from.0, from.1));
    }
    let ends_on_wire = crate::project::wires::is_connection_point(&doc.items, to.0, to.1)
        && crate::project::wires::needs_junction(&doc.items, to.0, to.1);
    for (a, b) in crate::project::wires::orthogonal_route(from, to) {
        add_wire_segment(doc, tipo, a, b);
    }
    if ends_on_wire {
        let id = doc.next_id();
        doc.items.push(SchematicItem::new_junction(id, to.0, to.1));
    }
    doc.sim.invalidate_cache();
}

/// Se neste ponto está o borne de um bloco de um diagrama, que só recebe linhas de sinal.
pub(crate) fn bears_signal(items: &[SchematicItem], at: (i32, i32)) -> bool {
    let mut blocks = (items.iter()).filter(|i| crate::symbols::control::DIAGRAM.contains(&i.tipo));
    blocks.any(|i| crate::sim::graph::item_pin_points(i).contains(&at))
}

/// Os condutores que a ferramenta `tipo` traça ao mesmo tempo; vazio num fio só.
pub fn bundle(tipo: i32) -> &'static [i32] {
    match tipo {
        crate::model::FERRAMENTA_3F => &[4000, 4000, 4000],
        crate::model::FERRAMENTA_3F_N => &[4000, 4000, 4000, 4009],
        _ => &[],
    }
}

/// Os fios de um feixe de `from` a `to`, cada um com o seu tipo. Correm a direito, para onde
/// se andou mais, à distância dos bornes de uma peça de potência: do borne 1 de uma ao borne 1
/// de outra ficam ligadas as três fases. Vazio num fio só.
pub fn bundle_route(
    tipo: i32,
    from: (i32, i32),
    to: (i32, i32),
) -> Vec<(i32, crate::project::wires::Segment)> {
    let step = crate::model::GRID_MODULE_UNITS as i32;
    let down = (to.1 - from.1).abs() >= (to.0 - from.0).abs();
    let end = if down { (from.0, to.1) } else { (to.0, from.1) };
    if from == end {
        return Vec::new();
    }
    (bundle(tipo).iter().zip(0..))
        .map(|(kind, k)| {
            let side = |p: (i32, i32)| match down {
                true => (p.0 + k * step, p.1),
                false => (p.0, p.1 + k * step),
            };
            (*kind, (side(from), side(end)))
        })
        .collect()
}

/// Leva a ponta `end` (0 ou 1) do fio `id` para `at`, com o nó e os fios que estavam nela.
pub fn move_wire_end(doc: &mut SchematicDocument, id: i32, end: usize, at: (i32, i32)) -> bool {
    let Some(wire) = doc.items.iter().find(|i| i.id == id && i.is_wire()) else {
        return false;
    };
    let old = [(wire.x1, wire.y1), (wire.x2, wire.y2)][end.min(1)];
    let other = [(wire.x2, wire.y2), (wire.x1, wire.y1)][end.min(1)];
    if at == old || at == other {
        return false;
    }
    for item in &mut doc.items {
        let ends = item.is_wire() || item.is_junction();
        if ends && (item.x1, item.y1) == old {
            (item.x1, item.y1) = at;
        }
        if ends && (item.x2, item.y2) == old {
            (item.x2, item.y2) = at;
        }
    }
    doc.sim.invalidate_cache();
    true
}

/// Depois de levar a ponta de um fio até `at`: no meio de outro fio fica um nó, e o que veio
/// com ela sai se ali já não une nada.
pub fn settle_wire_end(doc: &mut SchematicDocument, at: (i32, i32)) {
    let here = |i: &SchematicItem| i.is_junction() && (i.x1, i.y1) == at;
    let carried = doc.items.iter().find(|i| here(i)).cloned();
    doc.items.retain(|i| !here(i));
    let ends = doc.items.iter().filter(|i| i.is_wire());
    let ends = ends.filter(|i| (i.x1, i.y1) == at || (i.x2, i.y2) == at);
    if ends.count() > 2 || crate::project::wires::needs_junction(&doc.items, at.0, at.1) {
        let id = doc.next_id();
        let new = || SchematicItem::new_junction(id, at.0, at.1);
        doc.items.push(carried.unwrap_or_else(new));
    }
    doc.sim.invalidate_cache();
}

fn add_wire_segment(doc: &mut SchematicDocument, tipo: i32, a: (i32, i32), b: (i32, i32)) {
    let id = doc.next_id();
    let oil = tipo == crate::model::FERRAMENTA_TUBO_OLEO;
    let tipo = if oil { crate::model::TUBO } else { tipo };
    let mut wire = SchematicItem::new_wire(id, tipo, a.0, a.1, b.0, b.1);
    if oil {
        wire.subvariant = 1;
    }
    doc.items.push(wire);
}

/// Formas e o campo de texto do menu Inserir, que se desenham com dois toques (início e
/// fim).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Shape {
    Line,
    Rect,
    Circle,
    Arc,
    TextField,
    /// Traço que atravessa os fios de um cabo: ver [`crate::project::cables`].
    Cable,
}

impl Shape {
    /// Um traço de um ponto ao outro; as outras formas ocupam a caixa entre eles.
    pub fn is_line(self) -> bool {
        matches!(self, Shape::Line | Shape::Cable)
    }

    /// `tipo` e `subvariant` do objeto na folha (`RE: 0x004338f0`).
    pub fn kind(self) -> (i32, i32) {
        match self {
            Shape::Line => (1, 0),
            Shape::Rect => (2, 0),
            Shape::Circle => (3, 0),
            Shape::Arc => (10, 0),
            Shape::TextField => (8, 1),
            Shape::Cable => (crate::model::CABO, 0),
        }
    }
}

/// Guias de alinhamento: de `at` até cada elemento (menos os de `skip`) cujo ponto de
/// referência está na mesma coluna ou na mesma linha. Os traços são verticais ou
/// horizontais.
pub fn alignment_guides(
    items: &[SchematicItem],
    at: (i32, i32),
    skip: &std::collections::HashSet<i32>,
) -> Vec<((i32, i32), (i32, i32))> {
    items
        .iter()
        .filter(|i| !skip.contains(&i.id))
        .filter(|i| (i.x1, i.y1) != at && (i.x1 == at.0 || i.y1 == at.1))
        .map(|i| (at, (i.x1, i.y1)))
        .collect()
}

/// Balde de preenchimento: a figura fechada (retângulo ou elipse) que está em `(x, y)`,
/// a de cima primeiro.
pub fn closed_shape_at(doc: &SchematicDocument, x: f32, y: f32) -> Option<i32> {
    let inside = |item: &SchematicItem| {
        let (x1, x2) = (item.x1.min(item.x2) as f32, item.x1.max(item.x2) as f32);
        let (y1, y2) = (item.y1.min(item.y2) as f32, item.y1.max(item.y2) as f32);
        match item.tipo {
            2 | 4 => x >= x1 - 1.5 && x <= x2 + 1.5 && y >= y1 - 1.5 && y <= y2 + 1.5,
            3 | 5 => {
                let (rx, ry) = (((x2 - x1) * 0.5).max(1.5), ((y2 - y1) * 0.5).max(1.5));
                let nx = (x - (x1 + x2) * 0.5) / rx;
                let ny = (y - (y1 + y2) * 0.5) / ry;
                nx * nx + ny * ny <= 1.25
            }
            _ => false,
        }
    };
    doc.items.iter().rev().find(|i| inside(i)).map(|i| i.id)
}

/// Junta um nó de conexão em `at` e devolve o seu número.
pub fn place_junction(doc: &mut SchematicDocument, at: (i32, i32)) -> i32 {
    let id = doc.next_id();
    doc.items.push(SchematicItem::new_junction(id, at.0, at.1));
    id
}

/// Desenha `shape` de `from` a `to` e devolve o número do objeto; `None` se os dois
/// pontos são o mesmo (um campo de texto tocado uma só vez fica com o tamanho de partida).
pub fn place_shape(
    doc: &mut SchematicDocument,
    lang: crate::text::i18n::AppLanguage,
    shape: Shape,
    from: (i32, i32),
    to: (i32, i32),
) -> Option<i32> {
    let (tipo, subvariant) = shape.kind();
    let to = match shape {
        Shape::TextField if from == to => (from.0 + 40, from.1 + 14),
        _ if from == to => return None,
        _ => to,
    };
    let ((x1, y1), (x2, y2)) = (from, to);
    let (x1, y1, x2, y2) = if tipo == 8 {
        (x1.min(x2), y1.min(y2), x1.max(x2), y1.max(y2))
    } else {
        (x1, y1, x2, y2)
    };
    let id = doc.next_id();
    let mut item = SchematicItem::new_graphic(id, tipo, x1, y1, x2, y2);
    item.subvariant = subvariant;
    match shape {
        Shape::TextField => {
            item.trailing_str = lang.tr("Campo de texto").to_string();
            item.sync_text_bounds();
        }
        // Um quarto de volta; os ângulos mudam-se nas propriedades.
        Shape::Arc => {
            item.aux_coords[0] = 0;
            item.aux_coords[1] = 90;
        }
        _ => {}
    }
    doc.items.push(item);
    Some(id)
}

/// Tamanho de uma imagem na folha: 48 u de largura e a altura na mesma proporção
/// (entre 18 e 96 u).
pub fn image_size(image: &SheetImage) -> (i32, i32) {
    let ratio = image.ratio().unwrap_or(4.0 / 3.0);
    (48, (48.0 / ratio).clamp(18.0, 96.0).round() as i32)
}

/// Põe a imagem com o centro perto de `center`, alinhada à grelha, e devolve o seu número.
pub fn place_image(doc: &mut SchematicDocument, image: SheetImage, center: (f32, f32)) -> i32 {
    let (w, h) = image_size(&image);
    let corner = |c: f32, size: i32| (c - size as f32 / 2.0).round() as i32;
    let (x, y, w, h) = crate::symbols::grid_norm::normalize_image_bounds_to_grid(
        corner(center.0, w),
        corner(center.1, h),
        w,
        h,
    );
    let id = doc.next_id();
    let mut item = SchematicItem::new_graphic(id, 9, x, y, x + w, y + h);
    item.trailing_str = image.name().to_string();
    item.picture = Some(image);
    doc.items.push(item);
    id
}

#[cfg(test)]
mod tests;
