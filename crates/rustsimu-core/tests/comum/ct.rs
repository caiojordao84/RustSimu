//! Um `.ct` escrito num ensaio, sem nenhum ficheiro de fora.

use rustsimu_core::files::ct::DEC;

/// Um `.ct` com este texto: o cabeçalho cifrado linha a linha e o corpo em blocos por comprimir.
pub fn ct_com(corpo: &[u8]) -> Vec<u8> {
    let cifra = |linha: &[u8]| -> Vec<u8> {
        let tabela = &DEC[linha.len() % 8 * 256..][..256];
        let volta = |b: &u8| tabela.iter().position(|d| d == b).unwrap() as u8;
        linha.iter().map(volta).collect()
    };
    // Assinatura, modo, onde começam os dados, janela, repetição máxima e bits do tamanho.
    let mut dados: Vec<u8> = [1u16, 0, 12, 0x800, 0x80, 11]
        .iter()
        .flat_map(|v| v.to_le_bytes())
        .collect();
    for bloco in corpo.chunks(127) {
        dados.push(0x80 + bloco.len() as u8);
        dados.extend_from_slice(bloco);
    }
    let mut ct = [cifra(b"Ensaio"), cifra(b"COMPRESS")].join(&b'\n');
    ct.push(b'\n');
    ct.extend(dados.iter().map(|b| b ^ 0x9a));
    ct
}
