//! O tamanho dos ficheiros e das funções, e os testes fora do meio do código.

use crate::pastas::sources;

/// Linhas de um ficheiro.
const FILE: usize = 800;
/// Linhas de uma função, da assinatura à chaveta que a fecha.
const FUNCTION: usize = 150;

/// Tabelas de dados: partidas, liam-se pior. Só estas podem passar.
const TABLES: [&str; 4] = [
    "crates/rustsimu-core/src/text/i18n/catalog.rs",
    "crates/rustsimu-core/src/symbols/catalog/",
    "crates/rustsimu-core/src/symbols/dictionary/concepts.rs",
    "crates/rustsimu-core/src/symbols/fluidsim_kb/",
];

fn is_table(path: &str) -> bool {
    TABLES.iter().any(|t| path.starts_with(t))
}

/// O nome, a linha e o tamanho de cada função. O `rustfmt` deixa a chaveta que fecha uma função
/// na coluna em que ela começa: não é preciso perceber o que está no meio.
fn functions(text: &str) -> Vec<(&str, usize, usize)> {
    let lines: Vec<&str> = text.lines().collect();
    let mut found = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let Some(name) = function_name(line) else {
            continue;
        };
        let indent = &line[..line.len() - line.trim_start().len()];
        let closing = format!("{indent}}}");
        let one_line = line.ends_with(['}', ';']);
        let end = match lines[i..].iter().position(|l| *l == closing) {
            Some(size) if !one_line => size + 1,
            _ => 1,
        };
        found.push((name, i + 1, end));
    }
    found
}

/// O nome da função que começa nesta linha.
fn function_name(line: &str) -> Option<&str> {
    let mut rest = line.trim_start();
    if let Some(after) = rest.strip_prefix("pub") {
        rest = match after.strip_prefix('(') {
            Some(scope) => scope.split_once(')')?.1,
            None => after,
        }
        .trim_start();
    }
    for word in ["const ", "async ", "unsafe ", "extern \"C\" "] {
        rest = rest.strip_prefix(word).unwrap_or(rest);
    }
    let name = rest.strip_prefix("fn ")?;
    name.split(['(', '<']).next()
}

#[test]
fn nenhum_ficheiro_passa_das_800_linhas() {
    let mut wrong = Vec::new();
    for extension in [".rs", ".slint"] {
        for (path, text) in sources("crates", extension) {
            let lines = text.lines().count();
            if lines > FILE && !is_table(&path) {
                wrong.push(format!(
                    "{path}: {lines} linhas. Parte-se numa pasta com o nome dele, por assunto"
                ));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn nenhuma_funcao_passa_das_150_linhas() {
    let mut wrong = Vec::new();
    for (path, text) in sources("crates", ".rs") {
        if is_table(&path) {
            continue;
        }
        for (name, line, size) in functions(&text) {
            if size > FUNCTION {
                wrong.push(format!("{path}:{line}: `{name}` tem {size} linhas"));
            }
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn os_testes_nao_estao_no_meio_do_codigo() {
    let mut wrong = Vec::new();
    for (path, text) in sources("crates", ".rs") {
        if text.lines().any(|l| l.trim_start() == "mod tests {") {
            wrong.push(format!("{path}: os testes vão para um `tests.rs` à parte"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn mede_as_funcoes() {
    let text = "impl X {\n    pub(crate) const fn a<T>(\n        t: T,\n    ) -> u8 {\n        1\n    }\n}\nfn b() {}\n";
    assert_eq!(functions(text), [("a", 2, 5), ("b", 8, 1)]);
}
