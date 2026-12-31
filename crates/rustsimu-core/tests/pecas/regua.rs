//! A régua de distâncias (FS590): cada marca atua um contacto, uma válvula de rolete ou várias peças
//! com a mesma TAG enquanto o cilindro está no troço dela, em mm do curso.

use super::ensaio::{fluid, rig, set, End, FORMATS, PART};
use crate::comum::bancada::{Bench, CONTACT_NO, LAMP};
use rustsimu_core::project::checks::{inspect, Kind};
use rustsimu_core::project::rulers;
use rustsimu_core::symbols::params::air::{PISTON_POSITION, STROKE};
use rustsimu_core::symbols::params::supply::PRESSURE;
use rustsimu_core::symbols::pneu::regua::{self, Marca, REGUA};
use rustsimu_core::text::i18n::AppLanguage;

const RULER: &str = "régua";

/// `(sensor, início, fim)` em mm.
type Marks<'a> = &'a [(&'a str, f64, f64)];

/// O cilindro de duplo efeito `1V1` da bancada, com a régua encaixada e estas marcas.
fn measured(stroke: f64, air: [End; 2], marks: Marks) -> Bench {
    let mut b = rig("PAL2", &[("1", air[0]), ("2", air[1])]);
    set(&mut b, PART, STROKE, stroke);
    let at = b.port(PART, "1");
    fluid(&mut b, REGUA, RULER, (at.0, at.1 - 12));
    let mark = |&(name, de_mm, ate_mm): &(&str, f64, f64)| Marca {
        nome: name.into(),
        de_mm,
        ate_mm,
    };
    let marks: Vec<Marca> = marks.iter().map(mark).collect();
    let (sheet, id) = b.id_of(RULER);
    let items = &mut b.doc(sheet).items;
    regua::poe_marcas(items.iter_mut().find(|i| i.id == id).unwrap(), &marks);
    rulers::refresh(&mut b.pages);
    b
}

/// Um contacto e uma lâmpada por sensor.
fn lamps(b: &mut Bench, names: &[&str]) {
    for (k, name) in (0..).zip(names) {
        b.branch(
            400 + 40 * k,
            (CONTACT_NO, name),
            (LAMP, &format!("H{name}")),
        );
    }
}

fn lit(b: &Bench, name: &str) -> bool {
    b.active(&format!("H{name}"))
}

const STILL: [End; 2] = [End::Empty, End::Empty];
const ADVANCES: [End; 2] = [End::Air(600.0), End::Empty];

/// Parado em cada sítio, só atuam as marcas em que está. O curso é de 200 mm: o cilindro começa onde a tabela diz.
#[test]
fn cada_sensor_atua_no_troco_dele() {
    let marks: Marks = &[
        ("1S1", 0.0, 0.0),
        ("1S2", 200.0, 200.0),
        ("1S3", 60.0, 80.0),
        ("1S4", 100.0, 100.0),
        ("1S5", 70.0, 200.0),
    ];
    let names = ["1S1", "1S2", "1S3", "1S4", "1S5"];
    let table: [(f64, &[&str]); 8] = [
        (0.0, &["1S1"]),
        (56.0, &[]),
        (62.0, &["1S3"]),
        (78.0, &["1S3", "1S5"]),
        (84.0, &["1S5"]),
        (100.0, &["1S4", "1S5"]),
        (106.0, &["1S5"]),
        (200.0, &["1S2", "1S5"]),
    ];
    for (mm, on) in table {
        let mut b = measured(200.0, STILL, marks);
        set(&mut b, PART, PISTON_POSITION, mm);
        lamps(&mut b, &names);
        for format in FORMATS {
            for tick in [10, 50, 100] {
                let mut b = b.reopened(format);
                b.tick_ms = tick;
                b.run_ms(400);
                let seen: Vec<&str> = names.into_iter().filter(|n| lit(&b, n)).collect();
                assert_eq!(seen, on, "a {mm} mm, {format}, {tick} ms");
            }
        }
    }
}

/// A andar, o contacto fecha entre os 120 e os 160 mm. O que o cilindro anda num passo é a folga.
#[test]
fn a_andar_o_contacto_fecha_so_no_troco() {
    for tick in [10, 50, 100] {
        let mut b = measured(400.0, ADVANCES, &[("1S3", 120.0, 160.0)]);
        lamps(&mut b, &["1S3"]);
        b.tick_ms = tick;
        let (mut steps, mut last) = (Vec::new(), 0.0);
        for _ in 0..(5000 / tick) {
            b.run(1);
            let now = b.position(PART) * 400.0;
            // Meio passo da simulação para o contacto ver a haste e outro para a lâmpada acender.
            if lit(&b, "1S3") {
                steps.push((last, now));
            }
            last = now;
        }
        assert_eq!(last, 400.0, "chega ao fim");
        let (first, end) = (steps.first(), steps.last());
        let (Some(first), Some(end)) = (first, end) else {
            panic!("com {tick} ms nunca fechou");
        };
        assert!(first.1 >= 118.0, "com {tick} ms fechou em {first:?}");
        assert!(
            end.0 <= 162.0 + (end.1 - end.0),
            "com {tick} ms abriu em {end:?}"
        );
    }
}

/// Num passo grande a haste salta por cima de um ponto, e o contacto dá na mesma o impulso.
#[test]
fn um_ponto_nunca_fica_por_ver() {
    for tick in [10, 50, 100] {
        let mut b = measured(50.0, ADVANCES, &[("1S3", 25.0, 25.0)]);
        lamps(&mut b, &["1S3"]);
        b.tick_ms = tick;
        let mut pulses = 0;
        let mut before = false;
        for _ in 0..(3000 / tick) {
            b.run(1);
            let now = lit(&b, "1S3");
            pulses += usize::from(now && !before);
            before = now;
        }
        assert_eq!((pulses, b.stroke(PART)), (1, 1000), "com {tick} ms");
    }
}

/// Uma válvula de rolete com a TAG da marca abre com o cilindro lá, e fecha fora.
#[test]
fn a_marca_atua_uma_valvula_de_rolete() {
    for (mm, kpa) in [(40.0, 0.0), (100.0, 500.0), (160.0, 0.0)] {
        let mut b = measured(200.0, STILL, &[("1S3", 80.0, 120.0)]);
        set(&mut b, PART, PISTON_POSITION, mm);
        fluid(&mut b, "PVWM3", "1S3", (120, 400));
        let ways = [b.port("1S3", "1"), b.port("1S3", "2")];
        fluid(&mut b, "PPE1", "0Z8", (ways[0].0, ways[0].1 + 30));
        set(&mut b, "0Z8", PRESSURE, 0.5);
        b.tube(("1S3", "1"), ("0Z8", "1"), false);
        fluid(&mut b, "ADEP1", "0Z9", (ways[1].0, ways[1].1 - 30));
        b.tube(("1S3", "2"), ("0Z9", "1"), false);
        for format in FORMATS {
            let mut b = b.reopened(format);
            b.run_ms(8000);
            let read = b.kpa_in("0Z9");
            assert!((read - kpa).abs() < 5.0, "a {mm} mm ({format}): {read}");
        }
    }
}

/// Um contacto noutra folha, e dois com a mesma TAG, obedecem todos à mesma marca.
#[test]
fn a_marca_vale_em_todas_as_folhas_e_para_todas_as_pecas_com_a_tag() {
    let mut b = measured(200.0, STILL, &[("1S3", 80.0, 120.0)]);
    set(&mut b, PART, PISTON_POSITION, 100.0);
    b.branch(400, (CONTACT_NO, "1S3"), (LAMP, "H1"));
    b.branch(440, (CONTACT_NO, "1S3"), (LAMP, "H2"));
    let other = Bench::new(2).pages.pop().unwrap();
    b.pages.push(other);
    b.branch_on(1, 60, (CONTACT_NO, "1S3"), (LAMP, "H3"));
    b.run_ms(400);
    assert!(["H1", "H2", "H3"].iter().all(|h| b.active(h)));
}

/// A verificação do projeto sabe que o contacto tem quem o acione, e avisa de uma régua solta.
#[test]
fn a_verificacao_conhece_as_marcas() {
    let kinds = |b: &Bench| -> Vec<Kind> {
        let found = inspect(AppLanguage::PtPt, &b.pages).into_iter();
        let about = |k: &Kind| matches!(k, Kind::OrphanContact | Kind::LoneRuler);
        found.map(|f| f.kind).filter(about).collect()
    };
    let mut b = measured(200.0, STILL, &[("1S3", 80.0, 120.0)]);
    lamps(&mut b, &["1S3"]);
    assert_eq!(kinds(&b), []);
    // Levada para longe, já ninguém aciona o contacto.
    let ruler = (b.doc(0).items.iter_mut()).find(|i| regua::e_regua(i));
    ruler.unwrap().x1 += 200;
    rulers::refresh(&mut b.pages);
    assert!(kinds(&b).contains(&Kind::LoneRuler), "{:?}", kinds(&b));
}
