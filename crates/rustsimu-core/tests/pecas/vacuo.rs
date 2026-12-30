//! Os geradores de vácuo, a ventosa e a economizadora (FS079 a FS083).
//!
//! Os valores esperados vêm de uma conta feita à parte. A sucção de um gerador desce a direito até
//! ao vácuo máximo, e por isso um volume esvazia-se com a constante de tempo `V · vácuo / sucção`
//! (integrada com os 10 ml do tubo e a entrada do reservatório); o que entra por uma fuga ou pela economizadora é o caudal da ISO 6358.

use crate::comum::bancada::{near, Bench};
use crate::ensaio::{at_any_speed, end_of, fluid, pipe, rig, set, End, FORMATS, PART, TANK};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::sim::commands::readings;
use rustsimu_core::symbols::params::air::VOLUME;
use rustsimu_core::symbols::params::supply::PRESSURE;
use rustsimu_core::symbols::params::vacuum as v;
use rustsimu_core::symbols::pneu::symbols::leitura_manometro;
use rustsimu_core::text::i18n::AppLanguage;
use End::{Air, Empty, Out};

fn reading(b: &Bench) -> String {
    let all = readings(AppLanguage::PtPt, &b.pages[0].doc, 100);
    let found = all.into_iter().find(|r| r.tag == PART);
    found.expect("leitura da peça").value
}

/// O gerador com 6 bar, a aspirar de um reservatório.
fn generator(class: &str, litres: f64) -> Bench {
    rig(class, &[("1", Air(600.0)), ("2", Out(litres, 0.0))])
}

/// Quanto demora o reservatório de um quarto desta depressão até ela, em cada formato.
#[track_caller]
fn empties(what: &str, b: &Bench, kpa: f64, expected: f64) {
    for format in FORMATS {
        let mut b = b.reopened(format);
        b.tick_ms = 10;
        let mut until = |kpa: f64| {
            let ticks = (0..1000).find(|_| {
                b.run(1);
                b.kpa_in(TANK) <= kpa
            });
            ticks.map_or(f64::INFINITY, |n| f64::from(n + 1) / 100.0)
        };
        until(kpa / 4.0);
        let measured = until(kpa);
        let what = format!("{what} ({format})");
        near(&what, measured, expected, expected * 0.02 + 0.01);
    }
}

/// A depressão em que fica uma via, em cada formato.
#[track_caller]
fn holds(what: &str, b: &Bench, port: &str, expected: f64) {
    for format in FORMATS {
        let mut b = b.reopened(format);
        b.run_ms(5000);
        near(
            &format!("{what} ({format})"),
            b.gauge_at(PART, port),
            expected,
            0.6,
        );
    }
}

/// `(ajuste, valor, litros, depressão, segundos)`.
type Emptying = (&'static str, f64, f64, f64, f64);

/// O que todos cumprem: a curva da sucção, a pressão de trabalho e o consumo.
fn draws(class: &str, deepest: f64, times: &[Emptying]) {
    for &(key, value, litres, kpa, expected) in times {
        let mut b = generator(class, litres);
        set(&mut b, PART, key, value);
        empties(&format!("{class} {key} {value}"), &b, kpa, expected);
    }
    holds(class, &generator(class, 0.1), "2", deepest);
    let mut none = generator(class, 0.1);
    set(&mut none, PART, v::MAX_VACUUM, 0.0);
    holds("sem vácuo", &none, "2", 0.0);
    // Com menos do que a pressão de trabalho, o vácuo é menos na mesma proporção.
    let mut weak = generator(class, 0.1);
    set(&mut weak, PART, v::WORKING_PRESSURE, 12.0);
    holds("a metade da pressão", &weak, "2", deepest / 2.0);
    for (consumption, kpa, expected) in [
        (1.0, 600.0, 1.0),
        (11.6, 600.0, 11.6),
        (1000.0, 600.0, 1000.0),
        (1000.0, 300.0, 571.43),
    ] {
        let mut b = rig(class, &[("1", Air(kpa)), ("2", Out(0.1, 0.0))]);
        set(&mut b, PART, v::AIR_CONSUMPTION, consumption);
        b.run_ms(3000);
        let what = format!("{class} gasta {consumption} a {kpa} kPa");
        near(&what, b.lpm_at(PART, "1"), expected, expected * 0.02);
    }
    at_any_speed(class, 5000, || generator(class, 0.1));
    let mut b = generator(class, 0.1);
    b.run_ms(8000);
    assert_eq!(b.stroke(PART), 1, "{class} a trabalhar");
    assert_eq!(
        reading(&b),
        format!("{:.2} bar", deepest / 100.0).replace('.', ",")
    );
}

/// Sem ar, o vácuo desfaz-se pelo escape.
fn lets_go(class: &str) {
    let mut b = generator(class, 0.1);
    b.run_ms(3000);
    set(&mut b, &end_of("1"), PRESSURE, 0.0);
    b.run_ms(5000);
    near("sem ar", b.kpa_in(TANK), 0.0, 0.5);
    assert_eq!(b.stroke(PART), 0, "{class} parado");
}

/// FS079.
#[test]
fn gerador_de_alto_vacuo() {
    let table = [
        (v::MAX_VACUUM, -0.85, 0.3, -40.0, 1.3461),
        (v::MAX_VACUUM, -0.999, 0.3, -40.0, 1.2575),
        (v::MAX_VACUUM, -0.2, 0.3, -15.0, 0.7308),
        (v::WORKING_PRESSURE, 0.1, 0.3, -40.0, 1.3461),
        (v::WORKING_PRESSURE, 20.0, 0.3, -10.0, 1.0400),
        (v::SUCTION_RATE, 0.1, 0.002, -40.0, 3.1260),
        (v::SUCTION_RATE, 1000.0, 20.0, -40.0, 0.6511),
    ];
    draws("PAV1", -85.0, &table);
    lets_go("PAV1");
}

/// FS080. Aspira mais, com menos vácuo.
#[test]
fn gerador_de_alta_vazao() {
    let table = [
        (v::MAX_VACUUM, -0.6, 0.3, -40.0, 0.6818),
        (v::MAX_VACUUM, -0.999, 0.3, -40.0, 0.5030),
        (v::MAX_VACUUM, -0.2, 0.3, -15.0, 0.2923),
        (v::WORKING_PRESSURE, 0.1, 0.3, -40.0, 0.6818),
        (v::WORKING_PRESSURE, 20.0, 0.3, -10.0, 0.4921),
        (v::SUCTION_RATE, 0.1, 0.002, -40.0, 3.9567),
        (v::SUCTION_RATE, 1000.0, 20.0, -40.0, 0.8328),
    ];
    draws("PAVL", -60.0, &table);
    lets_go("PAVL");
}

/// FS081. Ao cortar o ar, o que está no reservatório sai pela sucção e solta a peça.
#[test]
fn gerador_com_sopro() {
    let table = [
        (v::MAX_VACUUM, -0.85, 0.3, -40.0, 1.3461),
        (v::MAX_VACUUM, -0.999, 0.3, -40.0, 1.2575),
        (v::MAX_VACUUM, -0.2, 0.3, -15.0, 0.7308),
        (v::WORKING_PRESSURE, 0.1, 0.3, -40.0, 1.3461),
        (v::WORKING_PRESSURE, 20.0, 0.3, -10.0, 1.0400),
        (v::SUCTION_RATE, 0.1, 0.002, -40.0, 3.1260),
        (v::SUCTION_RATE, 1000.0, 20.0, -40.0, 0.6511),
    ];
    draws("PAVS", -85.0, &table);
    // O máximo a que chega a via 2, que estava em vácuo, com cada reservatório.
    for (litres, highest) in [(0.001, 0.0), (0.05, 94.76), (10.0, 488.1)] {
        for format in FORMATS {
            let mut b = generator("PAVS", 0.1);
            set(&mut b, PART, VOLUME, litres);
            let mut b = b.reopened(format);
            b.run_ms(60_000);
            near("antes do sopro", b.kpa_in(TANK), -85.0, 0.6);
            set(&mut b, &end_of("1"), PRESSURE, 0.0);
            b.tick_ms = 10;
            let mut top = f64::NEG_INFINITY;
            let mut blew = false;
            for _ in 0..150 {
                b.run(1);
                top = top.max(b.kpa_in(TANK));
                blew |= b.stroke(PART) == 2;
            }
            let what = format!("sopro de {litres} l ({format})");
            near(&what, top.max(0.0), highest, 0.5 + highest * 0.05);
            assert!(blew || litres < 0.01, "{what}: o que se vê");
        }
    }
    let mut b = generator("PAVS", 0.1);
    b.run_ms(3000);
    set(&mut b, &end_of("1"), PRESSURE, 0.0);
    b.run_ms(5000);
    near("depois do sopro", b.kpa_in(TANK), 0.0, 0.5);
    assert_eq!(b.stroke(PART), 0);
}

/// A fonte, um gerador e a ventosa ensaiada.
fn gripper() -> Bench {
    let mut b = Bench::new(1);
    fluid(&mut b, "PPE1", "0Z1", (60, 240));
    fluid(&mut b, "PAV1", "1Z1", (120, 150));
    fluid(&mut b, "PAV1S", PART, (240, 240));
    pipe(&mut b, ("0Z1", "1"), ("1Z1", "1"), 120);
    pipe(&mut b, ("1Z1", "2"), (PART, "1"), 200);
    b
}

/// FS082. Segura a peça se a depressão vezes a área chegar para o peso.
#[test]
fn ventosa() {
    // Com −85 kPa, uma de 20 mm faz 26,70 N.
    let held: [(&[(&'static str, f64)], bool); 12] = [
        (&[], true),
        (&[(v::LOAD, 0.001)], true),
        (&[(v::LOAD, 2.70)], true),
        (&[(v::LOAD, 2.75)], false),
        (&[(v::LOAD, 1000.0)], false),
        (&[(v::LOAD, 27.0), (v::SAFETY_FACTOR, 0.1)], true),
        (&[(v::LOAD, 27.5), (v::SAFETY_FACTOR, 0.1)], false),
        (&[(v::SAFETY_FACTOR, 100.0)], false),
        (&[(v::DIAMETER, 1.0), (v::LOAD, 0.0067)], true),
        (&[(v::DIAMETER, 1.0), (v::LOAD, 0.0070)], false),
        (
            &[
                (v::DIAMETER, 1000.0),
                (v::LOAD, 1000.0),
                (v::SAFETY_FACTOR, 6.7),
            ],
            true,
        ),
        (
            &[
                (v::DIAMETER, 1000.0),
                (v::LOAD, 1000.0),
                (v::SAFETY_FACTOR, 7.0),
            ],
            false,
        ),
    ];
    for (settings, holds) in held {
        let mut b = gripper();
        for &(key, value) in settings {
            set(&mut b, PART, key, value);
        }
        for format in FORMATS {
            let mut b = b.reopened(format);
            b.run_ms(5000);
            near("vácuo na ventosa", b.gauge_at(PART, "1"), -85.0, 0.6);
            assert_eq!(b.active(PART), holds, "{settings:?} ({format})");
            assert_eq!(b.stroke(PART), 1 + u64::from(holds), "{settings:?}");
        }
    }
    for (leak, kpa) in [(0.0, -85.0), (1.0, -70.83), (3.0, -45.25), (1000.0, 0.0)] {
        let mut b = gripper();
        set(&mut b, PART, v::LEAKAGE, leak);
        holds(&format!("fuga de {leak} l/min"), &b, "1", kpa);
    }
    let mut b = gripper();
    b.run_ms(5000);
    assert_eq!(reading(&b), "-0,85 bar · 26,7 N de 1,0 N");
    // Sem ar no gerador, a peça cai.
    set(&mut b, "0Z1", PRESSURE, 0.0);
    b.run_ms(5000);
    assert!(!b.active(PART), "sem vácuo");
    assert_eq!(b.stroke(PART), 1);
}

/// Livre, a ventosa deixa entrar o ar; clica-se nela para a encostar.
#[test]
fn ventosa_que_se_encosta_e_afasta_a_mao() {
    for away in [false, true] {
        let mut b = gripper();
        b.change(PART, Change::Param(v::AWAY, u8::from(away).to_string()));
        for format in FORMATS {
            let mut b = b.reopened(format);
            for click in 0..4 {
                b.run_ms(3000);
                let touching = (click % 2 == 0) != away;
                let kpa = if touching { -85.0 } else { -0.56 };
                near("na ventosa", b.gauge_at(PART, "1"), kpa, 0.6);
                assert_eq!(b.active(PART), touching, "{away} {click} {format}");
                assert_eq!(b.stroke(PART), if touching { 2 } else { 0 });
                b.press(PART);
                b.release(PART);
            }
        }
    }
}

/// FS083. Entre o gerador e a atmosfera: a depressão da linha é a que iguala o que ela deixa entrar
/// ao que o gerador aspira.
#[test]
fn valvula_economizadora() {
    let table: [(&[(&'static str, f64)], f64); 9] = [
        (&[], -57.37),
        (&[(v::SPRING_MIN, 0.0)], -57.37),
        (&[(v::SPRING_MAX, 0.11)], -57.37),
        (&[(v::SPRING_MAX, 1.0)], -40.91),
        (&[(v::SPRING_MIN, 0.9), (v::SPRING_MAX, 1.0)], -34.19),
        (&[(v::FLOW_MIN, 0.001)], -84.99),
        (&[(v::FLOW_MIN, 4.0)], -34.19),
        (&[(v::FLOW_MAX, 1.9)], -57.37),
        // Aberta passa mais do que o gerador aspira: nunca há diferença que a feche.
        (&[(v::FLOW_MAX, 1000.0)], 0.0),
    ];
    for (settings, line) in table {
        let mut b = Bench::new(1);
        fluid(&mut b, "PPE1", "0Z1", (60, 240));
        fluid(&mut b, "PAV1", "1Z1", (120, 60));
        fluid(&mut b, "PVEF", PART, (240, 150));
        fluid(&mut b, "ADEP1", "0Z3", (300, 240));
        set(&mut b, "0Z3", VOLUME, 1000.0);
        pipe(&mut b, ("0Z1", "1"), ("1Z1", "1"), 30);
        pipe(&mut b, ("1Z1", "2"), (PART, "1"), 120);
        pipe(&mut b, (PART, "2"), ("0Z3", "1"), 200);
        for &(key, value) in settings {
            set(&mut b, PART, key, value);
        }
        holds(&format!("{settings:?}"), &b, "1", line);
    }
}

/// Com uma ventosa livre, a outra continua a segurar a peça; sem economizadoras, cai.
#[test]
fn a_economizadora_salva_as_outras_ventosas() {
    for (saves, line) in [(true, -57.39), (false, -0.56)] {
        let mut b = Bench::new(1);
        fluid(&mut b, "PPE1", "0Z1", (60, 240));
        fluid(&mut b, "PAV1", "1Z1", (120, 60));
        pipe(&mut b, ("0Z1", "1"), ("1Z1", "1"), 30);
        for (cup, valve, x) in [("1U1", PART, 240), ("1U2", "1V2", 330)] {
            fluid(&mut b, "PAV1S", cup, (x, 240));
            if saves {
                fluid(&mut b, "PVEF", valve, (x, 150));
                pipe(&mut b, ("1Z1", "2"), (valve, "1"), 120);
                pipe(&mut b, (valve, "2"), (cup, "1"), 210);
            } else {
                pipe(&mut b, ("1Z1", "2"), (cup, "1"), 120);
            }
        }
        b.press("1U2");
        b.release("1U2");
        b.run_ms(5000);
        near("a linha", b.gauge_at("1Z1", "2"), line, 0.6);
        assert_eq!(b.active("1U1"), saves, "a que tem peça");
        assert!(!b.active("1U2"), "a livre");
        if saves {
            assert_eq!(
                [b.stroke(PART), b.stroke("1V2")],
                [0, 1],
                "fecha a da livre"
            );
        }
    }
    // Sem diferença de pressão está aberta.
    let mut b = rig("PVEF", &[("1", Empty), ("2", Out(0.1, 0.0))]);
    b.run_ms(1000);
    assert_eq!(b.stroke(PART), 0);
}

/// Um manómetro na linha de vácuo mostra a depressão, e zero ao desligar.
#[test]
fn o_manometro_mostra_o_vacuo() {
    let mut b = Bench::new(1);
    fluid(&mut b, "PPE1", "0Z1", (60, 240));
    fluid(&mut b, "PAV1", PART, (120, 150));
    fluid(&mut b, "152841", "1P1", (240, 240));
    pipe(&mut b, ("0Z1", "1"), (PART, "1"), 120);
    pipe(&mut b, (PART, "2"), ("1P1", "1"), 280);
    let shown = |b: &Bench| leitura_manometro("152841", b.stroke("1P1"));
    for (bar, line, on) in [(6.0, "-0.09", true), (0.0, "0.00", false)] {
        set(&mut b, "0Z1", PRESSURE, bar);
        b.run_ms(3000);
        assert_eq!((shown(&b).as_str(), b.active("1P1")), (line, on));
    }
}
