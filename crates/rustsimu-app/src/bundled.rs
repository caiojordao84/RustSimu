//! Símbolos levados dentro da aplicação (no Android, os `assets` do APK).
//!
//! `symbols.index` tem na primeira linha a versão dos símbolos e, nas seguintes, o
//! caminho de cada ficheiro. É feito por `packaging/android/build-apk.sh`.

use std::fs;
use std::io;
use std::path::Path;

const INDEX: &str = "symbols.index";
const STAMP: &str = "symbols.version";

/// Copia os símbolos para `dir/symbols_qet`, se ainda não estiver lá esta versão.
/// Só regista a versão no fim, por isso uma cópia interrompida é refeita.
pub fn install_symbols(
    dir: &Path,
    mut read: impl FnMut(&str) -> io::Result<Vec<u8>>,
) -> io::Result<()> {
    let index = String::from_utf8(read(INDEX)?).map_err(io::Error::other)?;
    let mut lines = index.lines();
    let version = lines.next().unwrap_or_default();
    let stamp = dir.join(STAMP);
    let target = dir.join("symbols_qet");
    if target.is_dir() && fs::read_to_string(&stamp).is_ok_and(|v| v == version) {
        return Ok(());
    }

    if stamp.exists() {
        fs::remove_file(&stamp)?;
    }
    if target.exists() {
        fs::remove_dir_all(&target)?;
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
mod tests {
    use super::*;

    #[test]
    fn copia_uma_vez_e_atualiza_com_a_versao() {
        let dir = std::env::temp_dir().join(format!("rustsimu-bundled-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let install = |version: &str, name: &str| {
            let mut reads = 0;
            install_symbols(&dir, |asset| {
                reads += 1;
                Ok(if asset == INDEX {
                    format!("{version}\nsymbols_qet/{name}\n").into_bytes()
                } else {
                    b"<svg/>".to_vec()
                })
            })
            .unwrap();
            reads
        };
        assert_eq!(install("1", "a/x.svg"), 2);
        assert_eq!(install("1", "a/x.svg"), 1, "a mesma versão só lê o índice");
        assert_eq!(install("2", "y.svg"), 2);
        assert!(dir.join("symbols_qet/y.svg").is_file());
        assert!(!dir.join("symbols_qet/a/x.svg").exists());
        fs::remove_dir_all(&dir).unwrap();
    }
}
