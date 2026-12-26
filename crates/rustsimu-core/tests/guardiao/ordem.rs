//! As pastas do núcleo só usam as que estão à esquerda delas, e o núcleo não conhece a interface.

use std::collections::BTreeSet;

use crate::pastas::{is_module_test, root, sources};

/// Da que não usa nenhuma à que usa todas.
const ORDER: [&str; 11] = [
    "text", "base", "model", "symbols", "sim", "project", "sheet", "library", "files", "editing",
    "export",
];

/// O código sem os comentários: um comentário pode falar de qualquer pasta.
fn code(text: &str) -> String {
    text.lines()
        .filter(|l| !l.trim_start().starts_with("//"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// As pastas do núcleo que este código usa: `crate::pasta` e `crate::{pasta, …}`.
fn used(code: &str) -> BTreeSet<&str> {
    let mut found = BTreeSet::new();
    for (at, start) in code.match_indices("crate::") {
        let rest = &code[at + start.len()..];
        let names = match rest.strip_prefix('{') {
            Some(list) => top_names(list),
            None => vec![rest],
        };
        for name in names {
            let end = name
                .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .unwrap_or(name.len());
            found.extend(ORDER.iter().find(|f| **f == &name[..end]));
        }
    }
    found
}

/// Os primeiros nomes de uma lista `{a::x, b::{y, z}}`: aqui, `a` e `b`.
fn top_names(list: &str) -> Vec<&str> {
    let (mut names, mut depth, mut from) = (Vec::new(), 0, 0);
    for (i, c) in list.char_indices() {
        match c {
            '{' => depth += 1,
            '}' if depth == 0 => {
                names.push(list[from..i].trim_start());
                break;
            }
            '}' => depth -= 1,
            ',' if depth == 0 => {
                names.push(list[from..i].trim_start());
                from = i + 1;
            }
            _ => {}
        }
    }
    names
}

#[test]
fn cada_pasta_do_nucleo_so_usa_as_da_esquerda() {
    let mut wrong = Vec::new();
    for (place, folder) in ORDER.iter().enumerate() {
        let mut uses = BTreeSet::new();
        for (path, text) in sources(&format!("crates/rustsimu-core/src/{folder}"), ".rs") {
            if is_module_test(&path) {
                continue;
            }
            for other in used(&code(&text)) {
                if ORDER[place + 1..].contains(&other) {
                    wrong.push(format!("{path} usa `{other}`, que está à direita dela"));
                } else if other != *folder {
                    uses.insert(ORDER.iter().position(|f| *f == other).unwrap());
                }
            }
        }
        // O README de cada pasta diz de quem ela depende: tem de ser verdade.
        let line = if uses.is_empty() {
            "**Usa:** nenhuma outra pasta do núcleo.".to_owned()
        } else {
            let names: Vec<_> = uses.iter().map(|i| format!("`{}`", ORDER[*i])).collect();
            format!("**Usa:** {}.", names.join(", "))
        };
        let readme = root().join(format!("crates/rustsimu-core/src/{folder}/README.md"));
        let text = std::fs::read_to_string(&readme).unwrap_or_default();
        if !text.lines().any(|l| l == line) {
            wrong.push(format!("no README de `{folder}` a linha certa é: {line}"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn o_nucleo_nao_conhece_a_interface() {
    let manifest = root().join("crates/rustsimu-core/Cargo.toml");
    let manifest = std::fs::read_to_string(manifest).expect("Cargo.toml do núcleo");
    for name in ["slint", "rfd", "femtovg", "glow", "rustsimu-app"] {
        let depends = manifest
            .lines()
            .any(|l| l.split(['=', '.', ' ']).next() == Some(name));
        assert!(!depends, "o núcleo não pode depender de `{name}`");
    }
}

#[test]
fn encontra_os_usos_escritos_de_qualquer_maneira() {
    let text =
        "use crate::{base::x, model::{A, sim}};\n// crate::export\nfn f() { crate::sheet::y() }";
    let code = code(text);
    let found: Vec<_> = used(&code).into_iter().collect();
    assert_eq!(found, ["base", "model", "sheet"]);
}
