//! O que o utilizador guarda para usar noutros projetos (modelos de legenda, blocos prontos): um
//! ficheiro por cada um, numa pasta do programa.

use crate::base::disk::OnDisk as _;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::text::failure::Failure;

/// O que se guarda numa [`Shelf`].
pub trait Kept: Sized + PartialEq {
    /// O nome do ficheiro, quando o nome da coisa não dá nenhum.
    const STEM: &'static str;

    fn name(&self) -> &str;
    fn set_name(&mut self, name: String);
    fn read(path: &Path) -> Result<Self, Failure>;
    fn write(&self, path: &Path) -> Result<(), Failure>;
}

#[derive(Debug)]
pub struct Shelf<T> {
    dir: Option<PathBuf>,
    /// Por ordem de nome, com o ficheiro de cada um.
    entries: Vec<(PathBuf, Arc<T>)>,
}

impl<T> Default for Shelf<T> {
    fn default() -> Self {
        Self {
            dir: None,
            entries: Vec::new(),
        }
    }
}

/// Um nome como nome de ficheiro.
fn file_stem(name: &str, otherwise: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| match c {
            '/' | '\\' | ':' | '*' | '?' | '"' | '<' | '>' | '|' => '-',
            c if c.is_control() => '-',
            c => c,
        })
        .take(80)
        .collect();
    match clean.trim_matches(['.', ' ']) {
        "" => otherwise.to_string(),
        clean => clean.to_string(),
    }
}

impl<T: Kept> Shelf<T> {
    /// Lê o que há em `dir`. Um ficheiro que não se consegue ler fica onde está e não aparece.
    pub fn open(dir: PathBuf) -> Self {
        let mut shelf = Self {
            dir: Some(dir),
            entries: Vec::new(),
        };
        shelf.reload();
        shelf
    }

    pub fn reload(&mut self) {
        let Some(files) = self
            .dir
            .as_ref()
            .and_then(|d| crate::base::disk::read_dir(d).ok())
        else {
            // Sem pasta (nos testes) fica o que se guardou na memória.
            if self.dir.is_some() {
                self.entries.clear();
            }
            return;
        };
        self.entries = files
            .flatten()
            .map(|f| f.path())
            .filter(|p| p.extension().is_some_and(|e| e == "toml"))
            .filter_map(|p| Some((p.clone(), Arc::new(T::read(&p).ok()?))))
            .collect();
        self.sort();
    }

    fn sort(&mut self) {
        self.entries
            .sort_by(|a, b| crate::base::order::natural_cmp(a.1.name(), b.1.name()));
    }

    pub fn iter(&self) -> impl Iterator<Item = &Arc<T>> {
        self.entries.iter().map(|(_, t)| t)
    }

    pub fn get(&self, name: &str) -> Option<&Arc<T>> {
        self.iter().find(|t| t.name() == name)
    }

    /// Um nome que ainda ninguém tem, a partir de `name`.
    pub fn free_name(&self, name: &str) -> String {
        let name = name.trim();
        if self.get(name).is_none() {
            return name.to_string();
        }
        (2..)
            .map(|n| format!("{name} ({n})"))
            .find(|n| self.get(n).is_none())
            .unwrap_or_default()
    }

    /// Guarda `thing`, no lugar do que tiver o nome `replacing` ou o dele.
    pub fn save(&mut self, thing: T, replacing: &str) -> Result<Arc<T>, Failure> {
        let thing = Arc::new(thing);
        let known = |name: &str| self.entries.iter().position(|(_, t)| t.name() == name);
        let at = known(thing.name()).or_else(|| known(replacing));
        let path = match (&self.dir, at) {
            (_, Some(i)) => self.entries[i].0.clone(),
            (Some(dir), None) => {
                crate::base::disk::create_dir_all(dir)?;
                let stem = file_stem(thing.name(), T::STEM);
                let named = |n: usize| match n {
                    1 => dir.join(format!("{stem}.toml")),
                    n => dir.join(format!("{stem} {n}.toml")),
                };
                (1..).map(named).find(|p| !p.on_disk()).unwrap_or_default()
            }
            (None, None) => PathBuf::new(),
        };
        if self.dir.is_some() {
            thing.write(&path)?;
        }
        match at {
            Some(i) => self.entries[i].1 = thing.clone(),
            None => self.entries.push((path, thing.clone())),
        }
        self.sort();
        Ok(thing)
    }

    /// Apaga-o do computador; os projetos que o usam ficam com o deles.
    pub fn delete(&mut self, name: &str) -> Result<(), Failure> {
        let Some(i) = self.entries.iter().position(|(_, t)| t.name() == name) else {
            return Ok(());
        };
        if self.dir.is_some() {
            crate::base::disk::remove_file(&self.entries[i].0)?;
        }
        self.entries.remove(i);
        Ok(())
    }

    /// Junta o que está num ficheiro, com um nome livre.
    pub fn import(&mut self, path: &Path) -> Result<Arc<T>, Failure> {
        let mut thing = T::read(path)?;
        if thing.name().trim().is_empty() {
            let stem = path.file_stem().map(|s| s.to_string_lossy().into_owned());
            thing.set_name(stem.unwrap_or_default());
        }
        if let Some(same) = self.get(thing.name()).filter(|t| ***t == thing) {
            // Já cá está, igual.
            return Ok(same.clone());
        }
        thing.set_name(self.free_name(thing.name()));
        self.save(thing, "")
    }
}
