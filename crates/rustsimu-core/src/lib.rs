//! Núcleo do RustSimu: tudo o que não depende da interface.
//!
//! O programa de computador (Iced) reexporta estes módulos com os mesmos nomes, por
//! isso `cade_simu_rs::model` e `rustsimu_core::model` são o mesmo módulo.

pub mod canonical;
pub mod conversion;
pub mod cp1252;
pub mod ct;
pub mod dictionary;
pub mod drag;
pub mod editing;
pub mod export;
pub mod failure;
pub mod fluidsim_kb;
pub mod grid_fit;
pub mod grid_migration;
pub mod grid_norm;
pub mod help;
pub mod i18n;
pub mod io;
pub mod labels;
pub mod lib_format;
pub mod library;
pub mod model;
pub mod pages;
pub mod parts;
pub mod paths;
pub mod pneu;
pub mod prefs;
pub mod properties;
pub mod qet;
pub mod recents;
pub mod recovery;
pub mod report;
pub mod scene;
pub mod selection;
pub mod sheet_view;
pub mod sim;
pub mod sovereign;
pub mod svg_symbol;
pub mod symbols;
pub(crate) mod symbols_phase1;
pub(crate) mod symbols_phase2;
pub(crate) mod symbols_phase3;
pub mod symbols_retired;
pub mod transform;
pub mod viewport;
pub mod wires;
pub mod xref;

pub use xref::TerminalStripKind;
