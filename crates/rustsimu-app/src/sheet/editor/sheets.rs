//! As folhas do projeto: criar, apagar, mover, agrupar e mudar as propriedades.

use super::history::Snapshot;
use super::Editor;
use rustsimu_core::model::{ProjectPage, SchematicDocument, TitleBlock};
use rustsimu_core::sheet::pages::{self, PageProperties};
use rustsimu_core::sheet::sheet_tree::{self, Group, Heading, Row};
use rustsimu_core::text::i18n::AppLanguage;

pub fn blank_page(lang: AppLanguage, number: usize) -> ProjectPage {
    ProjectPage::new(
        number,
        lang.format("Folha {}", &[&number]),
        SchematicDocument {
            title_block: TitleBlock::blank(crate::today()),
            ..Default::default()
        },
    )
}

impl Editor {
    pub fn show_page(&mut self, index: usize) {
        self.cancel();
        self.active = index.min(self.pages.len() - 1);
    }

    /// Junta uma folha em branco em `at` (no fim, se passar), com o formato e a legenda da folha
    /// `like`, e mostra-a.
    pub fn insert_page(&mut self, at: usize, like: usize, lang: AppLanguage) {
        let mut page = blank_page(lang, self.pages.len() + 1);
        if let Some(like) = self.pages.get(like) {
            page.doc.title_block = TitleBlock {
                drawn_date: std::mem::take(&mut page.doc.title_block.drawn_date),
                subtitle: String::new(),
                sheet: String::new(),
                checked_date: String::new(),
                ..like.doc.title_block.clone()
            };
            let (settings, from) = (&mut page.doc.settings, &like.doc.settings);
            settings.set_page_format(from.page_format());
            settings.custom_width_mm = from.custom_width_mm;
            settings.custom_height_mm = from.custom_height_mm;
            settings.set_cajetin_style(from.cajetin_style());
        }
        page.doc.settings.auto_number = self.doc().settings.auto_number;
        self.restructure(|pages, _| Some(pages::insert(pages, at, page)));
    }

    /// Junta uma folha em branco a seguir à que está à vista (Ctrl+T).
    pub fn add_page(&mut self, lang: AppLanguage) {
        self.insert_page(self.active + 1, self.active, lang);
    }

    /// Apaga a folha `index`; a última não se apaga.
    pub fn delete_page(&mut self, index: usize) -> bool {
        self.restructure(|pages, active| pages::remove(pages, active, index))
    }

    /// Leva a folha `from` para a posição `to`; no meio de outro grupo, passa a ser dele.
    pub fn move_page(&mut self, from: usize, to: usize) -> bool {
        self.restructure(|pages, active| sheet_tree::move_to(pages, active, from, to))
    }

    /// Muda o local e a função das folhas `which`, que vão para junto das do mesmo grupo.
    pub fn regroup(&mut self, which: &[usize], change: impl Fn(Group) -> Group) -> bool {
        self.restructure(|pages, active| sheet_tree::regroup(pages, active, which, change))
    }

    /// Larga a folha `from` na árvore, por cima da linha `at`. Devolve onde ficou.
    pub fn drop_page(&mut self, from: usize, rows: &[Row], at: usize) -> Option<usize> {
        let mut to = None;
        self.restructure(|pages, active| {
            to = sheet_tree::drop_at(pages, from, from, rows, at);
            Some(rustsimu_core::sheet::pages::moved_index(active, from, to?))
        });
        to
    }

    /// Troca um título da árvore com o de antes ou o de depois.
    pub fn shift_group(&mut self, heading: &Heading, up: bool) -> bool {
        self.restructure(|pages, active| sheet_tree::shift(pages, active, heading, up))
    }

    pub fn rename_page(&mut self, index: usize, name: &str) -> bool {
        let name = name.trim();
        if name.is_empty() || self.pages.get(index).is_none_or(|p| p.name == name) {
            return false;
        }
        self.restructure(|pages, active| {
            pages[index].name = name.to_string();
            Some(active)
        })
    }

    /// Escreve as propriedades da folha à vista; diz se mudou alguma coisa.
    pub fn set_page_properties(&mut self, props: &PageProperties, group: &Group) -> bool {
        let mut page = self.pages[self.active].clone();
        props.apply(&mut page);
        if page == self.pages[self.active] && Group::of(&page) == *group {
            return false;
        }
        page.doc.sim.invalidate_cache();
        self.restructure(|pages, active| {
            pages[active] = page;
            let moved = sheet_tree::regroup(pages, active, &[active], |_| group.clone());
            Some(moved.unwrap_or(active))
        })
    }

    /// Título, entidade, autor e revisão em todas as folhas; diz se alguma coisa mudou.
    pub fn set_project_info(&mut self, info: &rustsimu_core::sheet::pages::ProjectInfo) -> bool {
        self.restructure(|pages, active| info.apply(pages).then_some(active))
    }

    /// Altera peças de várias folhas sem mudar a seleção nem a folha à vista; tudo se
    /// desfaz de uma vez. `change` diz se mudou alguma coisa.
    pub fn edit_pages(&mut self, change: impl FnOnce(&mut [ProjectPage]) -> bool) -> bool {
        let before = self.pages.clone();
        if !change(&mut self.pages) {
            return false;
        }
        for page in &mut self.pages {
            page.doc.sim.invalidate_cache();
        }
        self.push_undo(Snapshot::Pages {
            pages: before,
            active: self.active,
        });
        true
    }

    /// Muda as folhas e guarda-as como estavam no histórico. `change` recebe as folhas
    /// e a que está à vista e devolve a que fica à vista, ou `None` se nada mudou.
    fn restructure(
        &mut self,
        change: impl FnOnce(&mut Vec<ProjectPage>, usize) -> Option<usize>,
    ) -> bool {
        self.cancel();
        let before = self.pages.clone();
        let Some(active) = change(&mut self.pages, self.active) else {
            return false;
        };
        self.push_undo(Snapshot::Pages {
            pages: before,
            active: self.active,
        });
        self.active = active.min(self.pages.len() - 1);
        true
    }

    /// Como `edit_merged`, em várias folhas.
    pub fn edit_pages_merged(&mut self, key: &str, change: impl FnOnce(&mut [ProjectPage])) {
        if self.typing.as_deref() == Some(key) {
            change(&mut self.pages);
            self.modified = true;
        } else {
            let before = self.pages.clone();
            let changed = self.edit_pages(|pages| {
                change(pages);
                *pages != before[..]
            });
            if changed {
                self.typing = Some(key.to_string());
            }
        }
    }
}
