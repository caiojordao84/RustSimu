//! Enviar um relatório de conversão ao programador: uma issue no GitHub já preenchida
//! com o relatório e, à parte, um `.zip` com o ficheiro original e as imagens que o
//! utilizador quiser juntar (o GitHub não aceita anexos pelo endereço; arrastam-se).
//!
//! O ficheiro original só vai se o utilizador o escolher: pode ser um projeto confidencial.

use std::io::Write;

use crate::conversion::{grouped, ConversionReport};
use crate::i18n::AppLanguage;

/// Onde se abrem as issues.
pub const NEW_ISSUE: &str = "https://github.com/caiojordao84/RustSimu/issues/new";

/// O endereço fica curto o bastante para os navegadores; o resto do texto corta-se.
const MAX_BODY: usize = 6000;

/// O texto da issue: o relatório, o comentário do utilizador e o que vai no `.zip`.
pub fn issue_body(
    lang: AppLanguage,
    report: &ConversionReport,
    comment: &str,
    attached: &[String],
) -> String {
    let mut out = String::new();
    out.push_str(&format!("## {}\n\n", report.title));
    out.push_str(&report.summary_in(lang));
    out.push_str("\n\n");
    let sections = [
        (lang.tr("Apenas desenho"), &report.drawing_only),
        (lang.tr("Peças omitidas"), &report.dropped),
        (lang.tr("Outros"), &report.notes),
    ];
    for (heading, lines) in sections {
        if lines.is_empty() {
            continue;
        }
        out.push_str(&format!("### {heading}\n\n"));
        for line in grouped(lines.iter().cloned()) {
            out.push_str(&format!("- {line}\n"));
        }
        out.push('\n');
    }
    let comment = comment.trim();
    if !comment.is_empty() {
        out.push_str(&format!("### {}\n\n{comment}\n\n", lang.tr("Comentário")));
    }
    if !attached.is_empty() {
        out.push_str(&format!("### {}\n\n", lang.tr("No arquivo .zip")));
        for name in attached {
            out.push_str(&format!("- {name}\n"));
        }
        out.push('\n');
    }
    out.push_str(&format!(
        "RustSimu {} · {}\n",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS
    ));
    out
}

/// Endereço da issue nova, com título e texto.
pub fn issue_url(title: &str, body: &str) -> String {
    let mut body = body.to_string();
    if body.len() > MAX_BODY {
        let mut cut = MAX_BODY;
        while !body.is_char_boundary(cut) {
            cut -= 1;
        }
        body.truncate(cut);
        body.push_str("\n…\n");
    }
    format!(
        "{NEW_ISSUE}?labels=conversao&title={}&body={}",
        encode(title),
        encode(&body)
    )
}

/// Codifica um texto para um endereço (RFC 3986: só as letras, os números e `-._~` ficam).
fn encode(text: &str) -> String {
    let mut out = String::with_capacity(text.len() * 3);
    for b in text.bytes() {
        if b.is_ascii_alphanumeric() || b"-._~".contains(&b) {
            out.push(b as char);
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
    }
    out
}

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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn endereco_codificado_e_curto() {
        let url = issue_url("Peça & falta", &"x".repeat(9000));
        assert!(url.starts_with(NEW_ISSUE));
        assert!(url.contains("title=Pe%C3%A7a%20%26%20falta"));
        assert!(url.len() < MAX_BODY + 400);
    }

    #[test]
    fn texto_da_issue() {
        let report = ConversionReport {
            title: "Importação de a.cad".into(),
            converted: 3,
            drawing_only: vec!["K1: Relé".into(), "K1: Relé".into()],
            ..Default::default()
        };
        let lang = AppLanguage::Pt;
        let body = issue_body(lang, &report, " falta o relé ", &["a.cad".into()]);
        assert!(body.contains("- K1: Relé (2)"));
        assert!(body.contains("falta o relé\n"));
        assert!(body.contains("- a.cad"));
    }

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
        std::io::Read::read_to_end(&mut flate2::read::DeflateDecoder::new(data), &mut back)
            .unwrap();
        assert_eq!(back, files[0].1);
    }
}
