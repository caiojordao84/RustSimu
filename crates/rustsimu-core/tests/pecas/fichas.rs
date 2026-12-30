//! Lê a matriz, a paleta e as fichas de `Docs/Component-Library-RustSimu`.

use std::collections::HashMap;
use std::path::PathBuf;

/// Uma linha de um `.csv`, pelo nome da coluna.
pub type Row = HashMap<String, String>;

fn read(name: &str) -> String {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let path = root
        .join("../../Docs/Component-Library-RustSimu")
        .join(name);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

/// Os campos de uma linha separada por `;`, com ou sem aspas.
fn fields(line: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut quoted = false;
    for c in line.chars() {
        match c {
            '"' => quoted = !quoted,
            ';' if !quoted => out.push(String::new()),
            c => out.last_mut().unwrap().push(c),
        }
    }
    out
}

pub fn table(name: &str) -> Vec<Row> {
    let text = read(name);
    let mut lines = text.trim_start_matches('\u{feff}').lines();
    let head = fields(lines.next().expect(name));
    lines
        .map(|line| {
            let row = fields(line);
            assert_eq!(row.len(), head.len(), "{name}: {line}");
            head.iter().cloned().zip(row).collect()
        })
        .collect()
}

/// Um ajuste, como a ficha o descreve.
#[derive(Debug, Clone, PartialEq)]
pub struct SheetParam {
    pub name: String,
    pub range: String,
    pub start: String,
}

/// O que uma ficha manda ajustar e pôr a falhar.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sheet {
    pub params: Vec<SheetParam>,
    pub faults: Vec<String>,
    pub fault_params: Vec<SheetParam>,
}

/// Todas as fichas da coleção de referência, pelo número.
pub fn sheets() -> HashMap<String, Sheet> {
    sheets_in("Fichas.md", "FS")
}

/// As das nossas peças que a coleção não tem: `RS` e o tipo.
pub fn own_sheets() -> HashMap<String, Sheet> {
    sheets_in("Fichas-Proprias.md", "RS")
}

fn sheets_in(file: &str, letters: &str) -> HashMap<String, Sheet> {
    let text = read(file);
    let mark = format!("<a id=\"{letters}");
    let mut parts = text.split(&mark);
    parts.next();
    parts
        .map(|part| {
            let number = part.split('"').next().unwrap();
            (format!("{letters}{number}"), sheet(part))
        })
        .collect()
}

fn sheet(text: &str) -> Sheet {
    let mut out = Sheet::default();
    let mut section = "";
    for line in text.lines() {
        if line.starts_with("**") || line.starts_with("<a id") || line.starts_with("##") {
            section = line;
        }
        if let Some(fault) = line.strip_prefix("- ") {
            if section.starts_with("**Falhas para ensaiar") {
                out.faults.push(fault.trim().to_string());
            }
        }
        let cells: Vec<&str> = line.trim_matches('|').split('|').map(str::trim).collect();
        let [name, range, start] = cells[..] else {
            continue;
        };
        if !line.starts_with('|') || name == "Parâmetro" || name.starts_with("---") {
            continue;
        }
        let param = SheetParam {
            name: name.into(),
            range: range.into(),
            start: start.into(),
        };
        if section.starts_with("**Ajustes de falha") {
            out.fault_params.push(param);
        } else if section.starts_with("**Ajustes de operação") {
            out.params.push(param);
        }
    }
    out
}

#[test]
fn as_fichas_leem_se_por_inteiro() {
    let sheets = sheets();
    let count = |get: fn(&Sheet) -> usize| sheets.values().map(get).sum::<usize>();
    let rows = table("Matriz.csv");
    let total = |column: &str| -> usize {
        rows.iter()
            .map(|r| r[column].parse::<usize>().unwrap())
            .sum()
    };
    assert_eq!(count(|s| s.params.len()), total("Ajustes"));
    assert_eq!(count(|s| s.faults.len()), total("Falhas"));
    assert_eq!(
        count(|s| s.fault_params.len()),
        total("Parâmetros de falha")
    );
}
