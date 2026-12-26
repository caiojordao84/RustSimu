//! Pôr peças, blocos, fios e formas na folha.

use std::collections::HashSet;

use super::{Editor, Held, Tapped, Tool};
use rustsimu_core::editing::circuits::Placed;
use rustsimu_core::editing::{self, align, selection, Shape};
use rustsimu_core::library::articles::{self, Article};
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::project::{cables, numbering, wires};

/// Passo com que as peças andam na folha: o mesmo que serve ao encaixe dos fios.
pub(super) const STEP: i32 = 3;

/// Coloca uma peça e liga-a ao que está em linha; devolve o seu número e os fios traçados.
fn place_and_link(
    doc: &mut SchematicDocument,
    part: &LibraryPart,
    at: (i32, i32),
    connect: bool,
) -> Option<(i32, Vec<align::Link>)> {
    let id = editing::place_part_wired(doc, part, at, 0, connect)?;
    let links = if connect {
        align::settle_placed(doc, id)
    } else {
        Vec::new()
    };
    Some((id, links))
}

fn dress(doc: &mut SchematicDocument, id: Option<i32>, article: Option<&Article>) {
    let item = doc.items.iter_mut().find(|i| Some(i.id) == id);
    if let (Some(item), Some(article)) = (item, article) {
        articles::dress(item, article);
    }
}

pub(super) fn segments(links: Vec<align::Link>) -> Vec<wires::Segment> {
    links.into_iter().map(|l| (l.from, l.to)).collect()
}

/// Onde vai cair a peça que se está a colocar, e os fios que vai trazer.
pub struct Landing {
    pub area: (i32, i32, i32, i32),
    pub wires: Vec<wires::Segment>,
}

impl Editor {
    /// Toque na folha em `(x, y)`, com a ferramenta atual. `reach` é a folga do dedo.
    pub fn tap(&mut self, x: f32, y: f32, reach: f32) -> Tapped {
        match self.tool.clone() {
            Tool::Select => {
                let hit = self.hit(x, y, reach);
                let alone: HashSet<i32> = hit
                    .map(|id| selection::group_of(&self.doc().items, id))
                    .into_iter()
                    .flatten()
                    .collect();
                if hit == self.selected && alone == self.chosen {
                    return Tapped::Nothing;
                }
                self.select(hit);
                Tapped::Selection
            }
            Tool::Wire(tipo) => {
                let at = self.snap(x, y, reach);
                self.wire_to(tipo, at)
            }
            Tool::Text => {
                let at = self.grid_point(x, y);
                let mut id = 0;
                self.edit(|doc| {
                    id = doc.next_id();
                    let mut item = SchematicItem::new_graphic(id, 8, at.0, at.1, at.0, at.1);
                    item.trailing_str = "Texto".into();
                    item.sync_text_bounds();
                    doc.items.push(item);
                });
                self.tool = Tool::Select;
                self.select(Some(id));
                Tapped::NewText(id)
            }
            Tool::Fill => {
                let Some(id) = editing::closed_shape_at(self.doc(), x, y) else {
                    return Tapped::Selection;
                };
                let color = self.fill_color;
                let filled = self.edit(|doc| {
                    if let Some(item) = doc.items.iter_mut().find(|i| i.id == id) {
                        rustsimu_core::model::apply_fill_bucket_to_item(item, color);
                    }
                });
                if filled {
                    Tapped::Changed
                } else {
                    Tapped::Selection
                }
            }
            Tool::Junction => {
                let at = self.grid_point(x, y);
                self.edit(|doc| {
                    editing::place_junction(doc, at);
                });
                Tapped::Changed
            }
            Tool::Shape(shape) => {
                let at = self.grid_point(x, y);
                // O primeiro toque marca o início, como o fio; o segundo desenha.
                let Some(from) = self.wire_from.take() else {
                    self.wire_from = Some(at);
                    return Tapped::Selection;
                };
                let at = self.shape_end(shape, from, at);
                let mut id = None;
                let lang = self.lang;
                let article = self.article.clone().filter(|_| shape == Shape::Cable);
                self.edit(|doc| {
                    id = editing::place_shape(doc, lang, shape, from, at);
                    dress(doc, id, article.as_ref());
                });
                self.adopt(id, article);
                self.select(id);
                match (shape, id) {
                    (_, None) => Tapped::Selection,
                    (editing::Shape::TextField, Some(id)) => {
                        self.tool = Tool::Select;
                        Tapped::NewText(id)
                    }
                    (editing::Shape::Cable, Some(_)) => {
                        self.tool = Tool::Select;
                        Tapped::NewCable
                    }
                    _ => Tapped::Changed,
                }
            }
            Tool::Circuit(held) => {
                let at = self.circuit_point(&held, x, y);
                let placed = self.place_circuit(&held, at);
                self.tool = Tool::Select;
                self.select_many(placed.ids, false);
                Tapped::Changed
            }
            Tool::Place(part) => {
                let at = self.grid_point(x, y);
                let mut id = None;
                let connect = self.wiring.connect;
                let article = self.article.clone();
                self.edit(|doc| {
                    id = place_and_link(doc, &part, at, connect).map(|placed| placed.0);
                    dress(doc, id, article.as_ref());
                });
                self.adopt(id, article);
                self.tool = Tool::Select;
                self.select(id);
                if id.is_some() {
                    Tapped::Changed
                } else {
                    Tapped::Nothing
                }
            }
        }
    }

    /// Onde fica o bloco com o rato em `(x, y)`: na grelha e sem sair da folha.
    fn circuit_point(&self, held: &Held, x: f32, y: f32) -> (i32, i32) {
        let sheet = rustsimu_core::project::xref::sheet_dimensions(self.doc());
        held.circuit.settle(sheet, self.grid_point(x, y))
    }

    /// O bloco entra de uma vez: com os cabos com nome, os fios numerados, se for o caso, e os
    /// dados das peças. Desfaz-se num só passo.
    fn place_circuit(&mut self, held: &Held, at: (i32, i32)) -> Placed {
        let (page, connect) = (self.active, self.wiring.connect);
        let mut placed = Placed::default();
        self.edit_pages(|pages| {
            let before = numbering::is_automatic(pages).then(|| pages.to_vec());
            placed = (held.circuit).place(pages, page, &held.filling, at, connect);
            cables::name_new(pages);
            if let Some(before) = before {
                numbering::settle(&before, pages);
            }
            !placed.ids.is_empty()
        });
        held.circuit.share_parts(&mut self.parts, &held.filling);
        placed
    }

    /// A peça entrou na folha: o projeto fica com os dados do artigo dela.
    fn adopt(&mut self, placed: Option<i32>, article: Option<Article>) {
        if let (Some(_), Some(article)) = (placed, article) {
            articles::adopt(&mut self.parts, &article);
            self.article = None;
        }
    }

    /// Começa o fio em `at`, ou leva-o até lá: num borne ou noutro fio liga e termina;
    /// no vazio faz um canto; no ponto de onde vem, larga-o.
    fn wire_to(&mut self, tipo: i32, at: (i32, i32)) -> Tapped {
        let Some(from) = self.wire_from else {
            self.wire_from = Some(at);
            return Tapped::Selection;
        };
        if from == at {
            self.end_wire();
            return Tapped::Selection;
        }
        let ends = wires::is_connection_point(&self.doc().items, at.0, at.1);
        let first = self.wire_run.is_empty();
        self.edit(|doc| editing::draw_wire(doc, tipo, from, at, first));
        // As três fases correm a direito, sem cantos: acabam no segundo toque.
        if ends || !editing::bundle(tipo).is_empty() {
            self.end_wire();
        } else {
            self.wire_run.push(from);
            self.wire_from = Some(at);
        }
        Tapped::Changed
    }

    pub fn end_wire(&mut self) {
        self.wire_from = None;
        self.wire_run.clear();
    }

    /// Ponta do fio a meio, para a mostrar na folha.
    pub fn wire_from(&self) -> Option<(i32, i32)> {
        self.wire_from
    }

    /// Um arrasto com a ferramenta Fio só desenha se sair de um borne, de um fio ou da
    /// ponta que está a meio; de outro sítio move a folha.
    pub fn start_wire_drag(&mut self, x: f32, y: f32, reach: f32) -> bool {
        // Uma forma desenha-se a arrastar de onde se quiser.
        if matches!(self.tool, Tool::Shape(_)) {
            self.wire_from = Some(self.grid_point(x, y));
            return true;
        }
        if !matches!(self.tool, Tool::Wire(_)) {
            return false;
        }
        let near = |p: (i32, i32)| (p.0 as f32 - x).hypot(p.1 as f32 - y) <= reach;
        if self.wire_from.is_some_and(near) {
            return true;
        }
        let Some(at) = editing::nearest_connection(&self.doc().items, x, y, reach) else {
            return false;
        };
        self.end_wire();
        self.wire_from = Some(at);
        true
    }

    /// Caminho que o fio faria até ao dedo.
    pub fn wire_preview(&self, x: f32, y: f32, reach: f32) -> Vec<wires::Segment> {
        match (self.wire_from, &self.tool) {
            (Some(from), Tool::Shape(shape)) => {
                let to = self.shape_end(*shape, from, self.grid_point(x, y));
                if shape.is_line() {
                    return vec![(from, to)];
                }
                // As outras formas mostram a caixa onde ficam.
                let (a, b) = ((from.0, to.1), (to.0, from.1));
                vec![(from, a), (a, to), (to, b), (b, from)]
            }
            (Some(from), Tool::Wire(tipo)) if !editing::bundle(*tipo).is_empty() => {
                let route = editing::bundle_route(*tipo, from, self.snap(x, y, reach));
                route.into_iter().map(|(_, segment)| segment).collect()
            }
            (Some(from), _) => wires::orthogonal_route(from, self.snap(x, y, reach)),
            (None, _) => Vec::new(),
        }
    }

    /// O que [`Editor::tap`] faria com `tool` em `(x, y)`, sem mexer na folha.
    pub fn preview(&self, tool: &Tool, x: f32, y: f32) -> Option<Landing> {
        match tool {
            Tool::Place(part) => self.place_preview(part, x, y),
            Tool::Circuit(held) => {
                let at = self.circuit_point(held, x, y);
                let doc = self.doc().clone();
                Some(Landing {
                    area: held.circuit.area_at(at),
                    wires: segments(held.circuit.preview(doc, at, self.wiring.connect)),
                })
            }
            _ => None,
        }
    }

    pub(super) fn place_preview(&self, part: &LibraryPart, x: f32, y: f32) -> Option<Landing> {
        let mut doc = self.doc().clone();
        let at = self.grid_point(x, y);
        let (id, links) = place_and_link(&mut doc, part, at, self.wiring.connect)?;
        let item = doc.items.iter().find(|i| i.id == id)?;
        Some(Landing {
            area: rustsimu_core::symbols::identity::item_bounds(item),
            wires: segments(links),
        })
    }
}
