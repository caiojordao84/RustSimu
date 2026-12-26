use super::*;

/// O `lang_map.bin` do FluidSIM, com as referências no modo `0x0200`.
#[test]
fn descomprime_um_ficheiro_verdadeiro() {
    let bytes = include_bytes!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/ct/lang_map.bin"
    ));
    let out = decodifica_bloco_compress(bytes).expect("descomprimir");
    let text = String::from_utf8_lossy(&out);
    assert!(text.contains("049 Deutsch") && text.contains("001 English"));
    assert!(text.len() > 10_000);
}
