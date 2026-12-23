//! Os projetos que o menu mostra: uma pasta com ficheiros que o núcleo sabe abrir.
//!
//! No Android é uma pasta privada da aplicação, onde fica uma cópia de cada projeto
//! aberto; o ficheiro original nunca é alterado. No computador é a pasta dada.

use std::path::{Path, PathBuf};
use std::time::SystemTime;

const EXTENSIONS: [&str; 5] = ["json", "toml", "qet", "cad", "ct"];

fn is_project(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
}

/// Projetos da pasta, do mais recente para o mais antigo.
pub fn list(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut found: Vec<(SystemTime, PathBuf)> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.is_file() && is_project(p))
        .map(|p| {
            let when = p.metadata().and_then(|m| m.modified());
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
    if !first.exists() {
        return first;
    }
    (2..)
        .map(|n| dir.join(format!("{name} ({n}).toml")))
        .find(|p| !p.exists())
        .unwrap_or(first)
}

/// Põe na pasta dos projetos um ficheiro acabado de receber. Um projeto com o mesmo
/// nome é substituído: é a versão mais nova.
pub fn keep(received: &Path, dir: &Path) -> std::io::Result<PathBuf> {
    let name = received
        .file_name()
        .ok_or_else(|| std::io::Error::other("ficheiro sem nome"))?;
    std::fs::create_dir_all(dir)?;
    let kept = dir.join(name);
    std::fs::rename(received, &kept)?;
    Ok(kept)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cada_exemplo_aparece_uma_vez_e_no_formato_que_guarda_mais() {
        let dir = std::env::temp_dir().join(format!("rustsimu_exemplos_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        for name in ["b.cad", "a.qet", "a.cad", "a.toml", "a.json", "leia.txt"] {
            std::fs::write(dir.join(name), "").unwrap();
        }
        let found = examples(&dir);
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(found, [dir.join("a.toml"), dir.join("b.cad")]);
    }

    #[test]
    fn guarda_e_lista_so_projetos() {
        let base = std::env::temp_dir().join(format!("rustsimu-projetos-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        std::fs::create_dir_all(&base).unwrap();
        let dir = base.join("projetos");
        assert!(list(&dir).is_empty(), "a pasta ainda não existe");
        for (name, text) in [("a.JSON", "1"), ("b.cad", "2"), ("foto.jpg", "3")] {
            std::fs::write(base.join(name), text).unwrap();
            keep(&base.join(name), &dir).unwrap();
        }
        let mut names: Vec<_> = list(&dir)
            .iter()
            .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
            .collect();
        names.sort();
        assert_eq!(names, ["a.JSON", "b.cad"]);

        // O mesmo nome outra vez: fica a versão nova.
        std::fs::write(base.join("b.cad"), "novo").unwrap();
        let kept = keep(&base.join("b.cad"), &dir).unwrap();
        assert_eq!(std::fs::read_to_string(kept).unwrap(), "novo");

        // Um projeto novo nunca tapa outro nem sai da pasta.
        let first = new_file(&dir, " a/../b ");
        assert_eq!(first, dir.join("a-..-b.toml"));
        std::fs::write(&first, "1").unwrap();
        assert_eq!(new_file(&dir, "a/../b"), dir.join("a-..-b (2).toml"));
        assert_eq!(new_file(&dir, "  "), dir.join("projeto.toml"));
        std::fs::remove_dir_all(&base).unwrap();
    }

    /// O formato base leva tudo: folhas, tubos, válvulas e a lista de peças.
    #[test]
    fn o_toml_nao_perde_nada() {
        let source = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../Projetos/Prensa Eletro-hidráulica.json"
        );
        let mut project = rustsimu_core::io::load_project(Path::new(source)).unwrap();
        project.parts.entry_mut("chave").brand = "WEG".into();
        let dir = std::env::temp_dir().join(format!("rustsimu-toml-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = new_file(&dir, "prensa");
        rustsimu_core::io::save_project_with_parts(&path, &project.pages, 0, &project.parts)
            .unwrap();
        let back = rustsimu_core::io::load_project(&path).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        assert_eq!(back.parts, project.parts);
        assert_eq!(back.pages.len(), project.pages.len());
        for (a, b) in back.pages.iter().zip(&project.pages) {
            assert_eq!(a.name, b.name);
            assert_eq!(a.doc.items, b.doc.items);
        }
    }
}
