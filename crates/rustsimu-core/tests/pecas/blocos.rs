//! Os blocos de válvulas (FS084 a FS093): as que a pressão comuta, os temporizadores com
//! reservatório, os módulos de passo, o sequenciador, o comando bimanual e os redundantes.
//!
//! Os tempos vêm de uma conta feita à parte: o caudal da ISO 6358 por cada resistência, integrado
//! até a pressão de comutação. A ordem dos passos e o que cada gaveta faz vêm das fichas.

use crate::comum::bancada::{near, Bench, CONTACT_NO, LAMP, SOLENOID, SWITCH};
use crate::ensaio::{
    end_of, fluid, regulate, rig, set, settles, takes, times, End, FORMATS, PART, TANK,
};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::sim::commands::{is_drive_part, readings};
use rustsimu_core::symbols::params::air::{NOMINAL_FLOW, OPENING, VOLUME};
use rustsimu_core::symbols::params::blocks as p;
use rustsimu_core::symbols::params::flow::SWITCH_PRESSURE;
use rustsimu_core::symbols::params::supply::{MAX_FLOW, PRESSURE, VALVE_FLOW};
use rustsimu_core::symbols::params::valves::{
    HELD_POSITION, MIN_VOLTAGE, RETURN_TIME, SWITCH_TIME,
};
use rustsimu_core::text::i18n::AppLanguage;
use End::{Air, Out};

fn reading(b: &Bench) -> String {
    let all = readings(AppLanguage::PtPt, &b.pages[0].doc, 100);
    let found = all.into_iter().find(|r| r.tag == PART);
    found.expect("leitura da peça").value
}

/// A pressão da fonte que está numa via.
fn air(b: &mut Bench, port: &str, kpa: f64) {
    set(b, &end_of(port), PRESSURE, kpa / 1000.0);
}

/// O que as que têm uma só passagem demoram a encher um reservatório até esta pressão: `(caudal
/// nominal, litros, kPa, segundos)`.
const THIN: (f64, f64, f64, f64) = (0.1, 0.001, 50.0, 2.0013);
const WIDE: (f64, f64, f64, f64) = (5000.0, 20.0, 400.0, 0.9699);

/// Os segundos até acontecer alguma coisa.
fn until(b: &mut Bench, limit: f64, done: impl Fn(&Bench) -> bool) -> f64 {
    let ticks = (1..=(limit * 1000.0) as u64 / b.tick_ms).find(|_| {
        b.run(1);
        done(b)
    });
    ticks.map_or(f64::INFINITY, |t| (t * b.tick_ms) as f64 / 1000.0)
}

// --- Comutadas pela pressão ou pelo vácuo -----------------------------------------------------

fn switched(class: &str, at: f64) -> Bench {
    let ends = [("1", Air(600.0)), ("2", Out(0.05, 0.0)), ("12", Air(0.0))];
    let mut b = rig(class, &ends);
    set(&mut b, PART, SWITCH_PRESSURE, at);
    b
}

/// Passa por estas pressões no piloto, uma a seguir à outra: `(kPa, atuada)`.
#[track_caller]
fn sweep(b: &Bench, steps: &[(f64, bool)]) {
    for format in FORMATS {
        for tick in [10, 100] {
            let mut b = b.reopened(format);
            b.tick_ms = tick;
            for &(kpa, on) in steps {
                air(&mut b, "12", kpa);
                b.run_ms(2000);
                let case = format!("{kpa} kPa, {format}, {tick} ms");
                near(&case, b.kpa_in(TANK), if on { 600.0 } else { 0.0 }, 2.0);
                assert_eq!(b.stroke(PART), if on { 1000 } else { 0 }, "{case}");
            }
        }
    }
}

/// O que as duas cumprem: o caudal, e o ar da via 1 que move a gaveta.
fn pressure_operated(class: &str, on: f64) {
    let table = [THIN, (100.0, 0.8, 400.0, 1.2556), WIDE];
    for (flow, litres, kpa, expected) in table {
        let ends = [("1", Air(600.0)), ("2", Out(litres, 0.0)), ("12", Air(on))];
        let mut b = rig(class, &ends);
        set(&mut b, PART, NOMINAL_FLOW, flow);
        takes(&format!("{class} {flow} l/min"), &b, kpa, expected);
    }
    let mut b = switched(class, if on > 0.0 { 3.0 } else { -0.025 });
    air(&mut b, "12", on);
    air(&mut b, "1", 100.0);
    b.run_ms(3000);
    assert_eq!(b.stroke(PART), 0, "{class} sem ar que chegue para a gaveta");
    near(class, b.kpa_in(TANK), 0.0, 0.0);
    air(&mut b, "1", 600.0);
    b.run_ms(3000);
    near(class, b.kpa_in(TANK), 600.0, 2.0);
}

/// FS084.
#[test]
fn comutacao_por_vacuo() {
    let class = "PVG1V";
    let steps = [
        (0.0, false),
        (-23.0, false),
        (-27.0, true),
        (-23.0, true),
        (-20.0, false),
        (-23.0, false),
        (300.0, false),
    ];
    sweep(&switched(class, -0.025), &steps);
    let steps = [
        (-97.0, false),
        (-100.0, true),
        (-98.0, true),
        (-95.0, false),
    ];
    sweep(&switched(class, -0.1), &steps);
    sweep(&switched(class, 0.0), &[(0.0, true), (-50.0, true)]);
    pressure_operated(class, -60.0);

    let mut b = switched(class, -0.025);
    assert!(adjustable(&b));
    air(&mut b, "12", -40.0);
    b.run_ms(2000);
    assert_eq!(b.stroke(PART), 1000);
    assert_eq!(reading(&b), "-0,40 de -0,25 bar");
    regulate(&mut b, -0.06);
    b.run_ms(2000);
    assert_eq!(b.stroke(PART), 0, "regulada para mais vácuo");
}

/// FS085.
#[test]
fn valvula_de_sequencia() {
    let class = "PVG1";
    let steps = [
        (0.0, false),
        (297.0, false),
        (303.0, true),
        (293.0, true),
        (287.0, false),
        (297.0, false),
    ];
    sweep(&switched(class, 3.0), &steps);
    let steps = [
        (1997.0, false),
        (2000.0, true),
        (1993.0, true),
        (1987.0, false),
    ];
    sweep(&switched(class, 20.0), &steps);
    sweep(&switched(class, 0.0), &[(0.0, true), (300.0, true)]);
    pressure_operated(class, 600.0);

    let mut b = switched(class, 3.0);
    assert!(adjustable(&b));
    air(&mut b, "12", 400.0);
    b.run_ms(2000);
    assert_eq!(b.stroke(PART), 1000);
    assert_eq!(reading(&b), "4,00 de 3,00 bar");
    regulate(&mut b, 0.45);
    b.run_ms(2000);
    assert_eq!(b.stroke(PART), 0, "regulada para mais pressão");
    air(&mut b, "12", 460.0);
    b.run_ms(2000);
    assert_eq!(b.stroke(PART), 1000);
}

/// Se a peça tem a janela com que se regula em marcha.
fn adjustable(b: &Bench) -> bool {
    let (_, id) = b.id_of(PART);
    let items = &b.pages[0].doc.items;
    is_drive_part(items.iter().find(|i| i.id == id).unwrap())
}

// --- Temporizadores com reservatório ----------------------------------------------------------

fn timer(class: &str, litres: f64) -> Bench {
    let ends = [("1", Air(600.0)), ("2", Out(litres, 0.0)), ("12", Air(0.0))];
    rig(class, &ends)
}

/// `(abertura, caudal, reservatório, piloto, pressão de comutação, segundos)`.
const TIMER: [(f64, f64, f64, f64, f64, f64); 9] = [
    (100.0, 10.0, 0.01, 600.0, 0.3, 0.1108),
    (5.0, 10.0, 0.01, 600.0, 0.3, 2.2166),
    (100.0, 0.1, 0.001, 600.0, 0.3, 1.1083),
    (10.0, 5000.0, 5.0, 600.0, 0.3, 1.1083),
    (50.0, 5000.0, 100.0, 600.0, 0.3, 4.4333),
    (5.0, 10.0, 0.001, 600.0, 0.3, 0.2217),
    (5.0, 10.0, 0.1, 600.0, 0.01, 0.7266),
    (5.0, 10.0, 0.01, 2000.0, 1.9, 5.5545),
    (5.0, 10.0, 0.01, 400.0, 0.3, 3.3407),
];

fn reservoir_timer(class: &str) {
    let rest = if class == "PVG3" { 600.0 } else { 0.0 };
    let changed = move |b: &Bench| (b.kpa_in(TANK) - rest).abs() > 5.0;
    for (opening, flow, litres, pilot, at, expected) in TIMER {
        let mut b = timer(class, 0.01);
        let settings = [
            (OPENING, opening),
            (NOMINAL_FLOW, flow),
            (VOLUME, litres),
            (SWITCH_PRESSURE, at),
        ];
        for (key, value) in settings {
            set(&mut b, PART, key, value);
        }
        for format in FORMATS {
            let mut b = b.reopened(format);
            b.run_ms(2000);
            near("em repouso", b.kpa_in(TANK), rest, 2.0);
            b.tick_ms = 10;
            air(&mut b, "12", pilot);
            let measured = until(&mut b, 10.0, changed);
            let what = format!("{class} {settings:?} ({format})");
            near(&what, measured, expected, expected * 0.02 + 0.03);
            b.run_ms(1000);
            near("comutado", b.kpa_in(TANK), 600.0 - rest, 2.0);
        }
    }
    // Fechado nunca comuta.
    let mut b = timer(class, 0.01);
    set(&mut b, PART, OPENING, 0.0);
    air(&mut b, "12", 600.0);
    settles("fechado", &b, rest);
    // Cortado o sinal, a retenção esvazia o reservatório: volta logo, e recomeça do princípio.
    let mut b = timer(class, 0.01);
    set(&mut b, PART, OPENING, 5.0);
    b.run_ms(2000);
    b.tick_ms = 10;
    air(&mut b, "12", 600.0);
    b.run_ms(1900);
    near("ainda não", b.kpa_in(TANK), rest, 2.0);
    air(&mut b, "12", 0.0);
    b.run_ms(300);
    air(&mut b, "12", 600.0);
    near("de novo", until(&mut b, 10.0, changed), 2.2166, 0.08);
    b.run_ms(1000);
    assert_eq!(b.stroke(PART), 1000, "{class}");
    air(&mut b, "12", 0.0);
    let back = until(&mut b, 5.0, |b| (b.kpa_in(TANK) - rest).abs() < 100.0);
    assert!(back < 0.3, "{class}: volta em {back} s");
    b.run_ms(1000);
    assert_eq!(b.stroke(PART), 0);
    // Regula-se em marcha.
    assert!(adjustable(&b));
    regulate(&mut b, 10.0);
    air(&mut b, "12", 600.0);
    near("a 10 %", until(&mut b, 10.0, changed), 1.1083, 0.06);
    b.run_ms(20_000);
    assert_eq!(reading(&b), "6,00 de 3,00 bar");

    // O caudal da válvula, com o tempo que o reservatório demora a mais no fechado.
    let (pilot, extra) = if class == "PVG3" {
        (0.0, 0.0)
    } else {
        (600.0, 0.1108)
    };
    for (flow, litres, kpa, expected) in [THIN, (50.0, 0.4, 400.0, 1.2556), WIDE] {
        let mut b = timer(class, litres);
        set(&mut b, PART, VALVE_FLOW, flow);
        air(&mut b, "12", pilot);
        takes(&format!("{class} {flow} l/min"), &b, kpa, expected + extra);
    }
}

/// FS086.
#[test]
fn temporizador_com_reservatorio_nf() {
    reservoir_timer("PVG2");
}

/// FS087.
#[test]
fn temporizador_com_reservatorio_na() {
    reservoir_timer("PVG3");
}

// --- Módulos de passo e sequenciador ----------------------------------------------------------

/// A peça com uma fonte sem ar encostada a cada entrada e um reservatório pequeno a cada saída;
/// `P` tem 6 bar.
fn around(class: &str, inputs: &[&str], outputs: &[&str]) -> Bench {
    let mut b = Bench::new(1);
    fluid(&mut b, class, PART, (600, 600));
    for way in inputs {
        let (tag, at) = (end_of(way), b.port(PART, way));
        fluid(&mut b, "PPE1", &tag, at);
        set(&mut b, &tag, MAX_FLOW, 5000.0);
        air(&mut b, way, if *way == "P" { 600.0 } else { 0.0 });
    }
    for way in outputs {
        let (tag, at) = (end_of(way), b.port(PART, way));
        fluid(&mut b, "ADEP1", &tag, at);
        set(&mut b, &tag, VOLUME, 0.01);
    }
    b
}

const INPUTS: [&str; 5] = ["P", "Yn", "Zn+1", "L", "X"];
const OUTPUTS: [&str; 3] = ["A", "Zn", "Yn+1"];

/// O ar em A, em Zn e em Yn+1.
#[track_caller]
fn gives(b: &mut Bench, what: &str, out: [bool; 3]) {
    b.run_ms(1500);
    for (way, on) in OUTPUTS.iter().zip(out) {
        let kpa = b.kpa_in(&end_of(way));
        near(
            &format!("{what}: {way}"),
            kpa,
            if on { 600.0 } else { 0.0 },
            3.0,
        );
    }
}

fn impulse(b: &mut Bench, port: &str) {
    air(b, port, 600.0);
    b.run_ms(500);
    air(b, port, 0.0);
    b.run_ms(500);
}

fn stepper(class: &str) {
    let starts_on = class == "PG2";
    let build = || around(class, &INPUTS, &OUTPUTS);
    const OFF: [bool; 3] = [false; 3];
    const ON: [bool; 3] = [true, true, false];
    for format in FORMATS {
        let mut b = build().reopened(format);
        gives(&mut b, "no arranque", if starts_on { ON } else { OFF });
        impulse(&mut b, "Zn+1");
        gives(&mut b, "apagado pelo seguinte", OFF);
        assert_eq!((b.stroke(PART), reading(&b)), (0, "Desligado".into()));
        impulse(&mut b, "X");
        gives(&mut b, "a confirmação sozinha", OFF);
        impulse(&mut b, "Yn");
        gives(&mut b, "ligado pelo anterior", ON);
        assert_eq!((b.stroke(PART), reading(&b)), (1, "Ligado".into()));
        air(&mut b, "X", 600.0);
        gives(&mut b, "confirmado", [true; 3]);
        assert_eq!(b.stroke(PART), 2);
        air(&mut b, "X", 0.0);
        gives(&mut b, "sem confirmação", ON);
        // Sem alimentação não dá ar, mas lembra-se.
        air(&mut b, "P", 0.0);
        gives(&mut b, "sem P", OFF);
        air(&mut b, "P", 600.0);
        gives(&mut b, "outra vez com P", ON);
        // O rearme apaga o A, e liga o B.
        if starts_on {
            impulse(&mut b, "Zn+1");
        }
        impulse(&mut b, "L");
        gives(&mut b, "rearmado", if starts_on { ON } else { OFF });
        // A mão, na barra do lado do piloto que o muda.
        b.press(PART);
        b.run_ms(500);
        b.release(PART);
        gives(&mut b, "à mão", if starts_on { OFF } else { ON });
        b.press(PART);
        b.run_ms(500);
        b.release(PART);
        gives(&mut b, "outra vez à mão", if starts_on { ON } else { OFF });
    }
    for (side, on) in [(p::LEFT, false), (p::RIGHT, true)] {
        let mut b = build();
        b.change(PART, Change::Param(p::INITIAL_POSITION, side.into()));
        for format in FORMATS {
            gives(&mut b.reopened(format), side, if on { ON } else { OFF });
        }
    }
    for (held, on) in [(1.0, false), (2.0, true)] {
        let mut b = build();
        set(&mut b, PART, HELD_POSITION, held);
        for format in FORMATS {
            let mut b = b.reopened(format);
            for port in ["Yn", "Zn+1", "L"] {
                impulse(&mut b, port);
                gives(&mut b, "mantido à força", if on { ON } else { OFF });
            }
        }
    }
    for (flow, litres, kpa, expected) in [THIN, (60.0, 0.48, 400.0, 1.2556), WIDE] {
        let mut b = around(class, &["P"], &["A"]);
        b.change(PART, Change::Param(p::INITIAL_POSITION, p::RIGHT.into()));
        set(&mut b, PART, NOMINAL_FLOW, flow);
        set(&mut b, &end_of("A"), VOLUME, litres);
        for format in FORMATS {
            let mut b = b.reopened(format);
            b.tick_ms = 10;
            let full = |b: &Bench| b.kpa_in(&end_of("A")) >= kpa;
            let measured = until(&mut b, 5.0, full);
            let what = format!("{class} {flow} l/min ({format})");
            near(&what, measured, expected, expected * 0.02 + 0.02);
        }
    }
}

/// FS088.
#[test]
fn modulo_de_passo_a() {
    stepper("PG1");
}

/// FS089. Começa ligado, e o rearme volta a ligá-lo.
#[test]
fn modulo_de_passo_b() {
    stepper("PG2");
}

/// Três módulos A e um B em fila, encostados ou com tubos entre eles, com o último a chamar o primeiro: só um dá ar de cada vez.
#[test]
fn uma_cadeia_de_modulos_de_passo() {
    chain(39);
    chain(90);
}

fn chain(pitch: i32) {
    let mut b = Bench::new(1);
    let tags = ["1K1", "1K2", "1K3", "1K4"];
    for (n, tag) in tags.iter().enumerate() {
        let class = if n == 3 { "PG2" } else { "PG1" };
        fluid(&mut b, class, tag, (300 + pitch * n as i32, 300));
    }
    for pair in tags.windows(2).filter(|_| pitch > 39) {
        for (from, to) in [("Yn+1", "Yn"), ("P'", "P"), ("Zn+1", "Zn"), ("L'", "L")] {
            b.tube((pair[0], from), (pair[1], to), false);
        }
    }
    // As voltas do último para o primeiro, por cima e por baixo.
    for (last, first, dy) in [("Yn+1", "Yn", -60), ("Zn+1", "Zn", 90)] {
        let (from, to) = (b.port(tags[3], last), b.port(tags[0], first));
        let (right, left) = (from.0 + 24, to.0 - 24);
        let y = from.1 + dy;
        let path = [
            from,
            (right, from.1),
            (right, y),
            (left, y),
            (left, to.1),
            to,
        ];
        crate::ensaio::lay(&mut b, &path);
    }
    // As fontes encostam às vias.
    let sources = [("0Z1", tags[0], "P"), ("0Z2", tags[0], "L")];
    let checks = [("8Z0", 0), ("8Z1", 1), ("8Z2", 2), ("8Z3", 3)].map(|(z, n)| (z, tags[n], "X"));
    for (source, tag, port) in sources.into_iter().chain(checks) {
        let at = b.port(tag, port);
        fluid(&mut b, "PPE1", source, at);
        let mpa = if port == "P" { 0.6 } else { 0.0 };
        set(&mut b, source, PRESSURE, mpa);
    }
    // Uma saída A sem nada deixava fugir o ar da peça.
    for (n, tag) in tags.iter().enumerate() {
        let at = b.port(tag, "A");
        let tank = format!("7Z{n}");
        fluid(&mut b, "ADEP1", &tank, at);
        set(&mut b, &tank, VOLUME, 0.01);
    }
    let on = |b: &Bench| -> Vec<usize> { (0..4).filter(|&n| b.active(tags[n])).collect() };
    for format in FORMATS {
        let mut b = b.reopened(format);
        b.run_ms(1000);
        assert_eq!(on(&b), [3], "começa no último, à espera");
        for n in [3, 0, 1, 2, 3, 0, 1] {
            assert_eq!(on(&b), [n], "{format}");
            // As confirmações dos outros passos não contam.
            let other = format!("8Z{}", (n + 1) % 4);
            set(&mut b, &other, PRESSURE, 0.6);
            b.run_ms(500);
            set(&mut b, &other, PRESSURE, 0.0);
            b.run_ms(500);
            assert_eq!(on(&b), [n], "{format}");
            let own = format!("8Z{n}");
            set(&mut b, &own, PRESSURE, 0.6);
            b.run_ms(1000);
            set(&mut b, &own, PRESSURE, 0.0);
            b.run_ms(500);
        }
        assert_eq!(on(&b), [2]);
        set(&mut b, "0Z2", PRESSURE, 0.6);
        b.run_ms(1000);
        set(&mut b, "0Z2", PRESSURE, 0.0);
        b.run_ms(500);
        assert_eq!(on(&b), [3], "rearmada ({format})");
    }
}

/// FS090.
#[test]
fn sequenciador() {
    let outputs: Vec<String> = (1..=12).map(|n| format!("A{n}")).collect();
    let checks: Vec<String> = (1..=12).map(|n| format!("X{n}")).collect();
    let mut inputs = vec!["P", "MAN", "AUTO", "L"];
    inputs.extend(checks.iter().map(String::as_str));
    let outputs: Vec<&str> = outputs.iter().map(String::as_str).collect();
    let on = |b: &Bench| -> Vec<usize> {
        let with_air = |n: &usize| b.kpa_in(&end_of(&format!("A{n}"))) > 500.0;
        (1..=12).filter(with_air).collect()
    };
    let b = around("PSEQ", &inputs, &outputs);
    for (format, tick) in FORMATS.into_iter().zip([20, 50, 100]) {
        let mut b = b.reopened(format);
        b.tick_ms = tick;
        b.run_ms(500);
        assert_eq!((on(&b), b.stroke(PART)), (vec![1], 0));
        assert_eq!(reading(&b), "Passo 1 de 12");
        // Sem AUTO as confirmações não contam, e cada impulso em MAN avança um.
        impulse(&mut b, "X1");
        assert_eq!(on(&b), [1], "sem AUTO");
        impulse(&mut b, "MAN");
        impulse(&mut b, "MAN");
        assert_eq!((on(&b), b.stroke(PART)), (vec![3], 2));
        impulse(&mut b, "L");
        assert_eq!(on(&b), [1], "rearmado");
        air(&mut b, "AUTO", 600.0);
        impulse(&mut b, "X5");
        assert_eq!(on(&b), [1], "a confirmação de outro passo");
        for n in 1..=12 {
            assert_eq!(on(&b), [n], "{format} {tick} ms");
            impulse(&mut b, &format!("X{n}"));
        }
        assert_eq!(on(&b), [1], "do último volta ao primeiro");
        impulse(&mut b, "X1");
        air(&mut b, "P", 0.0);
        b.run_ms(1500);
        assert!(on(&b).is_empty(), "sem alimentação");
        air(&mut b, "P", 600.0);
        b.run_ms(1500);
        assert_eq!(on(&b), [2], "lembra-se do passo");
    }
}

// --- Comando bimanual -------------------------------------------------------------------------

fn two_hands() -> Bench {
    let ends = [("11", Air(0.0)), ("12", Air(0.0)), ("2", Out(0.01, 0.0))];
    rig("PBIM", &ends)
}

/// Carrega com uma mão e, passado este tempo, com a outra: se há ar na saída.
fn both_after(b: &mut Bench, [first, second]: [&str; 2], seconds: f64, kpa: f64) -> bool {
    b.tick_ms = 10;
    air(b, first, kpa);
    b.run_ms((seconds * 1000.0).round() as u64);
    assert_eq!(b.kpa_in(TANK), 0.0, "uma mão só não dá ar");
    air(b, second, kpa);
    b.run_ms(1500);
    let out = b.kpa_in(TANK);
    assert!(out < 3.0 || (out - kpa).abs() < 3.0, "{out}");
    out > 100.0
}

/// FS091.
#[test]
fn comando_bimanual() {
    // O tempo entre as mãos que ainda conta: `(abertura, caudal, pressão, segundos)`.
    for (opening, flow, kpa, limit) in [
        (100.0, 50.0, 600.0, 0.5),
        (100.0, 50.0, 300.0, 0.477),
        (100.0, 50.0, 800.0, 0.508),
        (50.0, 50.0, 600.0, 1.0),
        (100.0, 100.0, 600.0, 0.25),
        (100.0, 25.0, 600.0, 1.0),
    ] {
        let mut b = two_hands();
        set(&mut b, PART, OPENING, opening);
        set(&mut b, PART, NOMINAL_FLOW, flow);
        for (format, hands) in FORMATS
            .iter()
            .zip([["11", "12"], ["12", "11"], ["11", "12"]])
        {
            let what = format!("{opening} % {flow} l/min {kpa} kPa {hands:?}");
            let try_at = |s: f64| both_after(&mut b.reopened(format), hands, s, kpa);
            assert!(try_at(0.0), "{what}: ao mesmo tempo");
            assert!(try_at(limit * 0.92), "{what}: a tempo");
            assert!(!try_at(limit * 1.08), "{what}: tarde de mais");
        }
    }
    for (key, value, late) in [(OPENING, 0.0, true), (NOMINAL_FLOW, 0.1, true)] {
        let mut b = two_hands();
        set(&mut b, PART, key, value);
        let gave = both_after(&mut b, ["11", "12"], 4.0, 600.0);
        assert_eq!(gave, late, "{key} {value}: o reservatório não enche");
    }
    let mut b = two_hands();
    set(&mut b, PART, NOMINAL_FLOW, 5000.0);
    assert!(!both_after(&mut b, ["11", "12"], 0.1, 600.0), "enche logo");
}

/// Largar uma mão corta o ar, e só volta a dar depois de se largarem as duas.
#[test]
fn comando_bimanual_que_se_larga() {
    for tick in [10, 50, 100] {
        let mut b = two_hands();
        b.tick_ms = tick;
        let hands = |b: &mut Bench, left: bool, right: bool| {
            air(b, "11", if left { 600.0 } else { 0.0 });
            air(b, "12", if right { 600.0 } else { 0.0 });
            b.run_ms(1500);
            (b.kpa_in(TANK) > 500.0, b.stroke(PART))
        };
        assert_eq!(hands(&mut b, false, false), (false, 0));
        assert_eq!(hands(&mut b, true, true), (true, 1), "{tick} ms");
        b.run_ms(10_000);
        assert_eq!(hands(&mut b, true, true), (true, 1), "não se corta sozinho");
        assert_eq!(hands(&mut b, true, false), (false, 2), "larga uma");
        assert_eq!(hands(&mut b, true, true), (false, 2), "carrega outra vez");
        assert_eq!(hands(&mut b, false, true), (false, 2));
        assert_eq!(hands(&mut b, false, false), (false, 0));
        assert_eq!(hands(&mut b, true, true), (true, 1), "largadas as duas");
    }
}

// --- Blocos redundantes -----------------------------------------------------------------------

/// O bloco `1V1`, um reservatório na saída que as duas gavetas atuam, um interruptor e uma bobina
/// para cada solenoide, e uma lâmpada para cada detector de posição.
fn safety(class: &str, litres: f64) -> Bench {
    let work = if class == "PSEG5" { "4" } else { "2" };
    let mut b = rig(class, &[("1", Air(600.0)), (work, Out(litres, 0.0))]);
    for (n, side) in ["A", "B"].iter().enumerate() {
        let x = 1200 + 120 * n as i32;
        b.branch(
            x,
            (SWITCH, &format!("0S{side}")),
            (SOLENOID, &format!("1Y1{side}")),
        );
        let lamp = format!("8H{side}");
        b.branch(x + 60, (CONTACT_NO, &format!("1B1{side}")), (LAMP, &lamp));
    }
    b
}

fn safety_block(class: &str, flow: f64, litres: f64, [switch, back]: [f64; 2]) {
    let build = safety(class, 0.01);
    let coils = |b: &mut Bench, on: [bool; 2]| {
        for (side, on) in ["0SA", "0SB"].iter().zip(on) {
            b.switch(side, on);
        }
    };
    let lamps = |b: &Bench| ["8HA", "8HB"].map(|lamp| b.active(lamp));
    for (format, tick) in FORMATS.into_iter().zip([10, 50, 100]) {
        let mut b = build.reopened(format);
        b.tick_ms = tick;
        for on in [
            [false, false],
            [true, false],
            [true, true],
            [false, true],
            [false, false],
            [false, true],
            [true, true],
            [false, false],
        ] {
            coils(&mut b, on);
            b.run_ms(1500);
            let kpa = if on == [true; 2] { 600.0 } else { 0.0 };
            near(&format!("{class} {on:?}"), b.kpa_in(TANK), kpa, 2.0);
            assert_eq!(lamps(&b), on, "{class}: detectores");
            assert_eq!(b.active(PART), on == [true; 2]);
            let state = match on {
                [true, true] => "As duas atuadas",
                [true, false] => "Só a gaveta A",
                [false, true] => "Só a gaveta B",
                [false, false] => "Em repouso",
            };
            assert_eq!(reading(&b), state);
        }
        // O comando manual carrega nas duas.
        b.press(PART);
        b.run_ms(1500);
        near("à mão", b.kpa_in(TANK), 600.0, 2.0);
        b.release(PART);
        b.run_ms(1500);
        near("largada", b.kpa_in(TANK), 0.0, 1.0);
    }
    for (volts, moves) in [(0.1, true), (23.0, true), (25.0, false), (300.0, false)] {
        let mut b = safety(class, 0.01);
        set(&mut b, PART, MIN_VOLTAGE, volts);
        let mut b = b.reopened("toml");
        coils(&mut b, [true; 2]);
        b.run_ms(1500);
        assert_eq!(
            b.active(PART),
            moves,
            "{class} com 24 V e mínimo de {volts} V"
        );
    }
    for (go, back) in [
        (switch, back),
        (1e-4, 1e-4),
        (1.0, 2.0),
        (10.0, 0.5),
        (0.5, 10.0),
    ] {
        let mut b = safety(class, 0.01);
        set(&mut b, PART, SWITCH_TIME, go);
        set(&mut b, PART, RETURN_TIME, back);
        let mut b = b.reopened("toml");
        b.run_ms(500);
        for (on, expected) in [(true, go), (false, back)] {
            b.tick_ms = if expected < 0.1 { 2 } else { 20 };
            coils(&mut b, [on; 2]);
            let measured = until(&mut b, 12.0, |b| b.active(PART) == on);
            let what = format!("{class} {go} s e {back} s, {on}");
            near(
                &what,
                measured,
                expected,
                expected * 0.02 + 3.0 * b.tick_ms as f64 / 1000.0,
            );
        }
    }
    for (flow, litres, kpa, expected) in [THIN, (flow, litres, 400.0, 1.2556), WIDE] {
        let mut b = safety(class, litres);
        set(&mut b, PART, NOMINAL_FLOW, flow);
        let mut b = b.reopened("toml");
        b.press(PART);
        times(
            &format!("{class} {flow} l/min"),
            &mut b,
            kpa,
            expected + switch,
        );
    }
}

/// FS092.
#[test]
fn bloco_de_seguranca_5_2() {
    safety_block("PSEG5", 950.0, 7.6, [0.022, 0.056]);
    // Em repouso, e com uma só gaveta, o ar está do outro lado.
    let mut b = rig("PSEG5", &[("1", Air(600.0)), ("2", Out(0.01, 0.0))]);
    b.run_ms(1000);
    near("a 2 em repouso", b.kpa_in(TANK), 600.0, 2.0);
    b.press(PART);
    b.run_ms(1000);
    near("a 2 com as duas", b.kpa_in(TANK), 0.0, 1.0);
}

/// FS093.
#[test]
fn bloco_de_seguranca_3_2() {
    safety_block("PSEG3", 1050.0, 8.4, [0.024, 0.054]);
}
