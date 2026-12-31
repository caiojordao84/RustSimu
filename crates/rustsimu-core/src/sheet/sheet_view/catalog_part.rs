//! As peças elétricas do catálogo: desenho, cor do estado, bornes e textos.

use super::parts::SymbolInk;
use super::SheetView;
use crate::base::scene::{Color, Frame, LineDash, Path, Place, Point, Size, Stroke, Text};
use crate::model::symbol::SymbolDef;
use crate::model::{transform_offset, ItemSimState, MotorMode, SchematicItem};
use crate::sheet::labels;
use crate::symbols::held;

/// Peça acionada na simulação.
fn is_active(item: &SchematicItem, st: &ItemSimState) -> bool {
    let running =
        matches!(item.tipo, 1000..=1018) && (st.motor_dir != 0 || st.motor_mode != MotorMode::Off);
    st.active || running || (matches!(item.tipo, 7500..=7600) && st.sensor_triggered)
}

impl<'a> SheetView<'a> {
    pub(super) fn draw_catalog_part(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        sym: &SymbolDef,
        selected: bool,
    ) {
        if selected {
            let (x1, y1, x2, y2) = sym.bounds;
            let (ax, ay) = transform_offset(x1 / 5, y1 / 5, item.orientation);
            let (bx, by) = transform_offset(x2 / 5, y2 / 5, item.orientation);
            let from = (item.x1 + ax.min(bx) - 1, item.y1 + ay.min(by) - 1);
            let to = (item.x1 + ax.max(bx) + 1, item.y1 + ay.max(by) + 1);
            self.draw_selection_box(
                frame,
                (from.0 as f32, from.1 as f32),
                (to.0 as f32, to.1 as f32),
            );
        }

        let st = self.doc.sim.get(item.id);
        let active = self.sim_running && is_active(item, &st);
        let color = if selected {
            self.tokens().focus
        } else {
            self.catalog_ink(item, &st, active)
        };
        let fill = self.catalog_fill(item, &st, active);
        let held = !self.sim_running && self.doc.sim.held.contains(&item.id);
        let drew_svg = (held.then(|| held::contact_drawing(item, sym)).flatten())
            .map(Into::into)
            .or_else(|| sym.svg_for_item(item, self.sim_running, &st, active))
            .is_some_and(|svg_path| {
                let lowest_pin = sym.pins.iter().map(|p| p.conn_pos.1).fold(0, i32::max);
                let ink = SymbolInk {
                    color,
                    width: sym.svg_stroke_width(),
                    // A haste e o êmbolo dos atuadores tapam a mola com o fundo da folha, mesmo ativos.
                    fill: fill.filter(|_| !crate::symbols::pneu::atuadores::e_atuador(item.tipo)),
                    span: if lowest_pin > 0 {
                        lowest_pin as f32
                    } else {
                        12.0
                    },
                };
                self.draw_svg_symbol(frame, item, &svg_path, ink)
            });
        if !drew_svg {
            let cmds = if active {
                sym.active_cmds
            } else {
                sym.idle_cmds
            };
            self.draw_symbol_primitives(frame, item, cmds, color, fill);
        }

        self.draw_pins(frame, item, sym);
        self.draw_tag(frame, item, item.tag.clone());
        self.draw_status(frame, item);
    }

    /// A cor do traço: avaria, estado, a que o utilizador deu ou a tinta.
    fn catalog_ink(&self, item: &SchematicItem, st: &ItemSimState, active: bool) -> Color {
        let tok = self.tokens();
        let is_lamp = item.is_lamp_or_signaling();
        if self.shows_fault(item, st) {
            tok.danger
        } else if active && !crate::symbols::shows_state(item) {
            match item.tipo {
                _ if is_lamp => tok.lamp_color(item.color),
                1083..=1121 | 1124..=1160 | 3000..=3037 => tok.success,
                7500..=7600 if st.sensor_triggered => tok.success,
                7500..=7600 | 10500..=10509 | 10550 => tok.primary,
                _ => tok.danger,
            }
        } else if item.color != 0 && !is_lamp && item.tipo != 8023 {
            Color::from_hex(item.color as u32)
        } else if crate::symbols::symbols_retired::is_retired_tipo(item.tipo) {
            tok.amber
        } else {
            tok.ink
        }
    }

    /// Com que se enche o corpo da peça.
    ///
    /// Uma peça que mostra o estado no desenho não leva cor de fundo: um semicondutor vazado está
    /// bloqueado. A luz de uma lâmpada e a tecla do botão de painel são a exceção: têm a cor das
    /// propriedades.
    fn catalog_fill(&self, item: &SchematicItem, st: &ItemSimState, active: bool) -> Option<Color> {
        let tok = self.tokens();
        let is_lamp = item.is_lamp_or_signaling();
        let is_key = item.tipo == 8023;
        let glows = !crate::symbols::shows_state(item)
            || crate::symbols::is_pilot_lamp(item.tipo)
            || is_key;
        let lamp = |a: f32| {
            Some(Color {
                a,
                ..tok.lamp_color(item.color)
            })
        };
        if active && glows {
            return match item.tipo {
                // A intermitente só está acesa em metade do tempo.
                9009 => lamp(if st.timer_phase == 0 { 0.85 } else { 0.12 }),
                _ if is_lamp || is_key => lamp(0.75),
                7500..=7600 => Some(Color {
                    a: 0.25,
                    ..if st.sensor_triggered {
                        tok.success
                    } else {
                        tok.primary
                    }
                }),
                10500..=10509 | 10550 => Some(Color {
                    a: 0.20,
                    ..tok.primary
                }),
                _ => None,
            };
        }
        if self.shows_fault(item, st) {
            return Some(Color {
                a: 0.30,
                ..tok.danger
            });
        }
        // Em repouso, a cor escolhida para a lente ou a tecla, ao de leve.
        if is_key {
            lamp(0.30)
        } else if is_lamp && glows {
            lamp(0.20)
        } else {
            None
        }
    }

    /// Num fusível, o vermelho fica só no polo fundido.
    fn shows_fault(&self, item: &SchematicItem, st: &ItemSimState) -> bool {
        self.sim_running && st.fault && crate::symbols::config::fused_poles(item.tipo) == 0
    }

    /// Os bornes e os nomes deles.
    fn draw_pins(&self, frame: &mut Frame, item: &SchematicItem, sym: &SymbolDef) {
        for (idx, name, (x, y)) in sym.world_pins(item) {
            if self.show_terminals {
                self.draw_terminal(frame, x as f32, y as f32);
            }
            if self.shows_pin_names() && item.pin_visibility.get(idx).copied().unwrap_or(1) == 1 {
                let at = labels::pin_label(sym, item, idx, &name);
                self.draw_pin_name(frame, name, at, labels::pin_text(sym, item, idx));
            }
        }
    }

    pub(super) fn shows_pin_names(&self) -> bool {
        self.show_texts && self.show_pin_numbers && self.doc.settings.show_pin_numbers_flag()
    }

    pub(super) fn draw_pin_name(&self, frame: &mut Frame, name: String, at: Place, size: f32) {
        frame.fill_text(Text {
            content: name,
            position: self.world_to_screen(at.x, at.y),
            color: self.tokens().text2,
            size: self.letter(size),
            horizontal_alignment: at.h,
            vertical_alignment: at.v,
            ..Text::default()
        });
    }

    /// A TAG (-KM1, -Q1), com o que mais se escrever ao lado dela.
    pub(super) fn draw_tag(&self, frame: &mut Frame, item: &SchematicItem, content: String) {
        if !self.show_texts
            || !self.doc.settings.show_tags_flag()
            || item.show_tag != 1
            || item.tag.is_empty()
        {
            return;
        }
        let at = labels::tag(item, &content);
        frame.fill_text(Text {
            content,
            position: self.world_to_screen(at.x, at.y),
            color: self.tokens().w_cmd,
            size: self.letter(labels::TAG_TEXT),
            horizontal_alignment: at.h,
            vertical_alignment: at.v,
            ..Text::default()
        });
    }

    /// Uma peça que o catálogo já não tem: uma caixa tracejada com a TAG, para nunca desaparecer.
    pub(super) fn draw_unknown_part(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        selected: bool,
    ) {
        let tok = self.tokens();
        let corner = self.world_to_screen((item.x1 - 6) as f32, (item.y1 - 6) as f32);
        let size = Size::new(12.0 * self.zoom, 12.0 * self.zoom);
        let color = if selected { tok.focus } else { tok.amber };
        let mut stroke = Stroke::default().with_color(color).with_width(1.3);
        stroke.line_dash = LineDash {
            segments: &[3.0, 2.0],
            offset: 0,
        };
        frame.stroke(&Path::rectangle(corner, size), stroke);
        let content = if item.tag.is_empty() { "?" } else { &item.tag };
        frame.fill_text(Text {
            content: content.to_string(),
            position: Point::new(corner.x + 2.0, corner.y + 2.0),
            color,
            size: self.letter(labels::TAG_TEXT),
            ..Text::default()
        });
    }
}
