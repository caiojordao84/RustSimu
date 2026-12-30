//! A folha de prova: cada atuador com 6 bar e um interruptor por solenoide.

use super::circuito::fitted;
use crate::comum::bancada::{near, Bench, SWITCH};
use crate::ensaio::{fluid, set};
use rustsimu_core::editing::{place_shape, Shape};
use rustsimu_core::model::{ProjectPage, SchematicItem, TUBO};
use rustsimu_core::symbols::find_symbol_ref;
use rustsimu_core::symbols::params::native::HELD_WIDTH;
use rustsimu_core::text::i18n::AppLanguage;

/// Quatro por folha.
const SHEETS: [&[i32]; 3] = [
    &[10500, 10501, 10502, 10503],
    &[10504, 10505, 10506, 10508],
    &[10507, 10509],
];

type Point = (i32, i32);

fn line(b: &mut Bench, kind: i32, points: &[Point]) {
    let doc = b.doc(0);
    for pair in points.windows(2).filter(|p| p[0] != p[1]) {
        let id = doc.next_id();
        let ((x1, y1), (x2, y2)) = (pair[0], pair[1]);
        let line = SchematicItem::new_wire(id, kind, x1, y1, x2, y2);
        doc.items.push(line);
    }
}

fn cell(b: &mut Bench, tipo: i32, n: usize, at: Point) {
    let tag = format!("{n}A1");
    b.native(tipo, &tag, at);
    let name = find_symbol_ref(tipo).unwrap().name;
    let (from, to) = ((at.0 - 30, at.1 - 63), (at.0 + 60, at.1 - 54));
    place_shape(b.doc(0), AppLanguage::PtPt, Shape::TextField, from, to);
    b.doc(0).items.last_mut().unwrap().trailing_str = AppLanguage::PtPt.tr(name).to_string();
    for side in 0..fitted(tipo) {
        let [plus, minus] = [["Y1+", "Y1-"], ["Y2+", "Y2-"]][side].map(|p| b.port(&tag, p));
        // Um interruptor de cada lado, com o fio a direito até ao solenoide.
        let x = [plus.0 - 12, plus.0 + 18][side];
        let top = at.1 - 45;
        b.native(3008, "+24V", (x, top));
        b.native(SWITCH, &format!("{n}S{}", side + 1), (x, top + 6));
        line(b, 4000, &[(x, top), (x, top + 6)]);
        let lane = plus.1 - 9 - 3 * side as i32;
        line(b, 4000, &[(x, top + 18), (x, lane), (plus.0, lane), plus]);
        // O símbolo diz que é o negativo: escrito, tapava o nome dos bornes.
        line(b, 4000, &[minus, (minus.0, minus.1 - 3)]);
        b.native(3009, "0V", (minus.0, minus.1 - 3));
        b.doc(0).items.last_mut().unwrap().show_tag = 0;
    }
    let feed = b.port(&tag, "1");
    let source = (feed.0, feed.1 + 12);
    fluid(b, "PPE1", &format!("{n}Z1"), source);
    line(b, TUBO, &[feed, source]);
    if tipo == 10506 {
        // Uma peça entre os mordentes, para se ler a força.
        set(b, &tag, HELD_WIDTH, 20.0);
    }
}

pub fn proof_sheets() -> Vec<ProjectPage> {
    let mut pages = Vec::new();
    let mut n = 0;
    for (sheet, parts) in SHEETS.iter().enumerate() {
        let mut b = Bench::new(1);
        for (i, &tipo) in (0..).zip(*parts) {
            n += 1;
            cell(&mut b, tipo, n, (72 + 150 * (i % 2), 72 + 93 * (i / 2)));
        }
        let mut page = b.pages.remove(0);
        page.id = sheet + 1;
        page.name = format!("Folha {}", sheet + 1);
        let block = &mut page.doc.title_block;
        block.title = "Atuadores com eletroválvula".into();
        block.subtitle = "RS10500 a RS10509".into();
        block.file_ref = String::new();
        pages.push(page);
    }
    pages
}

/// Grava a folha em `.provas/`, para a abrir no programa.
#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_de_prova() {
    crate::ensaio::write_proof("atuadores com eletroválvula", &proof_sheets());
}

/// Onde está cada um em repouso, com Y1, e depois com Y2 ou sem comando.
fn stops(tipo: i32) -> [f64; 3] {
    match tipo {
        10501 => [1.0, 0.0, 1.0],
        // Os mordentes param na peça: 40 dos 60 mm.
        10506 => [0.0, 0.667, 0.0],
        _ => [0.0, 1.0, 0.0],
    }
}

#[test]
fn a_folha_de_prova_move_os_dez() {
    let mut n = 0;
    for (page, parts) in proof_sheets().into_iter().zip(SHEETS) {
        let mut b = Bench::of(vec![page]);
        let first = n;
        n += parts.len();
        let parts = || (first + 1..).zip(parts.iter().copied());
        for step in 0..3 {
            for (n, tipo) in parts() {
                b.switch(&format!("{n}S1"), step == 1);
                if fitted(tipo) == 2 {
                    b.switch(&format!("{n}S2"), step == 2);
                }
            }
            b.run_ms(8000);
            for (n, tipo) in parts() {
                let (_, id) = b.id_of(&format!("{n}A1"));
                let state = b.pages[0].doc.sim.get(id);
                if tipo == 10509 {
                    assert_eq!(state.motor_dir, [0, 1, -1][step], "motor, {step}");
                    continue;
                }
                let at = f64::from(state.actuator_pos_permille) / 1000.0;
                near(&format!("{tipo}, {step}"), at, stops(tipo)[step], 0.001);
            }
        }
    }
    assert_eq!(n, 10);
}
