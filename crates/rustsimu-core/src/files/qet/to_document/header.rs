//! O tamanho da folha e a legenda.

use super::super::attributes::{FUNCTION, LOCATION, REVISION};
use super::super::text::{from_qet_date, to_qet_date};
use super::PageReader;
use crate::model::page::NATIVE_ENTITY;
use crate::model::PageFormat;

impl PageReader<'_> {
    pub(super) fn read_header(&mut self) {
        let diag = self.diag;
        let own = |name: &str| diag.raw_attributes.get(name).cloned().unwrap_or_default();
        let folio = diag.raw_attributes.get("folio");
        let folio = folio.filter(|text| !text.contains('%'));
        let block = &mut self.doc.title_block;
        block.title = diag.title.clone();
        block.drawn_by = diag.author.clone();
        block.drawn_date = from_qet_date(&diag.date);
        block.sheet = folio.cloned().unwrap_or_default();
        block.file_ref = diag.filename.clone();
        block.subtitle = self.project.title.clone();
        block.entity = NATIVE_ENTITY.to_string();
        block.location = own(LOCATION);
        block.function = own(FUNCTION);
        block.signature = own(REVISION);
        block.extra = diag.custom.clone();

        if self.ours {
            block.entity = own("cade_entity");
            self.restore_own_data();
            return;
        }
        // A folha do QElectroTech tem o tamanho das suas colunas e linhas.
        let side = |count: i32, size: f32, default: i32| {
            if count > 0 && size > 0.0 {
                (count as f32 * size).round() as i32
            } else {
                default
            }
        };
        let settings = &mut self.doc.settings;
        settings.format_code = PageFormat::Custom.code();
        settings.custom_width_mm = side(diag.cols, diag.colsize, 1020);
        settings.custom_height_mm = side(diag.rows, diag.rowsize, 660);
    }

    /// As definições e a legenda que gravámos. O que se mudou no outro programa vale mais do que
    /// o que lá pusemos.
    fn restore_own_data(&mut self) {
        let Some(data) = &self.diag.data else {
            return;
        };
        let read = std::mem::replace(&mut self.doc.title_block, data.title_block.clone());
        self.doc.settings = data.settings.clone();
        let block = &mut self.doc.title_block;
        block.drawn_by = read.drawn_by;
        block.location = read.location;
        block.function = read.function;
        block.signature = read.signature;
        if !read.extra.is_empty() {
            block.extra = read.extra;
        }
        if to_qet_date(&block.drawn_date) != to_qet_date(&read.drawn_date) {
            block.drawn_date = read.drawn_date;
        }
        if self.diag.title != data.name {
            block.title = read.title;
        }
    }
}
