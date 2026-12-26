//! Os símbolos e os circuitos que o guia mostra, feitos com os mesmos gestos que ele ensina.

use super::draw::{area, Area, Paper, Point};
use rustsimu_core::editing::place_native;
use rustsimu_core::export::{export_to_svg, ExportOptions};
use rustsimu_core::library::libraries;
use rustsimu_core::library::libraries::editor::{How, SymbolEditor, Tool};
use rustsimu_core::model::symbol::{Definition, Symbol};
use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::sim::{rules, solver};
use rustsimu_core::text::i18n::AppLanguage;

/// As peças do programa que se redesenham.
pub const BUTTON: &str = "t8000";
const STOP: &str = "t8001";
const CONTACT: &str = "t7000";
const COIL: &str = "t9000";

pub const MOUSE: How = How {
    reach: 3.0,
    mouse: true,
    add: false,
    copy: false,
    straight: false,
    under: false,
};

/// Um símbolo novo, que é o desenho de `like`.
pub fn blank(name: &str, like: &str) -> SymbolEditor {
    let symbol = Symbol {
        name: name.to_string(),
        ..Default::default()
    };
    let mut e = SymbolEditor::open(symbol).expect("um símbolo em branco abre-se sempre");
    if !like.is_empty() {
        e.set_part(like);
    }
    e
}

/// Arrasta de `from` a `to` com a ferramenta `tool`.
pub fn drag(e: &mut SymbolEditor, tool: Tool, from: Point, to: Point) {
    start(e, tool, from, to);
    e.end_drag(to, MOUSE);
}

/// O mesmo, ainda sem largar.
pub fn start(e: &mut SymbolEditor, tool: Tool, from: Point, to: Point) {
    e.set_tool(tool);
    e.start_drag(from, MOUSE);
    e.drag(to, MOUSE);
}

pub fn lines(e: &mut SymbolEditor, all: &[(Point, Point)]) {
    for (from, to) in all {
        drag(e, Tool::Line, *from, *to);
    }
}

/// O mesmo desenho, com o de antes por trás do que se lhe mudar.
pub fn with_before(mut e: SymbolEditor) -> SymbolEditor {
    rest(&mut e);
    e.show_active(true);
    e.start_active(true);
    rest(&mut e);
    e
}

/// Larga a ferramenta e a seleção.
pub fn rest(e: &mut SymbolEditor) {
    e.set_tool(Tool::Select);
    e.select_none();
}

/// O fio de baixo, por onde vai o segundo passo.
pub const WIRE: (Point, Point) = ((0.0, 96.0), (0.0, 72.0));
/// O segundo contacto, do centro para fora.
pub const RING: (Point, Point) = ((0.0, 64.0), (0.0, 72.0));
/// A haste do botão.
pub const ROD: (Point, Point) = ((-16.0, 48.0), (-32.0, 48.0));
/// A caixa à volta do que se move.
pub const BOX: (Point, Point) = ((-40.0, 14.0), (-12.0, 82.0));

/// Só com os bornes da peça.
pub fn with_part(name: &str) -> SymbolEditor {
    blank(name, BUTTON)
}

/// A meio do segundo fio.
pub fn with_wires(name: &str) -> SymbolEditor {
    let mut e = with_part(name);
    lines(&mut e, &[((0.0, 0.0), (0.0, 24.0))]);
    start(&mut e, Tool::Line, WIRE.0, WIRE.1);
    e
}

/// A meio do segundo contacto.
pub fn with_rings(name: &str) -> SymbolEditor {
    let mut e = with_wires(name);
    e.end_drag(WIRE.1, MOUSE);
    drag(&mut e, Tool::Circle, (0.0, 32.0), (0.0, 24.0));
    start(&mut e, Tool::Circle, RING.0, RING.1);
    e
}

/// A meio da haste.
pub fn with_rod(name: &str) -> SymbolEditor {
    let mut e = with_rings(name);
    e.end_drag(RING.1, MOUSE);
    lines(&mut e, &[((-16.0, 24.0), (-16.0, 72.0))]);
    start(&mut e, Tool::Line, ROD.0, ROD.1);
    e
}

/// O desenho em repouso, pronto.
fn at_rest(name: &str) -> SymbolEditor {
    let mut e = with_rod(name);
    e.end_drag(ROD.1, MOUSE);
    rest(&mut e);
    e
}

/// Acionado, com a caixa à volta do que se move.
pub fn boxed(name: &str) -> SymbolEditor {
    let mut e = at_rest(name);
    e.show_active(true);
    e.start_active(true);
    start(&mut e, Tool::Select, BOX.0, BOX.1);
    e
}

/// Acionado, com a barra já nos contactos.
pub fn moved(name: &str) -> SymbolEditor {
    let mut e = boxed(name);
    e.end_drag(BOX.1, MOUSE);
    e.nudge(1, 0, false);
    e
}

/// O botão pronto, com os dois desenhos.
pub fn button(name: &str) -> SymbolEditor {
    let mut e = moved(name);
    rest(&mut e);
    e.show_active(false);
    e
}

/// Os símbolos NEMA das peças de um arranque com autoalimentação.
fn nema() -> Vec<Symbol> {
    let mut stop = blank("NC", STOP);
    lines(
        &mut stop,
        &[((0.0, 0.0), (0.0, 24.0)), ((0.0, 72.0), (0.0, 96.0))],
    );
    drag(&mut stop, Tool::Circle, (0.0, 32.0), (0.0, 24.0));
    drag(&mut stop, Tool::Circle, (0.0, 64.0), (0.0, 72.0));
    lines(
        &mut stop,
        &[((8.0, 24.0), (8.0, 72.0)), ((8.0, 48.0), (-24.0, 48.0))],
    );
    let mut contact = blank("NO", CONTACT);
    lines(
        &mut contact,
        &[
            ((0.0, 0.0), (0.0, 40.0)),
            ((-16.0, 40.0), (16.0, 40.0)),
            ((-16.0, 56.0), (16.0, 56.0)),
            ((0.0, 56.0), (0.0, 96.0)),
        ],
    );
    let mut coil = blank("M", COIL);
    lines(
        &mut coil,
        &[((0.0, 0.0), (0.0, 24.0)), ((0.0, 72.0), (0.0, 96.0))],
    );
    drag(&mut coil, Tool::Circle, (0.0, 48.0), (0.0, 24.0));
    let all = [button("NO"), stop, contact, coil];
    all.iter().filter_map(|e| e.symbol().ok()).collect()
}

/// O símbolo como a folha o usa.
fn define(symbol: &Symbol) -> Option<&'static Definition> {
    libraries::define(&format!("guia/{}", symbol.like), symbol).ok()
}

/// O nome da peça do exemplo.
pub fn button_part() -> &'static str {
    libraries::base(BUTTON).map_or("", |d| d.name)
}

/// O símbolo do exemplo, para o mostrar numa lista.
pub fn icon(symbol: &SymbolEditor) -> String {
    let symbol = symbol.symbol().ok();
    symbol
        .and_then(|s| s.preview(false, false))
        .unwrap_or_default()
}

/// Um circuito desenhado pela folha, e a parte dela que se mostra, em unidades da folha.
pub struct Circuit {
    svg: String,
    pub view: Area,
}

/// Uma unidade da folha, nas medidas do desenho.
const UNIT: f32 = rustsimu_core::model::page::SVG_SCALE;

impl Circuit {
    fn of(doc: &SchematicDocument, lang: AppLanguage, simulation: bool, view: Area) -> Self {
        let ids: Vec<i32> = doc.items.iter().map(|i| i.id).collect();
        let options = ExportOptions {
            language: lang,
            include_cajetin: false,
            show_terminals: true,
            simulation,
            ..Default::default()
        };
        Self {
            svg: export_to_svg(doc, Some(&ids), options),
            view,
        }
    }

    /// Desenha-o à medida de `a`.
    pub fn draw(&self, p: &mut Paper, a: Area) {
        let v = self.view;
        let of_svg = area(v.x * UNIT, v.y * UNIT, v.w * UNIT, v.h * UNIT);
        p.part_of(&self.svg, of_svg, a);
    }

    /// Onde um ponto da folha fica na página, com o circuito em `a`.
    pub fn at(&self, a: Area, (x, y): Point) -> Point {
        let scale = (a.w / self.view.w).min(a.h / self.view.h);
        let (from, to) = (self.view.center(), a.center());
        (to.0 + (x - from.0) * scale, to.1 + (y - from.1) * scale)
    }
}

/// A coluna por onde passa a corrente.
const X: i32 = 60;

fn part(doc: &mut SchematicDocument, tipo: i32, at: (i32, i32), turned: i32, tag: &str) {
    let id = place_native(doc, tipo, at, turned, false).unwrap_or_default();
    if let Some(item) = doc.items.iter_mut().find(|i| i.id == id) {
        item.show_tag = i32::from(!tag.is_empty());
        item.tag = tag.to_string();
    }
}

fn wires(doc: &mut SchematicDocument, points: &[(i32, i32)]) {
    for pair in points.windows(2) {
        let id = doc.next_id();
        let ((x1, y1), (x2, y2)) = (pair[0], pair[1]);
        (doc.items).push(SchematicItem::new_wire(id, 4000, x1, y1, x2, y2));
    }
}

/// Desenha com os símbolos NEMA as peças que os têm.
fn redraw(doc: &mut SchematicDocument) {
    for definition in nema().iter().filter_map(define) {
        let of = |i: &&SchematicItem| Some(i.tipo) == definition.base();
        let ids: Vec<i32> = doc.items.iter().filter(of).map(|i| i.id).collect();
        for id in ids {
            libraries::redraw(doc, id, Some(definition));
        }
    }
}

/// Onde o botão do circuito da lâmpada fica.
pub const LAMP_BUTTON: Area = area(X as f32 - 10.0, 32.0, 16.0, 14.0);

/// Um botão que acende uma lâmpada. `nema`: com o botão do exemplo; `simulating`: a simular, com ele
/// solto ou carregado.
pub fn lamp(lang: AppLanguage, nema: bool, simulating: Option<bool>) -> Circuit {
    let mut doc = SchematicDocument::default();
    part(&mut doc, 3000, (X, 30), 0, "");
    part(&mut doc, 8000, (X, 33), 0, "-S1");
    part(&mut doc, 9008, (X, 48), 0, "-H1");
    part(&mut doc, 3001, (X, 63), 2, "");
    for (from, to) in [(30, 33), (45, 48), (60, 63)] {
        wires(&mut doc, &[(X, from), (X, to)]);
    }
    if nema {
        redraw(&mut doc);
    }
    if let Some(pressed) = simulating {
        rules::set_manual_by_tag(&mut doc, "-S1", pressed);
        for _ in 0..4 {
            solver::step_simulation(&mut doc, 50);
        }
    }
    let view = area(X as f32 - 14.0, 23.0, 26.0, 47.0);
    Circuit::of(&doc, lang, simulating.is_some(), view)
}

/// Os dois contactos em paralelo do arranque.
pub fn parallel(lang: AppLanguage) -> Circuit {
    Circuit {
        view: area(X as f32 - 12.0, 48.7, 38.0, 23.0),
        ..starter(lang, true, true)
    }
}

/// Um arranque com autoalimentação, com os símbolos do programa ou os NEMA. `names`: com as TAGs e os
/// nomes dos bornes.
pub fn starter(lang: AppLanguage, nema: bool, names: bool) -> Circuit {
    let mut doc = SchematicDocument::default();
    // As TAGs e os nomes dos bornes.
    doc.settings.view_flags[..2].fill(i32::from(names));
    let side = X + 18;
    part(&mut doc, 8001, (X, 36), 0, "-S0");
    part(&mut doc, 8000, (X, 54), 0, "-S1");
    part(&mut doc, 7000, (side, 54), 0, "-KM1");
    part(&mut doc, 9000, (X, 72), 0, "-KM1");
    for (from, to) in [(32, 36), (48, 51), (51, 54), (66, 69), (69, 72), (84, 88)] {
        wires(&mut doc, &[(X, from), (X, to)]);
    }
    wires(&mut doc, &[(X, 51), (side, 51), (side, 54)]);
    wires(&mut doc, &[(side, 66), (side, 69), (X, 69)]);
    for y in [51, 69] {
        let id = doc.next_id();
        doc.items.push(SchematicItem::new_junction(id, X, y));
    }
    if nema {
        redraw(&mut doc);
    }
    let view = area(X as f32 - 9.0, 33.0, 32.0, 54.0);
    Circuit::of(&doc, lang, false, view)
}
