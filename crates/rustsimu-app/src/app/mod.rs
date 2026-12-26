//! O arranque e o que está aberto: o estado, os projetos, a recuperação, a pasta e a placa gráfica.

pub mod bundled;
#[cfg(not(target_os = "android"))]
pub(crate) mod desktop;
pub(crate) mod files;
pub(crate) mod gpu;
pub(crate) mod language;
pub(crate) mod link;
pub(crate) mod models;
pub(crate) mod open;
#[cfg(target_os = "android")]
pub(crate) mod picker;
pub mod projects;
pub(crate) mod recover;
pub(crate) mod start;
pub(crate) mod state;
pub mod worker;
