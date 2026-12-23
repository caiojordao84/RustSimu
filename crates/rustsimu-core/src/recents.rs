//! A lista dos ficheiros abertos ou salvos há menos tempo: um caminho por linha, do mais
//! recente para o mais antigo. O que fazer com ela (pôr no topo, esquecer um, limpar) é
//! igual em qualquer interface; onde se guarda é com cada uma.

use std::path::{Path, PathBuf};

/// Quantos se guardam.
pub const MAX: usize = 12;

/// Lê a lista (as linhas vazias não contam).
pub fn parse(text: &str) -> Vec<PathBuf> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect()
}

/// A lista para guardar.
pub fn to_text(list: &[PathBuf]) -> String {
    list.iter().map(|p| format!("{}\n", p.display())).collect()
}

/// Põe `path` no topo, sem o repetir, e guarda só os [`MAX`] primeiros.
pub fn remember(list: &mut Vec<PathBuf>, path: &Path) {
    list.retain(|p| p != path);
    list.insert(0, path.to_path_buf());
    list.truncate(MAX);
}

/// Tira `path` da lista (o ficheiro fica onde está); diz se estava lá.
pub fn forget(list: &mut Vec<PathBuf>, path: &Path) -> bool {
    let before = list.len();
    list.retain(|p| p != path);
    list.len() != before
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn por_no_topo_esquecer_e_guardar() {
        let mut list = parse("/a.toml\n\n/b.toml\n");
        remember(&mut list, Path::new("/b.toml"));
        assert_eq!(list, [PathBuf::from("/b.toml"), PathBuf::from("/a.toml")]);
        for i in 0..20 {
            remember(&mut list, &PathBuf::from(format!("/{i}.toml")));
        }
        assert_eq!(list.len(), MAX);
        assert_eq!(list[0], PathBuf::from("/19.toml"));
        assert!(forget(&mut list, Path::new("/19.toml")));
        assert!(!forget(&mut list, Path::new("/19.toml")));
        assert_eq!(parse(&to_text(&list)), list);
    }
}
