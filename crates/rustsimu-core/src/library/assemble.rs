//! Montar um projeto acabado de ler: as peças ficam ligadas aos símbolos delas e as folhas aos
//! modelos de legenda, que vêm no mesmo ficheiro.

use crate::model::{ProjectDocument, StoredProject};

impl From<StoredProject> for ProjectDocument {
    fn from(mut stored: StoredProject) -> Self {
        let docs = stored.pages.iter_mut().map(|p| &mut p.doc);
        crate::library::libraries::link(docs, &stored.symbols);
        let docs = stored.pages.iter_mut().map(|p| &mut p.doc);
        crate::model::title_block::link(docs, &stored.title_blocks);
        crate::model::title_block::stamp(&mut stored.pages, None);
        Self {
            version: stored.version,
            pages: stored.pages,
            active_page_index: stored.active_page_index,
            parts: stored.parts,
            symbols: stored.symbols,
            title_blocks: stored.title_blocks,
        }
    }
}
