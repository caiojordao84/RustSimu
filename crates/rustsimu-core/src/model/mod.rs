//! O que um projeto é: as folhas, as peças, os fios, a legenda, as opções e o estado da simulação.

mod document;
mod drive;
pub mod figure;
pub mod instruments;
mod item;
pub mod network;
pub mod page;
pub mod parts_list;
pub mod sensors;
mod settings;
mod state;
pub mod symbol;
pub mod tables;
pub mod title_block;
mod units;

pub(crate) use document::StoredProject;
pub use document::{
    ProjectDocument, ProjectPage, SchematicDocument, CURRENT_PIN_GRID_VERSION,
    CURRENT_PROJECT_VERSION,
};
pub use drive::Drive;
pub use figure::{SheetImage, TextSide};
pub use item::{
    apply_fill_bucket_to_item, SchematicItem, CABO, FERRAMENTA_3F, FERRAMENTA_3F_N,
    FERRAMENTA_TUBO_OLEO, SINAL, TABELA_DE_PECAS, TUBO,
};
pub use settings::{
    CajetinStyle, DocumentSettings, GraphicLineStyle, GridDensity, PageFormat, TitleBlock,
};
pub use state::{ItemSimState, MotorMode, Potential, SimState};
pub use units::{PneuFlowUnit, PneuPressureUnit};

/// Módulo da grelha, o espaço entre bornes: 6 unidades, que são 4 mm ou 48 px a 300 pontos por
/// polegada.
pub const GRID_MODULE_UNITS: f32 = 6.0;
pub const GRID_MODULE_PX_300DPI: f32 = 48.0;

/// Meio módulo, para centrar corpos e eixos.
pub const SUB_GRID_UNITS: f32 = 3.0;

/// Raio de um borne: meia unidade, que são 4 px a 300 pontos por polegada (0,33 mm).
pub const TERMINAL_RADIUS_UNITS: f32 = 0.5;
pub const TERMINAL_RADIUS_PX_300DPI: f32 = 4.0;

/// Transformação exata de coordenadas `(dx, dy)` para as 8 orientações (`0..=7`)
/// extraída de `0x00846951` (`CCADe_SIMUView` / `Dibujo.cpp`) em `CADe_SIMU.exe`.
pub fn transform_offset(dx: i32, dy: i32, orientation: i32) -> (i32, i32) {
    match orientation.rem_euclid(8) {
        0 => (dx, dy),
        1 => (-dy, dx),
        2 => (-dx, -dy),
        3 => (dy, -dx),
        4 => (-dx, dy),
        5 => (dx, -dy),
        6 => (-dy, -dx),
        7 => (dy, dx),
        _ => (dx, dy),
    }
}

/// Versão em ponto flutuante da transformação de orientação para primitivas vetoriais `Dibujo` (escala 1/5).
pub fn transform_offset_f32(dx: f32, dy: f32, orientation: i32) -> (f32, f32) {
    match orientation.rem_euclid(8) {
        0 => (dx, dy),
        1 => (-dy, dx),
        2 => (-dx, -dy),
        3 => (dy, -dx),
        4 => (-dx, dy),
        5 => (dx, -dy),
        6 => (-dy, -dx),
        7 => (dy, dx),
        _ => (dx, dy),
    }
}
