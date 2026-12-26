//! A legenda da folha: a janela onde se escolhe um modelo e o editor em tabela. As regras estão em
//! [`rustsimu_core::sheet::title_block`]; aqui leva-se o que se tocou e mostra-se o que ele responde.

mod change;
mod fields;
mod files;
mod show;

use std::collections::HashMap;
use std::path::Path;
use std::rc::Rc;
use std::sync::Arc;

use change::{choose, insert_field, pick, pressed, typed};
use fields::{entries, Entry};
use files::{delete, file_picked, free_name, hand_over, pick_file, Picking};
use show::refresh;
use slint::{ComponentHandle, ModelRc, SharedPixelBuffer, VecModel};

use crate::app::link::{on, Link};
use crate::app::state::State;
use crate::sheet::edit::edited;
use crate::{AppWindow, BlockLine, BlockLogo, BlockPlate, BlockRow, BlockRule, BlockText, Blocks};
use rustsimu_core::base::scene::Picture;
use rustsimu_core::model::title_block::Template;
use rustsimu_core::sheet::title_block::editor::Editor;
use rustsimu_core::sheet::title_block::{layout_in, room, sample, Layout, Shelf};
use rustsimu_core::text::i18n::AppLanguage;

pub use change::op;
pub use fields::{choice, choices};
pub use files::received;

struct Open {
    editor: Editor,
    /// O nome que tem na pasta do utilizador; vazio, ainda lá não está.
    known_as: String,
    /// Como era ao abrir ou ao salvar pela última vez: as folhas que o têm passam para o novo.
    original: Option<Arc<Template>>,
    /// Um modelo novo pode salvar-se logo, mesmo sem mudar nada.
    fresh: bool,
    /// A que folhas se dá ao salvar: à que está à vista, a todas ou a nenhuma.
    scope: i32,
    /// O texto da célula antes de se começar a escrever, para o Esc.
    before: Option<String>,
    /// Escolheu-se "Logotipo" numa célula que ainda não tem nenhum.
    wants_logo: bool,
    message: String,
}

/// Os modelos do utilizador, a janela de os escolher e o que está aberto no editor.
#[derive(Default)]
pub struct Bench {
    pub shelf: Shelf,
    entries: Vec<Entry>,
    picking: Option<Picking>,
    open: Option<Open>,
    /// Ao fechar o editor, sai-se do programa.
    leaving: bool,
    pictures: HashMap<u64, slint::Image>,
    rules: Rc<VecModel<BlockRule>>,
    texts: Rc<VecModel<BlockText>>,
    plates: Rc<VecModel<BlockPlate>>,
    columns: Rc<VecModel<BlockLine>>,
    lines: Rc<VecModel<BlockLine>>,
    logos: Rc<VecModel<BlockLogo>>,
}

impl Bench {
    pub fn is_modified(&self) -> bool {
        self.open.as_ref().is_some_and(|o| o.editor.is_changed())
    }

    fn image(&mut self, picture: &Picture) -> slint::Image {
        let made = || {
            slint::Image::from_rgba8(SharedPixelBuffer::clone_from_slice(
                &picture.rgba,
                picture.width,
                picture.height,
            ))
        };
        self.pictures.entry(picture.id).or_insert_with(made).clone()
    }

    fn pieces(&mut self, layout: &Layout) -> (Vec<BlockRule>, Vec<BlockText>, Vec<BlockPlate>) {
        let rules = layout.rules.iter().map(|[x0, y0, x1, y1]| BlockRule {
            x: *x0,
            y: *y0,
            w: x1 - x0,
            h: y1 - y0,
        });
        let texts = layout.labels.iter().map(|l| BlockText {
            text: l.text.as_str().into(),
            x: l.x,
            y: l.y,
            size: l.size,
            align: l.align as i32,
            bold: l.bold,
            // Um campo por preencher só mostra o nome.
            faint: l.caption || l.text.contains('{'),
        });
        let (rules, texts) = (rules.collect(), texts.collect());
        let plates = layout.plates.iter().map(|p| {
            let [x, y, w, h] = p.area;
            BlockPlate {
                picture: self.image(&p.picture),
                x,
                y,
                w,
                h,
            }
        });
        (rules, texts, plates.collect())
    }
}

/// Lê os modelos do utilizador da pasta da aplicação.
pub fn start(ui: &AppWindow, s: &mut State) {
    if let Some(dir) = s.folders.private.as_ref().map(|p| p.join("carimbos")) {
        s.blocks.shelf = Shelf::open(dir);
    }
    let g = ui.global::<Blocks>();
    let b = &s.blocks;
    g.set_rules(b.rules.clone().into());
    g.set_texts(b.texts.clone().into());
    g.set_plates(b.plates.clone().into());
    g.set_columns(b.columns.clone().into());
    g.set_lines(b.lines.clone().into());
    g.set_logos(b.logos.clone().into());
}

/// O nome com que um modelo se mostra.
fn name_of(lang: AppLanguage, template: &Template) -> String {
    match template.ours {
        true => lang.tr(&template.name).to_string(),
        false => template.name.clone(),
    }
}

fn say(ui: &AppWindow, text: impl Into<slint::SharedString>) {
    ui.global::<Blocks>().set_message(text.into());
}

/// O resultado de entregar um ficheiro, se a janela está aberta: a barra de estado está tapada.
#[cfg(not(target_os = "android"))]
pub fn report(ui: &AppWindow, text: &str) {
    if ui.global::<Blocks>().get_open() {
        say(ui, text);
    }
}

pub fn show(ui: &AppWindow, s: &mut State) {
    if s.running {
        return;
    }
    s.blocks.shelf.reload();
    s.blocks.picking = None;
    say(ui, "");
    list(ui, s, None);
    let g = ui.global::<Blocks>();
    g.set_deleting(false);
    g.set_open(true);
}

/// Refaz a lista; fica escolhido o modelo do utilizador com o nome `pick` ou o da folha.
fn list(ui: &AppWindow, s: &mut State, pick: Option<&str>) {
    let lang = s.lang;
    s.blocks.entries = entries(&s.blocks.shelf, &s.editor.pages, lang);
    let wide = room(s.doc());
    let mut rows = Vec::new();
    for entry in s.blocks.entries.clone() {
        let current = entry.is_of(s.doc());
        let origin = match &entry {
            Entry::None => "",
            Entry::Style(_) | Entry::Ready(_) => lang.tr("Do programa"),
            Entry::Project(_) => lang.tr("Do projeto"),
            Entry::Own(_) => lang.tr("Meu"),
        };
        let mut row = BlockRow {
            name: lang.tr("Sem carimbo").into(),
            origin: origin.into(),
            current,
            none: true,
            own: matches!(entry, Entry::Own(_)),
            ours: matches!(entry, Entry::Style(_) | Entry::Ready(_)),
            ..Default::default()
        };
        if let Some(t) = entry.template() {
            let doc = sample(s.doc(), t, lang);
            let layout = layout_in(t, &doc, (0.0, 0.0), t.width_in(wide), lang);
            let (rules, texts, plates) = s.blocks.pieces(&layout);
            row = BlockRow {
                name: name_of(lang, t).into(),
                none: false,
                wide: layout.area[2],
                tall: layout.area[3],
                rules: ModelRc::new(VecModel::from(rules)),
                texts: ModelRc::new(VecModel::from(texts)),
                plates: ModelRc::new(VecModel::from(plates)),
                ..row
            };
        }
        rows.push(row);
    }
    let named = |name: &str| {
        (s.blocks.entries.iter()).position(|e| matches!(e, Entry::Own(t) if t.name == name))
    };
    let chosen = pick
        .and_then(named)
        .or_else(|| rows.iter().position(|r| r.current))
        .unwrap_or(0);
    let g = ui.global::<Blocks>();
    g.set_rows(ModelRc::new(VecModel::from(rows)));
    g.set_chosen(chosen as i32);
}

fn chosen(ui: &AppWindow, s: &State) -> Option<Entry> {
    let i = ui.global::<Blocks>().get_chosen();
    s.blocks.entries.get(usize::try_from(i).ok()?).cloned()
}

fn close(ui: &AppWindow, s: &mut State) {
    s.blocks.picking = None;
    ui.global::<Blocks>().set_open(false);
}

/// Dá o modelo escolhido à folha à vista ou a todas.
fn apply(ui: &AppWindow, s: &mut State, all: bool) {
    let Some(entry) = chosen(ui, s) else {
        return;
    };
    let count = give(ui, s, all, &entry);
    close(ui, s);
    let text = match (count, all) {
        (0, _) => s.lang.tr("As folhas já tinham este carimbo.").to_string(),
        (_, false) => s.lang.tr("Carimbo da folha mudado.").to_string(),
        (n, true) => s.lang.format("Carimbo mudado em {} folhas.", &[&n]),
    };
    ui.app().set_status(text.into());
}

/// Devolve quantas folhas mudaram.
fn give(ui: &AppWindow, s: &mut State, all: bool, entry: &Entry) -> usize {
    let active = s.editor.active;
    let mut count = 0;
    let changed = s.editor.edit_pages(|pages| {
        for (i, page) in pages.iter_mut().enumerate() {
            if (all || i == active) && entry.give(&mut page.doc) {
                count += 1;
            }
        }
        count > 0
    });
    if changed {
        s.editor.modified = true;
        edited(ui, s);
    }
    count
}

fn edit_chosen(ui: &AppWindow, s: &mut State) {
    let Some(entry) = chosen(ui, s) else {
        return;
    };
    let lang = s.lang;
    let open = match &entry {
        Entry::None => return,
        Entry::Style(_) | Entry::Ready(_) => {
            let Some(t) = entry.template() else {
                return;
            };
            let copy = t.localized(lang, free_name(s, &name_of(lang, t)));
            (copy, String::new(), None)
        }
        Entry::Project(t) => ((**t).clone(), String::new(), Some(t.clone())),
        Entry::Own(t) => ((**t).clone(), t.name.clone(), Some(t.clone())),
    };
    begin(ui, s, open.0, open.1, open.2);
}

fn begin(
    ui: &AppWindow,
    s: &mut State,
    template: Template,
    known_as: String,
    original: Option<Arc<Template>>,
) {
    s.blocks.open = Some(Open {
        editor: Editor::new(template),
        fresh: known_as.is_empty(),
        known_as,
        original,
        scope: 0,
        before: None,
        wants_logo: false,
        message: String::new(),
    });
    let g = ui.global::<Blocks>();
    g.set_asking(false);
    g.set_zoom(1.0);
    refresh(ui, s, None);
    g.set_editing(true);
    close(ui, s);
}

fn leave(ui: &AppWindow, s: &mut State) {
    s.blocks.open = None;
    s.blocks.pictures.clear();
    let g = ui.global::<Blocks>();
    g.set_asking(false);
    g.set_editing(false);
    if std::mem::take(&mut s.blocks.leaving) {
        crate::app::open::start_quit(ui, s);
    }
}

/// Vai-se sair do programa: com um modelo por salvar, pergunta-se primeiro. Diz se se pode sair já.
pub fn may_leave(ui: &AppWindow, s: &mut State) -> bool {
    if !s.blocks.is_modified() {
        return true;
    }
    s.blocks.leaving = true;
    ui.global::<Blocks>().set_asking(true);
    false
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    let g = ui.global::<Blocks>();
    on!(g, link, on_show, |ui, s| show(ui, s));
    on!(g, link, on_close, |ui, s| close(ui, s));
    on!(g, link, on_apply, |ui, s, all| apply(ui, s, all));
    on!(g, link, on_edit, |ui, s| edit_chosen(ui, s));
    on!(g, link, on_blank, |ui, s| {
        let name = free_name(s, s.lang.tr("Carimbo novo"));
        begin(ui, s, Template::blank(name), String::new(), None);
    });
    on!(g, link, on_import, |ui, s| pick_file(
        ui,
        s,
        Picking::Template
    ));
    on!(g, link, on_import_logo, |ui, s| pick_file(
        ui,
        s,
        Picking::Logo
    ));
    on!(g, link, on_file_picked, |ui, s, path| {
        file_picked(ui, s, Path::new(path.as_str()))
    });
    on!(g, link, on_hand_over, |ui, s| hand_over(ui, s));
    on!(g, link, on_delete, |ui, s| delete(ui, s));
    on!(g, link, on_op, |ui, s, what| op(ui, s, what));
    on!(g, link, on_pick, |ui, s, what, value| pick(
        ui, s, what, value
    ));
    on!(g, link, on_typed, |ui, s, entry, text| typed(
        ui, s, entry, &text
    ));
    on!(g, link, on_insert_field, |ui, s, i, at| {
        insert_field(ui, s, i.max(0) as usize, at)
    });
    on!(g, link, on_pick_column, |ui, s, i, extend| {
        choose(ui, s, |e| e.select_column(i.max(0) as usize, extend))
    });
    on!(g, link, on_pick_row, |ui, s, i, extend| {
        choose(ui, s, |e| e.select_row(i.max(0) as usize, extend))
    });
    on!(g, link, on_pressed, |ui, s, x, y, extend, keep| pressed(
        ui, s, x, y, extend, keep
    ));
    on!(g, link, on_dragged, |ui, s, x, y| pressed(
        ui, s, x, y, true, false
    ));
    on!(g, link, on_column_dragged, |ui, s, i, x| {
        let wide = room(s.doc());
        choose(ui, s, |e| {
            let total = e.template().width_in(wide);
            e.drag_column(i.max(0) as usize, x, total);
        })
    });
    on!(g, link, on_row_dragged, |ui, s, i, y| {
        choose(ui, s, |e| e.drag_row(i.max(0) as usize, y))
    });
    g.on_printable(|text| {
        // As setas e as outras teclas chegam como caracteres da zona de uso privado.
        let key = |c: char| c.is_control() || ('\u{E000}'..='\u{F8FF}').contains(&c);
        !text.is_empty() && !text.chars().any(key)
    });
}

#[cfg(test)]
mod tests;
