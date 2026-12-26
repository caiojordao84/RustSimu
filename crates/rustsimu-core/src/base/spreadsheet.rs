//! Ler tabelas feitas noutros programas: Excel (`.xlsx`) e texto (`.csv`, `.txt`). Só interessam
//! os valores das células; as fórmulas dão o último resultado que o Excel guardou.

use std::borrow::Cow;
use std::collections::HashMap;

use quick_xml::events::{BytesStart, Event};
use quick_xml::{Reader, XmlVersion};

use crate::text::failure::Failure;

/// Para uma tabela enorme não esgotar a memória de um telemóvel.
const MAX_CELLS: usize = 3_000_000;
/// As colunas a partir daqui não se leem.
const MAX_COLUMNS: usize = 256;

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Text(String),
    Number(f64),
}

impl Value {
    pub fn text(&self) -> Cow<'_, str> {
        match self {
            Self::Text(text) => text.trim().into(),
            // O Excel guarda 24,1 como 24.100000000000001.
            Self::Number(n) => ((n * 1e6).round() / 1e6).to_string().into(),
        }
    }

    pub fn is_empty(&self) -> bool {
        matches!(self, Self::Text(text) if text.trim().is_empty())
    }
}

/// Uma folha, com as linhas que têm alguma coisa escrita.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sheet {
    /// Vazio num CSV.
    pub name: String,
    pub rows: Vec<Vec<Value>>,
}

/// `0` → `A`, `26` → `AA`.
pub fn letters(mut column: usize) -> String {
    let mut out = String::new();
    loop {
        out.insert(0, (b'A' + (column % 26) as u8) as char);
        if column < 26 {
            return out;
        }
        column = column / 26 - 1;
    }
}

/// As folhas de um ficheiro de Excel, ou a única de um CSV. O que conta é o conteúdo, não o nome
/// do ficheiro.
pub fn read(bytes: &[u8]) -> Result<Vec<Sheet>, Failure> {
    let wrong = || crate::failure!("Este arquivo não é uma tabela do Excel nem CSV.");
    let sheets = if bytes.starts_with(b"PK") {
        let files = crate::base::archive::unzip(bytes).ok_or_else(wrong)?;
        workbook(&files)?.ok_or_else(wrong)?
    } else if bytes.starts_with(&[0xd0, 0xcf, 0x11, 0xe0]) {
        return Err(crate::failure!(
            "Este arquivo é do formato antigo do Excel (.xls) ou tem senha. Salve-o no Excel como .xlsx ou .csv."
        ));
    } else {
        let text = decode(bytes).ok_or_else(wrong)?;
        vec![Sheet {
            name: String::new(),
            rows: csv(&text)?,
        }]
    };
    Ok(sheets)
}

/// Junta uma linha, se não está vazia.
fn push(rows: &mut Vec<Vec<Value>>, mut row: Vec<Value>, cells: &mut usize) -> Result<(), Failure> {
    let used = row.iter().rposition(|v| !v.is_empty()).map_or(0, |i| i + 1);
    row.truncate(used.min(MAX_COLUMNS));
    *cells += row.len();
    if *cells > MAX_CELLS {
        return Err(crate::failure!("A tabela é grande demais."));
    }
    if !row.is_empty() {
        rows.push(row);
    }
    Ok(())
}

// --- CSV ------------------------------------------------------------------------------------

/// O texto, em UTF-8, em UTF-16 ou na codificação do Windows. `None` se não é texto.
fn decode(bytes: &[u8]) -> Option<String> {
    let wide = |rest: &[u8], unit: fn([u8; 2]) -> u16| {
        let units: Vec<u16> = (rest.as_chunks::<2>().0.iter()).map(|b| unit(*b)).collect();
        String::from_utf16_lossy(&units)
    };
    match bytes {
        [0xff, 0xfe, rest @ ..] => Some(wide(rest, u16::from_le_bytes)),
        [0xfe, 0xff, rest @ ..] => Some(wide(rest, u16::from_be_bytes)),
        _ => {
            let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(bytes);
            let start = &bytes[..bytes.len().min(4096)];
            if start.contains(&0) || start.starts_with(b"%PDF") {
                return None;
            }
            Some(match std::str::from_utf8(bytes) {
                Ok(text) => text.to_string(),
                Err(_) => crate::base::cp1252::decode_cp1252(bytes),
            })
        }
    }
}

/// Uma linha de cada vez, com as aspas à maneira do Excel: `"a ""b"" c"`.
struct Records<'a> {
    text: std::iter::Peekable<std::str::Chars<'a>>,
    delimiter: char,
}

impl Iterator for Records<'_> {
    type Item = Vec<String>;

    fn next(&mut self) -> Option<Vec<String>> {
        self.text.peek()?;
        let (mut record, mut field) = (Vec::new(), String::new());
        let mut quoted = false;
        while let Some(c) = self.text.next() {
            match c {
                '"' if quoted && self.text.peek() == Some(&'"') => {
                    self.text.next();
                    field.push('"');
                }
                '"' if quoted => quoted = false,
                // Só no princípio: `tubo 1/2" x 3` não abre aspas.
                '"' if field.trim().is_empty() => {
                    field.clear();
                    quoted = true;
                }
                _ if quoted => field.push(c),
                '\r' => {}
                '\n' => break,
                c if c == self.delimiter => record.push(std::mem::take(&mut field)),
                c => field.push(c),
            }
        }
        record.push(field);
        Some(record)
    }
}

fn records(text: &str, delimiter: char) -> Records<'_> {
    Records {
        text: text.chars().peekable(),
        delimiter,
    }
}

/// O separador que parte as primeiras linhas em mais colunas, sempre as mesmas.
fn delimiter(text: &str) -> char {
    let score = |d: char| {
        let mut lengths: HashMap<usize, usize> = HashMap::new();
        for record in records(text, d).take(100) {
            *lengths.entry(record.len()).or_default() += 1;
        }
        let scores = lengths.into_iter().map(|(len, lines)| (len - 1) * lines);
        scores.max().unwrap_or(0)
    };
    // Em caso de empate ganha o último, por isso o mais provável vai no fim.
    [',', '|', '\t', ';']
        .into_iter()
        .max_by_key(|d| score(*d))
        .unwrap_or(';')
}

fn csv(text: &str) -> Result<Vec<Vec<Value>>, Failure> {
    // O Excel pode dizer o separador na primeira linha: `sep=;`.
    let told = text.strip_prefix("sep=").and_then(|rest| {
        let mut rest = rest.chars();
        let d = rest.next()?;
        Some((d, rest.as_str().trim_start_matches(['\r', '\n'])))
    });
    let (delimiter, text) = told.unwrap_or_else(|| (delimiter(text), text));
    let (mut rows, mut cells) = (Vec::new(), 0);
    for record in records(text, delimiter) {
        let row = record.into_iter().map(Value::Text).collect();
        push(&mut rows, row, &mut cells)?;
    }
    Ok(rows)
}

// --- Excel ----------------------------------------------------------------------------------

type Files = [(String, Vec<u8>)];

fn file<'a>(files: &'a Files, path: &str) -> Option<&'a [u8]> {
    let mut all = files.iter();
    all.find(|(name, _)| name.eq_ignore_ascii_case(path))
        .map(|(_, bytes)| &bytes[..])
}

/// `xl/workbook.xml` e `worksheets/sheet1.xml` → `xl/worksheets/sheet1.xml`.
fn resolve(target: &str) -> String {
    match target.strip_prefix('/') {
        Some(full) => full.to_string(),
        None => format!("xl/{}", target.trim_start_matches("./")),
    }
}

/// As folhas à vista de um livro do Excel. `None` se não é um.
fn workbook(files: &Files) -> Result<Option<Vec<Sheet>>, Failure> {
    let text = |path: &str| std::str::from_utf8(file(files, path)?).ok();
    let (Some(book), Some(rels)) = (text("xl/workbook.xml"), text("xl/_rels/workbook.xml.rels"))
    else {
        return Ok(None);
    };
    let rels = roxmltree::Document::parse(rels)?;
    let targets: HashMap<&str, &str> = (rels.descendants())
        .filter_map(|n| Some((n.attribute("Id")?, n.attribute("Target")?)))
        .collect();
    let shared = rels.descendants().find(|n| {
        n.attribute("Type")
            .is_some_and(|t| t.ends_with("/sharedStrings"))
    });
    let shared = shared.and_then(|n| file(files, &resolve(n.attribute("Target")?)));
    let shared = shared.map_or(Ok(Vec::new()), strings)?;
    let book = roxmltree::Document::parse(book)?;
    let (mut sheets, mut cells) = (Vec::new(), 0);
    for node in book
        .descendants()
        .filter(|n| n.tag_name().name() == "sheet")
    {
        let hidden = node.attribute("state").is_some_and(|s| s != "visible");
        // `r:id`, com o prefixo que o programa lhe deu.
        let id = node.attributes().find(|a| a.name() == "id");
        let target = id.and_then(|a| targets.get(a.value()));
        let Some(xml) = target.and_then(|t| file(files, &resolve(t))) else {
            continue;
        };
        if !hidden {
            sheets.push(Sheet {
                name: node.attribute("name").unwrap_or_default().to_string(),
                rows: rows(xml, &shared, &mut cells)?,
            });
        }
    }
    Ok(Some(sheets))
}

fn broken<T>(_: T) -> Failure {
    crate::failure!("A tabela está danificada.")
}

fn attribute(tag: &BytesStart, name: &str) -> Option<String> {
    let found = tag.try_get_attribute(name).ok()??;
    let value = found.normalized_value(XmlVersion::Implicit1_0).ok()?;
    Some(value.into_owned())
}

/// Junta a `out` o texto de um evento, com `&amp;` e companhia já trocados.
fn add_text(out: &mut String, event: &Event) -> Result<(), Failure> {
    match event {
        Event::Text(t) => out.push_str(&t.decode().map_err(broken)?),
        Event::CData(t) => out.push_str(&t.decode().map_err(broken)?),
        Event::GeneralRef(r) => {
            if let Some(c) = r.resolve_char_ref().map_err(broken)? {
                out.push(c);
            } else {
                let name = r.decode().map_err(broken)?;
                let known = quick_xml::escape::resolve_predefined_entity(&name);
                out.push_str(known.unwrap_or_default());
            }
        }
        _ => {}
    }
    Ok(())
}

/// Os textos partilhados. Um texto com vários formatos vem aos bocados.
fn strings(xml: &[u8]) -> Result<Vec<String>, Failure> {
    let mut reader = Reader::from_reader(xml);
    let mut found = Vec::new();
    let mut text = String::new();
    // Dentro de `<t>`; e de `<rPh>`, que é a leitura em voz alta de um texto japonês.
    let (mut inside, mut spoken) = (false, false);
    loop {
        let event = reader.read_event().map_err(broken)?;
        match &event {
            Event::Eof => return Ok(found),
            Event::Start(tag) => match tag.local_name().as_ref() {
                b"si" => text.clear(),
                b"t" => inside = !spoken,
                b"rPh" => spoken = true,
                _ => {}
            },
            Event::Empty(tag) if tag.local_name().as_ref() == b"si" => found.push(String::new()),
            Event::End(tag) => match tag.local_name().as_ref() {
                b"si" => found.push(std::mem::take(&mut text)),
                b"t" => inside = false,
                b"rPh" => spoken = false,
                _ => {}
            },
            event if inside => add_text(&mut text, event)?,
            _ => {}
        }
        if found.len() > MAX_CELLS {
            return Err(crate::failure!("A tabela é grande demais."));
        }
    }
}

/// `C12` → 2.
fn column(reference: &str) -> Option<usize> {
    let letters = reference.bytes().take_while(u8::is_ascii_alphabetic);
    let number = letters.take(4).fold(0, |n, b| {
        n * 26 + usize::from(b.to_ascii_uppercase() - b'A') + 1
    });
    number.checked_sub(1)
}

/// As linhas de uma folha.
fn rows(xml: &[u8], shared: &[String], cells: &mut usize) -> Result<Vec<Vec<Value>>, Failure> {
    let mut reader = Reader::from_reader(xml);
    let mut rows = Vec::new();
    let mut row: Vec<Value> = Vec::new();
    let (mut at, mut kind, mut text) = (0, String::new(), String::new());
    let mut inside = false;
    loop {
        let event = reader.read_event().map_err(broken)?;
        match &event {
            Event::Eof => return Ok(rows),
            Event::Start(tag) => match tag.local_name().as_ref() {
                b"c" => {
                    at = (attribute(tag, "r").and_then(|r| column(&r))).unwrap_or(row.len());
                    kind = attribute(tag, "t").unwrap_or_default();
                    text.clear();
                }
                // O valor, ou um texto escrito na própria célula.
                b"v" | b"t" => inside = true,
                _ => {}
            },
            Event::End(tag) => match tag.local_name().as_ref() {
                b"v" | b"t" => inside = false,
                b"c" if at < MAX_COLUMNS && !text.is_empty() => {
                    if row.len() <= at {
                        row.resize(at + 1, Value::Text(String::new()));
                    }
                    row[at] = value(&kind, &text, shared);
                }
                b"row" => push(&mut rows, std::mem::take(&mut row), cells)?,
                _ => {}
            },
            // Uma célula só com formato conta para o lugar das seguintes.
            Event::Empty(tag) if tag.local_name().as_ref() == b"c" => {
                let at = attribute(tag, "r").and_then(|r| column(&r));
                if at.is_none() && row.len() < MAX_COLUMNS {
                    row.push(Value::Text(String::new()));
                }
            }
            event if inside => add_text(&mut text, event)?,
            _ => {}
        }
    }
}

fn value(kind: &str, text: &str, shared: &[String]) -> Value {
    match kind {
        "s" => {
            let index = text.trim().parse::<usize>().ok();
            Value::Text((index.and_then(|i| shared.get(i)).cloned()).unwrap_or_default())
        }
        // `#N/A` e parecidos.
        "e" => Value::Text(String::new()),
        "" | "n" => match text.trim().parse::<f64>() {
            Ok(n) if n.is_finite() => Value::Number(n),
            _ => Value::Text(text.to_string()),
        },
        _ => Value::Text(text.to_string()),
    }
}

#[cfg(test)]
mod tests;
