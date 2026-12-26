use super::*;

#[test]
fn dec_table_len() {
    assert_eq!(DEC.len(), 2048);
    // Identidade parcial na linha 0 para 0x00 (valor observado na geração).
    assert_eq!(DEC[0], 0x00);
}
