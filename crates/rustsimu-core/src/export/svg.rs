//! A folha em SVG, de onde saem também as imagens e o PDF.

mod area;
mod frame;
mod graphics;
mod parts;
mod shapes;
mod wires;

use std::fmt::Write;

use super::{ExportOptions, WireInk};
use crate::base::encoding::xml_escape;
use crate::model::page::{sheet_dimensions_cad, SVG_SCALE};
use crate::model::{SchematicDocument, SchematicItem};

#[cfg(test)]
pub(super) use shapes::write_primitives;

/// A letra de todos os textos.
const FONT: &str = r#"font-family="Inter, Arial, DejaVu Sans, sans-serif""#;

/// A folha enquanto se escreve.
struct SvgSheet<'a> {
    doc: &'a SchematicDocument,
    /// Os itens a exportar; `None` é a folha inteira.
    ids: Option<&'a [i32]>,
    opts: &'a ExportOptions,
    scale: f32,
    /// Pixels por unidade das letras, que têm o mesmo tamanho em relação às peças que no ecrã.
    letters: f32,
    out: String,
}

impl<'a> SvgSheet<'a> {
    fn items(&self) -> impl Iterator<Item = &'a SchematicItem> + 'a {
        let ids = self.ids;
        let chosen = move |i: &&SchematicItem| ids.is_none_or(|ids| ids.contains(&i.id));
        self.doc.items.iter().filter(chosen)
    }

    /// `color`, ou `plain` numa exportação a preto e branco.
    fn pick(&self, plain: &'static str, color: &'static str) -> &'static str {
        if self.opts.monochrome {
            plain
        } else {
            color
        }
    }

    /// A cor que o utilizador deu a um item ou, sem ela, `default`.
    fn ink(&self, color: i32, default: &str) -> String {
        if self.opts.monochrome {
            "#000000".to_string()
        } else if color != 0 {
            hex(color)
        } else {
            default.to_string()
        }
    }

    /// Um texto numa linha. `attrs` vem logo a seguir ao sítio, com um espaço antes.
    fn text(&mut self, (x, y): (f32, f32), attrs: &str, size: f32, fill: &str, content: &str) {
        let content = xml_escape(content);
        let _ = writeln!(
            self.out,
            r#"  <text x="{x:.1}" y="{y:.1}"{attrs} font-size="{size:.1}" {FONT} fill="{fill}">{content}</text>"#
        );
    }

    /// O círculo de um borne, em unidades da folha.
    fn terminal(&mut self, x: f32, y: f32) {
        let radius = (crate::model::TERMINAL_RADIUS_UNITS * self.scale).max(1.2);
        let color = self.pick("#000000", "#d32f2f");
        let (x, y) = (x * self.scale, y * self.scale);
        let _ = writeln!(
            self.out,
            r#"  <circle cx="{x:.1}" cy="{y:.1}" r="{radius:.1}" stroke="{color}" stroke-width="1.0" fill="none"/>"#
        );
    }

    /// O cabeçalho e o papel, da área `[x, y, largura, altura]` em pixels.
    fn open(&mut self, [x, y, w, h]: [f32; 4]) {
        let (px_w, px_h) = (w.round(), h.round());
        let paper = match self.doc.settings.sheet_bg_color {
            Some(color) if !self.opts.monochrome => hex(color),
            _ => "#ffffff".to_string(),
        };
        let _ = write!(
            self.out,
            r#"<?xml version="1.0" encoding="UTF-8"?>
<svg xmlns="http://www.w3.org/2000/svg" width="{px_w:.0}" height="{px_h:.0}" viewBox="{x:.1} {y:.1} {w:.1} {h:.1}">
  <defs>
    <style>
      text {{ font-family: 'Inter', Arial, 'DejaVu Sans', sans-serif; }}
    </style>
  </defs>
  <rect x="{x:.1}" y="{y:.1}" width="{w:.1}" height="{h:.1}" fill="{paper}"/>
"#
        );
    }
}

/// Uma cor `0xRRGGBB` em minúsculas, como a exportação sempre a escreveu.
fn hex(color: i32) -> String {
    format!("#{:06x}", color & 0xFF_FFFF)
}

/// Gera uma representação SVG pura a partir de um `SchematicDocument`.
///
/// - `items_filter`: Se `Some(ids)`, exporta apenas os itens com esses IDs (modo Seleção)
///   com bounding box ajustado sem cortar rótulos. Se `None`, exporta a folha inteira.
/// - `options`: Configurações de cajetín, exibição de bornes e modo monocromático.
pub fn export_to_svg(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: ExportOptions,
) -> String {
    let scale = SVG_SCALE;
    let (sheet_w, sheet_h) = sheet_dimensions_cad(doc);
    let mut svg = SvgSheet {
        doc,
        ids: items_filter,
        opts: &options,
        scale,
        letters: scale * crate::sheet::title_block::scale(doc),
        out: String::with_capacity(32_768),
    };
    let area = items_filter.and_then(|ids| area::of_selection(doc, ids, options.simulation));
    svg.open(area.unwrap_or([0.0, 0.0, sheet_w * scale, sheet_h * scale]));
    if items_filter.is_none() && options.include_cajetin {
        svg.write_frame((sheet_w, sheet_h));
    }

    svg.out
        .push_str("  <g stroke-linecap=\"round\" stroke-linejoin=\"round\">\n");
    // Objetos vetoriais e imagens de fundo abaixo de cabos e elementos.
    for item in svg.items().filter(|i| !i.in_front()) {
        if item.is_computed() {
            svg.write_computed(item);
        } else if item.is_graphic_object() {
            svg.write_graphic(item);
        }
    }
    svg.write_wires();
    for item in svg.items() {
        if item.is_wire() || item.is_graphic_object() {
            continue;
        }
        if item.tipo == 8 {
            svg.write_text_field(item);
        } else {
            svg.write_symbol(item);
        }
    }
    svg.write_wire_labels();
    for item in svg.items().filter(|i| i.in_front()) {
        svg.write_graphic(item);
    }
    svg.out.push_str("  </g>\n</svg>\n");
    svg.out
}
