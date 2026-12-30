//! Bancadas já montadas de circuitos de óleo, sobre a bancada comum.

pub use crate::comum::bancada::*;
use rustsimu_core::symbols::pneu::hidraulica as h;

pub fn press(b: &mut Bench, valve: &str, links: [&str; 2], cylinder_links: [&str; 2]) {
    bancada_de_oleo(b, valve, links, h::CILINDRO_DUPLO, cylinder_links);
}

pub fn bancada_de_oleo(
    b: &mut Bench,
    valve: &str,
    links: [&str; 2],
    carga: &str,
    vinculos: [&str; 2],
) {
    b.part_on(0, h::RESERVATORIO, "T1", (0, 200), ["", ""]);
    b.part_on(0, h::RESERVATORIO, "T2", (90, 203), ["", ""]);
    b.part_on(0, h::RESERVATORIO, "T3", (150, 209), ["", ""]);
    b.part_on(0, h::BOMBA, "P1", (0, 150), ["", ""]);
    b.part_on(0, h::LIMITADORA, "V9", (90, 153), ["", ""]);
    b.part_on(0, valve, "1V1", (60, 84), links);
    b.part_on(0, carga, "1A1", (63, 12), vinculos);
    b.tube_on(0, ("P1", "S"), ("T1", "T"));
    b.tube_on(0, ("V9", "T"), ("T2", "T"));
    b.tube_on(0, ("1V1", "T"), ("T3", "T"));
    b.tube_on(0, ("P1", "P"), ("V9", "P"));
    b.tube_on(0, ("P1", "P"), ("1V1", "P"));
    b.tube_on(0, ("1V1", "A"), ("1A1", "A"));
    b.tube_on(0, ("1V1", "B"), ("1A1", "B"));
}
