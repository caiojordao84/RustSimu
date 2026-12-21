use iced::widget::{
    button, column, container, mouse_area, row, scrollable, svg, text, text_input, tooltip,
};
use iced::{Alignment, Element, Length, Padding};

use crate::app::{CadeSimuApp, Message};
use crate::canvas_view::EditorTool;
use crate::library::{
    fluid_entries, fluid_group, matches_fluid, matches_symbol, native_in_domain, part_svg,
    LibraryPart, DOMAINS, FLUID_GROUPS,
};
use crate::theme::{self, tokens, MONO, UI};

/// Campo de procura de peças (`/` põe aqui o cursor).
pub const PART_SEARCH_ID: &str = "procurar-peca";

pub fn get_subdivisions_for_family(
    family: Option<&str>,
) -> &'static [(&'static str, Option<&'static str>)] {
    match family {
        None => &[
            ("Todas", None),
            ("Motores", Some("motor")),
            ("Disjuntores", Some("circuit_breaker")),
            ("Fusíveis", Some("fuse")),
            ("Bobinas", Some("relay_coil")),
            ("Contatos", Some("contactor_contact")),
            ("Botoeiras", Some("momentary_button")),
            ("Chaves", Some("latching_switch")),
            ("Sinaleiros", Some("lamp")),
            ("Fontes", Some("source")),
            ("Bornes", Some("terminal")),
            ("Cargas", Some("load")),
            ("Válvulas", Some("pneu_valves")),
            ("Atuadores", Some("pneu_actuators")),
        ],
        Some("electric") => &[
            ("Todas", None),
            ("Motores", Some("motor")),
            ("Disjuntores", Some("circuit_breaker")),
            ("Fusíveis", Some("fuse")),
            ("Bobinas", Some("relay_coil")),
            ("Contatos", Some("contactor_contact")),
            ("Botoeiras", Some("momentary_button")),
            ("Chaves", Some("latching_switch")),
            ("Sinaleiros", Some("lamp")),
            ("Fontes", Some("source")),
            ("Bornes", Some("terminal")),
            ("Cargas", Some("load")),
        ],
        Some("pneumatic") => &[
            ("Todas", None),
            ("Válvulas", Some("pneu_valves")),
            ("Ar Comprimido", Some("pneu_air")),
            ("Atuadores / Cilindros", Some("pneu_actuators")),
            ("Sensores", Some("pneu_sensors")),
            ("FluidSIM v1", Some("fluidsim_v1")),
        ],
        Some("electropneumatic") => &[
            ("Todas", None),
            ("Solenóides / Válvulas", Some("pneu_valves")),
            ("Pressostatos", Some("pneu_sensors")),
            ("Comando elétrico", Some("fluidsim_v1")),
        ],
        Some("hydraulic") => &[
            ("Todas", None),
            ("Com simulação", Some("fluidsim_v1")),
            ("Válvulas de Controle", Some("hyd_valves")),
            ("Bombas", Some("hyd_pumps")),
            ("Cilindros", Some("hyd_cylinders")),
            ("Tanques", Some("hyd_tanks")),
            ("Filtros", Some("hyd_filters")),
        ],
        Some("cade_native") => &[
            ("Todas", None),
            ("Alimentações", Some("cade_power")),
            ("Disjuntores / Fusíveis", Some("cade_protection")),
            ("Contatores / Relés", Some("cade_control")),
            ("Motores", Some("cade_motors")),
            ("Botoeiras / Chaves", Some("cade_switches")),
            ("Sinalização", Some("cade_signaling")),
        ],
        Some(_) => &[("Todas", None)],
    }
}

fn section_label<'a>(label: &'a str, color: iced::Color) -> Element<'a, Message> {
    container(text(label.to_uppercase()).size(10.5).font(UI).color(color))
        .padding(Padding::from([10.0, 12.0]).bottom(4.0))
        .into()
}

/// Pré-visualização ao passar o rato: quadrado branco de 240 px, cantos arredondados,
/// a peça a preto, em qualquer tema. Fica por cima de tudo e não recebe cliques.
fn preview_card<'a>(svg_src: String) -> Element<'a, Message> {
    container(
        svg(svg::Handle::from_memory(svg_src.into_bytes()))
            .width(Length::Fill)
            .height(Length::Fill),
    )
    .width(Length::Fixed(240.0))
    .height(Length::Fixed(240.0))
    .padding(20)
    .style(theme::preview_card)
    .into()
}

/// Uma linha da biblioteca: ícone, nome e, à direita, uma nota curta.
#[allow(clippy::too_many_arguments)]
fn part_row<'a>(
    part: LibraryPart,
    is_dark: bool,
    name: String,
    note: String,
    selected: bool,
    on_press: Message,
    on_release: Message,
    note_color: iced::Color,
) -> Element<'a, Message> {
    let icon_el: Element<'a, Message> = match part_svg(&part, is_dark) {
        Some(svg_src) => container(
            svg(svg::Handle::from_memory(svg_src.into_bytes()))
                .width(Length::Fixed(28.0))
                .height(Length::Fixed(22.0)),
        )
        .width(30)
        .into(),
        None => iced::widget::Space::with_width(30).into(),
    };
    let content = container(
        row![
            icon_el,
            text(name).size(12.5).font(UI).width(Length::Fill),
            text(note).size(11).font(UI).color(note_color),
        ]
        .spacing(8)
        .align_y(Alignment::Center),
    )
    .style(theme::catalog_item(selected))
    .padding(Padding::from([4.0, 8.0]))
    .width(Length::Fill);
    let row_el: Element<'a, Message> = mouse_area(content)
        .interaction(iced::mouse::Interaction::Pointer)
        .on_press(on_press)
        .on_release(on_release)
        .into();
    match part_svg(&part, false) {
        Some(src) => tooltip(row_el, preview_card(src), tooltip::Position::Right)
            .gap(12)
            .into(),
        None => row_el,
    }
}

/// Peças já usadas no projeto (todas as folhas), as mais frequentes primeiro.
fn used_in_project(app: &CadeSimuApp) -> Vec<(String, Message)> {
    let docs = std::iter::once(&app.doc).chain(
        app.pages
            .iter()
            .enumerate()
            .filter(|(i, _)| *i != app.active_page_index)
            .map(|(_, p)| &p.doc),
    );
    crate::library::used_in_project(app.language, docs)
        .into_iter()
        .map(|(name, part)| {
            let tool = match part {
                LibraryPart::Native(tipo) => EditorTool::PlaceSymbol(tipo),
                LibraryPart::Fluid(id) | LibraryPart::Qet(id) => {
                    EditorTool::PlaceCanonicalSymbol(id)
                }
            };
            (name, Message::SelectTool(tool))
        })
        .collect()
}

pub fn view_collections_panel<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());

    if app.left_dock_collapsed {
        return container(
            button(crate::icons::view_icon(
                crate::icons::Icon::ChevronRight,
                14,
                t.text,
            ))
            .style(theme::tool)
            .padding(Padding::from([8.0, 5.0]))
            .on_press(Message::ToggleLeftDockCollapse),
        )
        .align_x(iced::alignment::Horizontal::Center)
        .style(theme::bar)
        .width(Length::Fixed(28.0))
        .height(Length::Fill)
        .into();
    }

    if app.sim_running {
        return crate::ui::sim_panel::view_sim_panel(app);
    }

    view_unified_library_panel(app)
}

pub fn view_unified_library_panel<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    use crate::symbols::{symbol_catalog, SymbolCategory};
    let t = tokens(&app.theme());
    let is_dark = app.is_dark();
    let domain = app.library_domain;

    // Procura
    let search = container(
        row![
            crate::icons::view_icon(crate::icons::Icon::Search, 14, t.text2),
            text_input(app.language.tr("Buscar peça"), &app.collection_search)
                .id(text_input::Id::new(PART_SEARCH_ID))
                .on_input(Message::CollectionSearchChanged)
                .padding(Padding::from([5.0, 2.0]))
                .size(12.5)
                .style(theme::field_bare),
            if app.collection_search.is_empty() {
                Element::from(
                    container(text("/").size(11).font(MONO).color(t.text2))
                        .padding(Padding::from([0.0, 5.0]))
                        .style(theme::tag_badge),
                )
            } else {
                button(crate::icons::view_icon(
                    crate::icons::Icon::Close,
                    12,
                    t.text2,
                ))
                .style(theme::tool)
                .padding(Padding::from([3.0, 4.0]))
                .on_press(Message::CollectionSearchChanged(String::new()))
                .into()
            },
        ]
        .spacing(6)
        .align_y(Alignment::Center),
    )
    .style(theme::search_box)
    .padding(Padding::from([0.0, 10.0]))
    .width(Length::Fill);

    // Separadores de domínio
    let mut tabs = row![].spacing(2);
    for (i, label) in DOMAINS.iter().enumerate() {
        let active = domain as usize == i;
        tabs = tabs.push(
            column![
                button(text(app.language.tr(label)).size(12.5).font(UI))
                    .style(theme::tab(active))
                    .padding(Padding::from([5.0, 9.0]))
                    .on_press(Message::SetLibraryDomain(i as u8)),
                container(iced::widget::Space::new(Length::Fill, 2))
                    .style(theme::tab_underline(active)),
            ]
            .width(Length::Shrink),
        );
    }

    let mut list = column![].spacing(1).padding(Padding::from([0.0, 6.0]));
    let q = app.collection_search.trim().to_lowercase();
    let catalog = symbol_catalog();
    let native_row = |sym: &crate::symbols::SymbolDef| {
        part_row(
            LibraryPart::Native(sym.tipo),
            is_dark,
            app.language.tr(sym.name).to_string(),
            String::new(),
            app.selected_collection_sym == Some(sym.tipo),
            Message::StartSymbolDrag(sym.tipo),
            Message::SelectCollectionSymbol(sym.tipo),
            t.text2,
        )
    };
    let fluid_entries = fluid_entries(domain);
    let fluid_row = |e: &crate::pneu::palette::EntradaPaleta| {
        part_row(
            LibraryPart::Fluid(e.classe.to_string()),
            is_dark,
            app.language.tr(&e.name_pt).to_owned(),
            if e.domain == "electropneumatic" {
                app.language.tr("elétrica").to_string()
            } else {
                String::new()
            },
            app.selected_canonical_id.as_deref() == Some(e.classe),
            Message::SelectFluidsimClass(e.classe.to_string()),
            Message::PlaceFluidsimClass(e.classe.to_string()),
            t.text2,
        )
    };

    if !q.is_empty() {
        let mut found = 0usize;
        for sym in catalog
            .iter()
            .filter(|s| native_in_domain(s.category, domain))
            .filter(|s| matches_symbol(s, &q))
        {
            list = list.push(native_row(sym));
            found += 1;
        }
        for e in fluid_entries
            .iter()
            .filter(|e| matches_fluid(e, app.language, &q))
        {
            list = list.push(fluid_row(e));
            found += 1;
        }
        if q.chars().count() >= 2 {
            // Um elemento do QElectroTech com peça nossa equivalente não aparece: a nossa
            // já está na lista.
            let extra = crate::library::search_qet(app.language, &q, domain);
            if !extra.is_empty() {
                list = list.push(section_label("QElectroTech", t.text2));
                for el in extra.iter().take(40) {
                    found += 1;
                    list = list.push(part_row(
                        LibraryPart::Qet(el.id.clone()),
                        is_dark,
                        app.language.qet_name(el).to_owned(),
                        if el.is_wireable() {
                            String::new()
                        } else {
                            app.language.tr("desenho").to_string()
                        },
                        app.selected_canonical_id.as_deref() == Some(el.id.as_str()),
                        Message::StartCanonicalSymbolDrag(el.id.clone()),
                        Message::SelectCanonicalSymbol(el.id.clone()),
                        t.text2,
                    ));
                }
                if extra.len() > 40 {
                    list = list.push(
                        container(
                            text(app.language.format(
                                "Mais {} · Digite mais para filtrar",
                                &[&(extra.len() - 40)],
                            ))
                            .size(11.5)
                            .color(t.text2),
                        )
                        .padding(Padding::from([6.0, 8.0])),
                    );
                }
            }
        }
        if found == 0 {
            list = list.push(
                container(
                    text(app.language.tr("Nenhuma peça encontrada."))
                        .size(12)
                        .color(t.text2),
                )
                .padding(Padding::from([12.0, 8.0])),
            );
        }
    } else {
        // Usadas neste projeto
        let used = used_in_project(app);
        let mut head = column![];
        if !used.is_empty() {
            head = head.push(section_label(
                app.language.tr("Usadas neste projeto"),
                t.text2,
            ));
            let mut chips = row![].spacing(4);
            for (name, msg) in used {
                // Nomes compridos cortam-se: a pastilha é um atalho, não a descrição.
                let short = if name.chars().count() > 22 {
                    format!("{}…", name.chars().take(21).collect::<String>().trim_end())
                } else {
                    name
                };
                chips = chips.push(
                    button(text(short).size(11.5).font(UI))
                        .style(theme::chip)
                        .padding(Padding::from([3.0, 8.0]))
                        .on_press(msg),
                );
            }
            let lines = chips.wrap();
            head = head.push(container(lines).padding(Padding::from([0.0, 12.0]).bottom(6.0)));
        }
        list = list.push(head);

        // Grupos
        let mut groups: Vec<(String, Vec<Element<'a, Message>>)> = Vec::new();
        for cat in SymbolCategory::ALL
            .iter()
            .copied()
            .filter(|c| native_in_domain(*c, domain))
        {
            let key = cat.title().to_string();
            let open = app.library_open_group.as_deref() == Some(key.as_str());
            let syms: Vec<_> = catalog.iter().filter(|s| s.category == cat).collect();
            let rows = if open {
                syms.iter().map(|s| native_row(s)).collect()
            } else {
                Vec::new()
            };
            groups.push((format!("{key}\u{1f}{}", syms.len()), rows));
        }
        if domain > 0 {
            let mut by_group: Vec<(&str, Vec<&crate::pneu::palette::EntradaPaleta>)> = Vec::new();
            for g in FLUID_GROUPS {
                let v: Vec<_> = fluid_entries
                    .iter()
                    .filter(|e| fluid_group(e.classe) == *g)
                    .collect();
                if !v.is_empty() {
                    by_group.push((g, v));
                }
            }
            for (g, v) in by_group {
                let open = app.library_open_group.as_deref() == Some(g);
                let rows = if open {
                    v.iter().map(|e| fluid_row(e)).collect()
                } else {
                    Vec::new()
                };
                groups.push((format!("{g}\u{1f}{}", v.len()), rows));
            }
        }
        for (key_count, rows) in groups {
            let (key, count) = key_count.split_once('\u{1f}').unwrap_or((&key_count, ""));
            let open = app.library_open_group.as_deref() == Some(key);
            list = list.push(
                button(
                    row![
                        crate::icons::view_icon(
                            if open {
                                crate::icons::Icon::ChevronDown
                            } else {
                                crate::icons::Icon::ChevronRight
                            },
                            11,
                            t.text2
                        ),
                        text(app.language.tr(key).to_owned())
                            .size(12.5)
                            .font(UI)
                            .width(Length::Fill),
                        text(count.to_string()).size(11.5).font(UI).color(t.text2),
                    ]
                    .spacing(6)
                    .align_y(Alignment::Center),
                )
                .style(theme::tree_row(false))
                .padding(Padding::from([6.0, 8.0]))
                .width(Length::Fill)
                .on_press(Message::ToggleLibraryGroup(key.to_string())),
            );
            if !rows.is_empty() {
                let mut inner = column![].spacing(1);
                for r in rows {
                    inner = inner.push(r);
                }
                list = list.push(container(inner).padding(Padding::ZERO.left(12.0).bottom(6.0)));
            }
        }
        list = list.push(
            container(
                text(app.language.format(
                    "Busque mais símbolos {} do QElectroTech.",
                    &[&match domain {
                        1 => app.language.tr("pneumáticos"),
                        2 => app.language.tr("hidráulicos"),
                        _ => app.language.tr("elétricos"),
                    }],
                ))
                .size(11.5)
                .color(t.text2),
            )
            .padding(Padding::from([10.0, 8.0])),
        );
    }

    let hint = container(
        text(
            app.language
                .tr("Clique em uma peça e depois na folha. Enter repete a última."),
        )
        .size(11.5)
        .color(t.text2),
    )
    .padding(Padding::from([8.0, 12.0]))
    .width(Length::Fill)
    .style(theme::top_rule);

    column![
        container(search).padding(Padding::from([12.0, 12.0]).bottom(8.0)),
        container(tabs).padding(Padding::from([0.0, 10.0])),
        container(iced::widget::Space::new(Length::Fill, 1)).style(theme::divider),
        scrollable(list).height(Length::Fill),
        hint,
    ]
    .height(Length::Fill)
    .into()
}
