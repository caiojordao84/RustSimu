//! O código que também corre no navegador passa pelo que lá existe: o disco em memória e o relógio da página.
//!
//! Compila na mesma com os do sistema, e só falha quando alguém abre a página: por isso se vigia aqui.

use crate::pastas::{is_module_test, sources};

/// O que não funciona numa página, e o que usar em vez disso.
const MISSING: [(&str, &str); 9] = [
    ("std::fs", "`base::disk`"),
    (".is_file()", "`is_document()`, de `base::disk::OnDisk`"),
    (".is_dir()", "`is_folder()`, de `base::disk::OnDisk`"),
    (".exists()", "`on_disk()`, de `base::disk::OnDisk`"),
    ("std::time::Instant", "`web_time::Instant`"),
    ("std::time::SystemTime", "`web_time::SystemTime`"),
    ("std::time::{", "`web_time::{…}`"),
    ("thread::spawn", "`app::background`"),
    ("std::env::temp_dir", "a pasta de estado do programa"),
];

/// Os que só correm fora do navegador, ou que escolhem entre os dois.
const APART: [&str; 6] = [
    "crates/rustsimu-core/src/base/disk.rs",
    "crates/rustsimu-core/src/base/disk/memory.rs",
    // A alternativa quando o sistema não tem pasta de estado; a página tem a dela.
    "crates/rustsimu-core/src/files/recovery.rs",
    "crates/rustsimu-core/src/bin/",
    "crates/rustsimu-app/src/app/desktop.rs",
    "crates/rustsimu-app/src/app/mod.rs",
];

/// O que uma linha usa que não existe numa página. Um comentário pode falar de tudo.
fn missing(line: &str) -> Option<&'static (&'static str, &'static str)> {
    let code = line.split("//").next().unwrap_or_default();
    MISSING.iter().find(|(name, _)| code.contains(name))
}

#[test]
fn o_codigo_da_pagina_so_usa_o_que_la_existe() {
    let mut wrong = Vec::new();
    for start in ["crates/rustsimu-core/src", "crates/rustsimu-app/src"] {
        for (path, text) in sources(start, ".rs") {
            if is_module_test(&path) || APART.iter().any(|p| path.starts_with(p)) {
                continue;
            }
            for (i, line) in text.lines().enumerate() {
                if let Some((name, instead)) = missing(line) {
                    let i = i + 1;
                    wrong.push(format!("{path}:{i} usa `{name}`: use {instead}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn encontra_o_que_nao_ha_numa_pagina() {
    assert!(missing("    let x = std::fs::read(path);").is_some());
    assert!(missing("use std::time::{Duration, Instant};").is_some());
    assert!(missing("use std::time::Duration;").is_none());
    assert!(missing("    // std::fs não serve aqui").is_none());
}
