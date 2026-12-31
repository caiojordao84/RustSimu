//! Fios, cabos, textos, imagens, tabelas e formas.

use super::electric::adjust;
use super::{choice, field, show, swatch, text_field, tr, Choice, Input, Row};
use crate::sheet::editor::Editor;
use rustsimu_core::editing::properties::{self, Change};
use rustsimu_core::model::{GraphicLineStyle, SchematicItem, TextSide};
use rustsimu_core::project::cables::{self, CableChange, Marking};
use rustsimu_core::project::numbering::{self, WireChange};
use rustsimu_core::project::wires;
use rustsimu_core::sheet::parts_table::{self, Order, Scope};
use rustsimu_core::text::i18n::AppLanguage;

pub(super) fn text_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let modes = ["Texto em uma linha", "Caixa de texto"];
    rows.push(Row::Choices {
        label: tr(lang, "Modo:"),
        choices: (0..2)
            .map(|m| {
                choice(
                    lang.tr(modes[m]),
                    item.subvariant == m as i32,
                    Change::TextMode(m as i32),
                )
            })
            .collect(),
    });
    let label = lang.tr("Texto").to_string();
    rows.push(field(label, &item.trailing_str, "", Input::Text));
    size_rows(lang, item, rows);
    let quarter = item.orientation.rem_euclid(4);
    rows.push(Row::Choices {
        label: tr(lang, "Orientação:"),
        choices: (0..4)
            .map(|q| {
                choice(
                    format!("{}°", q * 90),
                    quarter == q,
                    Change::TextOrientation(q),
                )
            })
            .collect(),
    });
    let side = item.text_side();
    rows.push(Row::Choices {
        label: tr(lang, "Alinhamento"),
        choices: TextSide::ALL
            .map(|s| choice(lang.tr(s.label()), s == side, Change::TextSide(s)))
            .into(),
    });
    let bold = item.text_is_bold();
    rows.push(Row::Check {
        label: lang.tr("Negrito").to_string(),
        on: bold,
        change: Change::TextBold(!bold),
    });
}

/// Altura das letras de um texto ou de uma tabela.
fn size_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let now = item.text_world_height();
    let names = ["P", "M", "G", "GG"];
    rows.push(Row::Choices {
        label: tr(lang, "Tamanho:"),
        choices: names
            .iter()
            .zip(rustsimu_core::sheet::labels::TEXT_SIZES)
            .map(|(name, h)| choice(lang.tr(name), (now - h).abs() < 0.3, Change::TextSize(h)))
            .collect(),
    });
    rows.push(adjust(
        format!("{now:.1} u"),
        properties::TEXT_SIZE_STEP,
        "u",
        Change::TextSizeAdjust,
    ));
}

/// Tabela de peças: o que mostra, o tamanho e em quantas colunas se divide.
pub(super) fn table_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let scope = Scope::of(item);
    rows.push(Row::Choices {
        label: tr(lang, "Mostrar:"),
        choices: Scope::ALL
            .map(|s| choice(lang.tr(s.label()), s == scope, Change::TableScope(s)))
            .into(),
    });
    let each = parts_table::one_per_device(item);
    rows.push(Row::Check {
        label: lang.tr("Uma linha por aparelho").to_string(),
        on: each,
        change: Change::TableEach(!each),
    });
    let order = Order::of(item);
    rows.push(Row::Choices {
        label: tr(lang, "Ordem das linhas"),
        choices: Order::ALL
            .map(|o| choice(lang.tr(o.label()), o == order, Change::TableOrder(o)))
            .into(),
    });
    size_rows(lang, item, rows);
    let columns = parts_table::columns(item);
    rows.push(Row::Choices {
        label: tr(lang, "Dividir em colunas:"),
        choices: (0..=parts_table::MAX_COLUMNS)
            .map(|n| {
                let name = match n {
                    0 => lang.tr("Automático").to_string(),
                    n => n.to_string(),
                };
                choice(name, n == columns, Change::TableColumns(n))
            })
            .collect(),
    });
}

/// Cor própria do elemento; a escolhida passa também a ser a do balde.
pub(super) fn color_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let choices = properties::ELEMENT_COLORS.iter().map(|&(code, name, _)| {
        let on = item.color == code;
        match code {
            0 => choice(lang.tr(name), on, Change::Color(0)),
            _ => swatch(code as u32, lang.tr(name), on, Change::Color(code)),
        }
    });
    rows.push(Row::Choices {
        label: tr(lang, "Cor:"),
        choices: choices.collect(),
    });
}

/// Atrás ou à frente do esquema.
fn layer_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let front = item.in_front();
    let names = [("Atrás do esquema", false), ("À frente do esquema", true)];
    rows.push(Row::Choices {
        label: tr(lang, "Posição"),
        choices: names
            .map(|(name, at)| choice(lang.tr(name), front == at, Change::Front(at)))
            .into(),
    });
}

/// Linha, retângulo, círculo, arco e imagem.
pub(super) fn shape_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    if item.tipo == 9 {
        let path = std::path::Path::new(&item.trailing_str);
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        rows.push(Row::Note(format!(
            "{} {name}",
            lang.tr("Arquivo da Imagem:")
        )));
        if item.picture.is_none() {
            rows.push(Row::Note(tr(
                lang,
                "O arquivo não veio com o projeto. Insira a imagem de novo.",
            )));
        }
        let keep = item.keeps_ratio();
        rows.push(Row::Check {
            label: lang.tr("Manter a proporção").to_string(),
            on: keep,
            change: Change::KeepRatio(!keep),
        });
        layer_rows(lang, item, rows);
        return;
    }
    color_rows(lang, item, rows);
    let style = item.graphic_line_style();
    rows.push(Row::Choices {
        label: tr(lang, "Estilo do Traço:"),
        choices: GraphicLineStyle::ALL
            .map(|s| choice(lang.tr(s.label()), s == style, Change::LineStyle(s)))
            .into(),
    });
    let width = item.graphic_stroke_width();
    let mut widths: Vec<Choice> = [1.0, 1.5, 2.0, 3.0]
        .map(|w| {
            choice(
                format!("{w:.1}"),
                (width - w).abs() < 0.15,
                Change::StrokeWidth(w),
            )
        })
        .into();
    widths.push(choice("−", false, Change::StrokeAdjust(-0.5)));
    widths.push(choice("+", false, Change::StrokeAdjust(0.5)));
    rows.push(Row::Choices {
        label: format!("{} {width:.1} px", lang.tr("Espessura:")),
        choices: widths,
    });
    if matches!(item.tipo, 2..=5) {
        let on = item.graphic_has_fill();
        rows.push(Row::Check {
            label: lang.tr("Preenchimento").to_string(),
            on,
            change: Change::Fill(!on),
        });
    }
    if matches!(item.tipo, 2 | 4) {
        let on = item.graphic_rounded_corners();
        rows.push(Row::Check {
            label: lang.tr("Cantos arredondados").to_string(),
            on,
            change: Change::Rounded(!on),
        });
    }
    if item.has_layer() {
        layer_rows(lang, item, rows);
    }
    if item.tipo == 10 {
        let (start, sweep) = properties::arc_angles(item);
        rows.push(Row::Divider);
        rows.push(Row::Pair(
            text_field(
                tr(lang, "Ângulo Inicial (graus):"),
                &start.to_string(),
                "0",
                Input::ArcStart,
            ),
            text_field(
                tr(lang, "Varredura (graus):"),
                &sweep.to_string(),
                "180",
                Input::ArcSweep,
            ),
        ));
        let mut presets: Vec<Choice> = [90, 180, 270]
            .map(|d| choice(format!("{d}°"), sweep == d, Change::ArcSweepDegrees(d)))
            .into();
        presets.push(choice(
            lang.tr("Inverter"),
            false,
            Change::ArcSweepDegrees(-sweep),
        ));
        rows.push(Row::Choices {
            label: String::new(),
            choices: presets,
        });
    }
}

/// Cabo: nome, tipo, comprimento e como se distinguem os condutores.
pub(super) fn cable_rows(lang: AppLanguage, e: &Editor, item: &SchematicItem, rows: &mut Vec<Row>) {
    let Some(cable) = cables::of_line(&e.pages, e.active, item.id) else {
        return;
    };
    let hint = |text| lang.format("Ex: {}", &[&numbering::decimal(lang, text)]);
    let label = |text| lang.tr(text).to_string();
    rows.push(field(label("Nome"), &item.tag, "-W1", Input::CableName));
    let example = hint("H07RV-F 4G2,5");
    rows.push(field(
        label("Tipo"),
        &cable.kind,
        &example,
        Input::CableKind,
    ));
    let length = cable.length_cm.map(|cm| numbering::length_text(lang, cm));
    rows.push(field(
        label("Comprimento (m)"),
        &length.unwrap_or_default(),
        &hint("3,5"),
        Input::CableLength,
    ));
    rows.push(Row::Choices {
        label: label("Marcação dos condutores"),
        choices: Marking::ALL
            .map(|m| {
                let change = Change::Cable(CableChange::Marking(m));
                choice(lang.tr(m.label()), m == cable.marking, change)
            })
            .into(),
    });
    let marks: Vec<&str> = cable.cores.iter().map(|c| c.mark.as_str()).collect();
    rows.push(Row::Note(match marks.is_empty() {
        true => label("O traço não atravessa nenhum fio."),
        false => lang.format("Condutores: {}", &[&marks.join(", ")]),
    }));
    if cable.lines.len() > 1 {
        rows.push(Row::Note(lang.format(
            "Este cabo tem {} traços no projeto. O tipo, o comprimento e a marcação são de todos.",
            &[&cable.lines.len()],
        )));
    }
}

pub(super) fn wire_rows(lang: AppLanguage, e: &Editor, item: &SchematicItem, rows: &mut Vec<Row>) {
    let label = tr(lang, "Numeração / Anilha:");
    let hint = lang.tr("Ex: 1, L1, N");
    if !item.is_conductor() {
        rows.push(field(label, &item.tag, hint, Input::Tag));
        rows.push(show(lang, item.show_tag == 1, Change::ShowTag));
        return;
    }
    let items = &e.doc().items;
    let wire = numbering::info(items, item.id);
    let number = numbering::Nets::of(&e.pages).number(&e.pages, e.active, item.id);
    rows.push(field(label, &number, hint, Input::WireNumber));
    rows.push(Row::Note(
        lang.tr("Vale para todos os fios ligados a este, também em outras folhas.")
            .to_string(),
    ));
    rows.push(show(lang, wire.shows_number, |on| {
        Change::Wire(WireChange::ShowNumber(on))
    }));
    rows.push(Row::Divider);
    let length = wire.length_cm.map(|cm| numbering::length_text(lang, cm));
    let example = |text| numbering::decimal(lang, text);
    let hint = |text| lang.format("Ex: {}", &[&example(text)]);
    rows.push(Row::Pair(
        text_field(
            lang.tr("Seção (mm²)").to_string(),
            &wire.section,
            &hint("1,5"),
            Input::WireSection,
        ),
        text_field(
            lang.tr("Comprimento (m)").to_string(),
            &length.unwrap_or_default(),
            &hint("3,5"),
            Input::WireLength,
        ),
    ));
    let same = |a: &str, b: &str| a.trim().replace(',', ".") == b.replace(',', ".");
    rows.push(Row::Choices {
        label: String::new(),
        choices: (numbering::SECTIONS.iter())
            .map(|mm2| {
                let on = same(&wire.section, mm2);
                let text = if on { String::new() } else { example(mm2) };
                let change = Change::Wire(WireChange::Section(text));
                choice(example(mm2), on, change)
            })
            .collect(),
    });
    rows.push(Row::Check {
        label: lang.tr("Exibir a seção no esquema").to_string(),
        on: wire.shows_section,
        change: Change::Wire(WireChange::ShowSection(!wire.shows_section)),
    });
    let chosen = e.wires_with(item.id);
    let others = (numbering::runs(items).iter())
        .filter(|run| run.iter().any(|&k| chosen.contains(&items[k].id)))
        .count();
    if others > 1 {
        rows.push(Row::Note(lang.format(
            "O número e o comprimento são só deste fio; o resto muda nos {} selecionados.",
            &[&others],
        )));
    }
    let role = wires::role_of(item, &wires::roles(&e.doc().items));
    rows.push(Row::Divider);
    if let Some(role) = role {
        rows.push(Row::Note(
            lang.format("Condutor: {}", &[&lang.tr(role.label())]),
        ));
    }
    let custom = item.color as u32;
    let mut choices = vec![choice(
        lang.tr("Do condutor"),
        custom == 0,
        Change::Wire(WireChange::Color(0)),
    )];
    choices.extend(wires::SWATCHES.iter().map(|(rgb, name)| {
        let on = custom != 0 && custom == *rgb;
        let change = Change::Wire(WireChange::Color(*rgb));
        swatch(*rgb, lang.tr(name), on, change)
    }));
    rows.push(Row::Choices {
        label: lang.tr("Cor deste fio").to_string(),
        choices,
    });
}
