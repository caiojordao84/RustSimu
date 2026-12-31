//! Abrir um `.cad`.

use super::TITLE_BLOCK_WIDTHS;
use crate::model::{DocumentSettings, SchematicDocument, SchematicItem, TitleBlock};
use crate::sheet::title_block::is_counted;
use crate::symbols::dictionary::global_concept_dictionary;
use crate::text::failure::Failure;

/// Faz o parse de um arquivo `.cad` legado do `CADe_SIMU.exe`
/// (`OnFileOpen` em `0x0042c290 - 0x00431400`).
pub fn parse_cad_str(input: &str) -> Result<SchematicDocument, Failure> {
    let trimmed = input.trim_start_matches('\u{feff}').trim();
    let Some(after_header) = trimmed.strip_prefix("CADe_SIMU") else {
        return Err(crate::failure!(
            "Cabeçalho inválido: arquivo não começa com 'CADe_SIMU'"
        ));
    };
    // No CADe_SIMU original, pode haver caracteres de controle/espaço antes do primeiro '*'
    let body = &after_header[after_header.find('*').unwrap_or(0)..];
    // Divide na marca "$$$" que encerra os itens do esquema
    let (items, rest) = body.split_once("$$$").unwrap_or((body, ""));

    let mut doc = SchematicDocument::default();
    let mut left = items;
    while let Some(star) = left.find('*') {
        left = &left[star + 1..];
        if left.is_empty() {
            break;
        }
        doc.items.push(read_item(&mut left));
    }
    if let Some((settings, block)) = rest.split_once("&&&") {
        read_settings(settings, &mut doc.settings);
        read_title_block(block, &mut doc.title_block);
    }
    if !doc.items.is_empty() {
        crate::symbols::grid_norm::normalize_imported_cad_to_grid(&mut doc);
        // Os atuadores com eletroválvula do CADe_SIMU têm os bornes da versão 4.
        doc.pin_grid_version = 4;
        crate::files::grid_migration::reconnect_moved_pins(&mut doc);
    }
    Ok(doc)
}

/// Tira de `left` o texto até `delimiter`, ou o que resta.
fn next_token<'a>(left: &mut &'a str, delimiter: char) -> &'a str {
    let (token, rest) = left.split_once(delimiter).unwrap_or((left, ""));
    *left = rest;
    token
}

fn next_number(left: &mut &str, delimiter: char) -> i32 {
    next_token(left, delimiter).trim().parse().unwrap_or(0)
}

/// Um item, a partir do número dele. `left` fica no asterisco do seguinte.
fn read_item(left: &mut &str) -> SchematicItem {
    let id = next_number(left, '*');
    let tipo = next_number(left, '#');
    let num_pins = if SchematicItem::is_extended_cad_type(tipo) {
        9
    } else {
        8
    };
    let tag = next_token(left, '#').trim().to_string();
    let value = next_token(left, '#').trim().to_string();
    let mut pins: [String; 9] = Default::default();
    for (i, pin) in pins.iter_mut().enumerate().take(num_pins) {
        let delimiter = if i + 1 == num_pins { '*' } else { '#' };
        *pin = next_token(left, delimiter).trim().to_string();
    }
    let mut pin_visibility = [1; 9];
    for visible in &mut pin_visibility[..num_pins] {
        *visible = next_number(left, '*');
    }
    // As coordenadas e as propriedades; a última acaba onde começa o texto.
    let mut numbers = [0; 15];
    for (i, number) in numbers.iter_mut().enumerate() {
        *number = next_number(left, if i == 14 { '#' } else { '*' });
    }
    let [x1, y1, x2, y2, aux0, aux1, aux2, aux3, color, orientation, subvariant, show_tag, show_value, extra_int1, extra_int2] =
        numbers;
    let (trailing_str, rest) = left.split_at(left.find('*').unwrap_or(left.len()));
    *left = rest;

    let mut item = SchematicItem {
        id,
        tipo,
        tag,
        value,
        pins,
        pin_visibility,
        x1,
        y1,
        x2,
        y2,
        aux_coords: [aux0, aux1, aux2, aux3],
        color,
        orientation,
        subvariant,
        show_tag,
        show_value,
        extra_int1,
        extra_int2,
        trailing_str: trailing_str.trim().to_string(),
        qet_type: None,
        qet_uuid: None,
        symbol_id: None,
        symbol_state: None,
        group_id: None,
        function: None,
        concept_id: None,
        section: None,
        length_cm: None,
        article: None,
        library: None,
        picture: None,
        params: Default::default(),
    };
    item.concept_id = global_concept_dictionary()
        .resolve_item(&item)
        .map(|r| r.concept.concept_id.clone());
    item
}

fn read_settings(text: &str, settings: &mut DocumentSettings) {
    let numbers: Vec<i32> = (text.split('*'))
        .filter_map(|s| s.trim().parse().ok())
        .collect();
    // A largura vem primeiro: 279 × 210 numa A4 deitada do CADe_SIMU.
    let fields = [
        &mut settings.format_code,
        &mut settings.format_orientation,
        &mut settings.border_ref,
        &mut settings.show_pin_refs,
        &mut settings.line_thickness,
        &mut settings.color_mode,
        &mut settings.sim_speed,
        &mut settings.auto_number,
        &mut settings.displace_lines,
        &mut settings.custom_width_mm,
        &mut settings.custom_height_mm,
    ];
    if numbers.len() >= fields.len() {
        for (field, number) in fields.into_iter().zip(numbers) {
            *field = number;
        }
    }
}

/// A legenda, pelos nomes da janela "Cajetín" do CADe_SIMU: desenhado (data e nome), verificado
/// (data e nome), entidade, título, data, número, "de" e arquivo.
// RE: 0x004389c0 (DLG 204, controlos 1056 a 1066 e 1065)
fn read_title_block(text: &str, block: &mut TitleBlock) {
    let Some(mut left) = text.strip_prefix('*') else {
        return;
    };
    if left.matches('*').count() + 1 < TITLE_BLOCK_WIDTHS.len() {
        return;
    }
    let [drawn, by, checked, checked_by, entity, title, date, number, total, file] =
        TITLE_BLOCK_WIDTHS.map(|width| next_padded(&mut left, width));
    block.drawn_date = drawn;
    block.drawn_by = by;
    block.checked_date = checked;
    block.checked_by = checked_by;
    block.entity = entity;
    block.title = title;

    // Até à 0.0.2 gravávamos nos quatro últimos o subtítulo, "1 / 1", o arquivo e a revisão.
    let has_digits = |text: &str| text.contains(|c: char| c.is_ascii_digit());
    let is_subtitle = !date.is_empty() && !has_digits(&date) && !has_digits(&number);
    if is_counted(&number) || is_subtitle {
        block.subtitle = date;
        block.sheet = number;
        block.file_ref = total;
        block.signature = file;
        return;
    }
    if block.drawn_date.is_empty() {
        block.drawn_date = date;
    }
    block.sheet = if number.is_empty() || total.is_empty() {
        number
    } else {
        format!("{number} / {total}")
    };
    // O nome do próprio `.cad`, inteiro ou cortado, já a legenda o mostra, como no CADe_SIMU, e
    // continua certo quando ele muda.
    let cut = file.chars().count() >= TITLE_BLOCK_WIDTHS[9];
    let own_name = cut || file.to_lowercase().ends_with(".cad");
    block.file_ref = if own_name { String::new() } else { file };
    block.subtitle.clear();
    block.signature.clear();
}

/// Tira de `left` um campo que ocupa pelo menos `width` letras. O CADe_SIMU enche-o com espaços
/// e, em alguns ficheiros, com asteriscos ("-Mar-2016**"), que não separam nada. Um asterisco com
/// texto a seguir separa: é um ficheiro sem enchimento.
fn next_padded(left: &mut &str, width: usize) -> String {
    let filling = |c: char| c == '*' || c.is_whitespace();
    let full = left
        .char_indices()
        .nth(width)
        .map_or(left.len(), |(i, _)| i);
    let text = left[..full].trim_end_matches(filling);
    let end = if left[full..].starts_with('*') && !text.contains('*') {
        full
    } else {
        left.find('*').unwrap_or(left.len())
    };
    let (field, rest) = left.split_at(end);
    *left = rest.strip_prefix('*').unwrap_or(rest);
    field.trim_matches(filling).to_string()
}
