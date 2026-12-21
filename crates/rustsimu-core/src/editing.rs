//! Edição da folha sem interface: o que está debaixo do dedo, encaixe nos bornes,
//! colocação de peças e traçado de fios. O programa do computador e o do telemóvel usam
//! as mesmas regras.

use crate::model::{transform_offset, transform_offset_f32, SchematicDocument, SchematicItem};
use crate::symbols::{
    classify_apparatus_role, detect_contact_kind, find_occupied_sequences_for_tag, find_symbol,
    find_symbol_ref, next_sequential_tag_for_role,
};
use crate::transform::item_bounds;

/// Ponto da grelha de 3 u mais próximo.
pub fn snap_to_grid(wx: f32, wy: f32) -> (i32, i32) {
    let sx = ((wx / 3.0).round() as i32) * 3;
    let sy = ((wy / 3.0).round() as i32) * 3;
    (sx, sy)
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
    if item.is_wire() || item.tipo == 1 {
        return point_near_segment(item.x1, item.y1, item.x2, item.y2, wx, wy, 3.0);
    }
    if let Some(sym) = find_symbol_ref(item.tipo) {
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
        crate::pneu::palette::ensure_svg_registrados();
        if let Some(parsed) = crate::svg_symbol::get_parsed_svg(qet_type) {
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
        if item.is_graphic_object() && item_hits_point(item, wx, wy) {
            hits.push(item.id);
        }
    }
    hits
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
    let new_id = doc.next_id();
    let mut item = sym.instantiate(new_id, x, y, orientation);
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
                let junc_id = doc.next_id();
                doc.items.push(SchematicItem::new_junction(junc_id, px, py));
            }
        }
    }

    doc.items.push(item);
    Some(new_id)
}

/// Coloca uma peça da biblioteca, venha de onde vier, e devolve o seu id.
pub fn place_part(
    doc: &mut SchematicDocument,
    part: &crate::library::LibraryPart,
    at: (i32, i32),
    orientation: i32,
) -> Option<i32> {
    use crate::library::LibraryPart as P;
    match part {
        P::Native(tipo) => place_native(doc, *tipo, at, orientation, true),
        P::Fluid(id) | P::Qet(id) => place_by_id(doc, id, at, orientation).map(|(id, _)| id),
    }
}

/// O que [`place_by_id`] colocou.
pub enum Placed {
    /// Válvula configurável: a configuração vai no `qet_type` (ver [`crate::pneu::valvula`]).
    Valve(crate::pneu::valvula::ConfigValvula),
    Fluid(&'static crate::dictionary::CanonicalConcept),
    Qet(&'static crate::canonical::CanonicalElement),
}

/// Coloca uma válvula configurável, uma peça de fluidos ou um símbolo do QElectroTech.
pub fn place_by_id(
    doc: &mut SchematicDocument,
    symbol_id: &str,
    (x, y): (i32, i32),
    orientation: i32,
) -> Option<(i32, Placed)> {
    if crate::pneu::valvula::e_configuravel(symbol_id) {
        let cfg = crate::pneu::valvula::ConfigValvula::de_codigo(symbol_id)?;
        let new_id = doc.next_id();
        let count = doc.items.iter().filter(|i| i.tag.starts_with("1V")).count() + 1;
        let mut item = SchematicItem::new_symbol(new_id, 20000, x, y, format!("1V{count}"));
        item.orientation = orientation;
        item.qet_type = Some(symbol_id.to_string());
        item.symbol_id = Some(symbol_id.to_string());
        item.symbol_state = Some('0');
        item.show_tag = 1;
        // As casas 7 e 8 dos pinos guardam os vínculos elétricos.
        for (k, nome) in cfg.bornes().into_iter().take(7).enumerate() {
            item.pins[k] = nome;
        }
        doc.items.push(item);
        return Some((new_id, Placed::Valve(cfg)));
    }
    // FluidSIM v1: symbol_id é a classe (PVWM8, PAL1, …).
    if let Some(concept) =
        crate::dictionary::global_concept_dictionary().get_by_fluidsim_class(symbol_id)
    {
        crate::pneu::palette::ensure_svg_registrados();
        let new_id = doc.next_id();
        let prefix = concept.default_tag_prefix.as_str();
        let count = doc
            .items
            .iter()
            .filter(|i| i.tag.starts_with(prefix))
            .count()
            + 1;
        let tag = format!("{prefix}{count}");
        let mut pins: [String; 9] = Default::default();
        for (idx, p) in concept.canonical_pins.iter().take(9).enumerate() {
            pins[idx] = p.clone();
        }
        // As peças de comando elétrico do FluidSIM têm equivalente nativo, que é
        // o que o simulador elétrico conhece.
        let native = concept.cade_tipo;
        let value = crate::pneu::valor_inicial(symbol_id);
        let item = SchematicItem {
            id: new_id,
            tipo: native.unwrap_or(20000),
            tag,
            value: value.to_string(),
            pins,
            pin_visibility: [1; 9],
            x1: x,
            y1: y,
            x2: x,
            y2: y,
            aux_coords: [0; 4],
            color: 0,
            orientation,
            subvariant: 0,
            show_tag: 1,
            show_value: 0,
            extra_int1: 0,
            extra_int2: 0,
            trailing_str: String::new(),
            qet_type: native.is_none().then(|| symbol_id.to_string()),
            qet_uuid: None,
            symbol_id: native.is_none().then(|| symbol_id.to_string()),
            symbol_state: Some('0'),
            group_id: None,
            function: None,
            concept_id: Some(concept.concept_id.clone()),
        };
        doc.items.push(item);
        return Some((new_id, Placed::Fluid(concept)));
    }
    let el = crate::canonical::global_dictionary()?.get_by_id(symbol_id)?;
    let new_id = doc.next_id();
    let native_tipo = if el.family == "cade_native" {
        el.slug
            .split('_')
            .next()
            .and_then(|p| p.parse::<i32>().ok())
            .unwrap_or(0)
    } else {
        0
    };

    let prefix = crate::pneu::qet_hidraulico::prefixo_tag(&el.slug)
        .unwrap_or_else(|| el.kind.default_tag_prefix());

    let count = doc
        .items
        .iter()
        .filter(|i| i.tag.starts_with(prefix))
        .count()
        + 1;
    let tag = format!("{}{}", prefix, count);

    let mut pins: [String; 9] = Default::default();
    for (idx, term) in el.terminals.iter().take(9).enumerate() {
        pins[idx] = term.name.clone();
    }

    let mut item = SchematicItem {
        id: new_id,
        tipo: native_tipo,
        tag,
        value: String::new(),
        pins,
        pin_visibility: [1; 9],
        x1: x,
        y1: y,
        x2: 0,
        y2: 0,
        aux_coords: [0, 0, 0, 0],
        color: 0,
        orientation,
        subvariant: 0,
        show_tag: 1,
        show_value: 0,
        extra_int1: 0,
        extra_int2: 0,
        trailing_str: String::new(),
        qet_type: Some(el.slug.clone()),
        qet_uuid: None,
        symbol_id: Some(el.id.clone()),
        symbol_state: Some('0'),
        group_id: None,
        function: None,
        concept_id: None,
    };
    if let Some(part) = crate::sim::fluids::fluidsim_class_of(&item)
        .and_then(|c| crate::pneu::hidraulica::peca_da_classe(&c))
    {
        item.value = part.valor_inicial.into();
    }
    let dict = crate::dictionary::global_concept_dictionary();
    item.concept_id = dict
        .resolve_item(&item)
        .or_else(|| dict.resolve_external_qet(&el.slug, Some(&el.name_en), &item.pins))
        .map(|r| r.concept.concept_id.clone());

    doc.items.push(item);
    Some((new_id, Placed::Qet(el)))
}

/// Desenha um troço de fio (um ou dois segmentos a 90°) de `from` a `to`, com os nós que
/// fizerem falta nas derivações. `first` diz se é o início do traçado.
pub fn draw_wire(
    doc: &mut SchematicDocument,
    tipo: i32,
    from: (i32, i32),
    to: (i32, i32),
    first: bool,
) {
    // Começar a meio de um fio liga-o: o nó só se desenha no primeiro troço.
    if first && crate::wires::needs_junction(&doc.items, from.0, from.1) {
        let id = doc.next_id();
        doc.items
            .push(SchematicItem::new_junction(id, from.0, from.1));
    }
    let ends_on_wire = crate::wires::is_connection_point(&doc.items, to.0, to.1)
        && crate::wires::needs_junction(&doc.items, to.0, to.1);
    for (a, b) in crate::wires::orthogonal_route(from, to) {
        add_wire_segment(doc, tipo, a, b);
    }
    if ends_on_wire {
        let id = doc.next_id();
        doc.items.push(SchematicItem::new_junction(id, to.0, to.1));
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
    if doc.settings.auto_number != 0 && !wire.is_tube() {
        let used: std::collections::HashSet<u32> = doc
            .items
            .iter()
            .filter(|i| i.is_wire())
            .filter_map(|i| i.tag.trim().parse::<u32>().ok())
            .collect();
        wire.tag = (1..).find(|n| !used.contains(n)).unwrap_or(1).to_string();
        wire.show_tag = 1;
    }
    doc.items.push(wire);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn um_contacto_fica_com_a_tag_do_seu_contactor() {
        let mut doc = SchematicDocument::default();
        let coil = place_native(&mut doc, 9000, (60, 60), 0, true).unwrap();
        let contact = place_native(&mut doc, 7000, (90, 60), 0, true).unwrap();
        let tag = |id| doc.items.iter().find(|i| i.id == id).unwrap().tag.clone();
        assert!(!tag(coil).is_empty());
        assert_eq!(tag(coil), tag(contact));
    }

    #[test]
    fn o_fio_faz_um_canto_e_liga_a_meio_de_outro() {
        let mut doc = SchematicDocument::default();
        draw_wire(&mut doc, 4000, (0, 30), (90, 30), true);
        draw_wire(&mut doc, 4000, (0, 90), (45, 30), true);
        let wires = doc.items.iter().filter(|i| i.is_wire()).count();
        assert_eq!(wires, 3, "um a direito e dois a 90 graus");
        let junctions: Vec<_> = doc.items.iter().filter(|i| i.is_junction()).collect();
        assert_eq!(junctions.len(), 1);
        assert_eq!((junctions[0].x1, junctions[0].y1), (45, 30));
        assert_eq!(
            nearest_connection(&doc.items, 46.0, 31.0, 2.2),
            Some((45, 30))
        );
    }
}
