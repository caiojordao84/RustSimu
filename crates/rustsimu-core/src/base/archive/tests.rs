use super::*;

#[test]
fn zip_com_dois_ficheiros() {
    let files = vec![
        ("relatório.md".to_string(), b"texto ".repeat(100)),
        ("a.cad".to_string(), vec![1, 2, 3]),
    ];
    let zip = zip(&files).unwrap();
    assert!(zip.starts_with(b"PK\x03\x04"));
    let end = &zip[zip.len() - 22..];
    assert!(end.starts_with(b"PK\x05\x06"));
    assert_eq!(u16::from_le_bytes([end[10], end[11]]), 2);
    // O índice central começa onde o fim diz, e cada entrada tem 46 bytes e o nome.
    let start = u32::from_le_bytes(end[16..20].try_into().unwrap()) as usize;
    let mut at = start;
    for (name, _) in &files {
        assert_eq!(&zip[at..at + 4], b"PK\x01\x02");
        let len = u16::from_le_bytes([zip[at + 28], zip[at + 29]]) as usize;
        assert_eq!(&zip[at + 46..at + 46 + len], name.as_bytes());
        at += 46 + len;
    }
    assert_eq!(at, zip.len() - 22);
    // O conteúdo comprimido volta ao original.
    let packed_len = u32::from_le_bytes(zip[18..22].try_into().unwrap()) as usize;
    let name_len = u16::from_le_bytes([zip[26], zip[27]]) as usize;
    let data = &zip[30 + name_len..30 + name_len + packed_len];
    let mut back = Vec::new();
    std::io::Read::read_to_end(&mut flate2::read::DeflateDecoder::new(data), &mut back).unwrap();
    assert_eq!(back, files[0].1);
}

#[test]
fn um_zip_volta_a_abrir_e_um_estragado_nao() {
    let files = vec![
        ("fotos/1-1.jpg".to_string(), vec![7; 5000]),
        ("relatório.md".to_string(), b"texto ".repeat(100)),
        ("vazio".to_string(), Vec::new()),
    ];
    let made = zip(&files).unwrap();
    assert_eq!(unzip(&made).unwrap(), files);
    // Um comentário no fim, como alguns programas escrevem.
    let mut noted = made.clone();
    let at = noted.len() - 2;
    noted[at] = 4;
    noted.extend(b"nota");
    assert_eq!(unzip(&noted).unwrap(), files);
    // Cortado, com um byte trocado ou outra coisa qualquer: nunca rebenta.
    for cut in 0..made.len() {
        assert!(unzip(&made[..cut]).is_none());
    }
    for at in 0..made.len() {
        let mut bad = made.clone();
        bad[at] ^= 0xff;
        let _ = unzip(&bad);
    }
    assert!(unzip(b"referencia = 1").is_none());
    // Mais do que cabe.
    assert!(unzip_up_to(&made, 5600).is_some());
    assert!(unzip_up_to(&made, 5599).is_none());
}
