//! As peças com desenho de uma biblioteca: as de ar e óleo, as importadas e as do utilizador.

use super::parts::SymbolInk;
use super::SheetView;
use crate::base::scene::{Color, Frame, Horizontal, Point, Size, Text, Vertical};
use crate::model::{transform_offset_f32, ItemSimState, SchematicItem};
use crate::sheet::labels;
use crate::symbols::held;
use crate::symbols::pneu::{
    cilindro, giratorios, hidraulica, palette, svg_editaveis, symbols as pneu, valvulas_fixas,
};
use crate::symbols::svg_symbol::{get_parsed_svg, SvgShape};

impl<'a> SheetView<'a> {
    pub(super) fn draw_library_part(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        slug: &str,
        selected: bool,
    ) {
        let tok = self.tokens();
        let st = self.doc.sim.get(item.id);
        // Num atuador de ar vê-se o movimento, e num cilindro o ar nas câmaras: não muda de cor.
        let air_cylinder = cilindro::tem_curso(slug);
        let active = self.sim_running && !air_cylinder && (st.active || st.manual_latched);
        let color = if selected {
            tok.focus
        } else if self.sim_running && st.fault {
            tok.danger
        } else if active {
            tok.success
        } else if item.color != 0 {
            self.user_color(item.color)
        } else {
            tok.ink
        };
        // Nos motores só os triângulos do óleo e a ponta da seta têm preenchimento.
        let motor = slug == hidraulica::MOTOR || giratorios::e_motor(slug);
        let fill = (active && !motor).then_some(Color {
            a: 0.35,
            ..tok.success
        });

        if selected {
            self.draw_library_selection(frame, item, slug);
        }
        let drawing = self.library_drawing(item, slug, &st, active);
        if self.sim_running && air_cylinder {
            self.draw_cylinder_air(frame, item);
        }
        let ink = SymbolInk {
            color,
            width: 1.5,
            fill,
            span: 1.0,
        };
        self.draw_svg_symbol(frame, item, &drawing, ink);

        if self.sim_running && pneu::classe_manometro(slug) {
            self.draw_gauge_reading(frame, item, slug, &st);
        }
        if self.show_terminals {
            self.draw_library_terminals(frame, item, slug, &drawing);
        }
        // Bornes elétricos de pressostatos e conversores: o nome vem das propriedades.
        if self.shows_pin_names() {
            for (name, at) in labels::fluid_pin_labels(item) {
                self.draw_pin_name(frame, name, at, labels::PIN_TEXT);
            }
        }
        self.draw_tag(frame, item, self.fluid_label(item));
    }

    fn draw_library_selection(&self, frame: &mut Frame, item: &SchematicItem, slug: &str) {
        let Some(parsed) = get_parsed_svg(&valvulas_fixas::desenho_da_peca(item, slug)) else {
            return;
        };
        let s = parsed.scale_factor();
        let (x, y, w, h) = parsed.view_box;
        let (x, y, w, h) = (x * s, y * s, w * s, h * s);
        let (ax, ay) = transform_offset_f32(x, y, item.orientation);
        let (bx, by) = transform_offset_f32(x + w, y + h, item.orientation);
        let (ox, oy) = (item.x1 as f32, item.y1 as f32);
        self.draw_selection_box(
            frame,
            ((ox + ax.min(bx)) - 2.0, (oy + ay.min(by)) - 2.0),
            ((ox + ax.max(bx)) + 2.0, (oy + ay.max(by)) + 2.0),
        );
    }

    /// O desenho no estado em que a peça está: a haste no sítio, a válvula na posição.
    fn library_drawing(
        &self,
        item: &SchematicItem,
        slug: &str,
        st: &ItemSimState,
        active: bool,
    ) -> String {
        palette::ensure_svg_registrados();
        if !self.sim_running {
            let held = self.doc.sim.held.contains(&item.id);
            let held = held.then(|| held::valve_drawing(item, slug)).flatten();
            return held.unwrap_or_else(|| pneu::chave_parada(item, slug));
        }
        let drawn = valvulas_fixas::desenho_da_peca(item, slug);
        if let Some(key) = pneu::chave_animada(&drawn, st.timer_elapsed_ms) {
            return key;
        }
        let use_active = active || pneu::classe_manometro(slug);
        let active_key = pneu::chave_ativa(slug, st.motor_dir);
        if use_active && get_parsed_svg(&active_key).is_some() {
            active_key
        } else {
            slug.to_string()
        }
    }

    /// A pressão do ramo, dentro do visor do manómetro, ou o que um sensor lê.
    fn draw_gauge_reading(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        slug: &str,
        st: &ItemSimState,
    ) {
        let shown = svg_editaveis::leituras(slug, item.orientation, st.timer_elapsed_ms);
        for ((dx, dy), reading) in shown {
            frame.fill_text(Text {
                position: self.world_to_screen(item.x1 as f32 + dx, item.y1 as f32 + dy),
                color: self.tokens().ink,
                size: self.letter(labels::reading_text(slug, &reading)),
                content: reading,
                horizontal_alignment: Horizontal::Center,
                vertical_alignment: Vertical::Center,
                ..Text::default()
            });
        }
    }

    /// Os bornes do desenho, se a peça se liga a fios ou tubos.
    fn draw_library_terminals(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        slug: &str,
        drawing: &str,
    ) {
        let is_wireable = crate::symbols::canonical::global_dictionary()
            .and_then(|dict| dict.get(slug))
            .is_none_or(|el| el.is_wireable());
        let Some(parsed) = get_parsed_svg(drawing).filter(|_| is_wireable) else {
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
                self.draw_terminal(frame, (item.x1 as f32) + dx, (item.y1 as f32) + dy);
            }
        }
    }

    /// Ar nas câmaras de um cilindro, com a cor da pressão dos tubos.
    fn draw_cylinder_air(&self, frame: &mut Frame, item: &SchematicItem) {
        for zone in cilindro::camaras(item, &self.doc.sim) {
            let [x, y, w, h] = zone.area;
            let corner = |lx: f32, ly: f32| {
                let (rx, ry) = transform_offset_f32(lx, ly, item.orientation);
                self.world_to_screen(item.x1 as f32 + rx, item.y1 as f32 + ry)
            };
            let (a, b) = (corner(x, y), corner(x + w, y + h));
            let [r, g, b_] = zone.cor;
            frame.fill_rectangle(
                Point::new(a.x.min(b.x), a.y.min(b.y)),
                Size::new((a.x - b.x).abs(), (a.y - b.y).abs()),
                Color::from_rgba(r, g, b_, cilindro::OPACIDADE_CAMARA),
            );
        }
    }

    /// TAG de uma peça de fluidos. Os símbolos da biblioteca não se animam: durante a simulação
    /// mostram a leitura ao lado da TAG.
    fn fluid_label(&self, item: &SchematicItem) -> String {
        let label = pneu::rotulo_com_vinculos(item);
        if self.sim_running && crate::symbols::pneu::qet_hidraulico::simbolo_do_item(item).is_some()
        {
            if let Some(reading) =
                crate::sim::fluids::live_reading_in(self.language, item, &self.doc.sim)
            {
                return format!("{label}  {reading}");
            }
        }
        label
    }
}
