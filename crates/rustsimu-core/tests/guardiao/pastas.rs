//! As pastas e os ficheiros do repositório que o guardião percorre.

use std::path::{Path, PathBuf};

/// A raiz do repositório.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("a raiz do repositório")
}

/// Uma pasta com o que tem dentro, por ordem.
pub struct Folder {
    pub path: PathBuf,
    pub files: Vec<String>,
    pub folders: Vec<String>,
}

/// `start` e todas as pastas dentro dela. As que começam por um ponto não são nossas.
pub fn folders(start: &Path) -> Vec<Folder> {
    let mut found = Vec::new();
    let mut pending = vec![start.to_path_buf()];
    while let Some(path) = pending.pop() {
        let (mut files, mut folders) = (Vec::new(), Vec::new());
        for entry in std::fs::read_dir(&path).expect("ler a pasta").flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with('.') {
                continue;
            }
            if entry.path().is_dir() {
                pending.push(entry.path());
                folders.push(name);
            } else {
                files.push(name);
            }
        }
        files.sort();
        folders.sort();
        found.push(Folder {
            path,
            files,
            folders,
        });
    }
    found.sort_by(|a, b| a.path.cmp(&b.path));
    found
}

/// Os ficheiros de código dentro de `start`, com o caminho a partir da raiz.
pub fn sources(start: &str, extension: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    for folder in folders(&root().join(start)) {
        for file in &folder.files {
            if file.ends_with(extension) {
                let path = folder.path.join(file);
                let text = std::fs::read_to_string(&path).expect("ler o ficheiro");
                found.push((shown(&path), text));
            }
        }
    }
    assert!(!found.is_empty(), "não há {extension} em {start}");
    found
}

/// Um caminho como se escreve no repositório, também no Windows.
pub fn shown(path: &Path) -> String {
    slashes(path.strip_prefix(root()).unwrap_or(path))
}

/// As partes de um caminho separadas por `/`.
pub fn slashes(path: &Path) -> String {
    let parts: Vec<_> = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect();
    parts.join("/")
}

/// Um teste junto do código: `nome/tests.rs` ou `nome/tests/assunto.rs`.
pub fn is_module_test(path: &str) -> bool {
    path.contains("/src/") && (path.ends_with("/tests.rs") || path.contains("/tests/"))
}
