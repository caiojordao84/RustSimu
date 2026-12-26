//! Cada pasta tem um README, e ele fala do que lá está: nem a menos, nem a mais.

use std::collections::BTreeSet;
use std::path::Path;

use crate::pastas::{folders, is_module_test, root, shown, slashes, sources, Folder};

const README: &str = "README.md";

/// As pastas de que o guardião trata, a partir da raiz.
const ROOTS: [&str; 7] = [
    "crates",
    "simbolos",
    "Projetos",
    "packaging",
    "assets",
    "logos",
    "Docs/decisoes",
];

/// O que está sempre no mesmo sítio e não precisa de ser dito.
const KNOWN: [&str; 4] = [README, "mod.rs", "tests.rs", "Cargo.toml"];

fn is_code(file: &str) -> bool {
    file.ends_with(".rs") || file.ends_with(".slint")
}

/// Uma pasta de código tem um README só dela. Uma que só tem `tests.rs` são os testes do ficheiro
/// com o mesmo nome.
fn needs_own(folder: &Folder) -> bool {
    folder.files.iter().any(|f| is_code(f) && f != "tests.rs")
}

/// Os nomes entre plicas, `assim`, e os endereços das ligações, tirando os blocos de comandos.
fn mentions(text: &str) -> BTreeSet<&str> {
    let mut found = BTreeSet::new();
    let mut commands = false;
    for line in text.lines() {
        if line.starts_with("```") {
            commands = !commands;
        } else if !commands {
            found.extend(line.split('`').skip(1).step_by(2));
            found.extend(line.split("](").skip(1).filter_map(|l| l.split(')').next()));
        }
    }
    found
}

/// Se o README fala deste ficheiro: pelo nome, ou por um `*.svg` que serve a todos.
fn covers(names: &BTreeSet<&str>, inside: &str) -> bool {
    let file = inside.rsplit('/').next().unwrap_or(inside);
    names.contains(inside)
        || names.iter().any(|n| {
            // `java/…/Ficheiro.java`: o caminho do meio não se escreve.
            n.split_once("/…/")
                .is_some_and(|(from, to)| inside.starts_with(from) && to == file)
                || n.strip_prefix('*').is_some_and(|end| file.ends_with(end))
        })
}

/// A primeira frase do ficheiro, pronta a pôr na tabela.
fn row(folder: &Path, file: &str) -> String {
    let text = std::fs::read_to_string(folder.join(file)).unwrap_or_default();
    let says = text.lines().next().unwrap_or_default();
    let says = says.trim_start_matches("//!").trim_start_matches("//");
    format!("| `{file}` | {} |", says.trim().trim_end_matches('.'))
}

#[test]
fn cada_pasta_tem_um_readme_que_fala_de_tudo_o_que_la_esta() {
    let mut wrong = Vec::new();
    for start in ROOTS {
        // O README que vale para cada pasta: o dela ou o da mais próxima acima.
        let mut readmes: Vec<(std::path::PathBuf, String)> = Vec::new();
        for folder in folders(&root().join(start)) {
            readmes.retain(|(path, _)| folder.path.starts_with(path));
            let own = std::fs::read_to_string(folder.path.join(README)).ok();
            if own.is_none() && (needs_own(&folder) || readmes.is_empty()) {
                wrong.push(format!("{}: falta o README.md", shown(&folder.path)));
                continue;
            }
            if let Some(text) = own {
                readmes.push((folder.path.clone(), text));
            }
            let (above, text) = readmes.last().expect("há um README");
            let names = mentions(text);
            let inside = folder.path.strip_prefix(above).expect("está dentro");
            let place = shown(&above.join(README));
            for file in &folder.files {
                let path = slashes(&inside.join(file));
                if !KNOWN.contains(&file.as_str()) && !covers(&names, &path) {
                    let line = row(&folder.path, file);
                    wrong.push(format!("{place} não fala de `{path}`. Por exemplo: {line}"));
                }
            }
            for sub in &folder.folders {
                let path = folder.path.join(sub);
                let inner = std::fs::read_dir(&path).map_or(0, |d| d.count());
                let only_tests = inner == 1 && path.join("tests.rs").exists();
                let written = format!("{}/", slashes(&inside.join(sub)));
                let named = names.iter().any(|n| {
                    let from = n.split_once("/…/").map(|(from, _)| from);
                    n.starts_with(&written) || from.is_some_and(|f| written.starts_with(f))
                });
                if inner > 0 && !only_tests && !named {
                    wrong.push(format!("{place} não fala da pasta `{written}`"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn cada_ficheiro_comeca_por_dizer_o_que_faz() {
    let mut wrong = Vec::new();
    for (extension, mark) in [(".rs", "//! "), (".slint", "// ")] {
        for (path, text) in sources("crates", extension) {
            if !is_module_test(&path) && !text.starts_with(mark) {
                wrong.push(format!("{path}: falta a primeira linha, `{mark}…`"));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn nenhum_readme_fala_do_que_ja_la_nao_esta() {
    let mut wrong = Vec::new();
    for start in ROOTS {
        for folder in folders(&root().join(start)) {
            let Ok(text) = std::fs::read_to_string(folder.path.join(README)) else {
                continue;
            };
            let place = shown(&folder.path.join(README));
            // A primeira coluna das tabelas são ficheiros; o resto do texto pode falar de outros.
            for line in text.lines().filter(|l| l.starts_with('|')) {
                let first = line.trim_start_matches('|').split('|').next().unwrap_or("");
                for name in first.split('`').skip(1).step_by(2) {
                    let is_path = name.ends_with('/') || Path::new(name).extension().is_some();
                    let is_pattern = name.contains(['*', '…']);
                    if is_path && !is_pattern && !folder.path.join(name).exists() {
                        wrong.push(format!("{place} fala de `{name}`, que não existe"));
                    }
                }
            }
            // As ligações, essas, têm todas de ir dar a algum lado.
            for link in text.split("](").skip(1).filter_map(|l| l.split(')').next()) {
                let file = link.split('#').next().unwrap_or("");
                if !file.is_empty() && !link.contains("://") && !folder.path.join(file).exists() {
                    wrong.push(format!("{place}: a ligação `{link}` não vai dar a nada"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}
