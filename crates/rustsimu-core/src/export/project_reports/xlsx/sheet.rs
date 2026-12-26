//! Uma folha do ficheiro: o cabeçalho, as linhas, o total e a largura das colunas.

use std::fmt::Write;

use super::{amount, escape, Strings, Style, NS, XML};
use crate::base::spreadsheet::letters;
use crate::export::project_reports::{ink_names, Align, Cell, Column, Kind, Report};
use crate::text::i18n::AppLanguage;

/// Primeira coluna da tabela: a da secção vai antes, se a houver.
pub(super) fn shift(report: &Report) -> usize {
    usize::from(!report.group.is_empty())
}

pub(super) fn sheet(
    lang: AppLanguage,
    report: &Report,
    first: bool,
    strings: &mut Strings,
) -> String {
    let shift = shift(report);
    let mut rows = Rows {
        lang,
        report,
        shift,
        strings,
        row: 1,
        xml: String::from("<row r=\"1\">"),
    };
    let group = std::iter::once(&*report.group).take(shift);
    let titles = group.chain(report.columns.iter().map(|c| &*c.title));
    for (i, title) in titles.enumerate() {
        rows.text(i, Style::Head, title);
    }
    rows.xml += "</row>";
    for section in &report.sections {
        for cells in &section.rows {
            rows.row += 1;
            let _ = write!(rows.xml, "<row r=\"{}\">", rows.row);
            if shift == 1 {
                rows.text(0, Style::Text, &section.title);
            }
            for (i, (cell, column)) in cells.iter().zip(&report.columns).enumerate() {
                rows.cell(i + shift, cell, column);
            }
            rows.xml += "</row>";
        }
    }
    let last = rows.row;
    rows.total(last);
    let Rows { row, xml: rows, .. } = rows;

    let end = letters(report.columns.len() + shift - 1);
    let columns = column_widths(report);
    let selected = if first { " tabSelected=\"1\"" } else { "" };
    let filter = match last {
        1 => String::new(),
        _ => format!("<autoFilter ref=\"A1:{end}{last}\"/>"),
    };
    // A ordem destes elementos é fixa no formato.
    format!(
        "{XML}<worksheet xmlns=\"{NS}\"><sheetPr><pageSetUpPr fitToPage=\"1\"/></sheetPr>\
         <dimension ref=\"A1:{end}{row}\"/>\
         <sheetViews><sheetView{selected} workbookViewId=\"0\"><pane ySplit=\"1\" topLeftCell=\"A2\" activePane=\"bottomLeft\" state=\"frozen\"/></sheetView></sheetViews>\
         <sheetFormatPr defaultRowHeight=\"15\"/><cols>{columns}</cols><sheetData>{rows}</sheetData>{filter}\
         <pageMargins left=\"0.5\" right=\"0.5\" top=\"0.6\" bottom=\"0.6\" header=\"0.3\" footer=\"0.3\"/>\
         <pageSetup paperSize=\"9\" orientation=\"landscape\" fitToHeight=\"0\"/>\
         <ignoredErrors><ignoredError sqref=\"A1:{end}{row}\" numberStoredAsText=\"1\"/></ignoredErrors></worksheet>"
    )
}

/// As linhas da tabela, à medida que se escrevem.
struct Rows<'r, 's> {
    lang: AppLanguage,
    report: &'r Report,
    shift: usize,
    strings: &'s mut Strings,
    /// A linha em que se está, a contar do 1.
    row: usize,
    xml: String,
}

impl Rows<'_, '_> {
    /// O nome da célula de uma coluna, nesta linha.
    fn at(&self, column: usize) -> String {
        format!("{}{}", letters(column), self.row)
    }

    fn text(&mut self, column: usize, style: Style, value: &str) {
        let (at, style) = (self.at(column), style as u8);
        let _ = if value.is_empty() {
            write!(self.xml, "<c r=\"{at}\" s=\"{style}\"/>")
        } else {
            let index = self.strings.add(value);
            write!(
                self.xml,
                "<c r=\"{at}\" s=\"{style}\" t=\"s\"><v>{index}</v></c>"
            )
        };
    }

    fn cell(&mut self, at: usize, cell: &Cell, column: &Column) {
        let name = self.at(at);
        let _ = match cell {
            Cell::Photo(_) => Ok(()),
            Cell::Text(text) => {
                let style = match column.align {
                    Align::Center => Style::Center,
                    _ => Style::Text,
                };
                self.text(at, style, text);
                Ok(())
            }
            Cell::Inks(inks) => {
                let names = ink_names(self.lang, inks).join("\n");
                self.text(at, Style::Text, names.trim_end());
                Ok(())
            }
            // Numa fórmula, um texto não pode ter mais de 255 caracteres.
            Cell::Link(address) if address.len() > 255 => {
                self.text(at, Style::Text, address);
                Ok(())
            }
            Cell::Link(address) => {
                let style = Style::Link as u8;
                let formula = format!("HYPERLINK(\"{}\")", address.replace('"', "%22"));
                let (formula, address) = (escape(&formula), escape(address));
                write!(
                    self.xml,
                    "<c r=\"{name}\" s=\"{style}\" t=\"str\"><f>{formula}</f><v>{address}</v></c>"
                )
            }
            Cell::Number(n) => {
                let style = match self.report.kind {
                    Kind::Cover => Style::NumberLeft,
                    _ => Style::Number,
                } as u8;
                write!(self.xml, "<c r=\"{name}\" s=\"{style}\"><v>{n}</v></c>")
            }
            Cell::Money(value) | Cell::Length(value) => {
                let style = match cell {
                    Cell::Length(_) => Style::Length,
                    _ => Style::Money,
                } as u8;
                let value = value.map(|v| format!("<v>{}</v>", amount(v)));
                let value = value.unwrap_or_default();
                write!(self.xml, "<c r=\"{name}\" s=\"{style}\">{value}</c>")
            }
            Cell::Product(cents) => {
                let style = Style::Money as u8;
                let quantity = self.at(self.report.product.0 + self.shift);
                let price = self.at(self.report.product.1 + self.shift);
                let formula = escape(&format!("IF({price}=\"\",\"\",{quantity}*{price})"));
                let (kind, value) = match cents {
                    Some(cents) => ("", amount(*cents)),
                    None => (" t=\"str\"", String::new()),
                };
                write!(
                    self.xml,
                    "<c r=\"{name}\" s=\"{style}\"{kind}><f>{formula}</f><v>{value}</v></c>"
                )
            }
        };
    }

    /// A linha do total, se o relatório a tem. `last`: a última linha da tabela.
    fn total(&mut self, last: usize) {
        let report = self.report;
        let Some(total) = &report.total else {
            return;
        };
        self.row += 1;
        let _ = write!(self.xml, "<row r=\"{}\">", self.row);
        let column = total.column + self.shift;
        self.text(column - 1, Style::TotalLabel, "Total");
        let mut all = report.sections.iter().flat_map(|s| &s.rows);
        let length = all.any(|r| matches!(r.get(total.column), Some(Cell::Length(_))));
        let style = match length {
            true => Style::TotalLength,
            false => Style::TotalMoney,
        } as u8;
        let name = letters(column);
        let formula = match last {
            1 => String::new(),
            _ => format!("<f>SUM({name}2:{name}{last})</f>"),
        };
        let (at, cents) = (self.at(column), amount(total.cents));
        let _ = write!(
            self.xml,
            "<c r=\"{at}\" s=\"{style}\">{formula}<v>{cents}</v></c></row>"
        );
    }
}

/// Um carácter do tipo de letra normal tem 7 pixels. No cabeçalho cabe a palavra mais comprida,
/// em negrito e com o botão do filtro ao lado.
fn column_widths(report: &Report) -> String {
    let word = |title: &str| {
        let longest = title.split_whitespace().map(|w| w.chars().count()).max();
        longest.unwrap_or(0) as f32 * 1.2 + 4.0
    };
    let longest = (report.sections.iter())
        .map(|s| s.title.chars().count())
        .max();
    let group = (longest.unwrap_or(0) as f32 * 1.1 + 2.0).clamp(16.0, 45.0);
    let widths = std::iter::repeat_n(group.max(word(&report.group)), shift(report))
        .chain((report.columns.iter()).map(|c| (c.width / 7.0).max(word(&c.title))));
    let mut out = String::new();
    for (n, width) in (1..).zip(widths) {
        let chars = width.max(11.0);
        let _ = write!(
            out,
            "<col min=\"{n}\" max=\"{n}\" width=\"{chars:.1}\" customWidth=\"1\"/>"
        );
    }
    out
}
