use super::*;

#[test]
fn test_all_256_bytes_roundtrip() {
    for b in 0..=255u8 {
        let ch = cp1252_byte_to_char(b);
        let back = char_to_cp1252_byte(ch);
        assert_eq!(
            back,
            Some(b),
            "Byte 0x{:02X} falhou no roundtrip: char = {:?} (U+{:04X})",
            b,
            ch,
            ch as u32
        );
    }
}

#[test]
fn test_cp1252_special_range_80_to_9f() {
    // Testa caracteres chave da faixa 0x80..=0x9F
    assert_eq!(cp1252_byte_to_char(0x80), '€');
    assert_eq!(cp1252_byte_to_char(0x85), '…');
    assert_eq!(cp1252_byte_to_char(0x8A), 'Š');
    assert_eq!(cp1252_byte_to_char(0x8C), 'Œ');
    assert_eq!(cp1252_byte_to_char(0x8E), 'Ž');
    assert_eq!(cp1252_byte_to_char(0x91), '‘');
    assert_eq!(cp1252_byte_to_char(0x92), '’');
    assert_eq!(cp1252_byte_to_char(0x93), '“');
    assert_eq!(cp1252_byte_to_char(0x94), '”');
    assert_eq!(cp1252_byte_to_char(0x95), '•');
    assert_eq!(cp1252_byte_to_char(0x96), '–');
    assert_eq!(cp1252_byte_to_char(0x97), '—');
    assert_eq!(cp1252_byte_to_char(0x99), '™');
    assert_eq!(cp1252_byte_to_char(0x9A), 'š');
    assert_eq!(cp1252_byte_to_char(0x9C), 'œ');
    assert_eq!(cp1252_byte_to_char(0x9E), 'ž');
    assert_eq!(cp1252_byte_to_char(0x9F), 'Ÿ');
}

#[test]
fn test_portuguese_and_latin1_accents() {
    let text = "Inversão de rotação motor trifásico – Linha 1: 380V ± 5%, 60Hz, 10µF, Grau 45°";
    let encoded = encode_cp1252(text);
    let decoded = decode_cp1252(&encoded);
    assert_eq!(text, decoded);
}

#[test]
fn test_lossy_transliterations() {
    // Micro grego U+03BC vira Micro Sign U+00B5 (0xB5)
    assert_eq!(char_to_cp1252_byte_lossy('μ'), 0xB5);
    // Ohm vira 'R'
    assert_eq!(char_to_cp1252_byte_lossy('Ω'), b'R');
    // Diâmetro vira Ø (0xD8)
    assert_eq!(char_to_cp1252_byte_lossy('⌀'), 0xD8);
    // Hífen tipográfico vira en dash (0x96)
    assert_eq!(char_to_cp1252_byte_lossy('−'), 0x96);
}

#[test]
fn test_decode_cad_bytes_utf8_and_cp1252() {
    // UTF-8 válido
    let utf8_bytes = "Motor de Indução".as_bytes();
    assert_eq!(decode_cad_bytes(utf8_bytes), "Motor de Indução");

    // Bytes CP-1252 (com 'É' = 0xC9 e '–' = 0x96 que quebram UTF-8)
    let cp1252_raw = b"BLOG ENSINANDO EL\xC9TRICA \x96 PAINEL \x93PRINCIPAL\x94";
    let decoded = decode_cad_bytes(cp1252_raw);
    assert_eq!(decoded, "BLOG ENSINANDO ELÉTRICA – PAINEL “PRINCIPAL”");
}
