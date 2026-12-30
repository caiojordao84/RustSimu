//! Os projetos que o menu mostra: uma pasta com ficheiros que o núcleo sabe abrir.
//!
//! No Android é uma pasta privada da aplicação, onde fica uma cópia de cada projeto
//! aberto; o ficheiro original nunca é alterado. Numa página é igual, com a pasta guardada pelo
//! navegador. No computador é a pasta dada.

use rustsimu_core::base::disk::{self, OnDisk as _};
use std::path::{Path, PathBuf};
use web_time::SystemTime;

const EXTENSIONS: [&str; 5] = ["json", "toml", "qet", "cad", "ct"];

fn is_project(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// Projetos da pasta, do mais recente para o mais antigo.
pub fn list(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = disk::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<(SystemTime, PathBuf)> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_document() && is_project(p))
        .map(|p| {
            let when = disk::metadata(&p).and_then(|m| m.modified());
            (when.unwrap_or(SystemTime::UNIX_EPOCH), p)
        })
        .collect();
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    found.into_iter().map(|(_, p)| p).collect()
}

/// Os exemplos de uma pasta, por ordem do nome. O mesmo projeto pode lá estar em vários
/// formatos: fica o que guarda mais.
pub fn examples(dir: &Path) -> Vec<PathBuf> {
    let rank = |p: &Path| {
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or_default();
        ["toml", "json", "qet"]
            .iter()
            .position(|e| ext.eq_ignore_ascii_case(e))
            .unwrap_or(3)
    };
    let mut found = list(dir);
    found.sort_by_cached_key(|p| (p.file_stem().map(|n| n.to_ascii_lowercase()), rank(p)));
    found.dedup_by(|a, b| a.file_stem() == b.file_stem());
    found
}

/// Caminho para um projeto novo com este nome, sem tapar nenhum que já exista.
pub fn new_file(dir: &Path, name: &str) -> PathBuf {
    let clean: String = name
        .trim()
        .trim_start_matches('.')
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            c if c.is_control() => '-',
            c => c,
        })
        .collect();
    let name = if clean.is_empty() { "projeto" } else { &clean };
    let first = dir.join(format!("{name}.toml"));
    if !first.on_disk() {
        return first;
    }
    (2..)
        .map(|n| dir.join(format!("{name} ({n}).toml")))
        .find(|p| !p.on_disk())
        .unwrap_or(first)
}

/// O projeto da pasta com o nome e o conteúdo do ficheiro recebido, se lá está. Nunca é o próprio ficheiro.
pub fn same(received: &Path, dir: &Path) -> Option<PathBuf> {
    let there = dir.join(received.file_name()?);
    if there == received {
        return None;
    }
    (disk::read(&there).ok()? == disk::read(received).ok()?).then_some(there)
}

/// Põe na pasta dos projetos um ficheiro acabado de receber. Um projeto com o mesmo nome é
/// substituído (`replace`: é a versão mais nova) ou, se diz outra coisa, ficam os dois.
pub fn keep(received: &Path, dir: &Path, replace: bool) -> std::io::Result<PathBuf> {
    let name = received
        .file_name()
        .ok_or_else(|| std::io::Error::other("ficheiro sem nome"))?;
    disk::create_dir_all(dir)?;
    let mut kept = dir.join(name);
    if !replace && kept.on_disk() && same(received, dir).is_none() {
        let stem = received.file_stem().unwrap_or_default().to_string_lossy();
        let ext = received.extension().unwrap_or_default().to_string_lossy();
        kept = (2..)
            .map(|n| dir.join(format!("{stem} ({n}).{ext}")))
            .find(|p| !p.on_disk())
            .unwrap_or(kept);
    }
    disk::rename(received, &kept)?;
    Ok(kept)
}

#[cfg(test)]
mod tests;
