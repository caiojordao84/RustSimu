//! Os campos que se podem pôr numa célula e as escolhas de cada um.

use std::sync::Arc;

use super::name_of;
use crate::app::state::State;
use rustsimu_core::model::title_block::Template;
use rustsimu_core::model::{CajetinStyle, ProjectPage, SchematicDocument};
use rustsimu_core::sheet::title_block::{self, gallery, Shelf};
use rustsimu_core::text::i18n::AppLanguage;

/// Um modelo na janela de escolher.
#[derive(Debug, Clone)]
pub(super) enum Entry {
    None,
    /// Os dois que a folha guarda pelo estilo.
    Style(CajetinStyle),
    /// Os outros do programa, já na língua do utilizador.
    Ready(Arc<Template>),
    /// Só está no projeto.
    Project(Arc<Template>),
    /// Da pasta do utilizador.
    Own(Arc<Template>),
}

impl Entry {
    pub(super) fn template(&self) -> Option<&Arc<Template>> {
        match self {
            Self::None => None,
            Self::Style(style) => title_block::builtin(*style),
            Self::Ready(t) | Self::Project(t) | Self::Own(t) => Some(t),
        }
    }

    /// Dá-se à folha `doc`; diz se ela mudou.
    pub(super) fn give(&self, doc: &mut SchematicDocument) -> bool {
        let of = |doc: &SchematicDocument| {
            (doc.settings.cajetin_style(), doc.title_block.design.clone())
        };
        let before = of(doc);
        match self {
            Self::None => title_block::set(doc, CajetinStyle::None, None),
            Self::Style(style) => title_block::set(doc, *style, None),
            Self::Ready(t) | Self::Project(t) | Self::Own(t) => {
                title_block::set(doc, doc.settings.cajetin_style(), Some(t.clone()));
            }
        }
        before != of(doc)
    }

    /// É a legenda desta folha?
    pub(super) fn is_of(&self, doc: &SchematicDocument) -> bool {
        let own = doc.title_block.design.as_ref().and_then(|d| d.template());
        self.is(doc.settings.cajetin_style(), own)
    }

    fn is(&self, style: CajetinStyle, own: Option<&Arc<Template>>) -> bool {
        match (self, own) {
            (Self::None, _) => style == CajetinStyle::None,
            _ if style == CajetinStyle::None => false,
            (Self::Style(mine), None) => *mine == style,
            (Self::Ready(t) | Self::Project(t) | Self::Own(t), Some(own)) => {
                t.name == own.name && t.same_design(own)
            }
            _ => false,
        }
    }
}

/// Os modelos à escolha: os do utilizador, os que só estão no projeto e os do programa.
pub(super) fn entries(shelf: &Shelf, pages: &[ProjectPage], lang: AppLanguage) -> Vec<Entry> {
    let mut ready = vec![
        Entry::Style(CajetinStyle::Cajetin1),
        Entry::Style(CajetinStyle::Cajetin2),
    ];
    ready.extend(gallery().into_iter().skip(2).map(|t| {
        let name = lang.tr(&t.name).to_string();
        Entry::Ready(Arc::new(t.localized(lang, name)))
    }));
    // Primeiro os do utilizador: são os que ele procura.
    let mut all = vec![Entry::None];
    all.extend(shelf.iter().cloned().map(Entry::Own));
    for page in pages {
        let design = page.doc.title_block.design.as_ref();
        let Some(t) = design.and_then(|d| d.template()) else {
            continue;
        };
        let same = |e: &Entry| (e.template()).is_some_and(|k| k.name == t.name && k.same_design(t));
        if !all.iter().chain(&ready).any(same) {
            all.push(Entry::Project(t.clone()));
        }
    }
    all.extend(ready);
    all
}

/// Os nomes dos modelos, para os escolher nas propriedades da folha, e o que lá está agora.
pub fn choices(
    s: &State,
    style: CajetinStyle,
    own: Option<&Arc<Template>>,
) -> (Vec<String>, usize) {
    let all = entries(&s.blocks.shelf, &s.editor.pages, s.lang);
    let names = all.iter().map(|e| match e.template() {
        Some(t) => name_of(s.lang, t),
        None => s.lang.tr("Sem carimbo").to_string(),
    });
    let at = all.iter().position(|e| e.is(style, own)).unwrap_or(0);
    (names.collect(), at)
}

/// O estilo e o modelo da escolha `index` de [`choices`], numa folha com o estilo `now`.
pub fn choice(
    s: &State,
    index: usize,
    now: CajetinStyle,
) -> Option<(CajetinStyle, Option<Arc<Template>>)> {
    let all = entries(&s.blocks.shelf, &s.editor.pages, s.lang);
    Some(match all.into_iter().nth(index)? {
        Entry::None => (CajetinStyle::None, None),
        Entry::Style(style) => (style, None),
        Entry::Ready(t) | Entry::Project(t) | Entry::Own(t) => {
            let shown = match now {
                CajetinStyle::None => CajetinStyle::Cajetin1,
                now => now,
            };
            (shown, Some(t))
        }
    })
}
