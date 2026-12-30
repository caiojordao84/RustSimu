//! Símbolos levados dentro da aplicação (no Android, os `assets` do APK).
//!
//! `symbols.index` tem na primeira linha a versão dos símbolos e, nas seguintes, o
//! caminho de cada ficheiro. É feito por `packaging/android/build-apk.sh`.

use rustsimu_core::base::disk as fs;
use rustsimu_core::base::disk::OnDisk as _;
use std::io;
use std::path::Path;

use rustsimu_core::base::paths::SYMBOLS;

const INDEX: &str = "symbols.index";
const STAMP: &str = "symbols.version";
/// A pasta dos símbolos até à versão 0.0.2.
const OLD: &str = "symbols_qet";

/// Copia os símbolos para `dir/simbolos`, se ainda não estiver lá esta versão.
/// Só regista a versão no fim, por isso uma cópia interrompida é refeita.
pub fn install_symbols(
    dir: &Path,
    mut read: impl FnMut(&str) -> io::Result<Vec<u8>>,
) -> io::Result<()> {
    let index = String::from_utf8(read(INDEX)?).map_err(io::Error::other)?;
    let mut lines = index.lines();
    let version = lines.next().unwrap_or_default();
    let stamp = dir.join(STAMP);
    let target = dir.join(SYMBOLS);
    if target.is_folder() && fs::read_to_string(&stamp).is_ok_and(|v| v == version) {
        return Ok(());
    }

    if stamp.on_disk() {
        fs::remove_file(&stamp)?;
    }
    for old in [target, dir.join(OLD)] {
        if old.on_disk() {
            fs::remove_dir_all(&old)?;
        }
    }
    for name in lines.filter(|l| !l.is_empty()) {
        let path = dir.join(name);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, read(name)?)?;
    }
    fs::write(stamp, version)
}

#[cfg(test)]
mod tests;
