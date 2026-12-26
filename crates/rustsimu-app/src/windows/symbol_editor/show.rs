//! Mostrar o desenho e o que está escolhido.

use slint::{ComponentHandle, ModelRc, VecModel};

use super::{words, Place};
use crate::app::models::sync_model;
use crate::app::state::State;
use crate::{AppWindow, DrawHandle, DrawLayer, DrawMark, Drawing};
use rustsimu_core::library::libraries;
use rustsimu_core::library::libraries::editor::{self, Tool, TEXT_SIZES, WIDTHS};
use rustsimu_core::symbols::svg_symbol::SvgFill;

/// Um símbolo pequeno não se abre ampliado até mais do que isto.
pub(super) const MOST_ZOOM: f32 = 6.0;
/// Os preenchimentos, pela ordem em que se escolhem.
pub(super) const FILLS: [SvgFill; 4] =
    [SvgFill::None, SvgFill::Tint, SvgFill::Solid, SvgFill::White];

/// O nome da biblioteca onde o símbolo está ou vai ficar.
fn place_text(s: &State, place: &Place) -> String {
    let lang = s.lang;
    let library = match place.library.as_str() {
        "" => s.symbols.target(),
        key => s.symbols.libraries.get(key),
    };
    let title = library.map_or(lang.tr("Minha biblioteca"), |l| l.title());
    match place.id.is_empty() {
        true => lang.format("Novo · {}", &[&title]),
        false => title.to_string(),
    }
}

/// Onde `value` está em `all`, ou -1.
fn index_of(all: &[f32], value: Option<f32>) -> i32 {
    let at = value.and_then(|v| all.iter().position(|a| (a - v).abs() < 0.06));
    at.map_or(-1, |i| i as i32)
}

/// Mostra tudo: o desenho, o que está escolhido e os botões.
pub(super) fn refresh(ui: &AppWindow, s: &mut State) {
    paint(ui, s);
    let g = ui.global::<Drawing>();
    let (lang, desktop) = (s.lang, ui.app().get_desktop());
    let place = s.drawing.open.as_ref().map(|o| place_text(s, &o.place));
    let Some(open) = &mut s.drawing.open else {
        return;
    };
    let e = &open.editor;
    let look = e.look();
    if g.get_name() != e.name() {
        g.set_name(e.name().into());
    }
    g.set_place(place.unwrap_or_default().into());
    let part = libraries::base(e.like()).map_or("", |d| lang.tr(d.name));
    g.set_part(part.into());
    g.set_fixed_terminals(!part.is_empty());
    g.set_modified(e.is_modified());
    g.set_active(e.shows_active());
    g.set_has_active(e.has_active());
    g.set_can_undo(e.can_undo());
    g.set_can_redo(e.can_redo());
    let tool = Tool::ALL.iter().position(|t| *t == e.tool());
    g.set_tool(tool.unwrap_or(0) as i32);
    g.set_step(lang.format("Grade {}", &[&e.step()]).into());
    g.set_ghost(e.ghost);
    g.set_corners(match e.tool() {
        Tool::Polyline => e.points_marked() as i32,
        _ => 0,
    });

    let chosen = look.shapes + look.terminals > 0;
    g.set_heading(words::heading(lang, e, &look).into());
    g.set_shapes(look.shapes > 0);
    g.set_can_delete(look.shapes > 0 || (look.terminals > 0 && part.is_empty()));
    g.set_can_paste(!s.drawing.clipboard.is_empty());
    g.set_whole(!chosen && e.tool() == Tool::Select);
    g.set_has_stroke(look.stroke);
    g.set_width(index_of(&WIDTHS, look.width));
    g.set_has_dashed(look.dashed.is_some());
    g.set_dashed(look.dashed == Some(true));
    g.set_has_fill(look.fillable);
    let fill = look.fill.and_then(|f| FILLS.iter().position(|a| *a == f));
    g.set_fill(fill.map_or(-1, |i| i as i32));
    g.set_has_alert(look.shapes > 0 || look.stroke || look.size.is_some());
    g.set_alert(look.alert);
    g.set_closed(look.closed.map_or(-1, i32::from));
    g.set_has_text(look.text.is_some());
    let text = look.text.unwrap_or_default();
    if g.get_text() != text {
        g.set_text(text.into());
    }
    g.set_has_size(look.size.is_some());
    g.set_size(index_of(&TEXT_SIZES, look.size));

    let names: Vec<String> = e.terminals().iter().map(|t| t.name.clone()).collect();
    if let Some(name) = look.terminal.and_then(|i| names.get(i)) {
        if g.get_terminal_name().trim() != name {
            g.set_terminal_name(name.into());
        }
    }
    g.set_terminal(look.terminal.map_or(-1, |i| i as i32));
    // Enquanto se escreve num campo ele não se refaz, que perdia o cursor.
    if open.names != names {
        let rows: Vec<slint::SharedString> = names.iter().map(Into::into).collect();
        g.set_terminals(ModelRc::new(VecModel::from(rows)));
        open.names = names;
    }
    let look = e.look();
    let hint = match open.message.is_empty() {
        true => words::hint(lang, desktop, e, &look),
        false => open.message.clone(),
    };
    g.set_hint(hint.into());
}

/// Mostra o desenho: a cada movimento do rato ou do dedo.
pub(super) fn paint(ui: &AppWindow, s: &mut State) {
    let g = ui.global::<Drawing>();
    let Some(open) = &s.drawing.open else {
        return;
    };
    let picture = open.editor.picture(&open.view);
    let layers = picture.layers.into_iter().map(|l| DrawLayer {
        path: l.path.into(),
        stroke: l.stroke as i32,
        width: l.width,
        fill: l.fill as i32,
    });
    sync_model(&s.drawing.layers, layers.collect());
    let marks = picture.marks.into_iter().map(|m| DrawMark {
        x: m.at.0,
        y: m.at.1,
        name: m.name.into(),
        name_x: m.corner.0,
        name_y: m.corner.1,
        size: m.size,
        chosen: m.chosen,
    });
    sync_model(&s.drawing.marks, marks.collect());
    let handles = picture.handles.into_iter();
    let handles = handles.map(|((x, y), round)| DrawHandle { x, y, round });
    sync_model(&s.drawing.handles, handles.collect());
    g.set_cursor_shown(picture.cursor.is_some());
    if let Some((x, y)) = picture.cursor {
        g.set_cursor_x(x);
        g.set_cursor_y(y);
    }
    g.set_frame_shown(picture.frame.is_some());
    if let Some((x, y, w, h)) = picture.frame {
        g.set_frame_x(x);
        g.set_frame_y(y);
        g.set_frame_width(w);
        g.set_frame_height(h);
    }
    g.set_position(words::measure(&open.editor).into());
}

/// A vista mudou: a grelha também.
pub(super) fn view_changed(ui: &AppWindow, s: &mut State) {
    let Some(open) = &s.drawing.open else {
        return;
    };
    let g = ui.global::<Drawing>();
    let [fine, modules] = editor::grid(&open.view, open.size, open.editor.step());
    g.set_grid_fine(fine.into());
    g.set_grid_modules(modules.into());
    paint(ui, s);
}

pub(super) fn sized(ui: &AppWindow, s: &mut State, w: f32, h: f32) {
    let Some(open) = &mut s.drawing.open else {
        return;
    };
    if w < 1.0 || h < 1.0 {
        return;
    }
    let (w0, h0) = std::mem::replace(&mut open.size, (w, h));
    let untouched = !open.moved && open.editor.area() == open.fitted;
    if (w0, h0) == (0.0, 0.0) || untouched {
        open.fit();
    } else {
        // A meio de um desenho, a vista não muda de escala: fica o mesmo ao centro.
        open.view.pan_by((w - w0) / 2.0, (h - h0) / 2.0);
    }
    view_changed(ui, s);
}

/// O painel tapa a tela até à altura `height`: o que está escolhido passa para baixo dele.
pub(super) fn covered(ui: &AppWindow, s: &mut State, height: f32) {
    const MARGIN: f32 = 24.0;
    let Some(open) = &mut s.drawing.open else {
        return;
    };
    let Some((_, y0, ..)) = open.editor.chosen_area() else {
        return;
    };
    let hidden = height + MARGIN - (y0 * open.view.zoom + open.view.pan_y);
    if hidden > 0.0 {
        open.view.pan_by(0.0, hidden);
        open.moved = true;
        view_changed(ui, s);
    }
}
