//! Todos os textos da aplicação estão no catálogo das línguas.

use rustsimu_core::i18n::AppLanguage;

fn files(dir: &str, ext: &str) -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(dir);
    let paths = std::fs::read_dir(dir).unwrap().map(|e| e.unwrap().path());
    let mut found: Vec<_> = paths
        .filter(|p| p.extension().is_some_and(|e| e == ext))
        .map(|p| {
            let name = p.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read_to_string(&p).unwrap())
        })
        .collect();
    found.sort();
    assert!(!found.is_empty());
    found
}

/// Textos entre aspas, com o que está antes deles na linha.
fn literals(line: &str) -> Vec<(&str, &str)> {
    let mut at = 0;
    let mut found = Vec::new();
    let pieces: Vec<&str> = line.split('"').collect();
    for (i, piece) in pieces.iter().enumerate() {
        if i % 2 == 1 {
            found.push((&line[..at - 1], *piece));
        }
        at += piece.len() + 1;
    }
    found
}

#[test]
fn o_ecra_nao_tem_textos_por_traduzir() {
    let mut missing = Vec::new();
    for (name, text) in files("ui", "slint") {
        for line in text.lines().map(str::trim) {
            if line.starts_with("//") || line.contains("import ") {
                continue;
            }
            for (before, literal) in literals(line) {
                let key = before.ends_with("I18n.t(") || before.ends_with("I18n.f(");
                let word = literal.chars().filter(|c| c.is_alphabetic()).count() > 1;
                let plain = before.ends_with("@image-url(") || ["RustSimu", "CSV", "TAG"].contains(&literal)
                    // Só uma variável, sem texto à volta: já vem traduzida.
                    || (literal.starts_with(r"\{")
                        && literal.find('}') == Some(literal.len() - 1));
                if (key && !AppLanguage::has_text(literal)) || (!key && word && !plain) {
                    missing.push(format!("{name}: {literal}"));
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}

#[test]
fn as_chaves_do_codigo_existem() {
    let mut missing = Vec::new();
    for (name, text) in files("src", "rs") {
        let code = text.split("#[cfg(test)]\nmod tests").next().unwrap();
        // A chave pode estar na linha seguinte à chamada.
        let code: String = code.split_whitespace().collect::<Vec<_>>().join(" ");
        for call in [".tr(", ".format(", " tr(lang, "] {
            for after in code.split(call).skip(1) {
                let Some(key) = after.trim_start().strip_prefix('"') else {
                    continue;
                };
                let key = key.split('"').next().unwrap();
                if !key.contains('\\') && !AppLanguage::has_text(key) {
                    missing.push(format!("{name}: {key}"));
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}
