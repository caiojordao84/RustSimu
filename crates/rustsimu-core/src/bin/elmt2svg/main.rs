//! Converte elementos do QElectroTech (`.elmt`) em símbolos de uma biblioteca do programa: um
//! `.svg` por elemento e uma entrada no `biblioteca.toml` da pasta. O que já lá está não muda.
//!
//! ```text
//! cargo run -p rustsimu-core --bin elmt2svg -- <pasta com .elmt> [pasta da biblioteca]
//! ```
//!
//! Sem a segunda pasta, junta-os aos de `simbolos/QET`. As pastas de origem passam a ser a
//! `category` de cada símbolo: a primeira diz o domínio (`electric`, `pneumatic`, `hydraulic`).

mod bornes;
mod element;
mod figures;
mod kind;

use std::collections::HashSet;
use std::fs;
use std::path::{Path, PathBuf};

use element::{convert, sanitize_filename, Converted};
use rustsimu_core::base::paths::SYMBOLS;
use rustsimu_core::library::libraries;
use rustsimu_core::symbols::canonical::QET;

type Failure = Box<dyn std::error::Error>;

/// A biblioteca a que se juntam os símbolos, e o que nela já está ocupado.
struct Target {
    dir: PathBuf,
    text: String,
    next_id: u32,
    /// `category/slug` dos símbolos que já tem.
    known: HashSet<String>,
    files: HashSet<String>,
}

impl Target {
    fn open(dir: &Path) -> Result<Self, Failure> {
        fs::create_dir_all(dir)?;
        let field = |symbol: &toml::Value, name: &str| {
            let value = symbol.get(name).and_then(toml::Value::as_str);
            value.unwrap_or_default().to_string()
        };
        let read = |dir: &Path| -> Result<(String, Vec<toml::Value>), Failure> {
            let path = dir.join(rustsimu_core::base::paths::LIBRARY_FILE);
            if !path.exists() {
                return Ok(Default::default());
            }
            let text = fs::read_to_string(path)?;
            let table: toml::Table = text.parse()?;
            let symbols = table.get("symbols").and_then(toml::Value::as_array);
            Ok((text.clone(), symbols.cloned().unwrap_or_default()))
        };
        let (text, symbols) = read(dir)?;
        // Um id é de um só símbolo nas bibliotecas todas da mesma pasta.
        let mut next_id = 1;
        for library in fs::read_dir(dir.join(".."))?.flatten() {
            for symbol in read(&library.path())?.1 {
                let id = u32::from_str_radix(&field(&symbol, "id"), 16).unwrap_or(0);
                next_id = next_id.max(id + 1);
            }
        }
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        let head = format!("version = 1\nname = {}\n", quoted(&name));
        let files = fs::read_dir(dir)?.flatten();
        Ok(Self {
            dir: dir.to_path_buf(),
            next_id,
            known: symbols
                .iter()
                .map(|s| format!("{}/{}", field(s, "category"), field(s, "slug")))
                .collect(),
            files: files
                .map(|f| f.file_name().to_string_lossy().to_lowercase())
                .collect(),
            text: if text.is_empty() { head } else { text },
        })
    }

    /// Junta um símbolo; `false` se a biblioteca já o tem.
    fn add(&mut self, symbol: Converted, category: &str) -> Result<bool, Failure> {
        if !self.known.insert(format!("{category}/{}", symbol.slug)) {
            return Ok(false);
        }
        let stem = libraries::slug(&symbol.slug);
        let names = std::iter::once(format!("{stem}.svg"))
            .chain((2..).map(|n| format!("{stem}-{n:02}.svg")));
        let file = { names }
            .find(|name| !self.files.contains(name))
            .unwrap_or_default();
        fs::write(self.dir.join(&file), &symbol.svg)?;
        self.files.insert(file.clone());
        let group = category.rsplit('/').next().unwrap_or(category);
        let group = group.trim_start_matches(|c: char| c.is_ascii_digit() || c == '_');
        let id = format!("{:05X}", self.next_id);
        self.next_id += 1;
        self.text += "\n[[symbols]]\n";
        for (field, value) in [
            ("id", id.as_str()),
            ("name", symbol.name_pt.as_deref().unwrap_or(&symbol.name_en)),
            ("name_en", &symbol.name_en),
            ("group", &group.replace('_', " ")),
            ("category", category),
            ("kind", symbol.kind.as_str()),
            ("slug", &symbol.slug),
            ("drawing", &file),
        ] {
            self.text += &format!("{field} = {}\n", quoted(value));
        }
        if !symbol.terminals.is_empty() {
            self.text += "terminals = [\n";
            for t in &symbol.terminals {
                // As mesmas casas decimais que no desenho.
                let round = |v: f64| (v * 100.0).round() / 100.0 + 0.0;
                self.text += &format!(
                    "    {{ name = {}, x = {}, y = {} }},\n",
                    quoted(&t.name),
                    round(t.x),
                    round(t.y)
                );
            }
            self.text += "]\n";
        }
        Ok(true)
    }

    fn save(&self) -> std::io::Result<()> {
        fs::write(
            self.dir.join(rustsimu_core::base::paths::LIBRARY_FILE),
            &self.text,
        )
    }
}

fn quoted(text: &str) -> String {
    toml::Value::String(text.to_string()).to_string()
}

/// Converte os `.elmt` de `dir` e das pastas dentro dela. Dá quantos juntou.
fn convert_folder(dir: &Path, category: &str, target: &mut Target) -> Result<usize, Failure> {
    let mut paths: Vec<_> = fs::read_dir(dir)?.flatten().map(|e| e.path()).collect();
    paths.sort();
    let mut added = 0;
    for path in paths {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        if path.is_dir() {
            let sub = match category {
                // `10_electric`: o domínio, sem o número.
                "" => name.trim_start_matches(|c: char| c.is_ascii_digit() || c == '_'),
                _ => &format!("{category}/{}", sanitize_filename(&name)),
            };
            added += convert_folder(&path, sub, target)?;
        } else if path.extension().is_some_and(|e| e == "elmt") {
            match convert(&path, category) {
                Ok(symbol) => added += usize::from(target.add(symbol, category)?),
                Err(e) => eprintln!("{}: {e}", path.display()),
            }
        }
    }
    Ok(added)
}

fn main() -> Result<(), Failure> {
    let mut args = std::env::args().skip(1);
    let Some(source) = args.next() else {
        return Err("uso: elmt2svg <pasta com .elmt> [pasta da biblioteca]".into());
    };
    let ours = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../..")).join(SYMBOLS);
    let library = args.next().map_or(ours.join(QET), PathBuf::from);
    let mut target = Target::open(&library)?;
    let added = convert_folder(Path::new(&source), "", &mut target)?;
    target.save()?;
    println!("{added} símbolos novos em {}", library.display());
    Ok(())
}

#[cfg(test)]
mod tests;
