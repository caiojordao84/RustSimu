//! Enviar um relatório de conversão ao programador: uma issue no GitHub já preenchida
//! com o relatório e, à parte, um `.zip` com o ficheiro original e as imagens que o
//! utilizador quiser juntar (o GitHub não aceita anexos pelo endereço; arrastam-se).
//!
//! O ficheiro original só vai se o utilizador o escolher: pode ser um projeto confidencial.

use crate::files::conversion::{grouped, ConversionReport};
use crate::text::i18n::AppLanguage;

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

#[cfg(test)]
mod tests;
