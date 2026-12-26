//! A lista dos ficheiros abertos ou salvos há menos tempo: um caminho por linha, do mais
//! recente para o mais antigo.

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
mod tests;
