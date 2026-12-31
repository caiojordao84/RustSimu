//! A cor, a grossura e os textos dos fios e dos tubos.

use super::tokens::{halo_for, OIL_TUBE_INK, SIGNAL_INK};
use super::SheetView;
use crate::base::scene::{Color, Frame, LineCap, LineDash, Path, Point, Stroke, Text, Vector};
use crate::model::{Potential, SchematicItem};

/// Como se pinta um fio: cor, largura, contorno, tracejado da terra e brilho com tensão.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WirePaint {
    pub color: Color,
    pub width: f32,
    pub halo: Option<Color>,
    pub stripe: Option<Color>,
    pub glow: bool,
}

impl<'a> SheetView<'a> {
    pub(super) fn draw_wire(&self, frame: &mut Frame, item: &SchematicItem, selected: bool) {
        let tok = self.tokens();
        let mut paint = self.wire_paint(item);
        if selected {
            paint.color = tok.focus;
            paint.width += 1.0;
            paint.stripe = None;
            paint.halo = None;
        }
        let (color, width) = (paint.color, paint.width);
        let aside = self.wire_displacement(item);
        let (ox, oy) = if item.x1 == item.x2 {
            (aside, 0.0)
        } else {
            (0.0, aside)
        };
        let line = Path::line(
            self.world_to_screen(item.x1 as f32 + ox, item.y1 as f32 + oy),
            self.world_to_screen(item.x2 as f32 + ox, item.y2 as f32 + oy),
        );
        let round = |color: Color, width: f32| {
            Stroke::default()
                .with_color(color)
                .with_width(width)
                .with_line_cap(LineCap::Round)
        };
        if paint.glow {
            frame.stroke(&line, round(Color { a: 0.28, ..color }, width + 5.0));
        }
        if let Some(halo) = paint.halo {
            frame.stroke(&line, round(halo, width + 2.4));
        }
        frame.stroke(&line, Stroke::default().with_color(color).with_width(width));
        if let Some(stripe) = paint.stripe {
            let dash = (2.0 * self.zoom).max(4.0);
            frame.stroke(
                &line,
                Stroke {
                    line_dash: LineDash {
                        segments: &[dash, dash],
                        offset: 0,
                    },
                    ..Stroke::default().with_color(stripe).with_width(width)
                },
            );
        }
        // O tronco de uma mangueira é oco.
        if item.is_hose_trunk() {
            let inner = Stroke::default()
                .with_color(tok.bg_canvas)
                .with_width((width * 0.35).max(0.8));
            frame.stroke(&line, inner);
        }
    }

    /// Quanto se afasta um fio dos que lhe passam por cima, com essa opção ligada na folha.
    fn wire_displacement(&self, item: &SchematicItem) -> f32 {
        if self.doc.settings.displace_lines == 0 {
            return 0.0;
        }
        let horizontal = item.y1 == item.y2;
        if horizontal == (item.x1 == item.x2) {
            // Um fio inclinado, ou sem comprimento, não se afasta.
            return 0.0;
        }
        // Onde o fio está num eixo, nas duas pontas, e de onde a onde vai no outro.
        let track = |i: &SchematicItem| {
            if horizontal {
                ([i.y1, i.y2], i.x1.min(i.x2), i.x1.max(i.x2))
            } else {
                ([i.x1, i.x2], i.y1.min(i.y2), i.y1.max(i.y2))
            }
        };
        let (axis, start, end) = track(item);
        let covers = |other: &&SchematicItem| {
            let (other_axis, from, to) = track(other);
            other.id < item.id && other.is_wire() && other_axis == axis && start < to && from < end
        };
        let rank = self.doc.items.iter().filter(covers).count();
        rank as f32 * self.doc.settings.line_displacement_offset()
    }

    pub(super) fn draw_junction(&self, frame: &mut Frame, item: &SchematicItem) {
        let (color, _) = self.wire_color(item);
        let center = self.world_to_screen(item.x1 as f32, item.y1 as f32);
        frame.fill(
            &Path::circle(center, (0.9 * self.zoom).clamp(2.2, 5.0)),
            color,
        );
    }

    pub fn wire_color(&self, item: &SchematicItem) -> (Color, f32) {
        let p = self.wire_paint(item);
        (p.color, p.width)
    }

    /// Largura de traço de um fio fora da simulação.
    pub fn wire_base_width(&self, item: &SchematicItem) -> f32 {
        if item.is_hose_trunk() {
            3.2
        } else {
            crate::project::wires::base_width(self.doc.settings.line_thickness, item.extra_int1)
        }
    }

    /// Cor de um condutor: a do próprio fio, se o utilizador lhe deu uma, senão a da sua linha.
    pub fn conductor_paint(
        &self,
        item: &SchematicItem,
        role: Option<crate::project::wires::Conductor>,
    ) -> (Color, Option<Color>) {
        use crate::project::wires::Conductor;
        if item.color != 0 {
            return (Color::from_hex(item.color as u32), None);
        }
        match role {
            Some(Conductor::PE) => (
                Color::from_hex(self.wire_colors.pe),
                Some(Color::from_hex(self.wire_colors.pe_stripe)),
            ),
            Some(c) => (Color::from_hex(self.wire_colors.get(c)), None),
            None => (self.tokens().ink, None),
        }
    }

    pub fn wire_paint(&self, item: &SchematicItem) -> WirePaint {
        use crate::project::wires::Conductor;
        let tok = self.tokens();
        let finish = |color: Color, width: f32, stripe: Option<Color>, glow: bool| WirePaint {
            color,
            width,
            halo: halo_for(Color { a: 1.0, ..color }, tok.sheet),
            stripe,
            glow,
        };
        if item.tipo == 4005 || item.is_hose_trunk() {
            // Tubo pneumático e tronco de mangueira: cor da tinta (tubos na Fase 10).
            if self.sim_running {
                if let Some(p) = self.fluid_paint(item) {
                    return p;
                }
            }
            let w = if item.tipo == 4005 {
                self.wire_base_width(item).max(2.0)
            } else {
                self.wire_base_width(item)
            };
            // O tubo de óleo distingue-se do de ar por um castanho escuro (o tracejado é das
            // linhas de pilotagem, pela ISO 1219).
            let ink = if item.is_oil_tube() && !self.plain_wires {
                OIL_TUBE_INK
            } else {
                tok.ink
            };
            return finish(ink, w, None, false);
        }
        if item.is_signal() {
            // Um sinal tem valor também a zero volts: a cor não muda com a simulação.
            let color = match item.color {
                0 if self.plain_wires => tok.ink,
                0 => SIGNAL_INK,
                own => Color::from_hex(own as u32),
            };
            return finish(color, self.wire_base_width(item), None, false);
        }
        let roles = (self.roles).get_or_init(|| crate::project::wires::roles(&self.doc.items));
        let role = crate::project::wires::role_of(item, roles);
        let base = self.wire_base_width(item);

        if self.plain_wires && !self.sim_running {
            return finish(tok.ink, base, None, false);
        }
        if !self.sim_running {
            let (color, stripe) = self.conductor_paint(item, role);
            return finish(color, base, stripe, false);
        }
        if let Some(p) = self.fluid_paint(item) {
            return p;
        }
        // Simulação: o fio mantém a sua cor; com tensão fica mais grosso e brilha,
        // sem tensão fica esbatido. O curto-circuito usa a cor de erro.
        let potential = self.doc.sim_potential(item.id);
        let live_role = match potential {
            Potential::L1 => Some(Conductor::L1),
            Potential::L2 => Some(Conductor::L2),
            Potential::L3 => Some(Conductor::L3),
            Potential::N => Some(Conductor::N),
            Potential::PE => Some(Conductor::PE),
            Potential::DcPos => Some(Conductor::DcPos),
            Potential::DcNeg => Some(Conductor::DcNeg),
            Potential::ShortCircuit => return finish(tok.danger, base + 2.0, None, true),
            Potential::None => None,
        };
        match live_role {
            Some(live) => {
                let (color, stripe) = self.conductor_paint(item, role.or(Some(live)));
                finish(color, base + 1.2, stripe, live != Conductor::PE)
            }
            None => {
                let (color, stripe) = if self.plain_wires {
                    (tok.ink, None)
                } else {
                    self.conductor_paint(item, role)
                };
                let dim = |c: Color| Color { a: 0.4, ..c };
                WirePaint {
                    halo: None,
                    ..finish(dim(color), base, stripe.map(dim), false)
                }
            }
        }
    }

    /// Cor de um tubo de ar ou de óleo durante a simulação: escala contínua pela pressão
    /// (ver [`crate::symbols::pneu::pressao`]).
    pub fn fluid_paint(&self, item: &SchematicItem) -> Option<WirePaint> {
        use crate::symbols::pneu::pressao::{pintura, Pintura};
        let paint = |color: Color, width: f32| WirePaint {
            color,
            width,
            halo: None,
            stripe: None,
            glow: false,
        };
        match pintura(self.doc.sim.tube_reading(item.id)?) {
            Pintura::Erro => Some(paint(self.tokens().danger, 3.0)),
            Pintura::Cor([r, g, b], w) => Some(paint(Color::from_rgb(r, g, b), w)),
            Pintura::Normal => None,
        }
    }

    /// Os números e as secções dos fios, por cima de todos eles.
    pub(super) fn draw_wire_labels(&self, frame: &mut Frame) {
        if !self.show_texts || !self.doc.settings.show_tags_flag() {
            return;
        }
        let tok = self.tokens();
        for (k, label) in crate::project::numbering::labels(&self.doc.items) {
            let item = &self.doc.items[k];
            let selected = self.selected_ids.contains(&item.id);
            let text = Text {
                content: label.text,
                color: if selected { tok.focus } else { tok.text },
                size: self.letter(crate::project::numbering::LABEL_TEXT),
                horizontal_alignment: label.place.h,
                vertical_alignment: label.place.v,
                ..Text::default()
            };
            let at = self.world_to_screen(label.place.x, label.place.y);
            if label.turned {
                frame.with_save(|frame| {
                    frame.translate(Vector::new(at.x, at.y));
                    frame.rotate(-std::f32::consts::FRAC_PI_2);
                    frame.fill_text(Text {
                        position: Point::ORIGIN,
                        ..text
                    });
                });
            } else {
                frame.fill_text(Text {
                    position: at,
                    ..text
                });
            }
        }
    }
}
