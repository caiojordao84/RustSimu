//! O que é igual em todas: a biblioteca, os bornes, os artigos e as ligações.

use super::{beside, choice, field, show, text_field, tr, Act, ArticleAct, Input, Row};
use crate::sheet::editor::Editor;
use rustsimu_core::editing::properties::Change;
use rustsimu_core::library::libraries::{self, Libraries};
use rustsimu_core::model::SchematicItem;
use rustsimu_core::project::parts::{self, Field};
use rustsimu_core::project::xref;
use rustsimu_core::symbols::{self, canonical, pneu};
use rustsimu_core::text::i18n::AppLanguage;

pub(super) fn name_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let hint = lang.tr("Nome / Tag (ex: -KM1, -Q1)");
    rows.push(field(tr(lang, "Nome:"), &item.tag, hint, Input::Tag));
    rows.push(show(lang, item.show_tag == 1, Change::ShowTag));
    // Nas peças de fluidos o valor é um dado técnico, com campo próprio.
    let technical = rustsimu_core::symbols::pneu::classe::fluidsim_class_of(item)
        .is_some_and(|class| pneu::descricao_valor_in(lang, &class, "").is_some());
    let fallback = if technical { "" } else { &item.value };
    let function = item.function.as_deref().unwrap_or(fallback);
    let hint = lang.tr("Função descritiva (ex: Alimentação Motor Principal)");
    rows.push(field(tr(lang, "Função:"), function, hint, Input::Function));
    rows.push(show(lang, item.show_value == 1, Change::ShowFunction));
}

/// O símbolo com que a peça se desenha: o do programa ou os das bibliotecas do utilizador.
pub(super) fn library_rows(
    lang: AppLanguage,
    libraries: &Libraries,
    item: &SchematicItem,
    rows: &mut Vec<Row>,
) {
    let link = item.library.as_ref();
    let now = link.and_then(|l| l.definition());
    let mut choices = Vec::new();
    if !rustsimu_core::symbols::identity::is_drawing(item) {
        let change = Change::Symbol(None);
        choices.push(choice(lang.tr("Do programa"), link.is_none(), change));
    }
    let mut old = false;
    for (library, symbol) in libraries::choices(libraries, item) {
        let id = library.id_of(symbol);
        let mine = now.is_some_and(|d| d.id == id);
        let current = mine && now.is_some_and(|d| d.symbol == *symbol);
        old |= mine && !current;
        let name = format!("{} · {}", library.title(), symbol.title());
        choices.push(choice(name, current, Change::Symbol(Some(id))));
    }
    let label = lang.tr("Símbolo").to_string();
    // De uma biblioteca que não está neste aparelho: o projeto traz o desenho.
    let from_file = link.filter(|_| !old && choices.iter().all(|c| !c.on));
    match (from_file, now) {
        (Some(_), Some(d)) => {
            let change = Change::Symbol(Some(d.id.clone()));
            choices.push(choice(d.symbol.title(), true, change));
        }
        (Some(link), None) => rows.push(Row::Note(format!("{label}: {}", link.key()))),
        _ => {}
    }
    if choices.len() > 1 || (link.is_some() && !choices.is_empty()) {
        rows.push(Row::Choices { label, choices });
    }
    if old {
        let text = "Este símbolo mudou na biblioteca. Toque nele para o atualizar.";
        rows.push(Row::Note(lang.tr(text).to_string()));
    }
}

/// Bornes da peça: os nomes de origem, por ordem.
fn pin_names(item: &SchematicItem) -> Vec<String> {
    if let Some(symbol) = symbols::symbol_of(item) {
        let pins = symbol.pins.iter().take(symbol.named_pins());
        return pins.map(|p| p.default_label.to_string()).collect();
    }
    let element = item
        .symbol_id_or_slug()
        .and_then(|id| canonical::global_dictionary()?.get(id));
    let terminals = element.map(|e| e.terminals.iter().take(9));
    terminals.map_or(Vec::new(), |t| t.map(|t| t.name.clone()).collect())
}

pub(super) fn pin_rows(lang: AppLanguage, e: &Editor, item: &SchematicItem, rows: &mut Vec<Row>) {
    // Pressostatos e conversores de fluidos: só os bornes elétricos.
    let fluid = rustsimu_core::symbols::pneu::svg_editaveis::bornes_editaveis(item);
    if !fluid.is_empty() {
        rows.push(Row::Divider);
        let title = tr(lang, "Numeração dos Bornes (IEC 60947-1 / IEC 81346):");
        rows.push(Row::Heading(title));
        for (i, name) in fluid {
            let label = lang.format("Borne {}:", &[&(i + 1)]);
            let label = label.trim_end_matches(':').to_string();
            rows.push(beside(label, &item.pins[i], name, Input::Pin(i)));
        }
        return;
    }
    let names = pin_names(item);
    if names.is_empty() {
        return;
    }
    rows.push(Row::Divider);
    let title = tr(lang, "Numeração dos Bornes (IEC 60947-1 / IEC 81346):");
    rows.push(Row::Heading(title));
    for (i, name) in names.iter().enumerate().take(item.pins.len()) {
        let label = lang.format("Borne {}:", &[&(i + 1)]);
        let label = label.trim_end_matches(':').to_string();
        rows.push(beside(label, &item.pins[i], name, Input::Pin(i)));
    }
    let preset = |text: &'static str, id: &'static str| {
        let pins = rustsimu_core::editing::properties::iec_pins(id);
        let on = item.pins.iter().zip(pins).all(|(a, b)| a.trim() == *b);
        choice(lang.tr(text), on, Change::IecPins(id))
    };
    let mut presets = Vec::new();
    let native = symbols::symbol_of(item);
    if native.is_some() && symbols::is_power_apparatus(item) {
        rows.push(Row::Note(
            lang.tr("• Ímpares (1, 3, 5 / L1, L2, L3): Entrada de alimentação\n• Pares (2, 4, 6 / T1, T2, T3): Saída para carga/motor")
                .to_string(),
        ));
        if names.first().is_some_and(|n| n == "U1") {
            presets.push(preset("U1, V1, W1, PE", "motor_3p"));
        }
        if names.len() >= 6 {
            presets.push(preset("1-2, 3-4, 5-6", "power_3p"));
            presets.push(preset("L1-T1, L2-T2, L3-T3", "power_3p_phases"));
        } else if names.len() == 2 {
            presets.push(preset("1-2", "power_1p"));
            presets.push(preset("L1-T1", "power_1p_phases"));
        }
    }
    if symbols::is_coil_or_timer_apparatus(item) {
        presets.push(preset("A1-A2 (IEC)", "coil"));
    }
    if item.is_lamp_or_signaling() {
        presets.push(preset("X1-X2 (IEC)", "lamp"));
    }
    if !presets.is_empty() {
        rows.push(Row::Choices {
            label: lang.tr("Predefinições").to_string(),
            choices: presets,
        });
    }
    let kind = native.and_then(|s| symbols::detect_contact_kind(item.tipo, &s.pins));
    if let Some(kind) = kind {
        let now = symbols::detect_current_sequence(&item.pins, kind);
        let used =
            symbols::find_occupied_sequences_for_tag(&e.doc().items, &item.tag, Some(item.id));
        let sequences = (1..=9).map(|digit| {
            let pins = kind.generate_pins(digit).join("-");
            // O asterisco marca as que outro contacto do aparelho já usa.
            let mark = if used.contains(&digit) { " *" } else { "" };
            let change = Change::Sequence(digit);
            choice(format!("{pins}{mark}"), now == Some(digit), change)
        });
        rows.push(Row::Choices {
            label: lang.tr("Predefinições").to_string(),
            choices: sequences.collect(),
        });
        if !used.is_empty() {
            rows.push(Row::Note(
                lang.tr("* já usada por outro contato deste aparelho.")
                    .to_string(),
            ));
        }
    }
    if symbols::is_terminal_item(item) {
        let strips = [
            ("XP (Força)", "-XP"),
            ("XC (Comando)", "-XC"),
            ("XT (Medição)", "-XT"),
            ("X1 (Geral)", "-X1"),
        ];
        rows.push(Row::Choices {
            label: tr(lang, "Régua de Bornes em Painéis (IEC 81346):"),
            choices: strips
                .map(|(name, tag)| {
                    let on = item.tag.trim() == tag;
                    choice(lang.tr(name), on, Change::Tag(tag.to_string()))
                })
                .into(),
        });
        let tag = item.tag.trim();
        let mut actions = Vec::new();
        if !tag.is_empty() {
            let text = lang.format("Renumerar régua '{}'", &[&tag]);
            actions.push((text, Act::Renumber(Some(tag.to_string()))));
        }
        let all = lang.tr("Renumerar Todas (1..N)").to_string();
        actions.push((all, Act::Renumber(None)));
        rows.push(Row::Actions {
            label: tr(lang, "Numeração dos bornes"),
            actions,
        });
    }
}

/// Chave da linha da lista de peças a que a peça pertence.
pub fn part_key(e: &Editor, item: &SchematicItem) -> Option<String> {
    parts::device_key(item, e.pages.iter().flat_map(|p| p.doc.items.iter()))
}

pub(super) fn parts_rows(lang: AppLanguage, e: &Editor, item: &SchematicItem, rows: &mut Vec<Row>) {
    let Some(key) = part_key(e, item) else {
        return;
    };
    let data = e.parts.data(&key);
    rows.push(Row::Divider);
    let title = lang.tr("Lista de peças");
    rows.push(Row::Heading(title.to_string()));
    let part = |label: &'static str, value: &str, hint: &'static str, column| {
        let label = lang.tr(label).to_string();
        text_field(label, value, lang.tr(hint), Input::Part(column))
    };
    let price = part("Preço", &data.price, "0,00", Field::Price);
    let act = |text: &str, act| (lang.tr(text).to_string(), Act::Article(act));
    let actions = if rustsimu_core::model::parts_list::is_article_key(&key) {
        let name = format!("{} {}", data.brand.trim(), data.model.trim());
        let text = match data.title.trim() {
            "" => name.trim().to_string(),
            title => format!("{} · {title}", name.trim()),
        };
        rows.push(Row::Note(text));
        rows.push(Row::Text(price));
        vec![
            act("Trocar...", ArticleAct::Choose),
            act("Remover o artigo", ArticleAct::Remove),
        ]
    } else {
        let brand = part("Marca", &data.brand, "ex: WEG", Field::Brand);
        rows.push(Row::Pair(brand, price));
        let model = part("Modelo", &data.model, "Referência do modelo", Field::Model);
        rows.push(Row::Text(model));
        vec![
            act("Escolher...", ArticleAct::Choose),
            act("Salvar no catálogo", ArticleAct::Keep),
        ]
    };
    let note = lang.tr("Vale para todas as peças iguais na lista.");
    rows.push(Row::Note(note.to_string()));
    rows.push(Row::Actions {
        label: tr(lang, "Catálogo de artigos"),
        actions,
    });
}

/// Linhas do separador "Contactos e ligações": o aparelho a que a peça pertence, os seus
/// contactos em todas as folhas e o que está ligado a cada borne.
pub fn links(lang: AppLanguage, e: &Editor, item: &SchematicItem) -> Vec<Row> {
    let mut rows = Vec::new();
    let Some(ctx) = xref::analyze_element_xref(item.id, &e.pages, e.active, e.doc()) else {
        return vec![Row::Note(
            lang.tr("Componente sem bornes elétricos configurados.")
                .to_string(),
        )];
    };
    let link = |s: &xref::XrefItemSummary| {
        let pins: Vec<&str> = s.pins.iter().map(|p| p.trim()).collect();
        let pins: Vec<&str> = pins.into_iter().filter(|p| !p.is_empty()).collect();
        Row::Link {
            text: format!("{} · {}", s.tag.trim(), lang.tr(&s.symbol_name)),
            detail: match pins.as_slice() {
                [] => s.grid_ref.clone(),
                _ => format!("{} · {}", s.grid_ref, pins.join("-")),
            },
            page: s.page_index,
            id: s.id,
        }
    };
    if let Some(parent) = &ctx.parent_apparatus {
        rows.push(Row::Heading(lang.tr("Aparelho principal").to_string()));
        rows.push(link(parent));
    }
    if !ctx.sibling_contacts.is_empty() {
        let title = lang.tr("Aparelho e contatos entre folhas");
        rows.push(Row::Heading(title.to_string()));
        rows.extend(ctx.sibling_contacts.iter().map(link));
    }
    let title = lang.tr("Ligações Elétricas dos Bornes (Série / Paralelo)");
    rows.push(Row::Heading(title.to_string()));
    if ctx.pin_connections.is_empty() {
        let note = lang.tr("Componente sem bornes elétricos configurados.");
        rows.push(Row::Note(note.to_string()));
    }
    for pin in &ctx.pin_connections {
        let name = lang.format("Borne {}:", &[&pin.pin_label]);
        if pin.targets.is_empty() {
            let open = lang.tr("[Aberto / Não Conectado]");
            rows.push(Row::Note(format!("{name} {open}")));
            continue;
        }
        rows.push(Row::Note(name));
        rows.extend(pin.targets.iter().map(|t| Row::Link {
            text: format!(
                "{} : {} · {}",
                t.tag.trim(),
                t.pin_label,
                lang.tr(&t.symbol_name)
            ),
            detail: format!("{} · {}", lang.tr(t.conn_type.badge_label()), t.grid_ref),
            page: e.active,
            id: t.item_id,
        }));
    }
    rows
}
