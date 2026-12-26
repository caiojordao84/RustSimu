//! A aplicação no computador: `cargo run -- [projeto.toml | pasta]`.
// No Windows, sem a janela preta da consola.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> Result<(), slint::PlatformError> {
    rustsimu_core::files::recovery::install_panic_log();
    let path = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    rustsimu_app::run(path)
}
