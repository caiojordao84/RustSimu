//! Janela "Cores dos condutores": uma cor por condutor (L1, L2, L3, N, PE, CC), escrita
//! em hexadecimal ou escolhida entre as amostras, a risca do terra e repor as de partida.
//! As regras (o que o campo aceita, a troca do terra, como se guardam) são do núcleo
//! (`rustsimu_core::project::wires`).

use crate::app::link::{on, Link};
use std::rc::Rc;

use slint::{Color, ModelRc, SharedString, VecModel};

use crate::app::state::State;
use crate::{AppWindow, WireColorRow, WireSwatch};
use rustsimu_core::project::wires::{hex as hex_code, Conductor, WireColors, SWATCHES};

fn color(rgb: u32) -> Color {
    let [_, r, g, b] = rgb.to_be_bytes();
    Color::from_rgb_u8(r, g, b)
}

fn row(s: &State, c: Conductor) -> WireColorRow {
    let colors = s.look.colors;
    WireColorRow {
        label: s.lang.tr(c.label()).into(),
        hex: hex_code(colors.get(c)).into(),
        color: color(colors.get(c)),
        stripe: color(colors.pe_stripe),
        earth: c == Conductor::PE,
    }
}

/// Volta a fazer as linhas (os campos passam a mostrar as cores de agora).
fn show(ui: &AppWindow, s: &State) {
    let rows: Vec<WireColorRow> = Conductor::ALL.iter().map(|c| row(s, *c)).collect();
    ui.app()
        .set_wire_color_rows(ModelRc::from(Rc::new(VecModel::from(rows))));
}

fn changed(ui: &AppWindow, s: &mut State, colors: WireColors) {
    s.set_wire_colors(colors);
    crate::sheet::draw::redraw(ui, s, true);
}

pub fn open(ui: &AppWindow, s: &mut State) {
    let swatches: Vec<WireSwatch> = SWATCHES
        .iter()
        .map(|(rgb, name)| WireSwatch {
            color: color(*rgb),
            name: SharedString::from(s.lang.tr(name)),
        })
        .collect();
    ui.app()
        .set_wire_swatches(ModelRc::from(Rc::new(VecModel::from(swatches))));
    show(ui, s);
    ui.app().set_wire_colors_open(true);
}

/// O que se escreveu no campo: muda quando o código fica completo. O campo não se refaz,
/// para não perder o que se está a escrever; só a amostra muda.
pub fn hex(ui: &AppWindow, s: &mut State, index: usize, text: &str) {
    let Some(c) = Conductor::ALL.get(index).copied() else {
        return;
    };
    let mut colors = s.look.colors;
    if colors.set_hex(c, text) {
        changed(ui, s, colors);
        let rows = ui.app().get_wire_color_rows();
        let mut fresh = row(s, c);
        fresh.hex = text.into();
        slint::Model::set_row_data(&rows, index, fresh);
    }
}

pub fn pick(ui: &AppWindow, s: &mut State, index: usize, swatch: usize) {
    let (Some(c), Some((rgb, _))) = (Conductor::ALL.get(index), SWATCHES.get(swatch)) else {
        return;
    };
    let mut colors = s.look.colors;
    colors.set(*c, *rgb);
    changed(ui, s, colors);
    show(ui, s);
}

/// Toca na segunda amostra do terra: troca a cor do fio com a da risca.
pub fn swap(ui: &AppWindow, s: &mut State) {
    let mut colors = s.look.colors;
    colors.swap_pe_stripe();
    changed(ui, s, colors);
    show(ui, s);
}

pub fn reset(ui: &AppWindow, s: &mut State) {
    changed(ui, s, WireColors::default());
    show(ui, s);
    ui.app()
        .set_status(s.lang.tr("Cores dos condutores restauradas.").into());
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    on!(ui.app(), link, on_wire_colors_dialog, |ui, s| open(ui, s));
    on!(ui.app(), link, on_wire_color_hex, |ui, s, row, text| hex(
        ui,
        s,
        row as usize,
        &text
    ));
    on!(ui.app(), link, on_wire_color_pick, |ui, s, row, swatch| {
        pick(ui, s, row as usize, swatch as usize)
    });
    on!(ui.app(), link, on_wire_color_swap, |ui, s| swap(ui, s));
    on!(ui.app(), link, on_wire_colors_reset, |ui, s| reset(ui, s));
}
