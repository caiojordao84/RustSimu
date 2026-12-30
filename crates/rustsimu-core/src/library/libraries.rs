//! Bibliotecas de símbolos do utilizador (NEMA, ABNT, JIS…): os mesmos aparelhos, com outro
//! desenho.
//!
//! Cada biblioteca é uma pasta com um [`FILE`] e um `.svg` por desenho. Um símbolo diz, em
//! [`Symbol::like`], que peça nossa é: na folha tem o desenho e os bornes dele e, na simulação, nas
//! listas e na verificação, é essa peça. Sem `like` é só um desenho com bornes.
//!
//! Um projeto leva dentro os símbolos que usa ([`crate::model::symbol::gather`], [`link`]), por isso abre igual num
//! computador sem a biblioteca, e não muda quando ela muda.

pub mod drawing;
pub mod editor;
mod known;
mod store;
mod swap;
mod symbol;
#[cfg(test)]
mod tests;
mod transfer;

use crate::base::disk::OnDisk as _;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use web_time::SystemTime;

use known::{lock, KNOWN};
use store::{already, file_names, read_library, write_library};

use crate::base::paths::LIBRARY_FILE as FILE;
use crate::model::symbol::{Symbol, SymbolCategory, SymbolDef, SymbolPin, Terminal};
use crate::text::failure::Failure;
use crate::text::i18n::AppLanguage;

pub use known::{define, known, link};
pub use swap::{apply, choices, outdated, redraw, refresh, restore, with_our_drawings};
pub use transfer::{Incoming, Merged};

/// Medidas de um desenho por módulo da folha (4 mm).
pub const MODULE: i32 = 48;
/// Os bornes ficam de meio em meio módulo, como os cabos.
pub const STEP: i32 = MODULE / 2;
/// Medidas de um desenho por unidade da folha.
const UNIT: i32 = 8;
/// O que uma peça da folha leva: os nomes de nove bornes.
const MOST_TERMINALS: usize = 9;

// --- As peças nossas de que um símbolo pode ser o desenho ----------------------------------------

/// A peça nossa com o código `code`, se um símbolo pode ser o desenho dela: as elétricas. As de ar
/// e óleo desenham-se conforme a posição e a pressão, o que um desenho parado não mostra.
pub fn base(code: &str) -> Option<&'static SymbolDef> {
    let tipo = code.strip_prefix('t')?.parse().ok()?;
    crate::symbols::find_symbol_ref(tipo).filter(|s| can_be_redrawn(s))
}

fn can_be_redrawn(s: &SymbolDef) -> bool {
    s.category != SymbolCategory::PneumaticActuators
        && crate::symbols::first_fluid_port(s.tipo).is_none()
        && !crate::symbols::symbols_retired::is_retired_tipo(s.tipo)
        // Só têm veio, e um desenho do utilizador não o leva.
        && !matches!(s.tipo, crate::symbols::TEST_BENCH | crate::symbols::SHAFT_LINK)
        && s.pins.len() <= MOST_TERMINALS
}

/// As peças nossas que se podem redesenhar, pela ordem do catálogo.
pub fn bases() -> impl Iterator<Item = &'static SymbolDef> {
    (crate::symbols::symbol_catalog().iter()).filter(|s| can_be_redrawn(s))
}

/// Os bornes de uma peça nossa, nas medidas de um desenho.
pub fn terminals_of(def: &SymbolDef) -> Vec<Terminal> {
    let terminal = |p: &SymbolPin| Terminal {
        name: p.default_label.to_string(),
        x: p.conn_pos.0 * UNIT,
        y: p.conn_pos.1 * UNIT,
    };
    def.pins.iter().map(terminal).collect()
}

/// Texto que serve de nome de ficheiro e de identificador: `Contacto NA` dá `contacto-na`.
pub fn slug(text: &str) -> String {
    let mut out = String::new();
    for c in text.trim().to_lowercase().chars() {
        let plain = match c {
            'á' | 'à' | 'â' | 'ã' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            c if c.is_ascii_alphanumeric() => c,
            _ => '-',
        };
        if plain != '-' || !(out.is_empty() || out.ends_with('-')) {
            out.push(plain);
        }
    }
    let out: String = out.chars().take(48).collect();
    match out.trim_end_matches('-') {
        "" => "simbolo".to_string(),
        // Nomes que o Windows guarda para ele.
        "con" | "prn" | "aux" | "nul" => format!("simbolo-{out}"),
        port if port.len() == 4
            && (port.starts_with("com") || port.starts_with("lpt"))
            && port.ends_with(|c: char| c.is_ascii_digit()) =>
        {
            format!("simbolo-{out}")
        }
        out => out.to_string(),
    }
}

// --- As bibliotecas do computador ----------------------------------------------------------------

/// Um símbolo que não se consegue usar, e porquê.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    pub name: String,
    pub reason: Failure,
}

/// Uma biblioteca lida da pasta dela.
#[derive(Debug, Clone, Default)]
pub struct Library {
    /// Nome da pasta: é a primeira parte da chave dos símbolos, e não muda com o nome.
    pub key: String,
    pub name: String,
    pub description: String,
    pub symbols: Vec<Symbol>,
    pub problems: Vec<Problem>,
    /// Os ficheiros dos dois desenhos de cada símbolo, com os nomes que o utilizador lhes deu.
    files: HashMap<String, [String; 2]>,
}

impl Library {
    pub fn title(&self) -> &str {
        match self.name.trim() {
            "" => &self.key,
            name => name,
        }
    }

    pub fn get(&self, id: &str) -> Option<&Symbol> {
        self.symbols.iter().find(|s| s.id == id)
    }

    /// A chave de um símbolo desta biblioteca nas peças da folha.
    pub fn id_of(&self, symbol: &Symbol) -> String {
        format!("{}/{}", self.key, symbol.id)
    }

    /// Um identificador livre, a partir de `wanted`.
    fn free_id(&self, wanted: &str) -> String {
        let wanted = slug(wanted);
        let free = |id: &String| self.get(id).is_none();
        std::iter::once(wanted.clone())
            .chain((2..).map(|n| format!("{wanted}-{n}")))
            .find(free)
            .unwrap_or(wanted)
    }
}

/// As bibliotecas do utilizador, na pasta `dir`.
#[derive(Debug, Default)]
pub struct Libraries {
    dir: Option<PathBuf>,
    pub list: Vec<Library>,
    /// Os ficheiros e quando mudaram, para voltar a ler quando alguém os edita.
    seen: Vec<(PathBuf, Option<SystemTime>)>,
}

impl Libraries {
    pub fn open(dir: PathBuf) -> Self {
        let mut out = Self {
            dir: Some(dir),
            ..Default::default()
        };
        out.read();
        out
    }

    pub fn dir(&self) -> Option<&Path> {
        self.dir.as_deref()
    }

    /// A pasta de uma biblioteca.
    pub fn folder(&self, key: &str) -> Option<PathBuf> {
        self.dir.as_ref().map(|d| d.join(key))
    }

    pub fn get(&self, key: &str) -> Option<&Library> {
        self.list.iter().find(|l| l.key == key)
    }

    /// Volta a ler se alguém mudou os ficheiros por fora. Diz se mudaram.
    pub fn reload(&mut self) -> bool {
        if self.files() == self.seen {
            return false;
        }
        self.read();
        true
    }

    /// Todos os ficheiros das bibliotecas e a hora de cada um.
    fn files(&self) -> Vec<(PathBuf, Option<SystemTime>)> {
        let inside = |dir: &Path| {
            let entries = crate::base::disk::read_dir(dir)
                .into_iter()
                .flatten()
                .flatten();
            entries.map(|e| e.path()).collect::<Vec<_>>()
        };
        let folders = self
            .dir
            .iter()
            .flat_map(|d| inside(d))
            .filter(|p| p.is_folder());
        let files = folders.flat_map(|folder| inside(&folder));
        let known = |p: &PathBuf| {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or_default();
            matches!(ext.to_ascii_lowercase().as_str(), "svg" | "toml")
        };
        let mut out: Vec<_> = (files.filter(known))
            .map(|p| {
                let time = crate::base::disk::metadata(&p)
                    .and_then(|m| m.modified())
                    .ok();
                (p, time)
            })
            .collect();
        out.sort();
        out
    }

    fn read(&mut self) {
        self.seen = self.files();
        let tables = self.seen.iter().filter(|(p, _)| p.ends_with(FILE));
        let tables: Vec<PathBuf> = tables.map(|(p, _)| p.clone()).collect();
        self.list.clear();
        for path in tables {
            let Some(folder) = path.parent() else {
                continue;
            };
            let key = folder.file_name().unwrap_or_default().to_string_lossy();
            let file = |name: &str| Ok(crate::base::disk::read_to_string(folder.join(name))?);
            let read = crate::base::disk::read_to_string(&path).map_err(Failure::from);
            let library = read.and_then(|text| read_library(&key, &text, file));
            // Uma biblioteca que não se lê aparece com o motivo, e os ficheiros ficam como estão.
            self.list.push(library.unwrap_or_else(|reason| Library {
                key: key.to_string(),
                problems: vec![Problem {
                    name: FILE.to_string(),
                    reason,
                }],
                ..Default::default()
            }));
        }
        self.list
            .sort_by_key(|l| (l.title().to_lowercase(), l.key.clone()));
        self.announce();
    }

    /// Os símbolos das bibliotecas passam a ser a versão atual de cada um.
    fn announce(&self) {
        for library in &self.list {
            for symbol in &library.symbols {
                let id = library.id_of(symbol);
                if let Ok(definition) = define(&id, symbol) {
                    lock(&KNOWN).insert(id, definition);
                }
            }
        }
    }

    /// Escreve uma biblioteca na pasta dela. Só mexe nos ficheiros que mudaram.
    fn store(&mut self, library: Library) -> Result<(), Failure> {
        let Some(folder) = self.folder(&library.key) else {
            return Err(crate::failure!("Não há pasta para guardar as bibliotecas."));
        };
        crate::base::disk::create_dir_all(&folder)?;
        // Os desenhos primeiro: o ficheiro da lista nunca aponta para um que não existe.
        for (name, bytes) in write_library(&library).into_iter().rev() {
            let path = folder.join(name);
            if !already(&path, &bytes) {
                crate::base::paths::atomic_write(&path, bytes)?;
            }
        }
        self.read();
        Ok(())
    }

    /// Uma biblioteca nova e vazia. Devolve a chave.
    pub fn create(&mut self, name: &str) -> Result<String, Failure> {
        let name = name.trim();
        let wanted: String = (name.chars())
            .map(|c| if c.is_alphanumeric() { c } else { '-' })
            .take(40)
            .collect();
        let wanted = wanted.trim_matches('-').to_string();
        let wanted = if wanted.is_empty() {
            "Biblioteca".into()
        } else {
            wanted
        };
        // Maiúsculas e minúsculas são a mesma pasta no Windows e no macOS.
        let taken = |key: &str| {
            self.list.iter().any(|l| l.key.eq_ignore_ascii_case(key))
                || self.folder(key).is_some_and(|f| f.on_disk())
        };
        let key = std::iter::once(wanted.clone())
            .chain((2..).map(|n| format!("{wanted}-{n}")))
            .find(|k| !taken(k))
            .unwrap_or(wanted);
        self.store(Library {
            key: key.clone(),
            name: name.to_string(),
            ..Default::default()
        })?;
        Ok(key)
    }

    /// Uma biblioteca nova com uma cópia de cada peça nossa que aceita outro desenho.
    pub fn copy_ours(&mut self, name: &str, lang: AppLanguage) -> Result<String, Failure> {
        let key = self.create(name)?;
        self.change(&key, |library| {
            for mut symbol in bases().filter_map(|def| Symbol::from_ours(def, lang)) {
                symbol.id = library.free_id(&symbol.id);
                library.symbols.push(symbol);
            }
        })?;
        Ok(key)
    }

    /// Muda o nome e a descrição; a chave fica, para os projetos continuarem ligados.
    pub fn rename(&mut self, key: &str, name: &str, description: &str) -> Result<(), Failure> {
        self.change(key, |library| {
            library.name = name.trim().to_string();
            library.description = description.trim().to_string();
        })
    }

    /// Junta um símbolo, ou muda o que tem o identificador `old`. Devolve o identificador.
    pub fn put(&mut self, key: &str, old: Option<&str>, symbol: Symbol) -> Result<String, Failure> {
        let Some(library) = self.get(key) else {
            return Err(crate::failure!("A biblioteca já não existe."));
        };
        let place = old.and_then(|id| library.symbols.iter().position(|s| s.id == id));
        let id = match (place, old) {
            // Quem já está nos projetos conserva o identificador, mesmo com outro nome.
            (Some(_), Some(old)) => old.to_string(),
            _ if symbol.id.is_empty() => library.free_id(&symbol.name),
            _ => library.free_id(&symbol.id),
        };
        let symbol = Symbol {
            id: id.clone(),
            ..symbol
        };
        define(&library.id_of(&symbol), &symbol)?;
        self.change(key, |library| match place {
            Some(i) => library.symbols[i] = symbol,
            None => library.symbols.push(symbol),
        })?;
        Ok(id)
    }

    /// Tira um símbolo da biblioteca. Os projetos que o usam levam a cópia deles.
    pub fn remove_symbol(&mut self, key: &str, id: &str) -> Result<(), Failure> {
        let library = self.get(key);
        let Some(names) = library.and_then(|l| Some(file_names(l, l.get(id)?))) else {
            return Ok(());
        };
        self.change(key, |library| library.symbols.retain(|s| s.id != id))?;
        let folder = self.folder(key).unwrap_or_default();
        for name in names.iter().filter(|n| !n.is_empty()) {
            let _ = crate::base::disk::remove_file(folder.join(name));
        }
        self.seen = self.files();
        Ok(())
    }

    /// Apaga uma biblioteca: a lista e os desenhos dela. O que mais houver na pasta fica.
    pub fn remove(&mut self, key: &str) -> Result<(), Failure> {
        let (Some(library), Some(folder)) = (self.get(key).cloned(), self.folder(key)) else {
            return Ok(());
        };
        crate::base::disk::remove_file(folder.join(FILE))?;
        for name in (library.symbols.iter()).flat_map(|s| file_names(&library, s)) {
            if !name.is_empty() {
                let _ = crate::base::disk::remove_file(folder.join(name));
            }
        }
        // Só sai se ficou vazia.
        let _ = crate::base::disk::remove_dir(&folder);
        self.read();
        Ok(())
    }

    /// Muda uma biblioteca e escreve-a. Uma com símbolos que não se leem não se reescreve, que os
    /// perdia.
    fn change(&mut self, key: &str, with: impl FnOnce(&mut Library)) -> Result<(), Failure> {
        let Some(mut library) = self.get(key).cloned() else {
            return Err(crate::failure!("A biblioteca já não existe."));
        };
        if let Some(problem) = library.problems.first() {
            return Err(crate::failure!(
                "Corrija primeiro o símbolo '{}', que não se consegue ler, ou tire-o de {}.",
                problem.name,
                FILE
            ));
        }
        with(&mut library);
        self.store(library)
    }

    /// Os símbolos que respondem à procura, com a biblioteca de cada um.
    pub fn search<'a>(
        &'a self,
        query: &'a str,
    ) -> impl Iterator<Item = (&'a Library, &'a Symbol)> + 'a {
        let all = self.list.iter();
        let all = all.flat_map(|l| l.symbols.iter().map(move |s| (l, s)));
        all.filter(move |(l, s)| matches_symbol(l, s, query))
    }
}

/// `query` em minúsculas: no nome, no grupo ou na biblioteca, ou no nome da peça nossa que é.
pub fn matches_symbol(library: &Library, symbol: &Symbol, query: &str) -> bool {
    let has = |text: &str| text.to_lowercase().contains(query);
    query.is_empty()
        || has(symbol.title())
        || has(&symbol.group)
        || has(library.title())
        || base(&symbol.like).is_some_and(|b| crate::library::matches_symbol(b, query))
}
