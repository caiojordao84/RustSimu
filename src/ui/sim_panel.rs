//! Painel esquerdo durante a simulação: os comandos para premir e o estado
//! dos aparelhos, sem ter de procurar cada um na folha.

use iced::widget::{column, container, mouse_area, row, scrollable, text};
use iced::{Alignment, Element, Length, Padding};

use crate::app::{CadeSimuApp, Message};
use crate::model::{SchematicDocument, SchematicItem};
use crate::symbols::{find_symbol, SymbolCategory};
use crate::theme::{self, tokens, UI};

fn heading<'a>(label: &'a str, color: iced::Color) -> Element<'a, Message> {
    container(text(label.to_uppercase()).size(10.5).font(UI).color(color))
        .padding(Padding::from([12.0, 0.0]).bottom(6.0))
        .into()
}

/// Um item por TAG, pela ordem da folha.
fn one_per_tag<'a>(items: impl Iterator<Item = &'a SchematicItem>) -> Vec<&'a SchematicItem> {
    let mut seen = std::collections::HashSet::new();
    items
        .filter(|i| {
            let tag = i.tag.trim();
            !tag.is_empty() && seen.insert(tag.to_uppercase())
        })
        .collect()
}

/// Proteções: o clique simula uma avaria (fusível fundido, térmico disparado).
fn is_protection(item: &SchematicItem) -> bool {
    if matches!(item.tipo, 5000..=5004) {
        return true;
    }
    let name = crate::parts::part_name(item).to_lowercase();
    name.contains("térmico") && !name.contains("disjuntor") && !name.contains("contato")
}

/// Leitura curta do estado de um aparelho, se ele tiver uma.
fn reading(
    lang: crate::i18n::AppLanguage,
    item: &SchematicItem,
    state: &crate::model::ItemSimState,
) -> Option<String> {
    let name = crate::parts::part_name(item).to_lowercase();
    if name.contains("cilindro") {
        return Some(format!("{} %", state.actuator_pos_permille / 10));
    }
    match find_symbol(item.tipo).map(|s| s.category) {
        Some(SymbolCategory::Motors) => Some(
            match state.motor_dir {
                0 => lang.tr("parado"),
                1 => lang.tr("girando"),
                _ => lang.tr("girando em sentido inverso"),
            }
            .to_string(),
        ),
        Some(SymbolCategory::CoilsTimersLamps) => Some(
            if name.contains("sinal") || name.contains("lâmpada") || name.contains("piloto") {
                if state.active {
                    lang.tr("acesa")
                } else {
                    lang.tr("apagada")
                }
            } else if state.active {
                lang.tr("ligado")
            } else {
                lang.tr("desligado")
            }
            .to_string(),
        ),
        _ => None,
    }
}

/// Comandos e proteções de uma folha, com o documento de onde se lê o estado.
pub struct SheetCommands<'a> {
    pub page: usize,
    pub doc: &'a SchematicDocument,
    pub controls: Vec<&'a SchematicItem>,
    pub protections: Vec<&'a SchematicItem>,
}

pub fn sheet_commands(app: &CadeSimuApp, page: usize) -> Option<SheetCommands<'_>> {
    let doc = app.page_doc(page)?;
    let (protections, controls) = one_per_tag(doc.items.iter().filter(|i| {
        crate::sim::rules::is_item_momentary(i) || crate::sim::rules::is_item_manual(i)
    }))
    .into_iter()
    .partition(|i| is_protection(i));
    Some(SheetCommands {
        page,
        doc,
        controls,
        protections,
    })
}

pub fn view_sim_panel<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let lang = app.language;
    let t = tokens(&app.theme());
    let pages = app.sim_command_pages();
    let multi = pages.len() > 1;
    let sheets: Vec<SheetCommands> = pages
        .into_iter()
        .filter_map(|page| sheet_commands(app, page))
        .collect();

    // Nome da folha por cima dos seus comandos; a folha aberta fica realçada.
    let sheet_name = |page: usize| -> Option<Element<'a, Message>> {
        let name = &app.pages.get(page).filter(|_| multi)?.name;
        let color = if page == app.active_page_index {
            t.accent
        } else {
            t.text2
        };
        Some(
            text(format!("{} · {}", page + 1, name))
                .size(11.5)
                .font(UI)
                .color(color)
                .into(),
        )
    };

    let row_for = |page: usize, item: &'a SchematicItem, label: &'static str, on: bool| {
        let action = mouse_area(
            container(text(label).size(12).font(UI))
                .style(theme::sim_control(on))
                .padding(Padding::from([5.0, 10.0]))
                .width(Length::Fixed(86.0))
                .align_x(iced::alignment::Horizontal::Center),
        )
        .interaction(iced::mouse::Interaction::Pointer)
        .on_press(Message::SimPressOnPage { page, id: item.id })
        .on_release(Message::SimReleaseOnPage { page, id: item.id });
        container(
            row![
                column![
                    text(item.tag.trim().to_string()).size(12.5).font(UI),
                    text(lang.part_name(item)).size(11).font(UI).color(t.text2),
                ]
                .width(Length::Fill),
                action,
            ]
            .spacing(8)
            .align_y(Alignment::Center),
        )
        .style(theme::card)
        .padding(Padding::from([6.0, 8.0]))
    };

    let mut col = column![heading(lang.tr("Comandos"), t.text2)].spacing(6);
    if sheets.iter().all(|s| s.controls.is_empty()) {
        col = col.push(
            text(if multi {
                lang.tr("O projeto não tem botões nem interruptores.")
            } else {
                lang.tr("Esta folha não tem botões nem interruptores.")
            })
            .size(12)
            .color(t.text2),
        );
    }
    for sheet in sheets.iter().filter(|s| !s.controls.is_empty()) {
        col = col.push_maybe(sheet_name(sheet.page));
        for &item in &sheet.controls {
            let latched = sheet.doc.sim.get(item.id).manual_latched;
            let label = match (crate::sim::rules::is_item_momentary(item), latched) {
                (true, true) => lang.tr("Pressionado"),
                (true, false) => lang.tr("Pressionar"),
                (false, true) => lang.tr("Ligado"),
                (false, false) => lang.tr("Desligado"),
            };
            col = col.push(row_for(sheet.page, item, label, latched));
        }
    }
    if sheets.iter().any(|s| !s.protections.is_empty()) {
        col = col.push(heading(lang.tr("Proteções"), t.text2));
    }
    for sheet in sheets.iter().filter(|s| !s.protections.is_empty()) {
        col = col.push_maybe(sheet_name(sheet.page));
        for &item in &sheet.protections {
            let latched = sheet.doc.sim.get(item.id).manual_latched;
            let label = match (matches!(item.tipo, 5000..=5004), latched) {
                (true, true) => lang.tr("Queimado"),
                (true, false) => lang.tr("Bom"),
                (false, true) => lang.tr("Disparado"),
                (false, false) => lang.tr("Armado"),
            };
            col = col.push(row_for(sheet.page, item, label, latched));
        }
    }

    // O estado é o dos aparelhos da folha que se está a ver.
    let readings: Vec<(String, String)> = one_per_tag(app.doc.items.iter())
        .into_iter()
        .filter_map(|i| {
            reading(lang, i, &app.doc.sim.get(i.id)).map(|r| (i.tag.trim().to_string(), r))
        })
        .take(30)
        .collect();
    if !readings.is_empty() {
        col = col
            .push(heading(lang.tr("Estado"), t.text2))
            .push_maybe(sheet_name(app.active_page_index));
        for (tag, value) in readings {
            col = col.push(
                row![
                    text(tag).size(12.5).font(UI).width(Length::Fill),
                    text(value).size(12.5).font(UI).color(t.accent),
                ]
                .align_y(Alignment::Center),
            );
        }
    }

    column![
        scrollable(container(col).padding(Padding::from([0.0, 12.0]).bottom(12.0)))
            .height(Length::Fill),
        container(
            text(lang.tr("Você também pode manter um botão pressionado na folha."))
                .size(11.5)
                .color(t.text2),
        )
        .padding(Padding::from([8.0, 12.0]))
        .width(Length::Fill),
    ]
    .height(Length::Fill)
    .into()
}
