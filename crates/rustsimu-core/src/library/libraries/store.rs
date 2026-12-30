//! Uma biblioteca no disco: a pasta, o `biblioteca.toml` e os desenhos.

use std::path::{Component, Path};

use serde::Deserialize;

use super::known::define;
use super::{drawing, slug, Library, Problem};
use crate::base::paths::LIBRARY_FILE as FILE;
use crate::model::symbol::{Symbol, VERSION};
use crate::text::failure::Failure;

/// O que está escrito no [`FILE`].
#[derive(Debug, Default, Deserialize)]
#[serde(default)]
struct Stored {
    pub(super) name: String,
    pub(super) description: String,
    pub(super) symbols: Vec<Symbol>,
}

/// O nome de um ficheiro dentro da pasta, nunca um caminho para fora dela.
pub(super) fn is_plain(name: &str) -> bool {
    let mut parts = Path::new(name).components();
    matches!(parts.next(), Some(Component::Normal(_)))
        && parts.next().is_none()
        && !name.contains(['/', '\\', ':'])
}

/// Lê o [`FILE`] de uma biblioteca, com `file` a dar cada desenho.
pub(super) fn read_library(
    key: &str,
    text: &str,
    file: impl Fn(&str) -> Result<String, Failure>,
) -> Result<Library, Failure> {
    let stored: Stored = toml::from_str(text).map_err(|e| Failure::toml(&e, text))?;
    let mut out = Library {
        key: key.to_string(),
        name: stored.name,
        description: stored.description,
        ..Default::default()
    };
    for mut symbol in stored.symbols {
        let stem = symbol.drawing.trim_end_matches(".svg").to_string();
        if symbol.id.trim().is_empty() || symbol.id.contains(['/', VERSION]) {
            symbol.id = slug(if stem.is_empty() { &symbol.name } else { &stem });
        }
        let names = [symbol.drawing.clone(), symbol.active.trim().to_string()];
        let open = |name: &mut String| -> Result<(), Failure> {
            if !is_plain(name) {
                return Err(crate::failure!("Falta o arquivo do desenho."));
            }
            let text =
                file(name).map_err(|e| crate::failure!("Não abriu o arquivo {}: {}", name; e))?;
            *name = drawing::read(&text)?.write();
            Ok(())
        };
        let mut read = open(&mut symbol.drawing);
        if read.is_ok() && !symbol.active.trim().is_empty() {
            read = open(&mut symbol.active);
        }
        let repeated = out.get(&symbol.id).is_some();
        let checked = read.and_then(|()| match repeated {
            true => Err(crate::failure!("Há outro símbolo com o mesmo id.")),
            false => define(&out.id_of(&symbol), &symbol).map(|_| ()),
        });
        match checked {
            Ok(()) => {
                out.files.insert(symbol.id.clone(), names);
                out.symbols.push(symbol);
            }
            Err(reason) => out.problems.push(Problem {
                name: symbol.title().to_string(),
                reason,
            }),
        }
    }
    Ok(out)
}

/// O nome dos ficheiros dos dois desenhos de um símbolo: os que já tem ou, num novo, o `id`.
pub(super) fn file_names(library: &Library, symbol: &Symbol) -> [String; 2] {
    let [idle, active] = library.files.get(&symbol.id).cloned().unwrap_or_default();
    let or = |name: String, new: String| if name.is_empty() { new } else { name };
    let active = match symbol.active.is_empty() {
        true => String::new(),
        false => or(active, format!("{}-1.svg", symbol.id)),
    };
    [or(idle, format!("{}.svg", symbol.id)), active]
}

/// O [`FILE`] e os desenhos de uma biblioteca, com os nomes.
pub(super) fn write_library(library: &Library) -> Vec<(String, Vec<u8>)> {
    let mut files = Vec::new();
    let mut symbols = Vec::new();
    for symbol in &library.symbols {
        let [drawing, active] = file_names(library, symbol);
        files.push((drawing.clone(), symbol.drawing.clone().into_bytes()));
        if !active.is_empty() {
            files.push((active.clone(), symbol.active.clone().into_bytes()));
        }
        symbols.push(Symbol {
            drawing,
            active,
            ..symbol.clone()
        });
    }
    let text = list_text(&library.name, &library.description, &symbols);
    files.insert(0, (FILE.to_string(), text.into_bytes()));
    files
}

/// O texto do [`FILE`], feito para se ler e mudar num editor: um borne por linha.
fn list_text(name: &str, description: &str, symbols: &[Symbol]) -> String {
    let quoted = |text: &str| toml::Value::String(text.to_string()).to_string();
    let mut out = String::from("version = 1\n");
    let mut put = |field: &str, value: &str, always: bool| {
        if always || !value.trim().is_empty() {
            out.push_str(&format!("{field} = {}\n", quoted(value)));
        }
    };
    put("name", name, true);
    put("description", description, false);
    for s in symbols {
        out.push_str("\n[[symbols]]\n");
        let mut put = |field: &str, value: &str| {
            if !value.trim().is_empty() {
                out.push_str(&format!("{field} = {}\n", quoted(value)));
            }
        };
        put("id", &s.id);
        put("name", &s.name);
        put("group", &s.group);
        put("like", &s.like);
        put("tag", &s.tag);
        put("drawing", &s.drawing);
        put("active", &s.active);
        if !s.terminals.is_empty() {
            out.push_str("terminals = [\n");
            for t in &s.terminals {
                let (name, x, y) = (quoted(&t.name), t.x, t.y);
                out.push_str(&format!("    {{ name = {name}, x = {x}, y = {y} }},\n"));
            }
            out.push_str("]\n");
        }
    }
    out
}

/// O ficheiro já diz o mesmo. Um desenho de outro programa conserva as camadas e os estilos dele.
pub(super) fn already(path: &Path, bytes: &[u8]) -> bool {
    let Ok(old) = crate::base::disk::read(path) else {
        return false;
    };
    let same_drawing = || {
        let old = drawing::read(std::str::from_utf8(&old).ok()?).ok()?;
        Some(old.write().as_bytes() == bytes)
    };
    old == bytes || same_drawing() == Some(true)
}
