//! Os relatórios num ficheiro de Excel (`.xlsx`), para o utilizador continuar a trabalhar
//! neles: cada relatório numa folha, com os números como números, filtros nas colunas e o
//! subtotal e o total em fórmulas, que se refazem quando se muda um preço.

mod sheet;

use std::collections::HashMap;
use std::fmt::Write;

use super::Report;
use crate::base::spreadsheet::letters;
use crate::text::failure::Failure;
use crate::text::i18n::AppLanguage;

/// Estilos das células, pela ordem em que estão em [`styles`].
#[derive(Clone, Copy)]
enum Style {
    Text = 0,
    Head = 1,
    Number = 2,
    Money = 3,
    TotalLabel = 4,
    TotalMoney = 5,
    Center = 6,
    Length = 7,
    TotalLength = 8,
    /// Número encostado à esquerda, numa coluna de textos.
    NumberLeft = 9,
    Link = 10,
}

const NS: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
const REL: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const PACKAGE: &str = "http://schemas.openxmlformats.org/package/2006";
const XML: &str = "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n";

/// O ficheiro, com um relatório por folha.
pub fn to_xlsx(lang: AppLanguage, reports: &[&Report]) -> Result<Vec<u8>, Failure> {
    let mut strings = Strings::default();
    let mut names: Vec<String> = Vec::new();
    let mut sheets = Vec::new();
    // Uma fotografia não cabe numa célula.
    let reports: Vec<_> = reports.iter().map(|r| r.without_photos()).collect();
    let reports: Vec<&Report> = reports.iter().map(|r| &**r).collect();
    for report in &reports {
        names.push(sheet_name(&report.title, &names));
        sheets.push(sheet::sheet(lang, report, sheets.is_empty(), &mut strings));
    }
    let currency = (reports.iter().map(|r| r.currency.trim()))
        .find(|c| !c.is_empty())
        .unwrap_or_default();
    let count = sheets.len();
    let mut files: Vec<(String, String)> = vec![
        ("[Content_Types].xml".into(), content_types(count)),
        (
            "_rels/.rels".into(),
            format!("{XML}<Relationships xmlns=\"{PACKAGE}/relationships\"><Relationship Id=\"rId1\" Type=\"{REL}/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>"),
        ),
        ("xl/workbook.xml".into(), workbook(&names, &reports)),
        ("xl/_rels/workbook.xml.rels".into(), workbook_rels(count)),
        ("xl/styles.xml".into(), styles(lang, currency)),
        ("xl/sharedStrings.xml".into(), strings.xml()),
    ];
    for (i, sheet) in sheets.into_iter().enumerate() {
        files.push((format!("xl/worksheets/sheet{}.xml", i + 1), sheet));
    }
    let files: Vec<(String, Vec<u8>)> = (files.into_iter())
        .map(|(name, text)| (name, text.into_bytes()))
        .collect();
    Ok(crate::base::archive::zip(&files)?)
}

/// Os textos do ficheiro, cada um uma vez.
#[derive(Default)]
struct Strings {
    index: HashMap<String, usize>,
    all: Vec<String>,
    uses: usize,
}

impl Strings {
    fn add(&mut self, text: &str) -> usize {
        self.uses += 1;
        if let Some(&i) = self.index.get(text) {
            return i;
        }
        self.all.push(text.to_string());
        self.index.insert(text.to_string(), self.all.len() - 1);
        self.all.len() - 1
    }

    fn xml(&self) -> String {
        let mut out = format!(
            "{XML}<sst xmlns=\"{NS}\" count=\"{}\" uniqueCount=\"{}\">",
            self.uses,
            self.all.len()
        );
        for text in &self.all {
            let _ = write!(
                out,
                "<si><t xml:space=\"preserve\">{}</t></si>",
                escape(text)
            );
        }
        out + "</sst>"
    }
}

/// Os caracteres de controlo não podem ir num XML, nem escapados.
fn escape(text: &str) -> String {
    let clean: String = (text.chars())
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .filter(|c| !matches!(c, '\u{fffe}' | '\u{ffff}'))
        .collect();
    crate::base::encoding::xml_escape(&clean)
}

/// O Excel aceita 31 caracteres, sem alguns sinais, e não aceita dois nomes iguais.
fn sheet_name(title: &str, taken: &[String]) -> String {
    let clean: String = (title.chars())
        .filter(|c| !matches!(c, '[' | ']' | ':' | '*' | '?' | '/' | '\\' | '\''))
        .take(28)
        .collect();
    let clean = clean.trim().to_string();
    (1..)
        .map(|n| match n {
            1 => clean.clone(),
            n => format!("{clean} {n}"),
        })
        .find(|name| !taken.iter().any(|t| t.eq_ignore_ascii_case(name)))
        .unwrap_or_default()
}

/// Cêntimos como número, com ponto, como o formato pede em qualquer língua.
fn amount(cents: i64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

fn content_types(sheets: usize) -> String {
    let base = "application/vnd.openxmlformats-officedocument.spreadsheetml";
    let mut out = format!("{XML}<Types xmlns=\"{PACKAGE}/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"{base}.sheet.main+xml\"/><Override PartName=\"/xl/styles.xml\" ContentType=\"{base}.styles+xml\"/><Override PartName=\"/xl/sharedStrings.xml\" ContentType=\"{base}.sharedStrings+xml\"/>");
    for n in 1..=sheets {
        let _ = write!(out, "<Override PartName=\"/xl/worksheets/sheet{n}.xml\" ContentType=\"{base}.worksheet+xml\"/>");
    }
    out + "</Types>"
}

fn workbook(names: &[String], reports: &[&Report]) -> String {
    let mut out =
        format!("{XML}<workbook xmlns=\"{NS}\" xmlns:r=\"{REL}\"><bookViews><workbookView/></bookViews><sheets>");
    for (i, name) in names.iter().enumerate() {
        let n = i + 1;
        let name = escape(name);
        let _ = write!(
            out,
            "<sheet name=\"{name}\" sheetId=\"{n}\" r:id=\"rId{n}\"/>"
        );
    }
    out.push_str("</sheets><definedNames>");
    // O filtro de cada folha e o cabeçalho repetido em cada página impressa.
    for (i, (name, report)) in names.iter().zip(reports).enumerate() {
        let end = letters(report.columns.len() + sheet::shift(report) - 1);
        let last = report.len() + 1;
        if last > 1 {
            let _ = write!(out, "<definedName name=\"_xlnm._FilterDatabase\" localSheetId=\"{i}\" hidden=\"1\">'{0}'!$A$1:${end}${last}</definedName>", escape(name));
        }
        let _ = write!(
            out,
            "<definedName name=\"_xlnm.Print_Titles\" localSheetId=\"{i}\">'{}'!$1:$1</definedName>",
            escape(name)
        );
    }
    out + "</definedNames><calcPr calcId=\"191029\" fullCalcOnLoad=\"1\"/></workbook>"
}

fn workbook_rels(sheets: usize) -> String {
    let mut out = format!("{XML}<Relationships xmlns=\"{PACKAGE}/relationships\">");
    let mut add = |n: usize, kind: &str, target: &str| {
        let _ = write!(
            out,
            "<Relationship Id=\"rId{n}\" Type=\"{REL}/{kind}\" Target=\"{target}\"/>"
        );
    };
    for n in 1..=sheets {
        add(n, "worksheet", &format!("worksheets/sheet{n}.xml"));
    }
    add(sheets + 1, "styles", "styles.xml");
    add(sheets + 2, "sharedStrings", "sharedStrings.xml");
    out + "</Relationships>"
}

fn styles(lang: AppLanguage, currency: &str) -> String {
    let currency = currency.replace(['"', '\\'], "");
    let money = match (&*currency, lang) {
        ("", _) => "#,##0.00".to_string(),
        (c, AppLanguage::En) => format!("\"{c}\"\\ #,##0.00"),
        (c, _) => format!("#,##0.00\\ \"{c}\""),
    };
    let money = escape(&money);
    let font = "<sz val=\"11\"/><name val=\"Calibri\"/><family val=\"2\"/>";
    let cell = |number: u8, font: u8, fill: u8, border: u8, align: &str| {
        format!("<xf numFmtId=\"{number}\" fontId=\"{font}\" fillId=\"{fill}\" borderId=\"{border}\" xfId=\"0\" applyNumberFormat=\"1\" applyFont=\"1\" applyFill=\"1\" applyBorder=\"1\" applyAlignment=\"1\"><alignment {align}/></xf>")
    };
    let (top, wrap) = ("vertical=\"top\"", "vertical=\"top\" wrapText=\"1\"");
    // Pela ordem de [`Style`].
    let cells = [
        cell(0, 0, 0, 0, wrap),
        cell(0, 1, 2, 1, "vertical=\"center\" wrapText=\"1\""),
        cell(1, 0, 0, 0, top),
        cell(164, 0, 0, 0, top),
        cell(0, 1, 0, 0, "horizontal=\"right\""),
        cell(164, 1, 0, 0, top),
        cell(
            0,
            0,
            0,
            0,
            "horizontal=\"center\" vertical=\"top\" wrapText=\"1\"",
        ),
        // O 4 é o formato #,##0.00.
        cell(4, 0, 0, 0, top),
        cell(4, 1, 0, 0, top),
        cell(1, 0, 0, 0, "horizontal=\"left\" vertical=\"top\""),
        cell(0, 2, 0, 0, top),
    ];
    let count = cells.len();
    let cells = cells.concat();
    format!(
        "{XML}<styleSheet xmlns=\"{NS}\"><numFmts count=\"1\"><numFmt numFmtId=\"164\" formatCode=\"{money}\"/></numFmts>\
         <fonts count=\"3\"><font>{font}</font><font><b/>{font}</font><font><u/><color rgb=\"FF1D4ED8\"/>{font}</font></fonts>\
         <fills count=\"3\"><fill><patternFill patternType=\"none\"/></fill><fill><patternFill patternType=\"gray125\"/></fill><fill><patternFill patternType=\"solid\"><fgColor rgb=\"FFE5E7EB\"/><bgColor indexed=\"64\"/></patternFill></fill></fills>\
         <borders count=\"2\"><border><left/><right/><top/><bottom/><diagonal/></border><border><left/><right/><top/><bottom style=\"thin\"><color rgb=\"FF111827\"/></bottom><diagonal/></border></borders>\
         <cellStyleXfs count=\"1\"><xf numFmtId=\"0\" fontId=\"0\" fillId=\"0\" borderId=\"0\"/></cellStyleXfs>\
         <cellXfs count=\"{count}\">{cells}</cellXfs>\
         <cellStyles count=\"1\"><cellStyle name=\"Normal\" xfId=\"0\" builtinId=\"0\"/></cellStyles></styleSheet>"
    )
}
