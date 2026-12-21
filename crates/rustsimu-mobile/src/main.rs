//! Protótipo no computador: `cargo run -p rustsimu-mobile -- [projeto.json | pasta]`.

fn main() -> Result<(), slint::PlatformError> {
    let path = std::env::args_os().nth(1).map(std::path::PathBuf::from);
    rustsimu_mobile::run(path)
}
