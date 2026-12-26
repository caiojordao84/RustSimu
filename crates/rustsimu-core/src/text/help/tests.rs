use super::*;
use crate::text::i18n::AppLanguage;

#[test]
fn os_textos_da_ajuda_estao_traduzidos() {
    let mut keys = vec![
        ABOUT_TAGLINE,
        ABOUT_HEADING,
        ABOUT_FEATURES,
        "Versão {} · Licença {}",
    ];
    for section in SHORTCUTS.iter().chain(&DRAWING).chain(&BLOCKS).chain([
        &TOUCH,
        &DRAWING_TOUCH,
        &BLOCKS_TOUCH,
    ]) {
        keys.push(section.title);
        for item in section.items {
            keys.push(item.action);
            // As teclas com palavras também se traduzem.
            let mut words = item.keys.to_string();
            for name in [
                "Ctrl", "Shift", "Alt", "Tab", "PgDn", "PgUp", "Enter", "Esc",
            ] {
                words = words.replace(name, "");
            }
            if words.chars().any(|c| c.is_lowercase()) {
                keys.push(item.keys);
            }
        }
    }
    let missing: Vec<_> = keys
        .into_iter()
        .filter(|k| !AppLanguage::has_text(k))
        .collect();
    assert!(missing.is_empty(), "{missing:?}");
}
