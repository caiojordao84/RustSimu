//! Os fios, os tubos, os nós e os números deles.

use std::fmt::Write;

use super::{hex, SvgSheet, WireInk};
use crate::model::{Potential, SchematicItem, SINAL};
use crate::project::wires::{self, Conductor, WireColors, DEFAULT_WIRE_COLORS};
use crate::symbols::pneu::pressao::{self, pintura, Pintura};

/// O condutor que a tensão de um fio indica.
fn live_conductor(potential: Potential) -> Option<Conductor> {
    match potential {
        Potential::None | Potential::ShortCircuit => None,
        Potential::L1 => Some(Conductor::L1),
        Potential::L2 => Some(Conductor::L2),
        Potential::L3 => Some(Conductor::L3),
        Potential::N => Some(Conductor::N),
        Potential::PE => Some(Conductor::PE),
        Potential::DcPos => Some(Conductor::DcPos),
        Potential::DcNeg => Some(Conductor::DcNeg),
    }
}

/// Cor e espessura de um fio com tensão na simulação; `None` se está sem tensão.
fn live_paint(potential: Potential) -> Option<(String, f32)> {
    if potential == Potential::ShortCircuit {
        return Some(("#d32f2f".to_string(), 3.2));
    }
    let conductor = live_conductor(potential)?;
    Some((wires::hex(DEFAULT_WIRE_COLORS.get(conductor)), 2.8))
}

impl SvgSheet<'_> {
    pub(super) fn write_wires(&mut self) {
        let conductors = match self.opts.wires {
            WireInk::Conductors { colors, sheet } if !self.opts.monochrome => Some((colors, sheet)),
            _ => None,
        };
        if let Some((colors, sheet)) = &conductors {
            self.write_conductors(colors, *sheet);
        }
        for item in self.items().filter(|i| i.is_wire()) {
            // Com a cor dos condutores, aqui ficam só os tubos.
            if conductors.is_some() && !item.is_tube() && !item.is_hose_trunk() {
                continue;
            }
            let [ax, ay, bx, by] =
                [item.x1, item.y1, item.x2, item.y2].map(|v| v as f32 * self.scale);
            let (color, width) = self.wire_paint(item);
            let _ = writeln!(
                self.out,
                r#"  <line x1="{ax:.1}" y1="{ay:.1}" x2="{bx:.1}" y2="{by:.1}" stroke="{color}" stroke-width="{width:.1}"/>"#
            );
        }
        if conductors.is_some() {
            return;
        }
        for item in self.items().filter(|i| i.is_junction()) {
            let (x, y) = (item.x1 as f32 * self.scale, item.y1 as f32 * self.scale);
            let radius = 0.9 * self.scale;
            let color = self.junction_ink(item);
            let _ = writeln!(
                self.out,
                r#"  <circle cx="{x:.1}" cy="{y:.1}" r="{radius:.1}" fill="{color}"/>"#
            );
        }
    }

    /// A cor e a espessura de um fio: a tensão ou a pressão na simulação, a cor própria ou a do
    /// tipo dele.
    fn wire_paint(&self, item: &SchematicItem) -> (String, f32) {
        let paint = |color: &str, width: f32| (color.to_string(), width);
        if self.opts.monochrome {
            return paint("#000000", 1.4);
        }
        let potential = self.doc.sim_potential(item.id);
        let live = (self.opts.simulation && !item.is_tube() && !item.is_signal())
            .then(|| live_paint(potential))
            .flatten();
        if let Some(live) = live {
            return live;
        }
        let has_fluids = !self.doc.sim.fluids.sem_pecas();
        let reading = (has_fluids && item.is_tube())
            .then(|| self.doc.sim.tube_reading(item.id))
            .flatten();
        if let Some(reading) = reading {
            return match pintura(reading) {
                Pintura::Erro => paint("#d32f2f", 3.0),
                Pintura::Cor(color, width) => (pressao::hex(color), width),
                Pintura::Normal if item.is_oil_tube() => paint("#7a4a12", 1.6),
                Pintura::Normal => paint("#1b2230", 1.6),
            };
        }
        // A espessura escolhida para o fio ou para o projeto, como no ecrã.
        let width = wires::base_width(self.doc.settings.line_thickness, item.extra_int1);
        if self.opts.wires == WireInk::Plain {
            return paint("#1b2230", width);
        }
        if has_fluids && item.tipo == 4003 {
            return match potential {
                Potential::DcPos | Potential::L1 => paint("#e60000", 2.4),
                Potential::DcNeg | Potential::N => paint("#1461d1", 2.2),
                _ => paint("#64748b", 1.4),
            };
        }
        if item.color != 0 {
            return (hex(item.color), width);
        }
        let color = match item.tipo {
            4003 => "#b91c1c",
            4004 => "#2563eb",
            4005 if item.is_oil_tube() => "#7a4a12",
            SINAL => SIGNAL_INK,
            _ => "#1b2230",
        };
        paint(color, width)
    }

    fn junction_ink(&self, item: &SchematicItem) -> String {
        if self.opts.monochrome {
            "#000000".to_string()
        } else if self.opts.wires == WireInk::Plain || item.color == 0 {
            "#1b2230".to_string()
        } else {
            hex(item.color)
        }
    }

    /// Fios e nós com as cores dos condutores, pelas mesmas regras da folha do computador: a
    /// cor própria do fio, senão a da sua linha; a terra às riscas; contorno se se confunde
    /// com a folha. Na simulação, com tensão é mais grosso e brilha; sem tensão fica esbatido.
    fn write_conductors(&mut self, colors: &WireColors, sheet: u32) {
        let roles = wires::roles(&self.doc.items);
        // Os contornos ficam por baixo de todos os fios, para não cortarem os vizinhos.
        let (mut under, mut over) = (String::new(), String::new());
        for item in self.items() {
            let wire = item.is_wire() && !item.is_tube() && !item.is_hose_trunk();
            if !(wire || item.is_junction()) {
                continue;
            }
            let potential = self.doc.sim_potential(item.id);
            let live =
                live_conductor(potential).filter(|_| self.opts.simulation && !item.is_signal());
            let short = self.opts.simulation && potential == Potential::ShortCircuit;
            let role = wires::role_of(item, &roles).or(live);
            let color = match role {
                _ if short => 0xD32F2F,
                _ if item.color != 0 => item.color as u32 & 0xFF_FFFF,
                _ if item.is_signal() => 0x6D_28D9,
                Some(role) => colors.get(role),
                None if wires::luminance(sheet) < 0.2 => 0xD2CFC8,
                None => 0x1B2230,
            };
            let paint = ConductorPaint {
                color,
                halo: wires::halo_for(color, sheet),
                stripe: (role == Some(Conductor::PE) && item.color == 0 && !short)
                    .then_some(colors.pe_stripe),
                live: live.is_some() || short,
                glows: short || live.is_some_and(|l| l != Conductor::PE),
                dim: self.opts.simulation && live.is_none() && !short && !item.is_signal(),
            };
            if wire {
                self.conductor_wire(item, &paint, &mut under, &mut over);
            } else {
                self.conductor_node(item, &paint, &mut under, &mut over);
            }
        }
        self.out += &under;
        self.out += &over;
    }

    fn conductor_node(
        &self,
        item: &SchematicItem,
        paint: &ConductorPaint,
        under: &mut String,
        over: &mut String,
    ) {
        let (x, y) = (item.x1 as f32 * self.scale, item.y1 as f32 * self.scale);
        let dot = |out: &mut String, color: u32, radius: f32| {
            let color = wires::hex(color);
            let _ = writeln!(
                out,
                r#"  <circle class="fio" cx="{x:.1}" cy="{y:.1}" r="{radius:.1}" fill="{color}"/>"#
            );
        };
        let radius = 0.9 * self.scale;
        if let Some(halo) = paint.halo {
            dot(under, halo, radius + 0.7);
        }
        dot(over, paint.color, radius);
    }

    fn conductor_wire(
        &self,
        item: &SchematicItem,
        paint: &ConductorPaint,
        under: &mut String,
        over: &mut String,
    ) {
        let [x, y, x2, y2] = [item.x1, item.y1, item.x2, item.y2].map(|v| v as f32 * self.scale);
        let line = |out: &mut String, color: u32, width: f32, more: &str| {
            let color = wires::hex(color);
            let _ = writeln!(
                out,
                r#"  <line class="fio" x1="{x:.1}" y1="{y:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="{color}" stroke-width="{width:.1}"{more}/>"#
            );
        };
        // Mais grossos do que nas exportações: num ecrã pequeno um traço fino perde a cor.
        // Na proporção da espessura escolhida; a de um projeto novo (1,8 px) dá estes valores.
        let k = wires::base_width(self.doc.settings.line_thickness, item.extra_int1) / 1.8;
        let width = k * if paint.live { 3.8 } else { 2.6 };
        if paint.glows {
            // Um fio que se confunde com a folha brilha com a cor do contorno.
            let glow = paint.halo.unwrap_or(paint.color);
            let more = r#" stroke-linecap="round" opacity="0.28""#;
            line(under, glow, width + 5.0, more);
        }
        if let Some(halo) = paint.halo {
            // Discreto, para não desbotar a cor do fio.
            let opacity = if paint.dim { 0.25 } else { 0.55 };
            let more = format!(r#" stroke-linecap="round" opacity="{opacity}""#);
            line(under, halo, width + 1.4, &more);
        }
        let dim = if paint.dim { r#" opacity="0.45""# } else { "" };
        line(over, paint.color, width, dim);
        if let Some(stripe) = paint.stripe {
            let more = format!(r#" stroke-dasharray="8 8"{dim}"#);
            line(over, stripe, width, &more);
        }
    }

    /// Os números e as secções dos fios, por cima de tudo.
    pub(super) fn write_wire_labels(&mut self) {
        if !self.doc.settings.show_tags_flag() {
            return;
        }
        let color = self.pick("#000000", "#1b2230");
        let size = crate::project::numbering::LABEL_TEXT * self.letters;
        for (k, label) in crate::project::numbering::labels(&self.doc.items) {
            let id = self.doc.items[k].id;
            if self.ids.is_some_and(|ids| !ids.contains(&id)) {
                continue;
            }
            let (x, y, anchor) = label.place.svg(self.scale, size);
            let mut attrs = anchor.to_string();
            if label.turned {
                let (cx, cy) = (label.place.x * self.scale, label.place.y * self.scale);
                let _ = write!(attrs, r#" transform="rotate(-90 {cx:.1} {cy:.1})""#);
            }
            self.text((x, y), &attrs, size, color, &label.text);
        }
    }
}

/// Uma linha de sinal, com a cor que tem na folha do computador.
const SIGNAL_INK: &str = "#6d28d9";

/// Como se pinta um fio com a cor do condutor.
struct ConductorPaint {
    color: u32,
    /// O contorno, se a cor se confunde com a folha.
    halo: Option<u32>,
    /// A segunda cor da terra.
    stripe: Option<u32>,
    live: bool,
    glows: bool,
    /// Sem tensão, com a simulação a correr.
    dim: bool,
}
