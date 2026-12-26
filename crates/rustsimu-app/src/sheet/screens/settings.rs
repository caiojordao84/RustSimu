//! As propriedades do projeto e a janela "Exibir...".

use super::{choice, field, open_form, toggle, Form};
use crate::app::state::State;
use crate::sheet::pages::pages_edited;
use crate::{AppWindow, FormField};
use rustsimu_core::model::GridDensity;
use rustsimu_core::project::wires::WIRE_THICKNESSES;
use rustsimu_core::sheet::pages::SHEET_BACKGROUNDS;
use rustsimu_core::text::i18n::AppLanguage;

/// Campos do carimbo comuns a todas as folhas.
const PROJECT_TEXTS: [&str; 4] = [
    "Título do projeto",
    "Entidade / Cliente:",
    "Autor / Projetista:",
    "Revisão / Assinatura Técnica:",
];

pub fn ask_project(ui: &AppWindow, s: &mut State) {
    let info = rustsimu_core::sheet::pages::ProjectInfo::of(&s.editor.pages, s.editor.active);
    let values = [&info.title, &info.entity, &info.author, &info.revision];
    let mut fields: Vec<FormField> = PROJECT_TEXTS
        .iter()
        .zip(values)
        .map(|(label, value)| field(s, label, value))
        .collect();
    let w = s.editor.wiring;
    fields.extend([
        toggle(
            s,
            "Autoconectar fios ao posicionar sobre terminais",
            w.connect,
        ),
        toggle(
            s,
            "Desconectar fios automaticamente ao mover elementos",
            w.disconnect,
        ),
        toggle(
            s,
            "Habilitar salvamento automático de segurança",
            s.auto_save,
        ),
    ]);
    open_form(ui, s, Form::Project, "Propriedades do projeto", fields);
}

/// Uma linha da janela "Configurações", pela ordem em que aparece.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Setting {
    Language,
    Theme,
    AutoSave,
    Grid,
    Snap,
    Density,
    TextGrid,
    Background,
    Guides,
    Cells,
    Headers,
    Crosshair,
    Texts,
    PinNumbers,
    Cajetin,
    Thickness,
    Library,
    SheetOnly,
}

const SETTINGS: [Setting; 18] = [
    Setting::Language,
    Setting::Theme,
    Setting::AutoSave,
    Setting::Grid,
    Setting::Snap,
    Setting::Density,
    Setting::TextGrid,
    Setting::Background,
    Setting::Guides,
    Setting::Cells,
    Setting::Headers,
    Setting::Crosshair,
    Setting::Texts,
    Setting::PinNumbers,
    Setting::Cajetin,
    Setting::Thickness,
    Setting::Library,
    Setting::SheetOnly,
];

/// Configurações...: língua, tema, gravação automática e o que o menu Exibir do
/// computador tem, numa janela.
pub fn ask_view(ui: &AppWindow, s: &mut State) {
    let tr = |key: &str| s.lang.tr(key).to_string();
    let g = s.look.grid;
    let fields = SETTINGS
        .iter()
        .map(|setting| match setting {
            Setting::Language => {
                let names = std::iter::once(tr("Idioma do sistema"))
                    .chain(AppLanguage::ALL.iter().map(|l| l.label().to_string()))
                    .collect();
                let chosen = s
                    .saved_language()
                    .and_then(|l| AppLanguage::ALL.iter().position(|o| *o == l))
                    .map_or(0, |i| i + 1);
                choice(s, "Idioma", names, chosen)
            }
            Setting::Theme => {
                let themes = ["Tema do sistema", "Tema claro", "Tema escuro"].map(tr);
                choice(s, "Tema", themes.into(), ui.app().get_theme_mode() as usize)
            }
            Setting::AutoSave => toggle(
                s,
                "Habilitar salvamento automático de segurança",
                s.auto_save,
            ),
            Setting::Grid => toggle(s, "Mostrar grade", g.show),
            Setting::Snap => toggle(s, "Ajustar à grade", s.editor.grid_snap),
            Setting::Density => {
                let names = GridDensity::ALL.map(|d| tr(d.short_label())).into();
                let at = GridDensity::ALL.iter().position(|d| *d == g.density);
                choice(s, "Espaçamento da grade", names, at.unwrap_or(1))
            }
            Setting::TextGrid => toggle(s, "Grade de texto", g.text),
            Setting::Background => {
                let names = SHEET_BACKGROUNDS.map(|(_, name)| tr(name)).into();
                let at = crate::sheet::view::background_index(s);
                choice(s, "Fundo da folha", names, at)
            }
            Setting::Guides => toggle(s, "Guias de alinhamento", g.guides),
            Setting::Cells => toggle(s, "Limites das células", g.cells),
            Setting::Headers => toggle(s, "Cabeçalhos sempre visíveis", g.headers),
            Setting::Crosshair => toggle(s, "Mira em toda a folha", g.crosshair),
            Setting::Texts => toggle(s, "TAGs e textos", g.texts),
            Setting::PinNumbers => toggle(s, "Números dos bornes", g.pin_numbers),
            Setting::Cajetin => toggle(s, "Carimbo da folha", g.cajetin),
            Setting::Thickness => {
                let names = WIRE_THICKNESSES.map(|(_, name)| tr(name)).into();
                let at = WIRE_THICKNESSES
                    .iter()
                    .position(|(l, _)| *l == s.doc().settings.line_thickness)
                    .unwrap_or(WIRE_THICKNESSES.len() - 1);
                choice(s, "Espessura dos fios", names, at)
            }
            Setting::Library => toggle(s, "Biblioteca", g.library),
            Setting::SheetOnly => toggle(s, "Apenas a folha", ui.app().get_sheet_only()),
        })
        .collect();
    open_form(ui, s, Form::View, "Configurações gerais", fields);
}

pub(super) fn accept_view(ui: &AppWindow, s: &mut State, fields: &[FormField]) {
    use crate::sheet::view::{apply, Choice};
    let mut language = None;
    for (setting, field) in SETTINGS.iter().zip(fields) {
        let on = field.choice == 1;
        let at = usize::try_from(field.choice).unwrap_or(0);
        let g = &mut s.look.grid;
        match setting {
            Setting::Language => language = Some(at),
            Setting::Theme => {
                let mode = field.choice.clamp(0, 2);
                if mode != ui.app().get_theme_mode() {
                    ui.app().set_theme_mode(mode);
                    crate::sheet::view::theme_picked(ui, s);
                }
            }
            Setting::AutoSave => s.auto_save = on,
            Setting::Grid => g.show = on,
            Setting::Snap => s.editor.grid_snap = on,
            Setting::Density => g.density = GridDensity::ALL[at.min(2)],
            Setting::TextGrid => g.text = on,
            // O fundo é do projeto e desfaz-se; o resto é uma preferência.
            Setting::Background => {
                if at != crate::sheet::view::background_index(s) {
                    let index = at.min(SHEET_BACKGROUNDS.len() - 1);
                    apply(ui, s, Choice::Background(index));
                }
            }
            Setting::Guides => g.guides = on,
            Setting::Cells => g.cells = on,
            Setting::Headers => g.headers = on,
            Setting::Crosshair => g.crosshair = on,
            Setting::Texts => g.texts = on,
            Setting::PinNumbers => g.pin_numbers = on,
            Setting::Cajetin => g.cajetin = on,
            Setting::Thickness => {
                let level = WIRE_THICKNESSES[at.min(WIRE_THICKNESSES.len() - 1)].0;
                if level != s.doc().settings.line_thickness {
                    apply(ui, s, Choice::Thickness(level));
                }
            }
            Setting::Library => g.library = on,
            Setting::SheetOnly => {
                if on != ui.app().get_sheet_only() {
                    apply(ui, s, Choice::SheetOnly(on));
                }
            }
        }
    }
    s.save_editing();
    crate::sheet::view::show(ui, s);
    crate::sheet::draw::redraw(ui, s, true);
    // A língua por último: refaz os textos da interface.
    if let Some(at) = language {
        let saved = s
            .saved_language()
            .and_then(|l| {
                rustsimu_core::text::i18n::AppLanguage::ALL
                    .iter()
                    .position(|o| *o == l)
            })
            .map_or(0, |i| i + 1);
        if at != saved {
            let picked = at
                .checked_sub(1)
                .and_then(|i| rustsimu_core::text::i18n::AppLanguage::ALL.get(i).copied());
            s.set_language(picked);
            crate::app::language::language_changed(ui, s);
        }
    }
}

pub(super) fn accept_project(ui: &AppWindow, s: &mut State, fields: &[FormField]) {
    let text = |i: usize| fields[i].value.to_string();
    let info = rustsimu_core::sheet::pages::ProjectInfo {
        title: text(0),
        entity: text(1),
        author: text(2),
        revision: text(3),
    };
    s.editor.wiring.connect = fields[4].choice == 1;
    s.editor.wiring.disconnect = fields[5].choice == 1;
    s.auto_save = fields[6].choice == 1;
    s.save_editing();
    crate::sheet::edit::wiring_shown(ui, s);
    if s.editor.set_project_info(&info) {
        pages_edited(ui, s, (usize::MAX, 0));
    }
    let count = s.editor.pages.len();
    let text = s.lang.format(
        "Propriedades globais aplicadas a todas as {} folhas do projeto.",
        &[&count],
    );
    ui.app().set_status(text.into());
}
