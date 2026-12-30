//! Durante a simulação: a janela de um aparelho de medida, com as leituras, o gráfico ou o ecrã, e
//! os botões que se rodam. O que se mede, se desenha e se escreve é do núcleo
//! (`sim::instruments::{panel, screen}`).

use slint::{ComponentHandle, ModelRc, VecModel};

use crate::app::link::{on, Link};
use crate::app::state::State;
use crate::sheet::screens::{hand_over, stem};
use crate::sheet::simulation::after_sim_change;
use crate::{AppWindow, MeterKnob, MeterTile, Meters};
use rustsimu_core::editing::properties::{apply, Change};
use rustsimu_core::model::instruments::Meter;
use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::sim::instruments::{panel, screen, settings};
use rustsimu_core::symbols::params;
use rustsimu_core::symbols::params::instruments as keys;

/// Quanto tempo o gráfico mostra (s).
const SPANS: [f64; 4] = [5.0, 10.0, 30.0, 60.0];

/// O que está na janela.
pub struct Shown {
    /// A folha e a peça.
    at: Option<(usize, i32)>,
    /// Parado: o que o aparelho tinha nesse instante. A simulação continua.
    held: Option<Box<Meter>>,
    span: usize,
    /// Onde estão os cursores, em partes da largura do ecrã.
    cursors: [f64; 2],
}

impl Default for Shown {
    fn default() -> Self {
        Self {
            at: None,
            held: None,
            span: 1,
            cursors: [0.25, 0.75],
        }
    }
}

/// Abre a janela, se `id` é um aparelho de medida da folha `page`; diz se abriu.
pub fn open(ui: &AppWindow, s: &mut State, page: usize, id: i32) -> bool {
    let doc = s.editor.pages.get(page).map(|p| &p.doc);
    let item = doc.and_then(|d| d.items.iter().find(|i| i.id == id));
    if !s.running || !item.is_some_and(|i| panel::has_window(i.tipo)) {
        return false;
    }
    s.meter.at = Some((page, id));
    s.meter.held = None;
    ui.global::<Meters>().set_open(true);
    show(ui, s);
    true
}

pub fn close(ui: &AppWindow, s: &mut State) {
    s.meter.at = None;
    s.meter.held = None;
    ui.global::<Meters>().set_open(false);
}

/// A folha e a peça que estão na janela.
fn target(s: &State) -> Option<(&SchematicDocument, &SchematicItem)> {
    let (page, id) = s.meter.at?;
    let doc = &s.editor.pages.get(page)?.doc;
    Some((doc, doc.items.iter().find(|i| i.id == id)?))
}

fn tiles(all: Vec<panel::Tile>) -> ModelRc<MeterTile> {
    let row = |t: panel::Tile| MeterTile {
        name: t.name.into(),
        value: t.value.into(),
        channel: t.channel.map_or(0, |k| k as i32 + 1),
    };
    ModelRc::new(VecModel::from_iter(all.into_iter().map(row)))
}

fn words(all: impl Iterator<Item = String>) -> ModelRc<slint::SharedString> {
    ModelRc::new(VecModel::from_iter(all.map(Into::into)))
}

/// Atualiza a janela aberta, a cada passo da simulação.
pub fn show(ui: &AppWindow, s: &State) {
    let g = ui.global::<Meters>();
    if s.meter.at.is_none() {
        return;
    }
    let Some((doc, item)) = target(s) else {
        g.set_open(false);
        return;
    };
    let lang = s.lang;
    let name = lang.part_name(item);
    g.set_title(match item.tag.trim() {
        "" => name.into(),
        tag => format!("{name} — {tag}").into(),
    });
    let is_scope = item.tipo == 1113;
    g.set_scope(is_scope);
    g.set_plotted(is_scope || item.tipo != 1121);
    g.set_counts_energy(matches!(item.tipo, 1115 | 1116));
    g.set_held(s.meter.held.is_some());
    g.set_warning(
        settings::warning(lang, item, &doc.sim)
            .unwrap_or_default()
            .into(),
    );
    let positions = panel::positions(item);
    let options = positions.iter().flat_map(|p| p.options);
    g.set_positions(words(options.map(|o| lang.tr(o.1).to_string())));
    g.set_position(positions.map_or(-1, |p| p.now as i32));
    g.set_spans(words(SPANS.iter().map(|n| match n {
        n if *n == 60.0 => lang.tr("Último minuto").to_string(),
        n => lang.format("Últimos {} s", &[n]),
    })));
    g.set_span(s.meter.span as i32);
    let knobs = panel::knobs(lang, item).into_iter().map(|k| MeterKnob {
        key: k.key.into(),
        name: k.name.into(),
        value: k.value.into(),
        less: k.less,
        more: k.more,
    });
    g.set_knobs(ModelRc::new(VecModel::from_iter(knobs)));

    let empty = Meter::default();
    let live = doc.sim.meters.get(&item.id);
    let meter = s.meter.held.as_deref().or(live).unwrap_or(&empty);
    g.set_tiles(tiles(panel::tiles(lang, item, meter)));
    let size = (
        f64::from(g.get_plot_width()),
        f64::from(g.get_plot_height()),
    );
    match is_scope {
        true => show_screen(&g, s, (item, meter), size),
        false => show_chart(&g, s, (item, meter), size),
    }
}

fn show_chart(g: &Meters, s: &State, (item, meter): (&SchematicItem, &Meter), size: screen::Size) {
    let chart = screen::chart(meter, SPANS[s.meter.span], size);
    let has = chart.is_some();
    g.set_has_trace(has);
    let chart = chart.unwrap_or(screen::Chart {
        curve: String::new(),
        top: 0.0,
        bottom: 0.0,
        zero: None,
        least: 0.0,
        most: 0.0,
        mean: 0.0,
    });
    let written = |value: f64| settings::written(item, value);
    g.set_curves(words(std::iter::once(chart.curve)));
    g.set_zeros(ModelRc::new(VecModel::from_iter(
        chart.zero.map(|y| y as f32),
    )));
    g.set_fired(-1.0);
    let edge = |value: f64| if has { written(value) } else { String::new() };
    g.set_top_label(edge(chart.top).into());
    g.set_bottom_label(edge(chart.bottom).into());
    let stats = [
        ("Mínimo", chart.least),
        ("Máximo", chart.most),
        ("Valor médio", chart.mean),
    ];
    let stats = stats.into_iter().map(|(name, value)| panel::Tile {
        name: s.lang.tr(name).to_string(),
        value: if has { written(value) } else { "—".into() },
        channel: None,
    });
    g.set_stats(tiles(stats.collect()));
}

fn show_screen(g: &Meters, s: &State, (item, meter): (&SchematicItem, &Meter), size: screen::Size) {
    let scope = meter.scope.as_deref();
    g.set_waiting(scope.is_some_and(|x| x.is_waiting()));
    g.set_captured(scope.is_some_and(|x| x.is_held()));
    let drawn = screen::screen(item, meter, size);
    g.set_has_trace(drawn.is_some());
    let drawn = drawn.unwrap_or_default();
    g.set_curves(words(drawn.curves.into_iter()));
    g.set_zeros(ModelRc::new(VecModel::from_iter(
        drawn.zeros.map(|y| y as f32),
    )));
    g.set_level(drawn.level as f32);
    g.set_level_channel(i32::from(params::choice(item, keys::TRIGGER) == Some("2")));
    g.set_fired(drawn.fired.map_or(-1.0, |x| x as f32));
    let volts = |k: usize| screen::per_division(settings::volts_per_division(item, k), "V");
    g.set_top_label(format!("CH1 {}   CH2 {}", volts(0), volts(1)).into());
    let time = params::choice(item, keys::SECONDS_DIV).and_then(|t| t.parse().ok());
    g.set_bottom_label(screen::per_division(time.unwrap_or_default(), "s").into());
    let [a, b] = s.meter.cursors;
    g.set_cursor_a(a as f32);
    g.set_cursor_b(b as f32);
    let read = match g.get_cursors() {
        true => panel::cursor_tiles(s.lang, item, meter, s.meter.cursors),
        false => Vec::new(),
    };
    g.set_stats(tiles(read));
}

/// Escreve um ajuste da peça, com a simulação a correr.
fn choose(ui: &AppWindow, s: &mut State, key: &'static str, value: String) {
    let Some((page, id)) = s.meter.at else {
        return;
    };
    s.meter.held = None;
    s.settle();
    let merged = format!("aparelho {page} {id} {key}");
    s.editor.edit_running(page, &merged, |doc| {
        if let Some(item) = doc.items.iter_mut().find(|i| i.id == id) {
            apply(item, Change::Param(key, value));
        }
    });
    ui.app().set_modified(true);
    s.step(0);
    after_sim_change(ui, s);
}

fn turn(ui: &AppWindow, s: &mut State, key: &str, up: bool) {
    let turned = target(s).and_then(|(_, item)| {
        let param = params::of(item)?.param(key)?;
        Some((param.key, panel::turned(item, key, up)?))
    });
    if let Some((key, value)) = turned {
        choose(ui, s, key, value);
    }
}

/// O que o aparelho guarda, para o mudar.
fn with_meter(ui: &AppWindow, s: &mut State, change: impl FnOnce(&mut Meter)) {
    let Some((page, id)) = s.meter.at else {
        return;
    };
    s.settle();
    let page = s.editor.pages.get_mut(page);
    if let Some(meter) = page.and_then(|p| p.doc.sim.meters.get_mut(&id)) {
        change(meter);
    }
    s.meter.held = None;
    show(ui, s);
}

fn hold(ui: &AppWindow, s: &mut State) {
    s.meter.held = match s.meter.held {
        Some(_) => None,
        None => {
            target(s).and_then(|(doc, item)| doc.sim.meters.get(&item.id).cloned().map(Box::new))
        }
    };
    show(ui, s);
}

fn save(ui: &AppWindow, s: &State) {
    let made = target(s).and_then(|(doc, item)| {
        let meter = s.meter.held.as_deref();
        let meter = meter.or_else(|| doc.sim.meters.get(&item.id))?;
        let text = panel::csv(s.lang, item, meter, SPANS[s.meter.span])?;
        let tag: String = (item.tag.chars())
            .filter(|c| c.is_alphanumeric() || *c == '-')
            .collect();
        Some((format!("{} {tag}.csv", stem(&s.name)), text))
    });
    let Some((name, text)) = made else {
        ui.app()
            .set_status(s.lang.tr("Ainda não há medições.").into());
        return;
    };
    hand_over(ui, s, &name, |path| {
        rustsimu_core::base::disk::write(path, text).map_err(|e| e.to_string())
    });
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    let g = ui.global::<Meters>();
    on!(g, link, on_close, |ui, s| close(ui, s));
    on!(g, link, on_refresh, |ui, s| show(ui, s));
    on!(g, link, on_turn, |ui, s, key, up| turn(ui, s, &key, up));
    on!(g, link, on_position_chosen, |ui, s, i| {
        let found = target(s).and_then(|(_, item)| {
            let all = panel::positions(item)?;
            Some((all.key, all.options.get(i as usize)?.0.to_string()))
        });
        if let Some((key, value)) = found {
            choose(ui, s, key, value);
        }
    });
    on!(g, link, on_span_chosen, |ui, s, i| {
        s.meter.span = (i as usize).min(SPANS.len() - 1);
        show(ui, s)
    });
    on!(g, link, on_hold, |ui, s| hold(ui, s));
    on!(g, link, on_restart, |ui, s| with_meter(ui, s, |m| m
        .history
        .clear()));
    on!(g, link, on_reset_energy, |ui, s| with_meter(ui, s, |m| m
        .energy =
        Default::default()));
    on!(g, link, on_arm, |ui, s| with_meter(ui, s, |m| {
        if let Some(scope) = m.scope.as_mut() {
            scope.arm(scope.trigger);
        }
    }));
    on!(g, link, on_cursor_moved, |ui, s, which, part| {
        s.meter.cursors[usize::from(which != 0)] = f64::from(part.clamp(0.0, 1.0));
        show(ui, s)
    });
    on!(g, link, on_save, |ui, s| save(ui, s));
}
