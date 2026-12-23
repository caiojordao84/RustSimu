pub mod app;
pub mod app_icon;
pub mod canvas_view;
pub mod icons;
pub mod layout;
pub mod theme;
pub mod ui;
pub mod wire_ink;

// Núcleo sem interface (crates/rustsimu-core), com os nomes de sempre.
pub use rustsimu_core::{
    canonical, conversion, cp1252, ct, dictionary, drag, editing, export, failure, fluidsim_kb,
    grid_fit, grid_migration, grid_norm, help, i18n, io, lib_format, library, model, pages, parts,
    paths, pneu, prefs, properties, qet, recovery, report, selection, sim, sovereign, svg_symbol,
    symbols, symbols_retired, transform, wires, xref,
};

pub use app::{
    ActiveMenu, CadeSimuApp, CoilPattern, ExportFormat, ExportPageOption, ExportScope, Message,
    PinSequenceOption, SaveFormat,
};
pub use canvas_view::EditorTool;
pub use xref::TerminalStripKind;
