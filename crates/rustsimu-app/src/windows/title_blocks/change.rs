//! O que cada botão, campo e toque faz ao modelo.

use slint::ComponentHandle;

use super::files::save;
use super::show::{as_typed, fields, refresh, BREAK};
use super::{leave, Open};
use crate::app::state::State;
use crate::{AppWindow, BlockEntry, BlockOp, BlockPick, Blocks};
use rustsimu_core::model::title_block::{Align, VAlign, Width, UNITS};
use rustsimu_core::sheet::title_block::editor::Editor;
use rustsimu_core::sheet::title_block::{room, stored};

/// Tamanhos de letra por que passam os botões de aumentar e diminuir, em décimos de milímetro.
const SIZES: [i32; 18] = [
    12, 15, 18, 20, 23, 25, 28, 30, 35, 40, 45, 50, 60, 70, 80, 100, 140, 200,
];

/// O número escrito numa caixa, em décimos.
pub(super) fn parse(text: &str) -> Option<i32> {
    let v: f32 = text.trim().replace(',', ".").parse().ok()?;
    (v.is_finite() && v >= 0.0).then_some((v.min(100_000.0) * 10.0).round() as i32)
}

fn from_typed(text: &str) -> String {
    stored(&text.replace(BREAK, "\n"))
}

/// Faz uma alteração e mostra-a.
fn change(ui: &AppWindow, s: &mut State, f: impl FnOnce(&mut Open)) {
    if let Some(open) = &mut s.blocks.open {
        open.message.clear();
        f(open);
        refresh(ui, s, None);
    }
}

/// Muda a seleção: o que se estava a escrever acabou.
pub(super) fn choose(ui: &AppWindow, s: &mut State, f: impl FnOnce(&mut Editor)) {
    change(ui, s, |open| {
        let before = open.editor.selection();
        f(&mut open.editor);
        if open.editor.selection() != before {
            open.before = None;
            open.wants_logo = false;
        }
    });
}

pub(super) fn next_size(now: i32, larger: bool) -> i32 {
    let found = match larger {
        true => SIZES.iter().find(|v| **v > now),
        false => SIZES.iter().rev().find(|v| **v < now),
    };
    found.copied().unwrap_or(now)
}

pub fn op(ui: &AppWindow, s: &mut State, op: BlockOp) {
    match op {
        BlockOp::Left => choose(ui, s, |e| e.step(0, -1, false)),
        BlockOp::Right => choose(ui, s, |e| e.step(0, 1, false)),
        BlockOp::Up => choose(ui, s, |e| e.step(-1, 0, false)),
        BlockOp::Down => choose(ui, s, |e| e.step(1, 0, false)),
        BlockOp::ExtendLeft => choose(ui, s, |e| e.step(0, -1, true)),
        BlockOp::ExtendRight => choose(ui, s, |e| e.step(0, 1, true)),
        BlockOp::ExtendUp => choose(ui, s, |e| e.step(-1, 0, true)),
        BlockOp::ExtendDown => choose(ui, s, |e| e.step(1, 0, true)),
        BlockOp::Next => choose(ui, s, |e| e.advance(true)),
        BlockOp::Previous => choose(ui, s, |e| e.advance(false)),
        BlockOp::SelectAll => choose(ui, s, Editor::select_all),
        BlockOp::Undo => choose(ui, s, Editor::undo),
        BlockOp::Redo => choose(ui, s, Editor::redo),
        BlockOp::Cut => change(ui, s, |o| o.editor.cut()),
        BlockOp::Copy => change(ui, s, |o| o.editor.copy()),
        BlockOp::Paste => change(ui, s, |o| o.editor.paste()),
        BlockOp::Clear => change(ui, s, |o| o.editor.clear()),
        BlockOp::Merge => change(ui, s, |o| o.editor.merge()),
        BlockOp::Split => change(ui, s, |o| o.editor.split()),
        BlockOp::Bold => change(ui, s, |o| {
            let bold = o.editor.current().bold;
            o.editor.set_bold(!bold);
        }),
        BlockOp::Smaller | BlockOp::Larger => change(ui, s, |o| {
            let size = next_size(o.editor.current().size, op == BlockOp::Larger);
            o.editor.set_size(size);
        }),
        BlockOp::RowAbove => choose(ui, s, |e| e.insert_row(false)),
        BlockOp::RowBelow => choose(ui, s, |e| e.insert_row(true)),
        BlockOp::DeleteRows => choose(ui, s, Editor::delete_rows),
        BlockOp::ColumnBefore => choose(ui, s, |e| e.insert_column(false)),
        BlockOp::ColumnAfter => choose(ui, s, |e| e.insert_column(true)),
        BlockOp::DeleteColumns => choose(ui, s, Editor::delete_columns),
        BlockOp::EvenColumns => change(ui, s, |o| o.editor.even_columns()),
        BlockOp::Write => {
            if let Some(open) = &mut s.blocks.open {
                if open.before.is_none() {
                    open.before = Some(open.editor.current().text);
                }
            }
        }
        BlockOp::Revert => change(ui, s, |o| {
            if let Some(before) = o.before.take() {
                if o.editor.current().text != before {
                    o.editor.set_text(&before);
                }
            }
        }),
        BlockOp::Settle => {
            if let Some(open) = &mut s.blocks.open {
                open.editor.settle();
                open.before = None;
                refresh(ui, s, None);
            }
        }
        BlockOp::Save => {
            save(ui, s);
        }
        BlockOp::Close if s.blocks.is_modified() => ui.global::<Blocks>().set_asking(true),
        BlockOp::Close | BlockOp::Discard => leave(ui, s),
        BlockOp::SaveClose => {
            ui.global::<Blocks>().set_asking(false);
            if save(ui, s) {
                leave(ui, s);
            } else {
                s.blocks.leaving = false;
            }
        }
        BlockOp::Stay => {
            s.blocks.leaving = false;
            ui.global::<Blocks>().set_asking(false);
        }
    }
}

pub(super) fn typed(ui: &AppWindow, s: &mut State, entry: BlockEntry, text: &str) {
    let Some(open) = &mut s.blocks.open else {
        return;
    };
    open.message.clear();
    let e = &mut open.editor;
    let value = parse(text);
    match (entry, value) {
        (BlockEntry::Text, _) => {
            open.wants_logo = false;
            e.set_text(&from_typed(text));
        }
        (BlockEntry::Label, _) => e.set_label(text),
        (BlockEntry::Name, _) => e.set_name(text),
        (BlockEntry::Size, Some(v)) => e.set_size(v),
        (BlockEntry::Column, Some(v)) => {
            let width = e.template().columns[e.selection().col].with(v);
            e.set_column_width(width);
        }
        (BlockEntry::Row, Some(v)) => e.set_row_height(v),
        (BlockEntry::Width, Some(v)) => e.set_width(v.max(1)),
        _ => {}
    }
    refresh(ui, s, Some(entry));
}

pub(super) fn pick(ui: &AppWindow, s: &mut State, what: BlockPick, value: i32) {
    let total = room(s.doc());
    change(ui, s, |open| {
        let e = &mut open.editor;
        let total = e.template().width_in(total);
        match what {
            BlockPick::Align => e.set_align(match value {
                1 => Align::Center,
                2 => Align::Right,
                _ => Align::Left,
            }),
            BlockPick::Valign => e.set_valign(match value {
                0 => VAlign::Top,
                2 => VAlign::Bottom,
                _ => VAlign::Center,
            }),
            BlockPick::Beside => e.set_beside(value == 1),
            BlockPick::Kind => {
                open.wants_logo = value == 1;
                if value == 0 && !e.current().logo.is_empty() {
                    e.set_logo("");
                }
            }
            BlockPick::Unit => e.convert_columns(
                match value {
                    1 => Width::Share(0),
                    2 => Width::Rest(0),
                    _ => Width::Mm(0),
                },
                total,
            ),
            BlockPick::WholeWidth => {
                // Com a largura que tem agora.
                let now = (total / UNITS).round() as i32;
                e.set_width(if value == 1 { now } else { 0 });
                e.settle();
            }
            BlockPick::Scope => open.scope = value,
            BlockPick::Logo => {
                let logos = &e.template().logos;
                let name = logos.get(value.max(0) as usize).map(|l| l.name.clone());
                if let Some(name) = name {
                    e.set_logo(&name);
                }
            }
            BlockPick::RemoveLogo => {
                let name = e.current().logo;
                e.remove_logo(&name);
            }
        }
    });
}

/// Põe um campo no texto da célula, na posição `at` da caixa (em bytes) ou no fim.
pub(super) fn insert_field(ui: &AppWindow, s: &mut State, index: usize, at: i32) {
    let Some(open) = &s.blocks.open else {
        return;
    };
    let Some(name) = fields(s, open.editor.template()).into_iter().nth(index) else {
        return;
    };
    let mut text = as_typed(s.lang, &open.editor.current().text);
    let at = usize::try_from(at)
        .ok()
        .filter(|i| text.is_char_boundary(*i))
        .unwrap_or(text.len());
    text.insert_str(at, &format!("{{{name}}}"));
    typed(ui, s, BlockEntry::Text, &text);
    refresh(ui, s, None);
}

/// A linha ou a coluna onde está `at`.
pub(super) fn index_at(edges: &[f32], at: f32) -> usize {
    let inner = &edges[1..edges.len() - 1];
    inner.iter().filter(|e| at >= **e).count()
}

/// A célula num ponto da tabela.
fn cell_at(s: &State, x: f32, y: f32) -> Option<(usize, usize)> {
    let t = s.blocks.open.as_ref()?.editor.template();
    let xs = t.column_edges(t.width_in(room(s.doc())));
    Some((index_at(&t.row_edges(), y), index_at(&xs, x)))
}

pub(super) fn pressed(ui: &AppWindow, s: &mut State, x: f32, y: f32, extend: bool, keep: bool) {
    let Some((row, col)) = cell_at(s, x, y) else {
        return;
    };
    choose(ui, s, |e| {
        let at = e.selection();
        let inside =
            (at.row..at.row + at.rows).contains(&row) && (at.col..at.col + at.cols).contains(&col);
        if !(keep && inside) {
            e.select(row, col, extend);
        }
    });
}
