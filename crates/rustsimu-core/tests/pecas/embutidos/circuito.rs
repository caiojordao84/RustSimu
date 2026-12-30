//! O circuito de ensaio: uma fonte na via 1 e um botão para cada solenoide.

use crate::comum::bancada::Bench;
use crate::ensaio::{set, PART};
use rustsimu_core::editing::properties::{ActuatorTag, Change};
use rustsimu_core::model::SchematicItem;
use rustsimu_core::sim::fluids::cup_kpa;
use rustsimu_core::symbols::params::native::VALVE;
use rustsimu_core::symbols::params::supply::{MAX_FLOW, PRESSURE};

pub const SOURCE: &str = "0Z1";
/// Os botões de Y1 e de Y2.
pub const BUTTONS: [&str; 2] = ["S1", "S2"];
/// Um comando dado aos dois solenoides.
pub type Command = [bool; 2];
pub const NONE: Command = [false, false];
pub const Y1: Command = [true, false];
pub const Y2: Command = [false, true];
pub const BOTH: Command = [true, true];

const COIL: i32 = 9000;

/// Quantos solenoides têm bornes na peça. O outro é o da bobina com a TAG dele.
pub fn fitted(tipo: i32) -> usize {
    match tipo {
        10500 | 10501 | 10506 | 10507 => 1,
        _ => 2,
    }
}

/// O atuador com 6 bar, sem comandos.
pub fn bare(tipo: i32) -> Bench {
    let mut b = Bench::new(1);
    b.part("PPE1", SOURCE, (300, 300));
    b.native(tipo, PART, (150, 150));
    set(&mut b, SOURCE, MAX_FLOW, 5000.0);
    set(&mut b, SOURCE, PRESSURE, 0.6);
    b
}

/// O mesmo com o tubo e os botões, e com estes ajustes.
pub fn rig(tipo: i32, valve: &str, sizes: &[(&'static str, f64)]) -> Bench {
    let mut b = bare(tipo);
    b.tube((SOURCE, "1"), (PART, "1"), false);
    for side in 0..2 {
        // Um de cada lado, para os fios não se tocarem.
        let x = [60, 240][side];
        if side < fitted(tipo) {
            button(&mut b, side, x);
            let [plus, minus] = [["Y1+", "Y1-"], ["Y2+", "Y2-"]][side];
            wire(
                &mut b,
                (BUTTONS[side], "14"),
                (PART, plus),
                78 + 24 * side as i32,
            );
            b.native(3009, "0V", b.port(PART, minus));
        } else {
            by_tag(&mut b, side, x);
        }
    }
    b.change(PART, Change::Param(VALVE, valve.into()));
    for (key, value) in sizes {
        set(&mut b, PART, key, *value);
    }
    b
}

/// Um fio que desce até à altura `y`, vai por ela e desce ao outro borne.
fn wire(b: &mut Bench, from: (&str, &str), to: (&str, &str), y: i32) {
    let [(x1, y1), (x2, y2)] = [from, to].map(|(tag, pin)| b.port(tag, pin));
    let doc = b.doc(0);
    for [a, c] in [[(x1, y1), (x1, y)], [(x1, y), (x2, y)], [(x2, y), (x2, y2)]] {
        let id = doc.next_id();
        let wire = SchematicItem::new_wire(id, 4000, a.0, a.1, c.0, c.1);
        doc.items.push(wire);
    }
}

fn button(b: &mut Bench, side: usize, x: i32) {
    b.native(8000, BUTTONS[side], (x, 60));
    b.native(3008, "+24V", b.port(BUTTONS[side], "13"));
}

/// Uma bobina com a TAG do solenoide, noutro sítio da folha.
pub fn by_tag(b: &mut Bench, side: usize, x: i32) {
    button(b, side, x);
    let (tag, which) = match side {
        0 => ("K1", ActuatorTag::CoilAdvance),
        _ => ("K2", ActuatorTag::CoilRetract),
    };
    b.native(COIL, tag, (x, 90));
    b.wire((BUTTONS[side], "14"), (tag, "A1"));
    b.native(3009, "0V", b.port(tag, "A2"));
    b.change(PART, Change::ActuatorTag(which, tag.into()));
}

pub fn drive(b: &mut Bench, command: Command) {
    for (tag, on) in BUTTONS.iter().zip(command) {
        b.switch(tag, on);
    }
}

/// Espera que o ar chegue a todo o lado: uma câmara cheia pode levar uns segundos.
pub fn rest(b: &mut Bench) {
    b.tick_ms = 100;
    b.run_ms(40_000);
    b.tick_ms = 10;
}

/// A posição que a folha mostra, de 0 a 1.
pub fn position(b: &Bench) -> f64 {
    let (_, id) = b.id_of(PART);
    f64::from(b.pages[0].doc.sim.get(id).actuator_pos_permille) / 1000.0
}

pub fn spool(b: &Bench) -> i8 {
    let (_, id) = b.id_of(PART);
    b.pages[0].doc.sim.get(id).valve_spool
}

pub fn rpm(b: &Bench) -> f64 {
    let (_, id) = b.id_of(PART);
    b.pages[0].doc.sim.fluids.motor_rpm(id as u32).unwrap()
}

pub fn suction(b: &Bench) -> f64 {
    let (_, id) = b.id_of(PART);
    let doc = &b.pages[0].doc;
    cup_kpa(doc.items.iter().find(|i| i.id == id).unwrap(), &doc.sim)
}

/// Quanto a peça saiu do repouso: a parte do curso, as rotações ou a depressão. Um motor a girar
/// ao contrário dá um número negativo.
pub fn away(tipo: i32, b: &Bench) -> f64 {
    match tipo {
        10501 => 1.0 - position(b),
        10507 => -suction(b) / 85.0,
        10509 => rpm(b),
        _ => position(b),
    }
}
