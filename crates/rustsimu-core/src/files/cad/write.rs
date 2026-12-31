//! Gravar um `.cad`, com o mesmo texto que o CADe_SIMU escreve.

use super::TITLE_BLOCK_WIDTHS;
use crate::model::{DocumentSettings, SchematicDocument, SchematicItem};
use crate::sheet::title_block::{own_number, value};
use crate::sim::graph::item_pin_points;
use crate::symbols::dictionary::global_concept_dictionary;
use crate::symbols::find_symbol;
use crate::symbols::params::number;

/// Serializa um `SchematicDocument` para o formato legado exato `.cad` do `CADe_SIMU.exe`
/// (`OnFileSave` em `0x00431600 - 0x00432343`).
pub fn serialize_cad_str(doc: &SchematicDocument) -> String {
    let mut out = String::from("CADe_SIMU");
    let ours = crate::library::libraries::with_our_drawings(doc);
    let doc = ours.as_ref();
    let flat = crate::sheet::parts_table::flattened(doc);
    for item in flat.as_ref().unwrap_or(&doc.items) {
        let known = item.tipo >= 1 || item.tipo == -1;
        if item.is_signal() {
            // Lá não há linhas de sinal: fica um fio.
            let mut wire = item.clone();
            wire.tipo = 4000;
            write_item(&mut out, &wire);
        } else if known && crate::files::conversion::cad_representable(item) {
            write_item(&mut out, item);
        }
    }
    // Separador de fim dos itens
    out.push_str("$$$");
    write_settings(&mut out, &doc.settings);
    write_title_block(&mut out, doc);
    // 14 flags de 1 dígito + trailer
    for flag in &doc.settings.view_flags {
        out.push_str(&format!("*{:1}", flag.clamp(&0, &9)));
    }
    out.push_str("***$$$&&&***$$$&&&");
    out
}

/// As conexões de 0 V e de 24 V são, lá, os polos da alimentação CC. Com outra tensão não há igual.
fn pole_of(item: &SchematicItem) -> Option<SchematicItem> {
    let tipo = match (item.tipo, number(item, "volts")?) {
        (3033 | 3034, 0.0) => 3009,
        (3033 | 3034, 24.0) => 3008,
        _ => return None,
    };
    let mut pole = item.clone();
    pole.tipo = tipo;
    let at = |item| item_pin_points(item).first().copied();
    let ((x, y), (px, py)) = (at(item)?, at(&pole)?);
    for (value, by) in [
        (&mut pole.x1, x - px),
        (&mut pole.x2, x - px),
        (&mut pole.y1, y - py),
        (&mut pole.y2, y - py),
    ] {
        *value += by;
    }
    Some(pole)
}

/// Um item: `*id*tipo#tag#valor#bornes*visíveis*números#texto`.
fn write_item(out: &mut String, item: &SchematicItem) {
    let pole = pole_of(item);
    let item = pole.as_ref().unwrap_or(item);
    let export_tipo = global_concept_dictionary()
        .resolve_for_cade_export(item)
        .unwrap_or(item.tipo);
    let extended = SchematicItem::is_extended_cad_type(export_tipo);
    let fallback_sym = if item.tipo == 20000 && export_tipo != 20000 {
        find_symbol(export_tipo)
    } else {
        None
    };

    // *id*tipo
    out.push_str(&format!("*{}*{}", item.id, export_tipo));

    // #tag#value#p1..#p8 (e #p9 se estendido)
    out.push('#');
    out.push_str(&item.tag);
    out.push('#');
    out.push_str(&item.value);
    let num_pins = if extended { 9 } else { 8 };
    for (i, pin) in item.pins.iter().enumerate().take(num_pins) {
        out.push('#');
        if !pin.is_empty() {
            out.push_str(pin);
        } else if let Some(ref sym) = fallback_sym {
            if let Some(pin_def) = sym.pins.get(i) {
                out.push_str(pin_def.default_label);
            }
        }
    }

    // *vis1..*vis8 (e *vis9 se estendido)
    for vis in item.pin_visibility.iter().take(num_pins) {
        out.push_str(&format!("*{vis}"));
    }

    // *x1*y1*x2*y2*aux0*aux1*aux2*aux3*color*orientation*subvariant*show_tag*show_value*extra1*extra2
    out.push_str(&format!(
        "*{}*{}*{}*{}*{}*{}*{}*{}*{}*{}*{}*{}*{}*{}*{}",
        item.x1,
        item.y1,
        item.x2,
        item.y2,
        item.aux_coords[0],
        item.aux_coords[1],
        item.aux_coords[2],
        item.aux_coords[3],
        item.color,
        item.orientation,
        item.subvariant,
        item.show_tag,
        item.show_value,
        item.extra_int1,
        item.extra_int2,
    ));

    // #trailing_str
    out.push('#');
    out.push_str(&item.trailing_str);
}

/// Configurações do documento
fn write_settings(out: &mut String, s: &DocumentSettings) {
    out.push_str(&format!(
        "*{}*{}*{}*{}*{}*{}*{}*{}*{}*{:3}*{:3}&&&",
        s.format_code,
        s.format_orientation,
        s.border_ref,
        s.show_pin_refs,
        s.line_thickness,
        s.color_mode,
        s.sim_speed,
        // O .cad só conhece ligado e desligado.
        i32::from(s.auto_number != 0),
        s.displace_lines,
        // No `.cad` a largura vem primeiro (279 numa A4 deitada do CADe_SIMU).
        s.custom_width_mm,
        s.custom_height_mm,
    ));
}

/// Cajetín (bloco de legenda). O subtítulo e a revisão não têm lá lugar.
fn write_title_block(out: &mut String, doc: &SchematicDocument) {
    let tb = &doc.title_block;
    let (number, total) = match own_number(doc) {
        Some(own) => (own.to_string(), String::new()),
        None => (value(doc, "numero"), value(doc, "total")),
    };
    let fields = [
        &tb.drawn_date,
        &tb.drawn_by,
        &tb.checked_date,
        &tb.checked_by,
        &tb.entity,
        &tb.title,
        &tb.drawn_date,
        &number,
        &total,
        &value(doc, "arquivo"),
    ];
    for (text, width) in fields.into_iter().zip(TITLE_BLOCK_WIDTHS) {
        out.push_str(&format!("*{:<width$}", truncate_str(text, width)));
    }
}

/// Serializa um `SchematicDocument` para bytes brutos codificados em Windows-1252 (CP-1252),
/// garantindo fidelidade estrita byte-a-byte com o `CADe_SIMU.exe` original.
pub fn serialize_cad_bytes(doc: &SchematicDocument) -> Vec<u8> {
    let text = serialize_cad_str(doc);
    crate::base::cp1252::encode_cp1252(&text)
}

fn truncate_str(s: &str, max_chars: usize) -> String {
    s.chars().take(max_chars).collect()
}
