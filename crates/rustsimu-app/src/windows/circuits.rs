//! Os blocos prontos: a janela onde se escolhem, guardar a seleção como bloco e o desenho deles.
//! O que um bloco é, e como entra na folha, está em [`rustsimu_core::editing::circuits`].

use crate::app::link::{on, Link};
use std::path::Path;
use std::sync::Arc;

use slint::{ComponentHandle, Image, ModelRc, SharedString, VecModel};

use crate::app::state::{Last, State};
use crate::sheet::editor::{Held, Tool};
use crate::sheet::screens::{self, Form};
use crate::sheet::{export_piece, Look};
use crate::{AppWindow, CircuitDevice, CircuitRow, Circuits, WirePiece};
use rustsimu_core::base::shelf::Kept;
use rustsimu_core::editing::circuits::{
    self, gallery, Card, Circuit, Device, Filling, Ready, Shelf,
};
use rustsimu_core::export::render_svg_to_fit;
use rustsimu_core::library::matches_part;
use rustsimu_core::model::page::SVG_SCALE;
use rustsimu_core::model::SchematicDocument;
use rustsimu_core::text::i18n::AppLanguage;

/// O tamanho dos desenhos, em pontos do ecrã.
const ICON: (f32, f32) = (56.0, 44.0);
const PICTURE: (f32, f32) = (560.0, 264.0);
const FORM_PICTURE: (f32, f32) = (392.0, 172.0);
/// O maior lado do desenho que anda com o rato, em píxeis.
const GHOST: f32 = 2000.0;

/// Um bloco à escolha: do utilizador ou do programa, este já na língua dele.
#[derive(Debug, Clone)]
pub struct Entry {
    pub ready: Ready,
    pub own: bool,
}

impl PartialEq for Entry {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.ready, &other.ready)
    }
}

impl Entry {
    pub fn name(&self) -> &str {
        &self.ready.card.name
    }

    pub fn matches(&self, query: &str) -> bool {
        let card = &self.ready.card;
        let texts = [&card.name, &card.group, &card.description];
        texts.iter().any(|t| matches_part(t, query))
    }
}

/// O desenho que anda com o rato: de que bloco é e a área da folha que ocupa.
struct Ghost {
    held: Held,
    dark: bool,
    /// Píxeis por unidade da folha.
    fine: u32,
    area: [f32; 4],
    image: Image,
}

/// Quanto se espera, sem se escrever, para refazer o desenho.
const PAUSE: std::time::Duration = std::time::Duration::from_millis(250);

/// O que a janela mostra e os blocos do utilizador.
#[derive(Default)]
pub struct Bench {
    pub shelf: Shelf,
    /// Os do programa na língua em que se mostram.
    ours: Vec<Ready>,
    spoken: AppLanguage,
    /// O bloco de cada linha (`None` num título).
    shown: Vec<Option<Entry>>,
    current: Option<Entry>,
    devices: Vec<Device>,
    filling: Filling,
    /// TAGs que o projeto ainda não tem, em vez das do bloco.
    fresh: bool,
    /// O que se escreveu e ainda não está no ficheiro.
    draft: Option<Card>,
    /// À espera do ficheiro a importar.
    picking: bool,
    pictures: Vec<(Ready, bool, (u32, u32), Image)>,
    ghost: Option<Ghost>,
    /// Conta o tempo desde a última tecla.
    pause: slint::Timer,
}

impl Bench {
    /// Primeiro os do utilizador: são os que ele procura.
    pub fn entries(&mut self, lang: AppLanguage) -> Vec<Entry> {
        if self.ours.is_empty() || self.spoken != lang {
            self.ours = (gallery().iter())
                .map(|c| Arc::new(c.localized(lang)))
                .collect();
            self.spoken = lang;
        }
        let mut own: Vec<Entry> = (self.shelf.iter().cloned())
            .map(|ready| Entry { ready, own: true })
            .collect();
        // Os do mesmo grupo juntos; dentro dele ficam por ordem de nome.
        own.sort_by_key(|e| e.ready.card.group.to_lowercase());
        let ours = self.ours.iter().cloned();
        own.extend(ours.map(|ready| Entry { ready, own: false }));
        own
    }

    /// O bloco com as TAGs livres, pronto a colocar.
    fn held(&self, ready: &Ready, s: &crate::sheet::editor::Editor) -> Held {
        Held {
            circuit: ready.clone(),
            filling: Filling::free(ready, &s.pages),
        }
    }

    /// Esquece os desenhos dos blocos que já não existem.
    fn prune(&mut self, lang: AppLanguage) {
        let all = self.entries(lang);
        (self.pictures).retain(|(of, ..)| all.iter().any(|e| Arc::ptr_eq(&e.ready, of)));
    }
}

pub fn start(s: &mut State) {
    if let Some(dir) = s.folders.private.as_ref().map(|p| p.join("blocos")) {
        s.circuits.shelf = Shelf::open(dir);
    }
}

/// Um circuito inteiro, reduzido, perdia os traços: engrossa-os para terem pelo menos `least`
/// pontos quando um ponto do ecrã leva `reduced` unidades do SVG.
fn legible(svg: &str, reduced: f32, least: f32) -> String {
    const WIDTH: &str = "stroke-width=\"";
    // O traço normal da folha.
    let more = (least * reduced / 1.5).max(1.0);
    let mut out = String::with_capacity(svg.len() + 256);
    let mut rest = svg;
    while let Some(i) = rest.find(WIDTH) {
        let (before, after) = rest.split_at(i + WIDTH.len());
        out.push_str(before);
        let end = after.find('"').unwrap_or(0);
        match after[..end].parse::<f32>() {
            Ok(width) => out.push_str(&format!("{:.2}", width * more)),
            Err(_) => out.push_str(&after[..end]),
        }
        rest = &after[end..];
    }
    out + rest
}

/// Desenha `doc` para caber em `size` pontos do ecrã; tão pequeno como um ícone, sem as letras.
fn draw(ui: &AppWindow, look: Look, doc: &SchematicDocument, size: (f32, f32)) -> Image {
    let small = size == ICON;
    let made = export_piece(doc, look).and_then(|(svg, [_, _, w, h])| {
        let reduced = SVG_SCALE * (w / size.0).max(h / size.1);
        let mut svg = legible(&svg, reduced, if small { 0.4 } else { 0.6 });
        if small {
            let lines = svg.lines().filter(|l| !l.contains("<text"));
            svg = lines.collect::<Vec<_>>().join("\n");
        }
        let density = ui.window().scale_factor();
        render_svg_to_fit(&svg, size.0 * density, size.1 * density).ok()
    });
    made.map(|pixmap| screens::image_of(&pixmap))
        .unwrap_or_default()
}

/// O desenho do bloco como foi guardado; fica feito para a próxima vez.
fn picture(ui: &AppWindow, s: &mut State, of: &Ready, dark: bool, size: (f32, f32)) -> Image {
    let density = ui.window().scale_factor();
    let pixels = [size.0, size.1].map(|v| (v * density).round() as u32);
    let key = (pixels[0], pixels[1]);
    let known = (s.circuits.pictures.iter())
        .find(|(ready, d, k, _)| Arc::ptr_eq(ready, of) && *d == dark && *k == key);
    if let Some((.., image)) = known {
        return image.clone();
    }
    let look = Look { dark, ..s.look };
    let image = draw(ui, look, &of.doc, size);
    let entry = (of.clone(), dark, key, image.clone());
    s.circuits.pictures.push(entry);
    image
}

/// O ícone de uma linha da biblioteca e, no computador, o cartão que aparece ao lado.
pub fn icons(ui: &AppWindow, s: &mut State, of: &Ready, desktop: bool) -> (Image, Image) {
    let icon = picture(ui, s, of, s.look.dark, ICON);
    let card = match desktop {
        true => picture(ui, s, of, false, (200.0, 200.0)),
        false => Image::default(),
    };
    (icon, card)
}

/// Mostra o próprio desenho onde o bloco vai cair: a caixa dele fica com o canto em `corner`.
pub fn show_ghost(ui: &AppWindow, s: &mut State, held: &Held, corner: (i32, i32)) {
    let (dark, density) = (s.look.dark, ui.window().scale_factor());
    // Ampliar um pouco não o desenha outra vez.
    let fine = ((s.view.zoom * density).ceil().max(1.0) as u32).next_power_of_two();
    let known = (s.circuits.ghost.as_ref())
        .is_some_and(|g| g.held == *held && g.dark == dark && g.fine == fine);
    if !known {
        let mut doc = held.circuit.dressed(&held.filling);
        // As letras têm o tamanho das da folha onde vai ficar.
        doc.settings = s.doc().settings.clone();
        s.circuits.ghost = export_piece(&doc, s.look).and_then(|(svg, area)| {
            let svg = legible(&svg, SVG_SCALE / fine as f32, 1.2);
            let sides = [area[2], area[3]].map(|v| (v * fine as f32).min(GHOST));
            let pixmap = render_svg_to_fit(&svg, sides[0], sides[1]).ok()?;
            Some(Ghost {
                held: held.clone(),
                dark,
                fine,
                area,
                image: screens::image_of(&pixmap),
            })
        });
    }
    let Some(ghost) = &s.circuits.ghost else {
        return;
    };
    let (x, y, _, _) = held.circuit.bounds();
    let [left, top, w, h] = ghost.area;
    let (left, top) = (left + (corner.0 - x) as f32, top + (corner.1 - y) as f32);
    ui.app().set_landing_picture(ghost.image.clone());
    ui.app().set_landing_picture_area(WirePiece {
        x1: left,
        y1: top,
        x2: left + w,
        y2: top + h,
    });
}

pub fn hide_ghost(ui: &AppWindow) {
    if ui.app().get_landing_picture().size().width > 0 {
        ui.app().set_landing_picture(Default::default());
    }
}

/// Pega no bloco para o pôr na folha, com TAGs que o projeto ainda não tem.
pub fn pick(ui: &AppWindow, s: &mut State, ready: &Ready) {
    let held = s.circuits.held(ready, &s.editor);
    hold(ui, s, held, true);
}

/// O bloco que se ia pegar em `ready`, para mostrar onde cai enquanto se arrasta.
pub fn tool(s: &State, ready: &Ready) -> Tool {
    match &s.circuits.ghost {
        Some(g) if Arc::ptr_eq(&g.held.circuit, ready) => Tool::Circuit(g.held.clone()),
        _ => Tool::Circuit(s.circuits.held(ready, &s.editor)),
    }
}

pub fn hold(ui: &AppWindow, s: &mut State, held: Held, fresh: bool) {
    let name = held.circuit.card.name.clone();
    s.last_part = Some(Last::Circuit {
        held: held.clone(),
        fresh,
    });
    ui.app().set_has_last_part(true);
    s.editor.set_tool(Tool::Circuit(held));
    ui.app().set_screen(0);
    crate::sheet::edit::refresh_edit(ui, s);
    let text = s.lang.format("Toque na folha para colocar: {}", &[&name]);
    ui.app().set_status(text.into());
}

/// Outra vez o último bloco: os mesmos valores, com TAGs livres se as anteriores também o eram.
pub fn repeat(ui: &AppWindow, s: &mut State, held: Held, fresh: bool) {
    let filling = match fresh {
        true => held.filling.again(&held.circuit, &s.editor.pages),
        false => held.filling,
    };
    let circuit = held.circuit;
    hold(ui, s, Held { circuit, filling }, fresh);
}

/// O bloco entrou na folha: falta trazer do catálogo os dados dos artigos dele.
pub fn placed(ui: &AppWindow, s: &mut State, name: &str) {
    s.circuits.ghost = None;
    s.shelf.catalog.reload();
    let (e, catalog) = (&mut s.editor, &s.shelf.catalog);
    rustsimu_core::library::articles::adopt_missing(&mut e.parts, &e.pages, catalog);
    let text = match s.folders.device {
        true => "Bloco colocado: {}. Arraste-o para acertar o lugar.",
        false => "Bloco colocado: {}. Aperte Enter para colocar outro.",
    };
    ui.app().set_status(s.lang.format(text, &[&name]).into());
}

fn say(ui: &AppWindow, text: impl Into<SharedString>) {
    ui.global::<Circuits>().set_message(text.into());
}

/// O resultado de entregar um ficheiro, se a janela está aberta: a barra de estado está tapada.
#[cfg(not(target_os = "android"))]
pub fn report(ui: &AppWindow, text: &str) {
    if ui.global::<Circuits>().get_open() {
        say(ui, text);
    }
}

pub fn show(ui: &AppWindow, s: &mut State) {
    if s.running {
        return;
    }
    let name = (s.circuits.current.take()).map(|e| (e.name().to_string(), e.own));
    s.circuits.shelf.reload();
    s.circuits.prune(s.lang);
    s.circuits.picking = false;
    let g = ui.global::<Circuits>();
    g.set_query("".into());
    g.set_can_save(!s.editor.chosen.is_empty());
    say(ui, "");
    list(ui, s);
    // Num telemóvel começa pela lista; com a página ao lado, no último que se viu.
    if ui.app().get_two_panes() {
        let mut all = s.circuits.shown.iter().flatten();
        let last = name.and_then(|(name, own)| {
            let same = |e: &&Entry| e.name() == name && e.own == own;
            all.clone().find(same)
        });
        let entry = last.or_else(|| all.next()).cloned();
        choose(ui, s, entry);
    } else {
        choose(ui, s, None);
    }
    g.set_scroll(0.0);
    g.set_open(true);
}

pub fn close(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    s.circuits.picking = false;
    ui.global::<Circuits>().set_open(false);
}

/// De vez em quando: guarda o que se escreveu.
pub fn tick(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
}

/// Põe no ficheiro o nome, o grupo e a descrição que se escreveram.
fn flush(ui: &AppWindow, s: &mut State) {
    let Some(card) = s.circuits.draft.take() else {
        return;
    };
    let Some(Entry { ready, own: true }) = s.circuits.current.clone() else {
        return;
    };
    let old = ready.card.name.clone();
    let name = match card.name.trim() {
        "" => old.clone(),
        name if name == old => old.clone(),
        name => s.circuits.shelf.free_name(name),
    };
    let mut circuit = (*ready).clone();
    circuit.card.group = card.group.trim().to_string();
    circuit.card.description = card.description.trim().to_string();
    circuit.set_name(name);
    match s.circuits.shelf.save(circuit, &old) {
        Ok(ready) => {
            // O desenho é o mesmo.
            for (of, ..) in &mut s.circuits.pictures {
                if of.card.name == old && of.doc.items == ready.doc.items {
                    *of = ready.clone();
                }
            }
            s.circuits.current = Some(Entry { ready, own: true });
            list(ui, s);
            screens::refresh_library(ui, s);
        }
        Err(e) => say(ui, e.text_in(s.lang)),
    }
}

/// Refaz a lista com o que se procura.
fn list(ui: &AppWindow, s: &mut State) {
    let lang = s.lang;
    let g = ui.global::<Circuits>();
    let query = g.get_query().trim().to_lowercase();
    let mut rows = Vec::new();
    let mut shown = Vec::new();
    let mut last = None;
    for entry in s.circuits.entries(lang) {
        if !query.is_empty() && !entry.matches(&query) {
            continue;
        }
        if last.replace(entry.own) != Some(entry.own) {
            let title = match entry.own {
                true => "Meus blocos",
                false => "Do programa",
            };
            rows.push(CircuitRow {
                heading: true,
                name: lang.tr(title).to_uppercase().into(),
                ..Default::default()
            });
            shown.push(None);
        }
        rows.push(CircuitRow {
            heading: false,
            name: entry.name().into(),
            detail: entry.ready.card.group.as_str().into(),
            icon: picture(ui, s, &entry.ready, s.look.dark, ICON),
        });
        shown.push(Some(entry));
    }
    s.circuits.shown = shown;
    g.set_rows(ModelRc::new(VecModel::from(rows)));
    mark(ui, s);
}

/// Destaca a linha do bloco à vista.
fn mark(ui: &AppWindow, s: &State) {
    let current = s.circuits.current.as_ref();
    let at = current.and_then(|c| s.circuits.shown.iter().position(|e| e.as_ref() == Some(c)));
    ui.global::<Circuits>()
        .set_current(at.map_or(-1, |i| i as i32));
}

pub fn search(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    ui.global::<Circuits>().set_scroll(0.0);
    list(ui, s);
    // A página ao lado é de um bloco da lista.
    if ui.app().get_two_panes() && ui.global::<Circuits>().get_current() < 0 {
        if let Some(entry) = s.circuits.shown.iter().flatten().next().cloned() {
            choose(ui, s, Some(entry));
        }
    }
}

pub fn picked(ui: &AppWindow, s: &mut State, index: usize) {
    flush(ui, s);
    say(ui, "");
    if let Some(entry) = s.circuits.shown.get(index).cloned().flatten() {
        choose(ui, s, Some(entry));
    }
}

pub fn back(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    say(ui, "");
    choose(ui, s, None);
}

/// Mostra o bloco `entry`, com TAGs que o projeto ainda não tem.
fn choose(ui: &AppWindow, s: &mut State, entry: Option<Entry>) {
    let g = ui.global::<Circuits>();
    g.set_chosen(entry.is_some());
    s.circuits.current = entry.clone();
    mark(ui, s);
    let Some(entry) = entry else {
        return;
    };
    let card = &entry.ready.card;
    g.set_own(entry.own);
    g.set_name(card.name.as_str().into());
    g.set_group(card.group.as_str().into());
    g.set_description(card.description.as_str().into());
    let groups: Vec<SharedString> = (circuits::groups(&s.circuits.shelf).into_iter())
        .map(SharedString::from)
        .collect();
    g.set_groups(ModelRc::new(VecModel::from(groups)));
    s.circuits.devices = entry.ready.devices(s.lang);
    s.circuits.filling = Filling::free(&entry.ready, &s.editor.pages);
    s.circuits.fresh = true;
    fill(ui, s);
}

/// Os aparelhos com as TAGs e os valores que vão ter.
fn fill(ui: &AppWindow, s: &mut State) {
    let c = &s.circuits;
    let devices = c.devices.iter().map(|d| CircuitDevice {
        tag: c.filling.tag(&d.tag).into(),
        name: d.name.as_str().into(),
        value: c.filling.value(d).into(),
        seconds: d.seconds,
    });
    let g = ui.global::<Circuits>();
    g.set_devices(ModelRc::new(VecModel::from(devices.collect::<Vec<_>>())));
    g.set_fresh(c.fresh);
    redraw(ui, s);
}

/// O desenho mostra as TAGs que se escolheram.
pub fn redraw(ui: &AppWindow, s: &mut State) {
    let Some(entry) = &s.circuits.current else {
        return;
    };
    let doc = entry.ready.dressed(&s.circuits.filling);
    let image = draw(ui, s.look, &doc, PICTURE);
    ui.global::<Circuits>().set_picture(image);
}

pub fn typed(ui: &AppWindow, s: &mut State) {
    let g = ui.global::<Circuits>();
    s.circuits.draft = Some(Card {
        name: g.get_name().into(),
        group: g.get_group().into(),
        description: g.get_description().into(),
    });
}

pub fn tags_picked(ui: &AppWindow, s: &mut State, fresh: bool) {
    let Some(entry) = s.circuits.current.clone() else {
        return;
    };
    let c = &mut s.circuits;
    c.fresh = fresh;
    c.filling = match fresh {
        true => c.filling.again(&entry.ready, &s.editor.pages),
        false => c.filling.with_saved_tags(),
    };
    fill(ui, s);
}

pub fn device_typed(ui: &AppWindow, s: &mut State, index: usize, tag: bool, text: &str) {
    let c = &mut s.circuits;
    let Some(device) = c.devices.get(index) else {
        return;
    };
    match tag {
        true => c.filling.set_tag(&device.tag, text),
        false => c.filling.set_value(device, text),
    }
    // Refazer o desenho a cada tecla atrasava o que se escreve.
    let weak = ui.as_weak();
    c.pause.start(slint::TimerMode::SingleShot, PAUSE, move || {
        if let Some(ui) = weak.upgrade() {
            ui.global::<Circuits>().invoke_redraw();
        }
    });
}

pub fn place(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    let Some(entry) = s.circuits.current.clone() else {
        return;
    };
    let held = Held {
        circuit: entry.ready,
        filling: s.circuits.filling.clone(),
    };
    let fresh = s.circuits.fresh;
    close(ui, s);
    hold(ui, s, held, fresh);
}

pub fn remove(ui: &AppWindow, s: &mut State) {
    s.circuits.draft = None;
    let Some(entry) = s.circuits.current.clone().filter(|e| e.own) else {
        return;
    };
    let text = match s.circuits.shelf.delete(entry.name()) {
        Ok(()) => s.lang.format(
            "“{}” excluído. Os projetos que o usam continuam com ele.",
            &[&entry.name()],
        ),
        Err(e) => e.text_in(s.lang),
    };
    let next = match ui.app().get_two_panes() {
        true => {
            list(ui, s);
            s.circuits.shown.iter().flatten().next().cloned()
        }
        false => None,
    };
    choose(ui, s, next);
    list(ui, s);
    screens::refresh_library(ui, s);
    say(ui, text);
}

/// Pergunta o nome com que as peças escolhidas ficam guardadas.
pub fn ask(ui: &AppWindow, s: &mut State) {
    if s.running {
        return;
    }
    let e = &s.editor;
    let made = Circuit::from_selection(Card::default(), &e.pages, e.active, &e.chosen, &e.parts);
    let Some(circuit) = made else {
        let text = "Selecione as peças e os fios que vão no bloco.";
        return ui.app().set_status(s.lang.tr(text).into());
    };
    if ui.global::<Circuits>().get_open() {
        close(ui, s);
    }
    ask_name(ui, s, Box::new(circuit), None);
}

/// `taken`: já há um bloco com esse nome, e pergunta-se se é para o substituir.
fn ask_name(ui: &AppWindow, s: &mut State, circuit: Box<Circuit>, taken: Option<String>) {
    let card = &circuit.card;
    let hints = circuits::groups(&s.circuits.shelf).into_iter().take(8);
    let hints: Vec<SharedString> = hints.map(SharedString::from).collect();
    let mut fields = vec![
        screens::field(s, "Nome", &card.name),
        screens::field(s, "Grupo", &card.group),
        screens::field(s, "Descrição", &card.description),
    ];
    fields[0].focused = true;
    fields[0].placeholder = s.lang.tr("ex: Partida do motor da esteira").into();
    fields[1].placeholder = s.lang.tr("ex: Partida de motores").into();
    fields[1].hints = ModelRc::new(VecModel::from(hints));
    let title = match taken {
        Some(_) => "Já há um bloco com este nome. Substituir?",
        None => "Salvar como bloco",
    };
    let image = draw(ui, s.look, &circuit.doc, FORM_PICTURE);
    screens::open_form(ui, s, Form::Circuit(circuit, taken), title, fields);
    ui.app().set_form_preview(image);
}

/// O formulário foi aceite com o nome, o grupo e a descrição em `values`.
pub fn keep(
    ui: &AppWindow,
    s: &mut State,
    mut circuit: Box<Circuit>,
    taken: Option<String>,
    values: &[String],
) {
    let text = |i: usize| values.get(i).map_or("", |v| v.trim());
    circuit.card.group = text(1).to_string();
    circuit.card.description = text(2).to_string();
    let name = match text(0) {
        "" => s.circuits.shelf.free_name(s.lang.tr("Bloco")),
        name => name.to_string(),
    };
    circuit.set_name(name.clone());
    if s.circuits.shelf.get(&name).is_some() && taken.as_deref() != Some(&name) {
        return ask_name(ui, s, circuit, Some(name));
    }
    let text = match s.circuits.shelf.save(*circuit, &name) {
        Ok(ready) => {
            s.circuits.prune(s.lang);
            // Quando se abrir a janela, é o que se mostra.
            s.circuits.current = Some(Entry { ready, own: true });
            screens::refresh_library(ui, s);
            let text = "Bloco salvo: {}. Está na biblioteca de peças, em Blocos prontos.";
            s.lang.format(text, &[&name])
        }
        Err(e) => s.lang.format("Não salvou: {}", &[&e.text_in(s.lang)]),
    };
    ui.app().set_status(text.into());
}

/// O bloco à vista num ficheiro, para onde o utilizador escolher.
pub fn export(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    say(ui, "");
    let Some(entry) = &s.circuits.current else {
        return;
    };
    let circuit = entry.ready.clone();
    let name = circuit.card.name.replace(['/', '\\', ':'], "-");
    #[cfg(not(target_os = "android"))]
    if !s.folders.device && s.folders.private.is_some() {
        return crate::app::desktop::save_circuit(ui, s.lang, name, circuit);
    }
    let lang = s.lang;
    screens::hand_over(ui, s, &format!("{name}.toml"), |path| {
        circuit.write(path).map_err(|e| e.text_in(lang))
    });
}

pub fn import(ui: &AppWindow, s: &mut State) {
    flush(ui, s);
    say(ui, "");
    s.circuits.picking = true;
    #[cfg(not(target_os = "android"))]
    if !s.folders.device {
        return crate::app::desktop::pick_circuit(ui, s.lang);
    }
    s.shelf.forget_picking();
    s.picking_sheet_image = false;
    ui.app().invoke_pick_file();
}

/// O ficheiro que o seletor do Android devolveu foi pedido por esta janela? Se foi, usa-se
/// (`None`: não se conseguiu ler).
pub fn received(ui: &AppWindow, s: &mut State, path: Option<&Path>) -> bool {
    let open = ui.global::<Circuits>().get_open();
    if !s.folders.device || !open || !s.circuits.picking {
        return false;
    }
    match path {
        Some(path) => file_picked(ui, s, path),
        None => s.circuits.picking = false,
    }
    true
}

pub fn file_picked(ui: &AppWindow, s: &mut State, path: &Path) {
    if !std::mem::take(&mut s.circuits.picking) {
        return;
    }
    match s.circuits.shelf.import(path) {
        Ok(ready) => {
            let name = ready.card.name.clone();
            ui.global::<Circuits>().set_query("".into());
            choose(ui, s, Some(Entry { ready, own: true }));
            list(ui, s);
            screens::refresh_library(ui, s);
            say(ui, s.lang.format("Bloco importado: {}", &[&name]));
        }
        Err(e) => say(ui, e.text_in(s.lang)),
    }
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    let g = ui.global::<Circuits>();
    on!(g, link, on_show, |ui, s| show(ui, s));
    on!(g, link, on_close, |ui, s| close(ui, s));
    on!(g, link, on_search, |ui, s| search(ui, s));
    on!(g, link, on_picked, |ui, s, i| picked(ui, s, i as usize));
    on!(g, link, on_back, |ui, s| back(ui, s));
    on!(g, link, on_save_selection, |ui, s| ask(ui, s));
    on!(g, link, on_import, |ui, s| import(ui, s));
    on!(g, link, on_file_picked, |ui, s, path| file_picked(
        ui,
        s,
        Path::new(path.as_str())
    ));
    on!(g, link, on_edited, |ui, s| typed(ui, s));
    on!(g, link, on_tags_picked, |ui, s, fresh| tags_picked(
        ui, s, fresh
    ));
    on!(g, link, on_tag_edited, |ui, s, i, text| {
        device_typed(ui, s, i as usize, true, &text)
    });
    on!(g, link, on_value_edited, |ui, s, i, text| {
        device_typed(ui, s, i as usize, false, &text)
    });
    on!(g, link, on_redraw, |ui, s| redraw(ui, s));
    on!(g, link, on_place, |ui, s| place(ui, s));
    on!(g, link, on_export, |ui, s| export(ui, s));
    on!(g, link, on_remove, |ui, s| remove(ui, s));
}

#[cfg(test)]
mod tests;
