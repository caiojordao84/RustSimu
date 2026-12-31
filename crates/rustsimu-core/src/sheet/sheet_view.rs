//! Desenho de uma folha em formas (`scene`), sem interface gráfica.
//!
//! A aplicação faz uma `SheetView` com o estado dela, pede `draw` e reproduz as formas no
//! seu motor.

mod catalog_part;
mod frame;
mod graphics;
mod items;
mod library_part;
mod parts;
mod status;
mod tokens;
mod wires;

use crate::base::scene::{Frame, Point, Vector};
use crate::model::page::{sheet_dimensions_cad, SVG_SCALE};
use crate::model::{SchematicDocument, SchematicItem};

pub use tokens::{halo_for, ink_on_dark, SheetTokens, OIL_TUBE_INK};
pub use wires::WirePaint;

/// O projeto sem o que a vista esconde (TAGs e textos, números dos bornes, carimbo), para
/// quem desenha a folha pela exportação. Sem nada escondido, é o próprio projeto.
pub fn hide_for_view(
    doc: &SchematicDocument,
    texts: bool,
    pin_numbers: bool,
    cajetin: bool,
) -> std::borrow::Cow<'_, SchematicDocument> {
    if texts && pin_numbers && cajetin {
        return std::borrow::Cow::Borrowed(doc);
    }
    let mut copy = doc.clone();
    let flags = &mut copy.settings.view_flags;
    if !texts {
        flags[0] = 0;
        flags[2] = 0;
    }
    if !texts || !pin_numbers {
        flags[1] = 0;
    }
    if !cajetin {
        flags[3] = 0;
    }
    std::borrow::Cow::Owned(copy)
}

/// Leitura do tubo que passa no ponto `at` (unidades da folha), durante a simulação:
/// pressão, vácuo ou mistura. Sem ar nem óleo no tubo, nada.
pub fn tube_reading_at(doc: &SchematicDocument, at: (i32, i32)) -> Option<String> {
    let (hx, hy) = at;
    let reading = doc.items.iter().filter(|i| i.is_wire()).find_map(|i| {
        crate::sim::graph::point_on_segment(hx, hy, i.x1, i.y1, i.x2, i.y2)
            .then(|| doc.sim.tube_reading(i.id))
            .flatten()
            .filter(|l| {
                l.estado != fluidos::contrato::NoFluido::SemPressao || l.vacuo || l.misturado
            })
    })?;
    Some(crate::symbols::pneu::pressao::texto(reading))
}

/// A linha (L1, N, PE…) de cada fio, pelo `id` dele.
pub type Roles = std::sync::Arc<std::collections::HashMap<i32, crate::project::wires::Conductor>>;

/// Estado da vista de uma folha: documento, seleção, zoom e opções de exibição.
#[derive(Clone)]
pub struct SheetView<'a> {
    pub language: crate::text::i18n::AppLanguage,
    pub doc: &'a SchematicDocument,
    pub selected_id: Option<i32>,
    pub selected_ids: &'a std::collections::HashSet<i32>,
    pub sim_running: bool,
    pub show_grid: bool,
    pub grid_density: crate::model::GridDensity,
    /// TAGs, valores e números dos bornes.
    pub show_texts: bool,
    /// Os números dos bornes, mesmo com os textos à vista.
    pub show_pin_numbers: bool,
    pub show_terminals: bool,
    pub show_cajetin: bool,
    pub show_text_grid: bool,
    pub show_cell_bounds: bool,
    pub is_dark: bool,
    /// Cores do tema para a folha.
    pub tokens: SheetTokens,
    pub zoom: f32,
    pub pan: Vector,
    /// Cores dos condutores escolhidas pelo utilizador.
    pub wire_colors: &'a crate::project::wires::WireColors,
    /// Fios todos com a tinta do desenho; na simulação só os que têm tensão ganham cor.
    pub plain_wires: bool,
    /// A linha a que cada fio pertence, contada uma vez por desenho: era isto que mais demorava.
    pub roles: std::cell::OnceCell<Roles>,
}

impl<'a> SheetView<'a> {
    /// Vista sem nada escolhido, com as opções por omissão do programa.
    pub fn new(
        doc: &'a SchematicDocument,
        selected_ids: &'a std::collections::HashSet<i32>,
        wire_colors: &'a crate::project::wires::WireColors,
    ) -> Self {
        Self {
            language: Default::default(),
            doc,
            selected_id: None,
            selected_ids,
            sim_running: false,
            show_grid: true,
            grid_density: Default::default(),
            show_texts: true,
            show_pin_numbers: true,
            show_terminals: true,
            show_cajetin: true,
            show_text_grid: false,
            show_cell_bounds: false,
            is_dark: true,
            tokens: SheetTokens::dark(),
            zoom: 1.0,
            pan: Vector::new(0.0, 0.0),
            wire_colors,
            plain_wires: false,
            roles: Default::default(),
        }
    }

    pub fn tokens(&self) -> SheetTokens {
        self.tokens
    }

    pub fn world_to_screen(&self, wx: f32, wy: f32) -> Point {
        Point::new(wx * self.zoom + self.pan.x, wy * self.zoom + self.pan.y)
    }

    /// Altura em pixels de uma letra com `units` na folha. Cresce e diminui sempre com ela, como as
    /// peças: um mínimo ou um máximo em pixels punha a TAG por cima do símbolo ou longe dele.
    fn letter(&self, units: f32) -> f32 {
        units * crate::sheet::title_block::scale(self.doc) * self.zoom
    }

    /// Desenha a folha inteira em `frame`, do tamanho da área visível. O que segue o rato (a
    /// peça ou o fio a colocar, a mira, as guias) é da interface.
    pub fn draw(&self, frame: &mut Frame) {
        let bounds = frame.size();
        let tok = self.tokens();

        // Fundo da área de trabalho do CADe_SIMU
        frame.fill_rectangle(Point::ORIGIN, bounds, tok.workspace);

        // Folha A4 + grade + Cajetín
        self.draw_sheet_and_cajetin(frame);

        // Camada 0 (base): objetos vetoriais e imagens abaixo dos cabos e elementos
        for item in &self.doc.items {
            if item.is_graphic_object() && !item.in_front() {
                self.draw_item(frame, item);
            }
        }
        // Camada 1: cabos elétricos
        for item in &self.doc.items {
            if item.is_wire() {
                self.draw_item(frame, item);
            }
        }
        // Camada 2 (topo): elementos elétricos, junções e anotações de texto
        for item in &self.doc.items {
            if !item.is_wire() && !item.is_graphic_object() {
                self.draw_item(frame, item);
            }
        }

        self.draw_wire_labels(frame);
        // Camada 3: as figuras e as imagens que o utilizador pôs à frente
        for item in self.doc.items.iter().filter(|i| i.in_front()) {
            self.draw_item(frame, item);
        }
    }
}

/// Retângulo `[x0, y0, x1, y1]`, em unidades da folha, dos traços e textos que a folha desenha para
/// estes elementos, no estado em que estão.
// RE: 0x00433d70 (`Exportar imagen` região desenhada `0x8111`)
pub(crate) fn drawn_extent(
    doc: &SchematicDocument,
    items: &[&SchematicItem],
    simulation: bool,
) -> Option<[f32; 4]> {
    use crate::base::scene::{Frame, Horizontal, PathStep, Shape, Size, Vector, Vertical};
    let (chosen, colors) = (
        std::collections::HashSet::new(),
        crate::project::wires::WireColors::default(),
    );
    let view = crate::sheet::sheet_view::SheetView {
        zoom: SVG_SCALE,
        pan: Vector::new(0.0, 0.0),
        sim_running: simulation,
        ..crate::sheet::sheet_view::SheetView::new(doc, &chosen, &colors)
    };
    let (w, h) = sheet_dimensions_cad(doc);
    let mut frame = Frame::new(Size::new(w * SVG_SCALE, h * SVG_SCALE));
    for item in items {
        view.draw_item(&mut frame, item);
    }
    let mut r = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    let mut add = |x0: f32, y0: f32, x1: f32, y1: f32| {
        r = [r[0].min(x0), r[1].min(y0), r[2].max(x1), r[3].max(y1)];
    };
    // Entre `Save` e `Restore` as coordenadas são as das letras rodadas do próprio símbolo.
    let mut turned = 0;
    for item in items.iter().filter(|i| i.is_image()) {
        let corners = [item.x1, item.y1, item.x2, item.y2].map(|v| v as f32 * SVG_SCALE);
        let [x0, y0, x1, y1] = corners;
        add(x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1));
    }
    for shape in &frame.shapes {
        match shape {
            Shape::Save => turned += 1,
            Shape::Restore => turned -= 1,
            Shape::Stroke(path, _) if turned == 0 => {
                for step in &path.steps {
                    match *step {
                        PathStep::MoveTo(p) | PathStep::LineTo(p) => add(p.x, p.y, p.x, p.y),
                        PathStep::Arc { center, radius, .. } => add(
                            center.x - radius,
                            center.y - radius,
                            center.x + radius,
                            center.y + radius,
                        ),
                        PathStep::Close => {}
                    }
                }
            }
            Shape::Text(t) if turned == 0 && !t.content.is_empty() => {
                let width = t.content.chars().count() as f32 * t.size * 0.6;
                let x = match t.horizontal_alignment {
                    Horizontal::Left => t.position.x,
                    Horizontal::Center => t.position.x - width / 2.0,
                    Horizontal::Right => t.position.x - width,
                };
                let y = match t.vertical_alignment {
                    Vertical::Top => t.position.y,
                    Vertical::Center => t.position.y - 0.6 * t.size,
                    Vertical::Bottom => t.position.y - 1.2 * t.size,
                };
                add(x, y, x + width, y + 1.2 * t.size);
            }
            _ => {}
        }
    }
    (r[0] <= r[2]).then(|| r.map(|v| v / SVG_SCALE))
}

#[cfg(test)]
mod tests;
