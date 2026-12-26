//! As letras com que a folha escreve: o tipo de letra, a largura de um texto e a quebra em linhas.

use std::sync::LazyLock;

/// Fonte TrueType Inter embutida para renderização independente do sistema operacional.
pub static INTER_FONT_DATA: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../assets/fonts/Inter-Regular.ttf"
));

/// Cria opções padrão para o `resvg`/`usvg` configuradas com a fonte Inter embutida e fontes do sistema.
pub fn create_usvg_options() -> resvg::usvg::Options<'static> {
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb_mut().load_system_fonts();
    opt.fontdb_mut().load_font_data(INTER_FONT_DATA.to_vec());
    opt.fontdb_mut().set_sans_serif_family("Inter");
    opt
}

/// As letras com que a folha escreve.
pub(crate) static LETTERS: LazyLock<Option<ttf_parser::Face<'static>>> =
    LazyLock::new(|| ttf_parser::Face::parse(INTER_FONT_DATA, 0).ok());

/// Cada letra de um texto, com o sítio onde começa e o fim dele, em alturas de letra.
pub(crate) fn letters(text: &str) -> (Vec<(ttf_parser::GlyphId, f32)>, f32) {
    let Some(face) = LETTERS.as_ref() else {
        return (Vec::new(), text.chars().count() as f32 * 0.6);
    };
    let em = f32::from(face.units_per_em());
    let mut at = 0.0;
    let mut out = Vec::new();
    for c in text.chars() {
        let glyph = face.glyph_index(c).unwrap_or_default();
        out.push((glyph, at));
        at += f32::from(face.glyph_hor_advance(glyph).unwrap_or_default()) / em;
    }
    (out, at)
}

/// Largura exata de um texto, na letra da folha.
pub(crate) fn text_width(text: &str, size: f32) -> f32 {
    letters(text).1 * size
}

/// Largura aproximada de um texto, por excesso.
pub(crate) fn rough_width(s: &str, size: f32) -> f32 {
    let units: f32 = s
        .chars()
        .map(|c| match c {
            ' ' | '.' | ',' | ':' | ';' | '|' | 'i' | 'l' | 'j' | 'I' | '\'' | '!' => 0.31,
            'f' | 't' | 'r' | '(' | ')' | '-' | '/' | '[' | ']' => 0.42,
            'm' | 'w' | 'M' | 'W' | '%' | '@' | '→' | '—' => 0.95,
            c if c.is_uppercase() || c.is_ascii_digit() => 0.7,
            c if c.is_lowercase() => 0.6,
            // Um símbolo ou uma letra de outra escrita.
            _ => 1.0,
        })
        .sum();
    units * size
}

/// Parte um texto em linhas que cabem em `width`; uma palavra maior do que a linha parte-se.
pub(crate) fn wrap(s: &str, width: f32, size: f32) -> Vec<String> {
    wrap_with(s, width, &|line| rough_width(line, size))
}

/// O mesmo, com a largura de uma linha medida por `measure`.
pub(crate) fn wrap_with(s: &str, width: f32, measure: &dyn Fn(&str) -> f32) -> Vec<String> {
    let mut lines = Vec::new();
    for paragraph in s.split('\n') {
        let mut line = String::new();
        for word in paragraph.split_whitespace() {
            let longer = match line.is_empty() {
                true => word.to_string(),
                false => format!("{line} {word}"),
            };
            if measure(&longer) <= width {
                line = longer;
                continue;
            }
            if !line.is_empty() {
                lines.push(std::mem::take(&mut line));
            }
            for c in word.chars() {
                line.push(c);
                if measure(&line) > width && line.chars().count() > 1 {
                    line.pop();
                    lines.push(std::mem::replace(&mut line, c.to_string()));
                }
            }
        }
        lines.push(line);
    }
    lines
}
