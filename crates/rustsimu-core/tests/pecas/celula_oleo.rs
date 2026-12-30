//! Uma célula de uma folha de prova de óleo: a peça com o nome por cima, e em cada via uma unidade,
//! uma alavanca, uma mangueira a fazer de carga ou um manómetro.

use crate::comum::bancada::Bench;
use crate::ensaio::{fluid, lay, set};
use rustsimu_core::editing::{place_shape, Shape};
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{ProjectPage, SchematicItem};
use rustsimu_core::symbols::params::oil_supply::{MAX_PRESSURE, PUMP_FLOW, RESISTANCE};
use rustsimu_core::text::i18n::AppLanguage;
use End::{Gauge, Lever, Load, Source, Tank};

pub type Point = (i32, i32);

/// O que se liga a uma via.
#[derive(Clone, Copy)]
pub enum End {
    /// Uma unidade de 6 l/min, até esta pressão (bar).
    Source(f64),
    /// Uma alavanca que dá esta pressão (bar), e ao largar escoa para o tanque.
    Lever(f64),
    /// Uma mangueira com esta resistência, até ao tanque.
    Load(f64),
    Tank,
    Gauge,
}

pub const FLOW: f64 = 6.0;

/// O tubo vai a direito da via até à altura `lane`, e por ela até à coluna `x`. As medidas são a
/// partir da peça.
#[derive(Clone, Copy)]
pub struct Way {
    pub port: &'static str,
    pub at: Point,
    pub end: End,
    /// A coluna de um manómetro, a meio do caminho.
    pub gauge: Option<i32>,
}

pub const fn way(port: &'static str, at: Point, end: End) -> Way {
    Way {
        port,
        at,
        end,
        gauge: None,
    }
}

impl Way {
    pub const fn read_at(self, column: i32) -> Way {
        Way {
            gauge: Some(column),
            ..self
        }
    }
}

pub fn hidden(b: &mut Bench, class: &str, tag: &str, at: Point) {
    fluid(b, class, tag, at);
    b.doc(0).items.last_mut().unwrap().show_tag = 0;
}

pub fn dot(b: &mut Bench, (x, y): Point) {
    let id = b.doc(0).next_id();
    b.doc(0).items.push(SchematicItem::new_junction(id, x, y));
}

pub fn source(b: &mut Bench, tag: &str, at: Point, bar: f64) {
    hidden(b, "HUNIS", tag, at);
    set(b, tag, PUMP_FLOW, FLOW);
    set(b, tag, MAX_PRESSURE, bar / 10.0);
}

pub fn end(b: &mut Bench, n: usize, k: usize, what: &End, at: Point) {
    let tag = format!("{n}Z{k}");
    match *what {
        Source(bar) => source(b, &tag, at, bar),
        Lever(bar) => {
            let lever = format!("{n}S{k}");
            fluid(b, "HV32M", &lever, at);
            // A saída da válvula fica na ponta do tubo.
            let out = b.port(&lever, "A");
            let item = b.doc(0).items.last_mut().unwrap();
            let (dx, dy) = (at.0 - out.0, at.1 - out.1);
            (item.x1, item.y1) = (item.x1 + dx, item.y1 + dy);
            (item.x2, item.y2) = (item.x2 + dx, item.y2 + dy);
            let [feed, back] = ["P", "T"].map(|way| b.port(&lever, way));
            let below = (feed.0, feed.1 + 3);
            lay(b, &[feed, below]);
            source(b, &tag, below, bar);
            let aside = (back.0 + 3, back.1 + 3);
            lay(b, &[back, (back.0, aside.1), aside]);
            hidden(b, "HTANQ", &format!("{n}T{k}"), aside);
        }
        Load(resistance) => {
            hidden(b, "HMANG", &tag, at);
            set(b, &tag, RESISTANCE, resistance);
            let tank = (at.0 + 21, at.1 + 3);
            lay(b, &[(at.0 + 18, at.1), (tank.0, at.1), tank]);
            hidden(b, "HTANQ", &format!("{n}T{k}"), tank);
        }
        Tank => hidden(b, "HTANQ", &format!("{n}T{k}"), at),
        Gauge => hidden(b, "HMANO", &format!("{n}M{k}"), at),
    }
}

/// Um nome comprido parte-se entre duas palavras.
pub fn in_lines(name: &str) -> String {
    let mut lines = vec![String::new()];
    for word in name.split(' ') {
        let last = lines.last_mut().unwrap();
        match last.chars().count() + word.chars().count() {
            0..38 if last.is_empty() => last.push_str(word),
            0..38 => *last += &format!(" {word}"),
            _ => lines.push(word.to_string()),
        }
    }
    lines.join("\n")
}

/// O nome da peça, por cima do sítio dela.
pub fn named(b: &mut Bench, class: &str, (x, y): Point) {
    let name = LibraryPart::Fluid(class.into()).name(AppLanguage::PtPt);
    let (from, to) = ((x - 33, y - 36), (x + 42, y - 27));
    place_shape(b.doc(0), AppLanguage::PtPt, Shape::TextField, from, to);
    b.doc(0).items.last_mut().unwrap().trailing_str = in_lines(&name);
}

/// A peça número `n` com o nome dela por cima. Dá a TAG.
pub fn placed(b: &mut Bench, class: &str, n: usize, at: Point) -> String {
    let part = format!("{n}V1");
    fluid(b, class, &part, at);
    named(b, class, at);
    part
}

/// O que se liga às vias da peça número `n`: a primeira é a `2`.
pub fn connect(b: &mut Bench, ways: &[Way], n: usize, (x, y): Point) {
    for (k, way) in (2..).zip(ways) {
        let port = b.port(&format!("{n}V1"), way.port);
        let at = (x + way.at.0, y + way.at.1);
        lay(b, &[port, (port.0, at.1), at]);
        if let Some(column) = way.gauge {
            let gauge = (x + column, at.1);
            dot(b, gauge);
            lay(b, &[gauge, (gauge.0, gauge.1 - 3)]);
            hidden(b, "HMANO", &format!("{n}M{k}"), (gauge.0, gauge.1 - 3));
        }
        end(b, n, k, &way.end, at);
    }
}

/// A folha montada, com o número, o título e as fichas de que é a prova.
pub fn titled(mut b: Bench, sheet: usize, title: &str, sheets: &str) -> ProjectPage {
    let mut page = b.pages.remove(0);
    page.id = sheet + 1;
    page.name = format!("Folha {}", sheet + 1);
    let block = &mut page.doc.title_block;
    block.title = format!("Óleo: {title}");
    block.subtitle = sheets.into();
    block.file_ref = String::new();
    page
}
