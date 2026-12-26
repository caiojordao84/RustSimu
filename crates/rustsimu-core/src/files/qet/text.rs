//! Textos, cores e datas como o `.qet` os escreve.

/// `31/10/2026` → `20261031`, como o QElectroTech escreve as datas.
pub(super) fn to_qet_date(date: &str) -> String {
    let parts: Vec<&str> = date.trim().split(['/', '-', '.']).collect();
    match parts[..] {
        [d, m, y] if y.len() == 4 && parts.iter().all(|p| p.parse::<u32>().is_ok()) => {
            format!("{y}{m:0>2}{d:0>2}")
        }
        _ => date.to_string(),
    }
}

pub(super) fn from_qet_date(date: &str) -> String {
    match date.trim() {
        "null" => String::new(),
        d if d.len() == 8 && d.bytes().all(|b| b.is_ascii_digit()) => {
            format!("{}/{}/{}", &d[6..], &d[4..6], &d[..4])
        }
        d => d.to_string(),
    }
}

/// Remove formatação HTML de textos ricos gerados pelo QET (ex: `<!DOCTYPE HTML...><p>Texto</p>`).
pub fn clean_html_text(raw: &str) -> String {
    let s = raw.trim();
    if s.is_empty() {
        return String::new();
    }
    if !s.contains('<') {
        return s.to_string();
    }

    let mut out = String::new();
    let mut in_tag = false;
    let mut in_head = false;
    let mut in_style = false;

    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if !in_tag && chars[i] == '<' {
            in_tag = true;
            // Verifica tags a ignorar
            let rest: String = chars[i..].iter().take(10).collect();
            let lower = rest.to_ascii_lowercase();
            if lower.starts_with("<br") {
                out.push('\n');
            }
            if lower.starts_with("<style") {
                in_style = true;
            } else if lower.starts_with("</style") {
                in_style = false;
            } else if lower.starts_with("<head") {
                in_head = true;
            } else if lower.starts_with("</head") {
                in_head = false;
            }
            i += 1;
            continue;
        }

        if in_tag {
            if chars[i] == '>' {
                in_tag = false;
            }
            i += 1;
            continue;
        }

        if !in_head && !in_style {
            out.push(chars[i]);
        }
        i += 1;
    }

    // Decodifica entidades HTML básicas
    let res = out
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
        .replace('\u{a0}', " ")
        .replace("&amp;", "&");

    res.trim().to_string()
}

/// Um texto da folha como o QElectroTech o lê: em HTML se tiver cor, várias linhas ou sinais que
/// ele tomaria por HTML.
pub(super) fn html_text(text: &str, color: Option<&str>) -> String {
    let plain = !text.contains(['<', '&', '\n']) && !text.contains("  ");
    if plain && color.is_none() {
        return text.to_string();
    }
    let text = crate::base::encoding::xml_escape(text).replace('\n', "<br/>");
    let color = color.map_or(String::new(), |c| format!(" style=\"color:{c};\""));
    format!("<html><body><p style=\"white-space:pre-wrap;margin:0px;\"><span{color}>{text}</span></p></body></html>")
}

/// A primeira cor de letra de um texto em HTML.
pub(super) fn html_color(html: &str) -> Option<String> {
    let at = html
        .match_indices("color:#")
        .map(|(i, _)| i)
        .find(|&i| !html[..i].ends_with('-'))?;
    let hex = html.get(at + 6..at + 13)?;
    let ok = hex[1..].bytes().all(|b| b.is_ascii_hexdigit());
    ok.then(|| hex.to_ascii_lowercase())
}

/// Converte uma cor hexadecimal "#RRGGBB" para um inteiro de 24 bits `0x00RRGGBB`.
pub fn parse_hex_color(hex_str: &str) -> i32 {
    let s = hex_str.trim().trim_start_matches('#');
    if s.len() == 6 {
        if let Ok(val) = u32::from_str_radix(s, 16) {
            // Se for preto puro (0x000000), usa 0x010101 para diferenciar de ausência de cor (0)
            if val == 0 {
                return 0x010101;
            }
            return (val & 0xFFFFFF) as i32;
        }
    }
    0
}

/// Converte um inteiro `0x00RRGGBB` de volta para string "#rrggbb".
pub fn format_hex_color(color_int: i32) -> String {
    let r = (color_int >> 16) & 0xFF;
    let g = (color_int >> 8) & 0xFF;
    let b = color_int & 0xFF;
    format!("#{:02x}{:02x}{:02x}", r, g, b)
}

pub(super) fn escape_xml_attr(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}
