//! Escrever e ler ficheiros `.zip`: os relatórios em Excel, o que se junta a um relatório de
//! conversão e o catálogo de artigos exportado.

use std::io::{Read, Write};

/// O que um `.zip` pode ter depois de aberto, para um ficheiro estragado ou feito de propósito
/// não esgotar a memória.
const MAX_BYTES: u64 = 256 * 1024 * 1024;

/// Um `.zip` com os ficheiros (nome, conteúdo), comprimidos.
pub fn zip(files: &[(String, Vec<u8>)]) -> std::io::Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut directory = Vec::new();
    for (name, bytes) in files {
        let mut crc = flate2::Crc::new();
        crc.update(bytes);
        let mut encoder = flate2::write::DeflateEncoder::new(Vec::new(), Default::default());
        encoder.write_all(bytes)?;
        let packed = encoder.finish()?;
        let offset = out.len() as u32;
        let header = |signature: u32, central: bool| {
            let mut h = Vec::new();
            h.extend(signature.to_le_bytes());
            if central {
                h.extend(20u16.to_le_bytes()); // feito por
            }
            h.extend(20u16.to_le_bytes()); // versão precisa
            h.extend(0x0800u16.to_le_bytes()); // nomes em UTF-8
            h.extend(8u16.to_le_bytes()); // deflate
            h.extend([0, 0, 0x21, 0]); // hora e data: 1/1/1980
            h.extend(crc.sum().to_le_bytes());
            h.extend((packed.len() as u32).to_le_bytes());
            h.extend((bytes.len() as u32).to_le_bytes());
            h.extend((name.len() as u16).to_le_bytes());
            h.extend(0u16.to_le_bytes()); // extra
            if central {
                h.extend([0; 6]); // comentário, disco, atributos internos
                h.extend(0u32.to_le_bytes()); // atributos externos
                h.extend(offset.to_le_bytes());
            }
            h.extend(name.as_bytes());
            h
        };
        out.extend(header(0x0403_4b50, false));
        out.extend(&packed);
        directory.extend(header(0x0201_4b50, true));
    }
    let start = out.len() as u32;
    let size = directory.len() as u32;
    out.extend(directory);
    out.extend(0x0605_4b50u32.to_le_bytes());
    out.extend([0; 4]); // discos
    out.extend((files.len() as u16).to_le_bytes());
    out.extend((files.len() as u16).to_le_bytes());
    out.extend(size.to_le_bytes());
    out.extend(start.to_le_bytes());
    out.extend(0u16.to_le_bytes());
    Ok(out)
}

/// Os ficheiros (nome, conteúdo) de um `.zip`, também de um feito por outro programa. `None` se
/// não se consegue ler ou se é grande demais. As pastas ficam de fora.
pub fn unzip(zip: &[u8]) -> Option<Vec<(String, Vec<u8>)>> {
    unzip_up_to(zip, MAX_BYTES)
}

fn unzip_up_to(zip: &[u8], mut room: u64) -> Option<Vec<(String, Vec<u8>)>> {
    let word = |at: usize| Some(u16::from_le_bytes(zip.get(at..at + 2)?.try_into().ok()?) as usize);
    let long = |at: usize| Some(u32::from_le_bytes(zip.get(at..at + 4)?.try_into().ok()?) as usize);
    // O fim tem 22 bytes e um comentário até 64 KiB. Lê-se pelo índice: só ele tem sempre os
    // tamanhos.
    let last = zip.len().checked_sub(22)?;
    let end = (last.saturating_sub(0xffff)..=last)
        .rev()
        .find(|at| zip[*at..].starts_with(b"PK\x05\x06"))?;
    let (count, mut at) = (word(end + 10)?, long(end + 16)?);
    let mut files = Vec::new();
    for _ in 0..count {
        if !zip.get(at..)?.starts_with(b"PK\x01\x02") {
            return None;
        }
        let (flags, method, crc) = (word(at + 8)?, word(at + 10)?, long(at + 16)?);
        let (packed, name) = (long(at + 20)?, word(at + 28)?);
        let (extra, comment, local) = (word(at + 30)?, word(at + 32)?, long(at + 42)?);
        let name_at = at + 46;
        let path = String::from_utf8_lossy(zip.get(name_at..name_at + name)?).replace('\\', "/");
        at = name_at + name + extra + comment;
        if path.ends_with('/') {
            continue;
        }
        // Com palavra-passe.
        if flags & 1 != 0 || !zip.get(local..)?.starts_with(b"PK\x03\x04") {
            return None;
        }
        let data = local + 30 + word(local + 26)? + word(local + 28)?;
        let data = zip.get(data..data.checked_add(packed)?)?;
        let mut bytes = Vec::new();
        let read = match method {
            0 => data.take(room + 1).read_to_end(&mut bytes),
            8 => (flate2::read::DeflateDecoder::new(data).take(room + 1)).read_to_end(&mut bytes),
            _ => return None,
        };
        room = room.checked_sub(read.ok()? as u64)?;
        let mut sum = flate2::Crc::new();
        sum.update(&bytes);
        if sum.sum() as usize != crc {
            return None;
        }
        files.push((path, bytes));
    }
    Some(files)
}

#[cfg(test)]
mod tests;
