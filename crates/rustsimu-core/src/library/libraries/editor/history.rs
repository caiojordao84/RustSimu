//! Desfazer, refazer e recuperar o que ficou por guardar.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};

use super::{text_of, Content, Doing, Pick, SymbolEditor};
use crate::library::libraries::Symbol;
use crate::text::failure::Failure;

/// Quantos passos se podem desfazer.
const MOST_UNDO: usize = 200;

/// O que o desfazer repõe.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Past {
    pub(super) content: Content,
    pub(super) active: bool,
    pub(super) chosen: BTreeSet<Pick>,
}

/// Um símbolo por salvar, para o recuperar se o programa se fechar com o editor aberto.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Unsaved {
    /// A biblioteca e o símbolo dela que se estava a mudar; vazios num símbolo novo.
    pub library: String,
    pub id: String,
    pub symbol: Symbol,
}

impl Unsaved {
    pub fn read(text: &str) -> Option<Self> {
        toml::from_str(text).ok()
    }

    pub fn write(&self) -> String {
        toml::to_string(self).unwrap_or_default()
    }
}

impl SymbolEditor {
    /// Volta a abrir um símbolo que tinha ficado por salvar.
    pub fn recover(symbol: Symbol) -> Result<Self, Failure> {
        let mut out = Self::open(symbol)?;
        out.saved = Default::default();
        Ok(out)
    }

    /// O símbolo tal como está, mesmo por acabar.
    pub fn draft(&self) -> Symbol {
        let content = self.settled();
        let active = content.active.map(|a| text_of(&a)).unwrap_or_default();
        let drawing = text_of(&content.idle);
        Symbol {
            // Acionado e em repouso iguais é não ter segundo desenho.
            active: if active == drawing {
                String::new()
            } else {
                active
            },
            drawing,
            terminals: content.terminals,
            like: content.like,
            ..self.symbol.clone()
        }
    }

    pub(super) fn past(&self) -> Past {
        Past {
            content: self.now.clone(),
            active: self.active,
            chosen: self.chosen.clone(),
        }
    }

    /// Muda o desenho e guarda como estava. Mudanças seguidas com o mesmo `name` são um passo só.
    pub(super) fn edit(
        &mut self,
        name: Option<&'static str>,
        change: impl FnOnce(&mut Self),
    ) -> bool {
        let before = self.past();
        change(self);
        self.keep(before, name)
    }

    pub(super) fn keep(&mut self, before: Past, name: Option<&'static str>) -> bool {
        if before.content == self.now {
            return false;
        }
        if name.is_none() || self.merging != name {
            if self.undo.len() == MOST_UNDO {
                self.undo.remove(0);
            }
            self.undo.push(before);
        }
        self.merging = name;
        self.redo.clear();
        true
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty() || matches!(self.doing, Doing::Drawing { .. })
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Volta um passo atrás; numa linha a meio, tira o último ponto.
    pub fn undo(&mut self) {
        if let Doing::Drawing { points, .. } = &mut self.doing {
            points.pop();
            if points.is_empty() {
                self.doing = Doing::Nothing;
            }
            return;
        }
        self.cancel();
        if let Some(past) = self.undo.pop() {
            let now = self.past();
            self.redo.push(now);
            self.restore(past);
        }
    }

    pub fn redo(&mut self) {
        self.cancel();
        if let Some(next) = self.redo.pop() {
            let now = self.past();
            self.undo.push(now);
            self.restore(next);
        }
    }

    fn restore(&mut self, past: Past) {
        self.now = past.content;
        self.active = past.active;
        self.chosen = past.chosen;
        (self.merging, self.pivot) = (None, None);
        self.doing = Doing::Nothing;
    }
}
