//! Montar uma peça entre fontes e reservatórios, e medir quanto demora e onde para.
//!
//! O reservatório que se mede chama-se `0Z3`.

use std::path::Path;

use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::files::io::save_project;
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{ProjectPage, SchematicItem, TUBO};
use rustsimu_core::symbols::params::air::VOLUME;
use rustsimu_core::symbols::params::supply::{MAX_FLOW, PRECHARGE, PRESSURE};

pub const FORMATS: [&str; 3] = ["toml", "json", "qet"];

pub fn fluid(b: &mut Bench, class: &str, tag: &str, at: (i32, i32)) {
    b.put(&LibraryPart::Fluid(class.into()), tag, at, 0);
}

pub fn set(b: &mut Bench, tag: &str, key: &'static str, value: f64) {
    b.change(tag, Change::Param(key, value.to_string()));
}

/// Um tubo por estes pontos.
pub fn lay(b: &mut Bench, points: &[(i32, i32)]) {
    let doc = b.doc(0);
    for pair in points.windows(2) {
        let id = doc.next_id();
        let ((x1, y1), (x2, y2)) = (pair[0], pair[1]);
        let tube = SchematicItem::new_wire(id, TUBO, x1, y1, x2, y2);
        doc.items.push(tube);
    }
}

/// Um tubo que vai pela altura `y` e chega às duas vias na vertical, como se desenham na folha.
pub fn pipe(b: &mut Bench, from: (&str, &str), to: (&str, &str), y: i32) {
    let ends = [from, to].map(|(tag, port)| b.port(tag, port));
    let [(x1, y1), (x2, y2)] = ends;
    let points = [(x1, y1), (x1, y), (x2, y), (x2, y2)];
    let doc = b.doc(0);
    for pair in points.windows(2).filter(|p| p[0] != p[1]) {
        let id = doc.next_id();
        let ((x1, y1), (x2, y2)) = (pair[0], pair[1]);
        let tube = SchematicItem::new_wire(id, TUBO, x1, y1, x2, y2);
        doc.items.push(tube);
    }
}

/// Um fio entre dois bornes, que vai pela altura `y`.
pub fn lead(b: &mut Bench, from: (&str, &str), to: (&str, &str), y: i32) {
    let [(x1, y1), (x2, y2)] = [from, to].map(|(tag, pin)| b.port(tag, pin));
    let doc = b.doc(0);
    for [x1, y1, x2, y2] in [[x1, y1, x1, y], [x1, y, x2, y], [x2, y, x2, y2]] {
        let id = doc.next_id();
        doc.items
            .push(SchematicItem::new_wire(id, 4000, x1, y1, x2, y2));
    }
}

/// Os segundos até o reservatório passar de `kpa`, a subir ou a descer.
pub fn seconds(b: &mut Bench, tag: &str, kpa: f64) -> Option<f64> {
    let above = |b: &Bench| b.kpa_in(tag) >= kpa;
    b.run(1);
    let start = above(b);
    let ticks = (1..10_000 / b.tick_ms).find(|_| {
        b.run(1);
        above(b) != start
    })?;
    Some(((ticks + 1) * b.tick_ms) as f64 / 1000.0)
}

/// Mede com o passo que basta para o tempo esperado: 2 % e mais um passo.
#[track_caller]
pub fn times(what: &str, b: &mut Bench, kpa: f64, expected: f64) {
    b.tick_ms = if expected > 1.5 { 50 } else { 10 };
    let measured = seconds(b, "0Z3", kpa).unwrap_or(f64::INFINITY);
    let margin = expected * 0.02 + b.tick_ms as f64 / 1000.0;
    near(what, measured, expected, margin);
}

#[track_caller]
pub fn takes(what: &str, b: &Bench, kpa: f64, expected: f64) {
    for format in FORMATS {
        times(
            &format!("{what} ({format})"),
            &mut b.reopened(format),
            kpa,
            expected,
        );
    }
}

#[track_caller]
pub fn never_fills(what: &str, b: &Bench) {
    let mut b = b.reopened("toml");
    b.run_ms(5000);
    near(what, b.kpa_in("0Z3"), 0.0, 0.0);
}

/// A pressão a que o reservatório acaba por ficar.
#[track_caller]
pub fn settles(what: &str, b: &Bench, expected: f64) {
    for format in FORMATS {
        let mut b = b.reopened(format);
        b.run_ms(10_000);
        near(
            &format!("{what} ({format})"),
            b.kpa_in("0Z3"),
            expected,
            2.0,
        );
    }
}

/// A TAG da peça ensaiada, e a do reservatório que se mede.
pub const PART: &str = "1V1";
pub const TANK: &str = "0Z3";

/// O que se liga a uma via.
#[derive(Clone, Copy)]
pub enum End {
    /// Uma fonte com esta pressão (kPa), que dá todo o ar que lhe pedirem.
    Air(f64),
    /// Um reservatório, com o volume (l) e a pressão com que começa (kPa).
    Tank(f64, f64),
    /// O mesmo, e é o que se mede.
    Out(f64, f64),
    /// Um reservatório tão grande que fica à pressão da atmosfera.
    Empty,
}

/// A TAG do que está ligado a uma via.
pub fn end_of(port: &str) -> String {
    format!("9Z{}", port.replace('.', "0"))
}

/// A peça, com um tubo de cada via ao que lhe toca. As vias de cima ligam-se por cima, e as que
/// têm outra por cima ligam-se por baixo: nenhum tubo passa por outra via.
pub fn rig(class: &str, ends: &[(&str, End)]) -> Bench {
    let mut b = Bench::new(1);
    fluid(&mut b, class, PART, (300, 300));
    let at: Vec<(i32, i32)> = ends.iter().map(|(p, _)| b.port(PART, p)).collect();
    // Contam também as vias que ficam soltas.
    let (_, ways) = rustsimu_core::symbols::pneu::svg_v1_classe(class, false).unwrap();
    let all: Vec<(i32, i32)> = ways.iter().map(|w| b.port(PART, &w.nome)).collect();
    for (n, &(port, end)) in ends.iter().enumerate() {
        let k = n as i32;
        let below = all.iter().any(|o| o.0 == at[n].0 && o.1 < at[n].1);
        let (y, lane) = if below {
            (480, 360 + 6 * k)
        } else {
            (60, 240 - 6 * k)
        };
        let tag = match end {
            End::Out(..) => TANK.to_string(),
            _ => end_of(port),
        };
        let class = if matches!(end, End::Air(_)) {
            "PPE1"
        } else {
            "ADEP1"
        };
        fluid(&mut b, class, &tag, (600 + 60 * k, y));
        match end {
            End::Air(kpa) => {
                set(&mut b, &tag, MAX_FLOW, 5000.0);
                set(&mut b, &tag, PRESSURE, kpa / 1000.0);
            }
            End::Tank(litres, kpa) | End::Out(litres, kpa) => {
                set(&mut b, &tag, VOLUME, litres);
                set(&mut b, &tag, PRECHARGE, kpa / 1000.0);
            }
            End::Empty => set(&mut b, &tag, VOLUME, 1000.0),
        }
        pipe(&mut b, (&tag, "1"), (PART, port), lane);
    }
    b
}

/// O que o reservatório demora com um ajuste em cada um destes valores: `(valor, litros, até onde,
/// segundos)`.
#[track_caller]
pub fn timed(
    class: &str,
    key: &'static str,
    table: &[(f64, f64, f64, f64)],
    build: impl Fn(f64) -> Bench,
) {
    for &(value, litres, kpa, expected) in table {
        let mut b = build(litres);
        set(&mut b, PART, key, value);
        takes(&format!("{class} {key} {value}"), &b, kpa, expected);
    }
}

/// O mesmo resultado com passos de 10, 50 e 100 ms.
#[track_caller]
pub fn at_any_speed(what: &str, ms: u64, build: impl Fn() -> Bench) {
    let read = [10, 50, 100].map(|tick| {
        let mut b = build();
        b.tick_ms = tick;
        b.run_ms(ms);
        b.kpa_in(TANK)
    });
    for kpa in read {
        near(&format!("{what}, outro passo"), kpa, read[0], 0.01);
    }
}

/// A folha manda na peça enquanto simula, como a janela dela.
pub fn regulate(b: &mut Bench, value: f64) {
    use rustsimu_core::sim::commands::DriveView;
    let (sheet, id) = b.id_of(PART);
    let doc = &mut b.pages[sheet].doc;
    let item = doc.items.iter().find(|i| i.id == id).unwrap();
    let view = DriveView::of(item, &doc.sim.get(id));
    let tenths = view.tenths(value as f32);
    rustsimu_core::sim::set_drive_setpoint(doc, id, tenths);
}

/// Grava a folha de prova de uma família em `.provas/`, na raiz do repositório e fora do git.
pub fn write_proof(family: &str, pages: &[ProjectPage]) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../.provas");
    std::fs::create_dir_all(&dir).unwrap();
    save_project(&dir.join(format!("Prova {family}.toml")), pages, 0).unwrap();
}
