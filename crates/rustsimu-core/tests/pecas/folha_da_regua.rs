//! O exemplo da régua de distâncias: um cilindro que vai e vem sozinho entre dois sensores, e um
//! sinal que só acende a meio do curso.

use super::ensaio::{fluid, lay, write_proof, FORMATS};
use super::sensores::lay_wire;
use crate::comum::bancada::{example, Bench};
use rustsimu_core::files::io::save_project;
use rustsimu_core::model::title_block::stamp;
use rustsimu_core::project::checks::inspect;
use rustsimu_core::project::rulers;
use rustsimu_core::symbols::pneu::regua::{self, Marca, REGUA};

const TITLE: &str = "Régua com Três Sensores";
const FILE: &str = "../../Projetos/Régua com Três Sensores.toml";

const POSITIVE: i32 = 3008;
const NEGATIVE: i32 = 3009;
const SWITCH: i32 = 8008;
const CLOSES: i32 = 8012;
const OPENS: i32 = 8013;
const CONTACT: i32 = 7000;
const COIL: i32 = 9000;
const SOLENOID: i32 = 9003;
const LAMP: i32 = 9008;

/// As peças de um ramo, de cima para baixo, com fios entre elas.
fn column(b: &mut Bench, x: i32, parts: &[(i32, &str)]) {
    let mut below = (x, 60);
    b.native(POSITIVE, "", below);
    for (k, &(tipo, tag)) in (0..).zip(parts) {
        let at = (x, 72 + 24 * k);
        b.native(tipo, tag, at);
        lay_wire(b, &[below, at]);
        below = (x, at.1 + 12);
    }
    let end = (x, 168);
    let minus = b.native(NEGATIVE, "", end);
    // O desenho dele fica por baixo da ponta do fio.
    let items = &mut b.doc(0).items;
    items
        .iter_mut()
        .find(|i| i.id == minus)
        .unwrap()
        .orientation = 2;
    lay_wire(b, &[below, end]);
}

pub fn build() -> Bench {
    let mut b = Bench::new(1);
    fluid(&mut b, "PAL2", "1A1", (54, 69));
    let valve = "VALV:M=AR;V=5;C=1-4.2-3/1-2.4-5;I=1;E=EL:SOL;D=MOLA;Q=360";
    fluid(&mut b, valve, "1V1", (54, 126));
    let (sheet, id) = b.id_of("1V1");
    let items = &mut b.doc(sheet).items;
    let item = items.iter_mut().find(|i| i.id == id).unwrap();
    item.set_fluid_links("1Y1", "");
    for (from, to) in [("4", "1"), ("2", "2")] {
        let (from, to) = (b.port("1V1", from), b.port("1A1", to));
        let y = if from.0 == to.0 { to.1 } else { 105 };
        lay(&mut b, &[from, (from.0, y)]);
        if from.0 != to.0 {
            lay(&mut b, &[(from.0, y), (to.0, y), to]);
        }
    }
    let one = b.port("1V1", "1");
    fluid(&mut b, "PPE1", "0Z1", (one.0, one.1 + 18));
    lay(&mut b, &[one, (one.0, one.1 + 18)]);

    fluid(&mut b, REGUA, "régua", (54, 54));
    let (sheet, id) = b.id_of("régua");
    let items = &mut b.doc(sheet).items;
    let marks = [
        Marca::em("1S1", 0.0),
        Marca {
            nome: "1S3".into(),
            de_mm: 80.0,
            ate_mm: 130.0,
        },
        Marca::em("1S2", 200.0),
    ];
    regua::poe_marcas(items.iter_mut().find(|i| i.id == id).unwrap(), &marks);
    rulers::refresh(&mut b.pages);

    column(
        &mut b,
        180,
        &[
            (SWITCH, "S1"),
            (CLOSES, "1S1"),
            (OPENS, "1S2"),
            (COIL, "K1"),
        ],
    );
    // A autorretenção, em paralelo com o 1S1.
    b.native(CONTACT, "K1", (201, 96));
    lay_wire(&mut b, &[(180, 90), (201, 90), (201, 96)]);
    lay_wire(&mut b, &[(201, 108), (201, 114), (180, 114)]);
    column(&mut b, 234, &[(CONTACT, "K1"), (SOLENOID, "1Y1")]);
    column(&mut b, 276, &[(CLOSES, "1S3"), (LAMP, "H1")]);
    let block = &mut b.doc(0).title_block;
    block.title = TITLE.into();
    block.file_ref = format!("{TITLE}.toml");
    stamp(&mut b.pages, None);
    b
}

/// Com o S1 ligado vai e volta sem parar, e a lâmpada acende duas vezes por ciclo, só entre os 80 e
/// os 130 mm.
#[test]
fn o_ciclo_segue_a_regua() {
    let built = example(FILE);
    for format in FORMATS {
        for tick in [10, 50, 100] {
            let mut b = built.reopened(format);
            b.tick_ms = tick;
            b.run_ms(1000);
            assert_eq!(b.stroke("1A1"), 0, "sem o S1 não anda");
            b.switch("S1", true);
            let (mut arrivals, mut flashes) = (0, 0);
            let mut last = (false, false);
            let mut before = 0.0;
            for _ in 0..(12_000 / tick) {
                b.run(1);
                let mm = b.position("1A1") * 200.0;
                let now = (mm >= 199.0, b.active("H1"));
                arrivals += usize::from(now.0 && !last.0);
                flashes += usize::from(now.1 && !last.1);
                if now.1 {
                    let (low, high) = (mm.min(before), mm.max(before));
                    assert!(high >= 78.0 && low <= 132.0, "{format} {tick} ms: {mm} mm");
                }
                (last, before) = (now, mm);
            }
            assert!(arrivals >= 2, "{format} {tick} ms: {arrivals} idas");
            assert!(
                flashes + 1 >= 2 * arrivals,
                "{format} {tick} ms: {flashes} em {arrivals} idas"
            );
        }
    }
}

#[test]
fn a_verificacao_nao_encontra_nada() {
    let found = inspect(Default::default(), &build().pages);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
#[ignore = "só a pedido: grava a folha em .provas"]
fn escreve_a_folha_da_regua() {
    write_proof("régua", &build().pages);
}

#[test]
#[ignore = "só a pedido: grava o exemplo"]
fn escreve_o_exemplo_da_regua() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(FILE);
    save_project(&path, &build().pages, 0).unwrap();
}
