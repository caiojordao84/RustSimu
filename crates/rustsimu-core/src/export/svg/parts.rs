//! As peças, com os bornes, as TAGs e os valores.

use std::fmt::Write;

use super::shapes::{write_drawing, write_primitives, SymbolInk};
use super::{SvgSheet, FONT};
use crate::base::encoding::xml_escape;
use crate::base::scene::Place;
use crate::model::symbol::SymbolDef;
use crate::model::{transform_offset_f32, ItemSimState, MotorMode, SchematicItem};
use crate::sheet::labels;
use crate::symbols::held;
use crate::symbols::pneu::{cilindro, pressao, svg_editaveis, symbols as pneu, valvulas_fixas};
use crate::symbols::svg_symbol::{get_parsed_svg, has_svg, SvgShape};
use crate::symbols::symbol_of;

/// Peça acionada na simulação, pelas mesmas regras da folha do computador.
fn is_active(item: &SchematicItem, st: &ItemSimState) -> bool {
    let running =
        matches!(item.tipo, 1000..=1018) && (st.motor_dir != 0 || st.motor_mode != MotorMode::Off);
    st.active
        || st.manual_latched
        || running
        || (matches!(item.tipo, 7500..=7600) && st.sensor_triggered)
}

/// Cor de uma lâmpada acesa, conforme a cor das propriedades.
fn lamp_hex(color: i32) -> &'static str {
    match color {
        2 => "#e5484d",
        3 => "#e0a23f",
        4 => "#2563eb",
        5 => "#e07a3f",
        0 => "#94a3b8",
        _ => "#16a34a",
    }
}

impl SvgSheet<'_> {
    pub(super) fn write_symbol(&mut self, item: &SchematicItem) {
        if let Some(slug) = item.symbol_id_or_slug().filter(|slug| has_svg(slug)) {
            self.write_library_part(item, slug);
        } else if let Some(sym) = symbol_of(item) {
            self.write_catalog_part(item, sym);
        } else if crate::symbols::symbols_retired::is_retired_item(item) {
            self.write_retired_part(item);
        }
    }

    /// Traço de uma peça durante a simulação: avaria a vermelho, lâmpada acesa na sua cor,
    /// peça acionada a verde. `None` fora da simulação ou em repouso.
    fn live_ink(&self, item: &SchematicItem, st: &ItemSimState) -> Option<String> {
        if !self.opts.simulation || self.opts.monochrome {
            return None;
        }
        // Num fusível, o vermelho fica só no polo fundido.
        if st.fault && crate::symbols::config::fused_poles(item.tipo) == 0 {
            return Some("#d32f2f".to_string());
        }
        if !is_active(item, st) || crate::symbols::shows_state(item) {
            return None;
        }
        let color = if item.is_lamp_or_signaling() {
            lamp_hex(item.color)
        } else {
            "#16a34a"
        };
        Some(color.to_string())
    }

    /// Uma peça com desenho de uma biblioteca: de ar e óleo, importada ou do utilizador.
    fn write_library_part(&mut self, item: &SchematicItem, slug: &str) {
        let has_fluids = !self.doc.sim.fluids.sem_pecas();
        let st = self.doc.sim.get(item.id);
        let drawing = self.library_drawing(item, slug, &st, has_fluids);
        // Num cilindro de ar vê-se o movimento e o ar nas câmaras: só uma avaria muda a cor.
        let air_cylinder = cilindro::tem_curso(slug);
        let color = self
            .live_ink(item, &st)
            .filter(|_| !air_cylinder || st.fault)
            .unwrap_or_else(|| self.ink(item.color, "#111827"));
        if has_fluids && air_cylinder && !self.opts.monochrome {
            self.write_cylinder_air(item);
        }
        let ink = SymbolInk {
            color: &color,
            width: 1.5,
            fill: None,
            monochrome: self.opts.monochrome,
            span: 1.0,
        };
        write_drawing(&mut self.out, item, &drawing, ink, self.scale);

        if has_fluids && pneu::classe_manometro(slug) {
            let shown = svg_editaveis::leituras(slug, item.orientation, st.timer_elapsed_ms);
            for ((dx, dy), reading) in shown {
                let at = (
                    (item.x1 as f32 + dx) * self.scale,
                    (item.y1 as f32 + dy + 0.9) * self.scale,
                );
                let size = labels::reading_text(slug, &reading) * self.letters;
                self.text(at, r#" text-anchor="middle""#, size, &color, &reading);
            }
        }
        if item.show_tag == 1 && !item.tag.is_empty() {
            let text = pneu::rotulo_com_vinculos(item);
            let place = labels::tag(item, &text);
            let color = self.pick("#000000", "#8c2e1f");
            self.write_label(place, labels::TAG_TEXT, color, &text);
        }
        // Bornes elétricos de pressostatos e conversores: o nome vem das propriedades.
        if self.doc.settings.show_pin_numbers_flag() {
            let color = self.pick("#374151", "#5c6675");
            for (name, place) in labels::fluid_pin_labels(item) {
                self.write_label(place, labels::PIN_TEXT, color, &name);
            }
        }
        if self.opts.show_terminals {
            self.write_library_terminals(item, &drawing);
        }
    }

    /// O desenho no estado em que a peça está: a haste no sítio, a válvula na posição.
    fn library_drawing(
        &self,
        item: &SchematicItem,
        slug: &str,
        st: &ItemSimState,
        has_fluids: bool,
    ) -> String {
        let animated = has_fluids
            .then(|| {
                pneu::chave_animada(
                    &valvulas_fixas::desenho_da_peca(item, slug),
                    st.timer_elapsed_ms,
                )
            })
            .flatten();
        if let Some(key) = animated {
            return key;
        }
        if !self.opts.simulation && !has_fluids {
            let held = self.doc.sim.held.contains(&item.id);
            let held = held.then(|| held::valve_drawing(item, slug)).flatten();
            return held.unwrap_or_else(|| pneu::chave_parada(item, slug));
        }
        let active_key = pneu::chave_ativa(slug, st.motor_dir);
        let use_active = st.active
            || (self.opts.simulation && st.manual_latched)
            || pneu::classe_manometro(slug);
        if use_active && get_parsed_svg(&active_key).is_some() {
            active_key
        } else {
            slug.to_string()
        }
    }

    /// Ar nas câmaras de um cilindro, com a cor da pressão dos tubos.
    fn write_cylinder_air(&mut self, item: &SchematicItem) {
        for zone in cilindro::camaras(item, &self.doc.sim) {
            let [x, y, w, h] = zone.area;
            let (ax, ay) = transform_offset_f32(x, y, item.orientation);
            let (bx, by) = transform_offset_f32(x + w, y + h, item.orientation);
            let _ = writeln!(
                self.out,
                r#"  <rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="{}" fill-opacity="{}" stroke="none"/>"#,
                (item.x1 as f32 + ax.min(bx)) * self.scale,
                (item.y1 as f32 + ay.min(by)) * self.scale,
                (ax - bx).abs() * self.scale,
                (ay - by).abs() * self.scale,
                pressao::hex(zone.cor),
                cilindro::OPACIDADE_CAMARA,
            );
        }
    }

    fn write_library_terminals(&mut self, item: &SchematicItem, drawing: &str) {
        let Some(parsed) = get_parsed_svg(drawing) else {
            return;
        };
        for shape in &parsed.shapes {
            if let SvgShape::Circle {
                cx,
                cy,
                is_terminal: true,
                ..
            } = shape
            {
                let (x, y) = parsed.map_point(*cx, *cy, 1.0);
                let (dx, dy) = transform_offset_f32(x, y, item.orientation);
                self.terminal((item.x1 as f32) + dx, (item.y1 as f32) + dy);
            }
        }
    }

    /// Uma peça elétrica do catálogo.
    fn write_catalog_part(&mut self, item: &SchematicItem, sym: &SymbolDef) {
        let st = self.doc.sim.get(item.id);
        let active = self.opts.simulation && is_active(item, &st);
        // Nas lâmpadas e no botão de painel, a cor é a da luz ou da tecla.
        let own = if item.is_lamp_or_signaling() || item.tipo == 8023 {
            0
        } else {
            item.color
        };
        let color = self
            .live_ink(item, &st)
            .unwrap_or_else(|| self.ink(own, "#111827"));
        // A lâmpada acesa leva a sua cor; a intermitente, só na meia fase em que está acesa.
        let lit = active
            && crate::symbols::is_pilot_lamp(item.tipo)
            && !(item.tipo == 9009 && st.timer_phase != 0)
            && !self.opts.monochrome;
        let held = !self.opts.simulation && self.doc.sim.held.contains(&item.id);
        let drew_svg = (held.then(|| held::contact_drawing(item, sym)).flatten())
            .map(Into::into)
            .or_else(|| sym.svg_for_item(item, self.opts.simulation, &st, active))
            .is_some_and(|drawing| {
                let lowest_pin = sym.pins.iter().map(|p| p.conn_pos.1).fold(0, i32::max);
                let ink = SymbolInk {
                    color: &color,
                    width: sym.svg_stroke_width(),
                    fill: lit.then(|| lamp_hex(item.color)),
                    monochrome: self.opts.monochrome,
                    span: if lowest_pin > 0 {
                        lowest_pin as f32
                    } else {
                        12.0
                    },
                };
                write_drawing(&mut self.out, item, &drawing, ink, self.scale)
            });
        if !drew_svg {
            let cmds = if active {
                sym.active_cmds
            } else {
                sym.idle_cmds
            };
            let at = (item.x1, item.y1);
            write_primitives(
                &mut self.out,
                at,
                item.orientation,
                cmds,
                &color,
                self.scale,
            );
        }
        self.write_pins(item, sym);
        self.write_texts(item);
    }

    /// Os bornes, se pedidos, e os nomes deles (13/14, A1/A2, U1/V1/W1).
    fn write_pins(&mut self, item: &SchematicItem, sym: &SymbolDef) {
        let pins = sym.world_pins(item);
        if self.opts.show_terminals {
            for &(_, _, (x, y)) in &pins {
                self.terminal(x as f32, y as f32);
            }
        }
        if self.doc.settings.show_pin_numbers_flag() {
            let color = self.pick("#374151", "#5c6675");
            for (idx, name, _) in pins {
                if item.pin_visibility.get(idx).copied().unwrap_or(1) == 1 {
                    let place = labels::pin_label(sym, item, idx, &name);
                    self.write_label(place, labels::pin_text(sym, item, idx), color, &name);
                }
            }
        }
    }

    /// A TAG (-KM1, -Q1) e o valor (tempo, ohms) de uma peça elétrica.
    fn write_texts(&mut self, item: &SchematicItem) {
        let settings = &self.doc.settings;
        if settings.show_tags_flag() && item.show_tag == 1 && !item.tag.is_empty() {
            let size = labels::TAG_TEXT * self.letters;
            let (x, y, anchor) = labels::tag(item, &item.tag).svg(self.scale, size);
            let color = self.pick("#000000", "#8c2e1f");
            let _ = writeln!(
                self.out,
                r#"  <text x="{x:.1}" y="{y:.1}"{anchor} font-size="{size:.1}" font-weight="bold" {FONT} fill="{color}">{}</text>"#,
                xml_escape(&item.tag)
            );
        }
        if settings.show_values_flag() && item.show_value == 1 && crate::sheet::tag::has_value(item)
        {
            let (place, text) = labels::value(item);
            let color = self.pick("#374151", "#5c6675");
            self.write_label(place, labels::VALUE_TEXT, color, &text);
        }
    }

    fn write_label(&mut self, place: Place, size: f32, color: &str, text: &str) {
        let size = size * self.letters;
        let (x, y, anchor) = place.svg(self.scale, size);
        self.text((x, y), anchor, size, color, text);
    }

    /// Uma peça que já não existe no catálogo: caixa tracejada com a TAG, como na folha.
    fn write_retired_part(&mut self, item: &SchematicItem) {
        let scale = self.scale;
        let side = 12.0 * scale;
        let _ = writeln!(
            self.out,
            r##"  <rect x="{:.1}" y="{:.1}" width="{side:.1}" height="{side:.1}" stroke="#111827" stroke-width="1.3" stroke-dasharray="3 2" fill="none"/>"##,
            (item.x1 - 6) as f32 * scale,
            (item.y1 - 6) as f32 * scale,
        );
        let at = ((item.x1 - 5) as f32 * scale, (item.y1 - 3) as f32 * scale);
        let tag = if item.tag.is_empty() { "?" } else { &item.tag };
        self.text(at, "", labels::TAG_TEXT * self.letters, "#111827", tag);
    }
}
