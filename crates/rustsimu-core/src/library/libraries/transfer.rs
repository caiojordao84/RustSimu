//! Levar uma biblioteca para outro computador ou aparelho: um `.zip` com a pasta dela.

use super::*;
use crate::library::libraries::store::is_plain;

/// Uma biblioteca lida de um `.zip`, ainda por guardar.
#[derive(Debug)]
pub struct Incoming {
    pub library: Library,
}

/// O que aconteceu, ou vai acontecer, ao juntá-la a uma que cá está.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Merged {
    pub added: usize,
    /// Já cá estavam e passaram a ser os do ficheiro.
    pub updated: usize,
    /// Já cá estavam com outro desenho.
    pub different: usize,
}

impl Incoming {
    /// Lê um ficheiro feito por [`Libraries::export`], ou a pasta de uma biblioteca que alguém
    /// comprimiu.
    pub fn read(bytes: &[u8]) -> Result<Self, Failure> {
        let wrong = || crate::failure!("Este arquivo não é uma biblioteca de símbolos.");
        let files = crate::base::archive::unzip(bytes).ok_or_else(wrong)?;
        let is_list = |name: &str| name == FILE || name.ends_with(&format!("/{FILE}"));
        let (path, text) = files.iter().find(|(n, _)| is_list(n)).ok_or_else(wrong)?;
        let folder = path.strip_suffix(FILE).unwrap_or_default();
        let text = std::str::from_utf8(text).map_err(|_| wrong())?;
        let file = |name: &str| {
            let path = format!("{folder}{name}");
            let found = files.iter().find(|(n, _)| *n == path);
            found
                .and_then(|(_, bytes)| String::from_utf8(bytes.clone()).ok())
                .ok_or_else(|| crate::failure!("arquivo ou pasta não encontrado"))
        };
        let key = folder.trim_end_matches('/').rsplit('/').next();
        let key = key.filter(|k| !k.is_empty() && is_plain(k));
        let mut library = read_library(key.unwrap_or("Biblioteca"), text, file)?;
        if library.name.trim().is_empty() {
            library.name = library.key.clone();
        }
        if library.symbols.is_empty() && library.problems.is_empty() {
            return Err(crate::failure!("A biblioteca não tem símbolos."));
        }
        Ok(Self { library })
    }
}

impl Libraries {
    /// Uma biblioteca num `.zip`, dentro de uma pasta com a chave dela.
    pub fn export(&self, key: &str) -> Result<Vec<u8>, Failure> {
        let Some(library) = self.get(key) else {
            return Err(crate::failure!("A biblioteca já não existe."));
        };
        let files = write_library(library).into_iter();
        let files: Vec<_> = files.map(|(n, b)| (format!("{key}/{n}"), b)).collect();
        Ok(crate::base::archive::zip(&files)?)
    }

    /// A biblioteca daqui que é a mesma que `incoming`: a que tem a chave dela.
    pub fn twin(&self, incoming: &Incoming) -> Option<&Library> {
        let key = &incoming.library.key;
        (self.list.iter()).find(|l| l.key.eq_ignore_ascii_case(key))
    }

    /// O que muda ao juntar `incoming`, sem mudar nada.
    pub fn compare(&self, incoming: &Incoming) -> Merged {
        let mut out = Merged::default();
        let twin = self.twin(incoming);
        for symbol in &incoming.library.symbols {
            match twin.and_then(|l| l.get(&symbol.id)) {
                None => out.added += 1,
                Some(mine) if mine != symbol => out.different += 1,
                Some(_) => {}
            }
        }
        out
    }

    /// Junta uma biblioteca: a que já cá está recebe os símbolos que faltam e, com `replace`, os
    /// que são diferentes. Devolve a chave e o que mudou.
    pub fn import(
        &mut self,
        incoming: &Incoming,
        replace: bool,
    ) -> Result<(String, Merged), Failure> {
        let mut out = self.compare(incoming);
        let theirs = &incoming.library;
        let Some(key) = self.twin(incoming).map(|l| l.key.clone()) else {
            let library = Library {
                problems: Vec::new(),
                ..theirs.clone()
            };
            self.store(library)?;
            return Ok((theirs.key.clone(), out));
        };
        if replace {
            (out.updated, out.different) = (out.different, 0);
        }
        self.change(&key, |mine| {
            for symbol in &theirs.symbols {
                match mine.symbols.iter_mut().find(|s| s.id == symbol.id) {
                    Some(mine) if replace => *mine = symbol.clone(),
                    Some(_) => {}
                    None => mine.symbols.push(symbol.clone()),
                }
            }
        })?;
        Ok((key, out))
    }
}
