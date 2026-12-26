use super::*;

#[test]
fn copia_uma_vez_e_atualiza_com_a_versao() {
    let dir = std::env::temp_dir().join(format!("rustsimu-bundled-{}", std::process::id()));
    fs::create_dir_all(dir.join(OLD)).unwrap();
    let install = |version: &str, name: &str| {
        let mut reads = 0;
        install_symbols(&dir, |asset| {
            reads += 1;
            Ok(if asset == INDEX {
                format!("{version}\nsimbolos/{name}\n").into_bytes()
            } else {
                b"<svg/>".to_vec()
            })
        })
        .unwrap();
        reads
    };
    assert_eq!(install("1", "a/x.svg"), 2);
    assert!(!dir.join(OLD).exists(), "os da versão 0.0.2 não ficam lá");
    assert_eq!(install("1", "a/x.svg"), 1, "a mesma versão só lê o índice");
    assert_eq!(install("2", "y.svg"), 2);
    assert!(dir.join("simbolos/y.svg").is_file());
    assert!(!dir.join("simbolos/a/x.svg").exists());
    fs::remove_dir_all(&dir).unwrap();
}
