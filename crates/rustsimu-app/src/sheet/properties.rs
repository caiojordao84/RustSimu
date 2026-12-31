//! O painel de propriedades: o que mostra de cada peça e o que muda ao tocar-lhe.
//!
//! As linhas são dados simples; o Slint só as desenha. As regras de cada alteração são
//! as do núcleo (`rustsimu_core::editing::properties`), as mesmas do programa do computador.

mod details;
mod drawing;
mod electric;
mod fluids;
mod params;
mod ruler;

use details::{library_rows, name_rows, parts_rows, pin_rows};
use drawing::{cable_rows, color_rows, shape_rows, table_rows, text_rows, wire_rows};
use electric::{loose_contact_rows, special_rows};
use params::param_rows;
use ruler::ruler_rows;

use crate::sheet::editor::Editor;
use rustsimu_core::editing::properties::{ActuatorTag, Change};
use rustsimu_core::library::libraries::Libraries;
use rustsimu_core::model::SchematicItem;
use rustsimu_core::project::cables::CableChange;
use rustsimu_core::project::numbering::{self, WireChange};
use rustsimu_core::project::parts::Field;
use rustsimu_core::project::xref;
use rustsimu_core::symbols::pneu::regua;
use rustsimu_core::symbols::pneu::valvula::ConfigValvula;
use rustsimu_core::text::i18n::AppLanguage;

pub use details::{links, part_key};

/// Campo de texto do painel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Tag,
    Function,
    Value,
    Pin(usize),
    TimerBase,
    TimerOff,
    Actuator(ActuatorTag),
    Pressure,
    Flow,
    Text,
    /// Um ajuste declarado da peça, pela chave.
    Param(&'static str),
    ValveName,
    ValveFlow,
    ArcStart,
    ArcSweep,
    /// Número de um fio; vale para todo o potencial.
    WireNumber,
    WireSection,
    WireLength,
    /// O nome é só deste traço; o resto é do cabo.
    CableName,
    CableKind,
    CableLength,
    /// Coluna da lista de peças; vale para todas as peças iguais.
    Part(Field),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ArticleAct {
    Choose,
    /// Guardar no catálogo o que está escrito.
    Keep,
    Remove,
}

/// O que um toque no painel faz.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    Change(Change),
    /// Mostra outra peça, noutra folha se for preciso.
    Go(usize, i32),
    /// O artigo do catálogo do aparelho.
    Article(ArticleAct),
    /// Renumera 1..N a régua com esta TAG, ou todas.
    Renumber(Option<String>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub text: String,
    pub on: bool,
    /// Amostra de cor, em vez de texto.
    pub color: Option<u32>,
    pub change: Change,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextField {
    pub label: String,
    pub value: String,
    pub hint: String,
    pub input: Input,
    /// O nome fica ao lado do campo, e não por cima.
    pub beside: bool,
    /// Nome comprido, em várias linhas, com um campo pequeno ao lado.
    pub long_label: bool,
}

/// Uma faixa: o que diz, e as cores que pode ter. Sem nenhuma ligada, nenhuma diz o valor dela.
#[derive(Debug, Clone, PartialEq)]
pub struct Band {
    pub name: String,
    pub choices: Vec<Choice>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    Heading(String),
    Divider,
    Note(String),
    Text(TextField),
    /// Dois campos curtos lado a lado.
    Pair(TextField, TextField),
    Check {
        label: String,
        on: bool,
        change: Change,
    },
    Choices {
        label: String,
        choices: Vec<Choice>,
    },
    /// As faixas de cor de uma resistência.
    Bands(Vec<Band>),
    /// Os botões − e + de um valor, com ele no meio.
    Stepper {
        value: String,
        choices: Vec<Choice>,
    },
    /// Botões que fazem alguma coisa ao projeto, e não só à peça.
    Actions {
        label: String,
        actions: Vec<(String, Act)>,
    },
    /// Uma ligação ou um contacto; tocar leva até lá.
    Link {
        text: String,
        detail: String,
        page: usize,
        id: i32,
    },
}

/// Traduz e tira os dois pontos: aqui o nome fica por cima do campo.
fn tr(lang: AppLanguage, key: &'static str) -> String {
    lang.tr(key).trim_end_matches(':').to_string()
}

fn text_field(label: String, value: &str, hint: &str, input: Input) -> TextField {
    TextField {
        label,
        value: value.to_string(),
        hint: hint.to_string(),
        input,
        beside: false,
        long_label: false,
    }
}

fn field(label: String, value: &str, hint: &str, input: Input) -> Row {
    Row::Text(text_field(label, value, hint, input))
}

fn beside(label: String, value: &str, hint: &str, input: Input) -> Row {
    Row::Text(TextField {
        beside: true,
        ..text_field(label, value, hint, input)
    })
}

fn choice(text: impl Into<String>, on: bool, change: Change) -> Choice {
    Choice {
        text: text.into(),
        on,
        color: None,
        change,
    }
}

fn swatch(rgb: u32, name: &str, on: bool, change: Change) -> Choice {
    Choice {
        color: Some(rgb),
        ..choice(name, on, change)
    }
}

/// Nome da peça, para o topo do painel.
pub fn title(lang: AppLanguage, item: &SchematicItem) -> String {
    let shape = match item.tipo {
        1 => Some("Linha Gráfica"),
        2 | 4 => Some("Retângulo"),
        3 | 5 => Some("Círculo / Elipse"),
        9 => Some("Imagem"),
        10 => Some("Arco"),
        rustsimu_core::model::TABELA_DE_PECAS => Some("Tabela de peças"),
        rustsimu_core::model::CABO => Some("Cabo"),
        _ => None,
    };
    if let Some(name) = shape {
        lang.tr(name).to_string()
    } else if item.tipo == 8 {
        lang.tr("Texto").to_string()
    } else if item.is_oil_tube() {
        lang.tr("Tubo de óleo").to_string()
    } else if item.is_tube() {
        lang.tr("Tubo de ar").to_string()
    } else if item.is_signal() {
        lang.tr("Linha de sinal").to_string()
    } else if item.is_wire() {
        lang.tr("Fio").to_string()
    } else if rustsimu_core::symbols::symbols_retired::is_retired_item(item) {
        lang.format("{} (sem suporte, apenas desenho)", &[&lang.part_name(item)])
    } else {
        lang.part_name(item)
    }
}

/// Número da peça e onde está, como na régua da folha.
pub fn place(e: &Editor, item: &SchematicItem) -> String {
    let at = xref::format_grid_ref_doc(e.active, item.x1 as f32, item.y1 as f32, e.doc());
    format!("#{} · {at}", item.id)
}

/// Há alguma coisa para mostrar deste elemento?
pub fn has_properties(item: &SchematicItem) -> bool {
    !item.is_junction()
}

/// Linhas do separador "Propriedades".
pub fn rows(
    lang: AppLanguage,
    e: &Editor,
    libraries: &Libraries,
    item: &SchematicItem,
) -> Vec<Row> {
    let mut rows = Vec::new();
    if item.tipo == 8 {
        text_rows(lang, item, &mut rows);
        color_rows(lang, item, &mut rows);
    } else if item.is_parts_table() {
        table_rows(lang, item, &mut rows);
    } else if item.is_cable() {
        cable_rows(lang, e, item, &mut rows);
        parts_rows(lang, e, item, &mut rows);
    } else if item.is_graphic() {
        shape_rows(lang, item, &mut rows);
    } else if item.is_wire() {
        wire_rows(lang, e, item, &mut rows);
    } else if regua::e_regua(item) {
        ruler_rows(lang, e, item, &mut rows);
    } else {
        name_rows(lang, item, &mut rows);
        loose_contact_rows(lang, e, item, &mut rows);
        special_rows(lang, item, &mut rows);
        param_rows(lang, item, &mut rows);
        library_rows(lang, libraries, item, &mut rows);
        pin_rows(lang, e, item, &mut rows);
        parts_rows(lang, e, item, &mut rows);
    }
    rows
}

fn show(lang: AppLanguage, on: bool, change: fn(bool) -> Change) -> Row {
    Row::Check {
        label: lang.tr("Exibir no esquema").to_string(),
        on,
        change: change(!on),
    }
}

/// A alteração que um texto escrito faz; `None` nas colunas da lista de peças.
pub fn change_for(input: Input, item: &SchematicItem, text: String) -> Option<Change> {
    let valve = |edit: &dyn Fn(&mut ConfigValvula)| {
        let mut cfg = ConfigValvula::de_codigo(item.symbol_id_or_slug()?)?;
        edit(&mut cfg);
        Some(Change::Valve(cfg.codigo()))
    };
    match input {
        Input::Tag => Some(Change::Tag(text)),
        Input::WireSection => Some(Change::Wire(WireChange::Section(text))),
        Input::WireLength => {
            let cm = numbering::parse_length(&text)?;
            Some(Change::Wire(WireChange::Length((cm > 0).then_some(cm))))
        }
        Input::CableName => Some(Change::Cable(CableChange::Name(text))),
        Input::CableKind => Some(Change::Cable(CableChange::Kind(text))),
        Input::CableLength => {
            let cm = numbering::parse_length(&text)?;
            Some(Change::Cable(CableChange::Length((cm > 0).then_some(cm))))
        }
        Input::Function => Some(Change::Function(text)),
        Input::Value => Some(Change::Value(text)),
        Input::Pin(i) => Some(Change::Pin(i, text)),
        Input::TimerBase => Some(Change::TimerBase(text)),
        Input::TimerOff => Some(Change::TimerOffBase(text)),
        Input::Actuator(tag) => Some(Change::ActuatorTag(tag, text)),
        Input::Pressure => Some(Change::Pressure(text)),
        Input::Flow => Some(Change::Flow(text)),
        Input::Param(key) => Some(Change::Param(key, text)),
        Input::Text => Some(Change::Text(text)),
        Input::ValveName => {
            valve(&|c| c.descricao = (!text.trim().is_empty()).then(|| text.clone()))
        }
        Input::ValveFlow => {
            let digits: String = text.chars().filter(char::is_ascii_digit).collect();
            let flow = digits.parse::<u32>().unwrap_or(0).min(5000);
            valve(&|c| c.caudal_lpm = flow)
        }
        Input::ArcStart => Some(Change::ArcStart(text)),
        Input::ArcSweep => Some(Change::ArcSweep(text)),
        // Mudam mais do que esta peça: quem os aplica é o painel.
        Input::Part(_) | Input::WireNumber => None,
    }
}

#[cfg(test)]
mod tests;
