//! Painel da biblioteca e escolha de símbolos.

use super::*;
use crate::model::SchematicItem;

impl CadeSimuApp {
    pub(super) fn update_library(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::SetLibraryDomain(d) => {
                self.library_domain = d.min(2);
                self.library_open_group = None;
            }
            Message::ToggleLibraryGroup(key) => {
                if self.library_open_group.as_deref() == Some(key.as_str()) {
                    self.library_open_group = None;
                } else {
                    self.library_open_group = Some(key);
                }
            }
            Message::FocusPartSearch => {
                self.left_dock_collapsed = false;
                self.left_dock_tab = 0;
                return iced::widget::text_input::focus(iced::widget::text_input::Id::new(
                    crate::ui::library::PART_SEARCH_ID,
                ));
            }
            Message::SelectCategory(cat) => {
                self.active_category = cat;
                self.cade_category_filter = Some(cat);
                self.show_cade_native_catalog = true;
            }
            Message::SetLibraryModeCade(enabled) => {
                self.show_cade_native_catalog = enabled;
                self.left_dock_tab = 0;
                self.left_dock_collapsed = false;
            }
            Message::SelectCadeCategoryFilter(cat_opt) => {
                self.cade_category_filter = cat_opt;
                self.show_cade_native_catalog = true;
                self.left_dock_tab = 0;
                self.left_dock_collapsed = false;
                if let Some(cat) = cat_opt {
                    self.active_category = cat;
                    if let Some(first) = crate::symbols::symbol_catalog()
                        .iter()
                        .find(|s| s.category == cat)
                    {
                        self.selected_collection_sym = Some(first.tipo);
                    }
                    self.status_msg = self
                        .language
                        .format("Categoria CADe_SIMU: {}", &[&self.language.tr(cat.title())]);
                } else {
                    self.status_msg = self
                        .language
                        .tr("Exibindo todas as categorias de símbolos.")
                        .to_string();
                }
            }
            Message::CollectionSearchChanged(query) => {
                self.collection_search = query;
            }
            Message::StartSymbolDrag(tipo) => {
                self.dragging_symbol = Some(tipo);
                self.selected_collection_sym = Some(tipo);
            }
            Message::SelectCollectionSymbol(tipo) => {
                // Um clique prepara a peça; o clique seguinte na folha coloca-a.
                self.dragging_symbol = None;
                self.selected_collection_sym = Some(tipo);
                self.last_placed_sym = Some(tipo);
                self.tool = EditorTool::PlaceSymbol(tipo);
                if let Some(sym) = find_symbol(tipo) {
                    self.status_msg = self.language.format(
                        "{}: clique na folha para colocar. Esc cancela.",
                        &[&self.language.tr(sym.name)],
                    );
                }
            }
            Message::InsertSelectedCollectionSymbol => {
                if let Some(tipo) = self.selected_collection_sym {
                    self.tool = EditorTool::PlaceSymbol(tipo);
                    if let Some(sym) = find_symbol(tipo) {
                        self.status_msg = self.language.format(
                            "Símbolo '{}' pronto no ponteiro - clique na folha para posicionar.",
                            &[&self.language.tr(sym.name)],
                        );
                    }
                }
            }
            Message::CanonicalSearchChanged(query) => {
                self.canonical_search = query;
                self.canonical_page = 0;
            }
            Message::SelectCanonicalFamily(fam) => {
                if fam.as_deref() == Some("cade_native") {
                    self.show_cade_native_catalog = true;
                } else if fam.is_some() {
                    self.show_cade_native_catalog = false;
                }
                self.canonical_family_filter = fam;
                self.canonical_kind_filter = None;
                self.canonical_page = 0;
            }
            Message::SelectCanonicalKind(kind) => {
                self.canonical_kind_filter = kind;
                self.canonical_page = 0;
            }
            Message::SelectCanonicalPage(page) => {
                self.canonical_page = page;
            }
            Message::NextCanonicalPage => {
                if let Some(dict) = crate::canonical::global_dictionary() {
                    let filtered = dict.filter_elements_with(
                        &self.canonical_search,
                        self.canonical_family_filter.as_deref(),
                        self.canonical_kind_filter.as_deref(),
                        |el, query| self.language.qet_name(el).to_lowercase().contains(query),
                    );
                    let total_pages = if filtered.is_empty() {
                        1
                    } else {
                        filtered.len().div_ceil(35)
                    };
                    if self.canonical_page + 1 < total_pages {
                        self.canonical_page += 1;
                    }
                }
            }
            Message::PrevCanonicalPage => {
                if self.canonical_page > 0 {
                    self.canonical_page -= 1;
                }
            }
            Message::StartCanonicalSymbolDrag(id) => {
                self.dragging_canonical_id = Some(id.clone());
                self.selected_canonical_id = Some(id);
            }
            Message::SelectCanonicalSymbol(id) => {
                self.dragging_canonical_id = None;
                self.selected_canonical_id = Some(id.clone());
                self.tool = EditorTool::PlaceCanonicalSymbol(id.clone());
                if let Some(el) =
                    crate::canonical::global_dictionary().and_then(|d| d.get_by_id(&id))
                {
                    self.status_msg = self.language.format(
                        "{}: clique na folha para colocar. Esc cancela.",
                        &[&self.language.qet_name(el)],
                    );
                }
            }
            Message::InsertSelectedCanonicalSymbol => {
                if let Some(ref id) = self.selected_canonical_id {
                    self.tool = EditorTool::PlaceCanonicalSymbol(id.clone());
                    if let Some(dict) = crate::canonical::global_dictionary() {
                        if let Some(el) = dict.get_by_id(id) {
                            self.status_msg = self.language.format("Símbolo '{}' ({}) pronto no ponteiro - clique na folha para posicionar.", &[&self.language.qet_name(el), &el.id]);
                        }
                    }
                }
            }
            Message::SelectFluidsimClass(classe) => {
                crate::pneu::palette::ensure_svg_registrados();
                self.selected_canonical_id = Some(classe.clone());
                self.status_msg = self.language.format(
                    "FluidSIM '{}' selecionado. Clique de novo para armar no ponteiro.",
                    &[&classe],
                );
            }
            Message::PlaceFluidsimClass(classe) => {
                crate::pneu::palette::ensure_svg_registrados();
                self.selected_canonical_id = Some(classe.clone());
                self.tool = EditorTool::PlaceCanonicalSymbol(classe.clone());
                self.status_msg = self.language.format(
                    "Símbolo FluidSIM '{}' pronto no ponteiro — clique na folha para posicionar.",
                    &[&classe],
                );
            }
            _ => {}
        }
        iced::Task::none()
    }

    /// Coloca uma válvula configurável: a configuração vai no `qet_type` (ver
    /// [`crate::pneu::valvula`]).
    pub(super) fn place_configurable_valve(&mut self, codigo: &str, x: i32, y: i32) {
        let Some(cfg) = crate::pneu::valvula::ConfigValvula::de_codigo(codigo) else {
            return;
        };
        self.push_undo();
        let new_id = self.doc.next_id();
        let count = self
            .doc
            .items
            .iter()
            .filter(|i| i.tag.starts_with("1V"))
            .count()
            + 1;
        let mut item = SchematicItem::new_symbol(new_id, 20000, x, y, format!("1V{count}"));
        item.orientation = self.placement_orientation;
        item.qet_type = Some(codigo.to_string());
        item.symbol_id = Some(codigo.to_string());
        item.symbol_state = Some('0');
        item.show_tag = 1;
        // As casas 7 e 8 dos pinos guardam os vínculos elétricos.
        for (k, nome) in cfg.bornes().into_iter().take(7).enumerate() {
            item.pins[k] = nome;
        }
        self.doc.items.push(item);
        self.selected_id = Some(new_id);
        self.is_modified = true;
        self.status_msg = self.language.format(
            "'{}' inserida em ({}, {}). Configure-a no painel de propriedades.",
            &[&cfg.descricao_in(self.language), &x, &y],
        );
    }
}
