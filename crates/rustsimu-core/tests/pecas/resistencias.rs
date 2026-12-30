//! As resistências (FS275 a FS280, FS282 e FS283): a fixa, os termístores, o varístor, o LDR e os
//! potenciómetros, com cada ajuste no mínimo, no valor inicial e no máximo.
//!
//! Os valores esperados saem das fórmulas escritas aqui e em [`super::contas`].

use super::contas::{root, Heated};
use super::ensaio::set;
use super::folha_da_rede::{ladder, part, BOTH};
use super::passivos::{close, everywhere, pole, text};
use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::network::BranchReading;
use rustsimu_core::sim::commands::{drive_for, DriveView};
use rustsimu_core::sim::set_drive_setpoint;

const SOURCE: i32 = 3021;
/// Uma fonte que também dá tensão negativa, e a massa dela.
const SIGNED: i32 = 3022;
const GROUND: i32 = 3024;
const RESISTOR: i32 = 1050;
const NTC: i32 = 1105;
const PTC: i32 = 1106;
const VARISTOR: i32 = 1107;
const LDR: i32 = 1108;
const LIT_LDR: i32 = 1109;
const POTENTIOMETER: i32 = 1110;
const DOUBLE: i32 = 1111;
const TOP: i32 = 54;
const BOTTOM: i32 = 150;

fn choose(b: &mut Bench, tag: &str, key: &'static str, value: &str) {
    b.change(tag, Change::Param(key, value.into()));
}

/// Uma corrente, que pode ser de nanoamperes.
#[track_caller]
fn amps(what: &str, read: f64, expected: f64) {
    near(what, read, expected, 1e-10 + 0.005 * expected.abs());
}

/// 24 V, R1 em série e a peça.
fn series(tipo: i32, tag: &'static str) -> Bench {
    ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), BOTH),
            part(RESISTOR, "-R1", "1 kΩ", (132, 66), &[TOP, 102]),
            part(tipo, tag, "", (132, 108), &[102, BOTTOM]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 78, 132)],
    )
}

/// Interrompida não passa nada; em curto-circuito, só R1 segura a corrente.
fn open_and_shorted(b: &Bench, tag: &str, volts: f64, ohms: f64) {
    for (fault, expected) in [("open", 0.0), ("shorted", volts / ohms)] {
        let mut b = b.reopened("toml");
        b.change(tag, Change::Fault(fault, true));
        everywhere(&b, 300, |how, b| {
            amps(&format!("{fault}, {how}"), pole(b, "-R1").amps.dc, expected);
        });
    }
}

#[test]
fn resistencia() {
    let start = ladder(
        &[
            part(SOURCE, "-G1", "10", (72, 90), BOTH),
            part(RESISTOR, "-R1", "", (132, 90), &[TOP, BOTTOM]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 78, 132)],
    );
    let check = |what: &str, changes: &[(&'static str, &str)], ohms: f64| {
        let mut b = start.reopened("toml");
        for &(key, value) in changes {
            choose(&mut b, "-R1", key, value);
        }
        everywhere(&b, 300, |how, b| {
            amps(
                &format!("{what}, {how}"),
                pole(b, "-R1").amps.dc,
                10.0 / ohms,
            );
        });
        b
    };
    check("sem valor escrito", &[], 100.0);
    check("mínimo", &[("ohms", "0.001")], 1e-3);
    check("máximo", &[("ohms", "1e8")], 1e8);
    // C10: 4,7 kΩ ± 5 % a 10 V dão de 2,026 a 2,240 mA.
    let r = ("ohms", "4700");
    for (which, ohms) in [("nominal", 4700.0), ("lowest", 4465.0), ("highest", 4935.0)] {
        check(which, &[r, ("deviation", which)], ohms);
    }
    for (part, ohms) in [("0", 4700.0), ("5", 4935.0), ("50", 7050.0)] {
        check(
            part,
            &[r, ("tolerance", part), ("deviation", "highest")],
            ohms,
        );
    }
    // 100 ppm/K: 1 % a mais por cada 100 graus.
    let drifts = |drift, celsius| [r, ("drift", drift), ("celsius", celsius)];
    check("100 ppm/K a 120 °C", &drifts("100", "120"), 4747.0);
    check("100 ppm/K a 20 °C", &drifts("100", "20"), 4700.0);
    check("a −55 °C", &drifts("-10000", "-55"), 4700.0 * 1.75);
    check("a 155 °C", &drifts("10000", "155"), 4700.0 * 2.35);
    // O que não pode ficar negativo.
    check("a gelar", &drifts("10000", "-55"), 4700.0 * 0.25);
    for (most, over) in [("0.01", true), ("0.03", false), ("100000", false)] {
        let mut b = check("potência", &[r, ("max_watts", most)], 4700.0);
        b.run(3);
        let warned = text(&b, "-R1").contains("potência acima da máxima");
        assert_eq!(warned, over, "21 mW com {most} W");
    }
    // As avarias.
    for ohms in [0.001, 100.0, 1e8] {
        let mut b = check("boa", &[r], 4700.0);
        b.change("-R1", Change::Fault("changed", true));
        set(&mut b, "-R1", "fault_ohms", ohms);
        everywhere(&b, 300, |how, b| {
            amps(how, pole(b, "-R1").amps.dc, 10.0 / ohms)
        });
    }
    let mut b = start.reopened("toml");
    b.change("-R1", Change::Fault("open", true));
    everywhere(&b, 300, |how, b| amps(how, pole(b, "-R1").amps.dc, 0.0));
}

/// C10: a tolerância não é um sorteio. A corrente é a mesma em todos os passos.
#[test]
fn a_tolerancia_nao_muda_com_o_tempo() {
    let mut b = series(RESISTOR, "-R2");
    choose(&mut b, "-R2", "deviation", "highest");
    b.run(3);
    let first = pole(&b, "-R2").amps.dc;
    for _ in 0..200 {
        b.run(1);
        assert_eq!(pole(&b, "-R2").amps.dc.to_bits(), first.to_bits());
    }
}

/// C09: quem muda as faixas muda o valor, e ele fica no projeto.
#[test]
fn faixas_de_cor_na_folha() {
    let mut b = series(RESISTOR, "-R2");
    choose(&mut b, "-R2", "bands", "6");
    // Castanho, preto, preto, vermelho, castanho, castanho: 10 kΩ ± 1 %, 100 ppm/K.
    for (band, colour) in [1, 0, 0, 2, 1, 1].into_iter().enumerate() {
        b.change("-R2", Change::Band(band, colour));
    }
    choose(&mut b, "-R2", "deviation", "lowest");
    set(&mut b, "-R2", "celsius", 120.0);
    let ohms = 10_000.0 * 0.99 * 1.01;
    everywhere(&b, 300, |how, b| {
        amps(how, pole(b, "-R2").amps.dc, 24.0 / (1000.0 + ohms));
    });
}

/// O que um termístor tem ao fim de `ms`: a corrente, e a temperatura que se lê.
#[track_caller]
fn heated(
    what: &str,
    (b, tag): (&Bench, &str),
    curve: &Heated,
    ms: u64,
    (volts, ohms): (f64, f64),
    air: (f64, f64, f64),
) {
    let (celsius, expected) = curve.after(ms as f64 / 1000.0, (volts, ohms), air);
    everywhere(b, ms, |how, b| {
        let what = format!("{what}, {how}");
        let read = pole(b, "-R1").amps.dc;
        near(&what, read, expected, 1e-9 + 0.01 * expected);
        let shown = text(b, tag);
        let shown: f64 = shown.split(" °C").next().unwrap().parse().expect(&what);
        near(&what, shown, celsius, 0.5 + 0.01 * (celsius - air.0).abs());
    });
}

const NTC_AT: [f64; 4] = [-40.0, 0.0, 20.0, 120.0];
const NTC_OHMS: [f64; 4] = [147_560.0, 15_040.0, 5855.0, 187.9];
const NTC_KEYS: [&str; 4] = ["ohms_1", "ohms_2", "ohms_3", "ohms_4"];

#[test]
fn termistor_ntc() {
    let start = series(NTC, "-R2");
    let check = |what: &str, ohms: [f64; 4], (ambient, slow, loss): (f64, f64, f64)| {
        let mut b = start.reopened("toml");
        for (key, ohms) in NTC_KEYS.into_iter().zip(ohms) {
            set(&mut b, "-R2", key, ohms);
        }
        set(&mut b, "-R2", "celsius", ambient);
        set(&mut b, "-R2", "seconds", slow);
        set(&mut b, "-R2", "loss", loss);
        let points: Vec<_> = NTC_AT.into_iter().zip(ohms).collect();
        let curve = Heated::through(&points);
        for ms in [100, 3000] {
            let air = (ambient, slow, loss);
            heated(what, (&b, "-R2"), &curve, ms, (24.0, 1000.0), air);
        }
    };
    let usual = (22.0, 15.0, 0.0156);
    check("inicial", NTC_OHMS, usual);
    for ambient in [-40.0, 140.0] {
        check("ambiente", NTC_OHMS, (ambient, 15.0, 0.0156));
    }
    for loss in [1e-3, 1.0] {
        check("dissipação", NTC_OHMS, (22.0, 15.0, loss));
    }
    check("lento", NTC_OHMS, (22.0, 1000.0, 0.0156));
    for i in 0..4 {
        for ohms in [1.0, 1e7] {
            let mut all = NTC_OHMS;
            all[i] = ohms;
            // Sem se aquecer: só a curva.
            check(NTC_KEYS[i], all, (22.0, 15.0, 1.0));
        }
    }
    open_and_shorted(&start, "-R2", 24.0, 1000.0);
}

/// Com a dissipação no mínimo e a constante de tempo no mínimo, a peça acaba logo onde a potência
/// que recebe é a que perde.
#[test]
fn termistores_no_limite_assentam() {
    for (tipo, points) in [
        (NTC, NTC_AT.into_iter().zip(NTC_OHMS).collect::<Vec<_>>()),
        (PTC, vec![(-40.0, 105.0), (20.0, 63.0), (80.0, 22_000.0)]),
    ] {
        let curve = Heated::through(&points);
        let mut b = series(tipo, "-R2");
        set(&mut b, "-R2", "seconds", 0.001);
        for loss in [1e-5, 0.01] {
            set(&mut b, "-R2", "loss", loss);
            // A primeira temperatura, a subir, em que perde tanto como recebe.
            let gains = |c: f64| {
                let r = curve.ohms(c);
                (24.0 / (1000.0 + r)).powi(2) * r - loss * (c - 22.0)
            };
            let after = (0..).map(|i| 22.0 + 0.1 * f64::from(i));
            let far = after.into_iter().find(|&c| gains(c) < 0.0).unwrap();
            let celsius = root(far - 0.1, far, |c| -gains(c));
            let expected = 24.0 / (1000.0 + curve.ohms(celsius));
            everywhere(&b, 500, |how, b| {
                let what = format!("{tipo}, {loss} W/K, {how}");
                near(&what, pole(b, "-R1").amps.dc, expected, 0.01 * expected);
            });
        }
    }
}

const PTC_POINTS: [(f64, f64); 3] = [(-40.0, 105.0), (20.0, 63.0), (80.0, 22_000.0)];

#[test]
fn termistor_ptc() {
    let mut start = series(PTC, "-R2");
    choose(&mut start, "-R1", "ohms", "100");
    let check = |what: &str, points: [(f64, f64); 3], (ambient, slow, loss): (f64, f64, f64)| {
        let mut b = start.reopened("toml");
        let keys = [
            ("celsius_1", "ohms_1"),
            ("celsius_2", "ohms_2"),
            ("celsius_3", "ohms_3"),
        ];
        for ((t, r), (celsius, ohms)) in keys.into_iter().zip(points) {
            set(&mut b, "-R2", t, celsius);
            set(&mut b, "-R2", r, ohms);
        }
        set(&mut b, "-R2", "celsius", ambient);
        set(&mut b, "-R2", "seconds", slow);
        set(&mut b, "-R2", "loss", loss);
        let mut points = points.to_vec();
        points.sort_by(|a, b| a.0.total_cmp(&b.0));
        let curve = Heated::through(&points);
        for ms in [100, 3000] {
            let air = (ambient, slow, loss);
            heated(what, (&b, "-R2"), &curve, ms, (24.0, 100.0), air);
        }
    };
    let usual = (22.0, 5.0, 7.5e-4);
    check("inicial", PTC_POINTS, usual);
    for ambient in [-40.0, 140.0] {
        check("ambiente", PTC_POINTS, (ambient, 5.0, 7.5e-4));
    }
    for loss in [0.01, 1.0] {
        check("dissipação", PTC_POINTS, (22.0, 5.0, loss));
    }
    check("lento", PTC_POINTS, (22.0, 1000.0, 7.5e-4));
    for i in 0..3 {
        for ohms in [1.0, 1e7] {
            let mut all = PTC_POINTS;
            all[i].1 = ohms;
            check("resistência", all, (22.0, 5.0, 1.0));
        }
        // No fim da escala, o ponto troca de lugar com os outros.
        for celsius in [-80.0, 300.0] {
            let mut all = PTC_POINTS;
            all[i].0 = celsius;
            check("temperatura", all, (22.0, 5.0, 1.0));
        }
    }
    open_and_shorted(&start, "-R2", 24.0, 100.0);
}

#[test]
fn varistor() {
    let start = ladder(
        &[
            part(SIGNED, "-G1", "", (72, 48), &[TOP]),
            part(RESISTOR, "-R1", "1 kΩ", (132, 66), &[TOP, 102]),
            part(VARISTOR, "-R2", "", (132, 114), &[102, BOTTOM]),
            part(GROUND, "-M1", "", (132, 156), &[BOTTOM]),
        ],
        &[(TOP, 72, 132)],
    );
    let check = |what: &str, volts: f64, knee: f64, exponent: f64| {
        let mut b = start.reopened("toml");
        set(&mut b, "-G1", "volts", volts);
        set(&mut b, "-R2", "knee", knee);
        set(&mut b, "-R2", "exponent", exponent);
        let through = |v: f64| 1e-3 * (v / knee).powf(exponent);
        let across = root(0.0, volts.abs(), |v| through(v) - (volts.abs() - v) / 1e3);
        let expected = (volts.abs() - across) / 1e3 * volts.signum();
        everywhere(&b, 300, |how, b| {
            let what = format!("{what}, {how}");
            // Bloqueado, só passa a fuga: 1 nA por volt.
            let read = pole(b, "-R2").amps.dc;
            near(&what, read, expected, 0.005 * expected.abs() + 1e-6);
        });
    };
    // Igual nos dois sentidos, bloqueado e a segurar.
    for volts in [-100.0, -24.0, 24.0, 100.0, 400.0] {
        check("tensão", volts, 39.0, 30.0);
    }
    for knee in [1.0, 2000.0] {
        check("joelho", 100.0, knee, 30.0);
    }
    for exponent in [2.0, 100.0] {
        check("expoente", 100.0, 39.0, exponent);
    }
    let mut b = start.reopened("toml");
    set(&mut b, "-G1", "volts", 100.0);
    for (most, over) in [(0.01, true), (1000.0, false), (100_000.0, false)] {
        set(&mut b, "-R2", "max_watts", most);
        everywhere(&b, 300, |how, b| {
            let warned = text(b, "-R2").contains("potência acima da máxima");
            assert_eq!(warned, over, "{how}, {most} W");
        });
    }
    open_and_shorted(&b, "-R2", 100.0, 1000.0);
}

/// 1/R = 1/Rmáx + (1/Rmín − 1/Rmáx)·E^γ
fn lit(dark: f64, bright: f64, light: f64, law: f64) -> f64 {
    1.0 / (1.0 / dark + (1.0 / bright - 1.0 / dark) * light.powf(law))
}

#[test]
fn ldr() {
    let start = series(LDR, "-R2");
    let check = |shine: f64, bright: f64, dark: f64, law: f64| {
        let mut b = start.reopened("toml");
        for (key, value) in [
            ("shine", shine),
            ("bright", bright),
            ("dark_ohms", dark),
            ("light_law", law),
        ] {
            set(&mut b, "-R2", key, value);
        }
        let expected = 24.0 / (1000.0 + lit(dark, bright, shine / 100.0, law));
        everywhere(&b, 300, |how, b| {
            let what = format!("{shine} %, {bright} a {dark} Ω, {law}, {how}");
            amps(&what, pole(b, "-R2").amps.dc, expected);
        });
    };
    for shine in [0.0, 50.0, 100.0] {
        check(shine, 183.0, 34_324.0, 0.7);
    }
    for bright in [1.0, 34_324.0] {
        check(50.0, bright, 34_324.0, 0.7);
    }
    for dark in [183.0, 1e6] {
        check(50.0, 183.0, dark, 0.7);
    }
    for law in [0.1, 3.0] {
        check(50.0, 183.0, 34_324.0, law);
    }
    open_and_shorted(&start, "-R2", 24.0, 1000.0);
}

/// A lâmpada em G2 e o LDR com R1 em G1.
fn lit_bench() -> Bench {
    ladder(
        &[
            part(SOURCE, "-G1", "24", (72, 90), BOTH),
            part(RESISTOR, "-R1", "1 kΩ", (132, 66), &[TOP, 102]),
            part(LIT_LDR, "-R2", "", (132, 114), &[96, 162, 102, BOTTOM]),
            part(SOURCE, "-G2", "12", (96, 120), &[96, 162]),
        ],
        &[
            (TOP, 72, 132),
            (BOTTOM, 78, 132),
            (96, 96, 120),
            (162, 102, 120),
        ],
    )
}

fn both(b: &Bench) -> [BranchReading; 2] {
    let (sheet, id) = b.id_of("-R2");
    let all = &b.pages[sheet].doc.sim.electric.branches[&id];
    [all[0], all[1]]
}

#[test]
fn ldr_com_lampada() {
    let start = lit_bench();
    #[derive(Clone, Copy)]
    struct Lamp {
        volts: f64,
        rated: f64,
        watts: f64,
        cold: f64,
        cover: f64,
        bright: f64,
        dark: f64,
        law: f64,
    }
    let usual = Lamp {
        volts: 12.0,
        rated: 12.0,
        watts: 2.4,
        cold: 0.1,
        cover: 0.0,
        bright: 176.5,
        dark: 2333.3,
        law: 0.7,
    };
    let check = |what: &str, p: Lamp| {
        let mut b = start.reopened("toml");
        for (key, value) in [
            ("rated_volts", p.rated),
            ("rated_watts", p.watts),
            ("cold", p.cold),
            ("cover", p.cover),
            ("bright", p.bright),
            ("dark_ohms", p.dark),
            ("light_law", p.law),
        ] {
            set(&mut b, "-R2", key, value);
        }
        set(&mut b, "-G2", "volts", p.volts);
        let heat = super::luz_e_operacionais::heat(p.volts, p.rated, p.cold);
        let light = heat * (1.0 - p.cover);
        let expected = 24.0 / (1000.0 + lit(p.dark, p.bright, light, p.law));
        everywhere(&b, 3000, |how, b| {
            let what = format!("{what}, {how}");
            let [ldr, lamp] = both(b);
            amps(&what, ldr.amps.dc, expected);
            close(&what, lamp.watts(), heat * p.watts);
        });
    };
    check("inicial", usual);
    for volts in [0.0, 6.0] {
        check("tensão", Lamp { volts, ..usual });
    }
    for (rated, volts) in [(0.1, 0.1), (400.0, 400.0)] {
        check(
            "nominal",
            Lamp {
                rated,
                volts,
                ..usual
            },
        );
    }
    for watts in [0.1, 10_000.0] {
        check("potência", Lamp { watts, ..usual });
    }
    for cold in [0.001, 1.0, 1000.0] {
        check("a frio", Lamp { cold, ..usual });
    }
    for cover in [0.5, 1.0] {
        check("cobertura", Lamp { cover, ..usual });
    }
    for bright in [1.0, 2333.3] {
        check("mínima", Lamp { bright, ..usual });
    }
    for dark in [176.5, 1e6] {
        check("máxima", Lamp { dark, ..usual });
    }
    for law in [0.1, 3.0] {
        let volts = 6.0;
        check(
            "lei",
            Lamp {
                law,
                volts,
                ..usual
            },
        );
    }
    // Com o LDR avariado, a lâmpada acende na mesma; com ela queimada, fica às escuras.
    let dark = 24.0 / (1000.0 + 2333.3);
    for (fault, ldr, watts) in [
        ("open", 0.0, 2.4),
        ("shorted", 0.024, 2.4),
        ("lamp_blown", dark, 0.0),
    ] {
        let mut b = start.reopened("toml");
        b.change("-R2", Change::Fault(fault, true));
        everywhere(&b, 3000, |how, b| {
            let what = format!("{fault}, {how}");
            amps(&what, pole(b, "-R1").amps.dc, ldr);
            // Em curto-circuito, a resistência dele vem antes.
            let all = &b.pages[0].doc.sim.electric.branches[&b.id_of("-R2").1];
            let lamp = all.last().unwrap();
            near(&what, lamp.watts(), watts, 0.01);
        });
    }
}

/// O cursor está na posição `x`: a parte da pista que fica entre ele e o último borne.
fn below(x: f64, law: &str) -> f64 {
    // A meio do curso, 10 % da pista: (81^x − 1)/80.
    let log = |x: f64| (81f64.powf(x) - 1.0) / 80.0;
    match law {
        "log" => log(x),
        "reverse_log" => 1.0 - log(1.0 - x),
        _ => x,
    }
}

/// 10 V no potenciómetro e, do cursor à massa, R1.
fn divider() -> Bench {
    let mut b = ladder(
        &[
            part(SOURCE, "-G1", "10", (72, 90), BOTH),
            part(POTENTIOMETER, "-R2", "", (132, 96), &[TOP, 102, BOTTOM]),
            part(RESISTOR, "-R1", "2,5 kΩ", (162, 120), &[102, BOTTOM]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 78, 162), (102, 138, 162)],
    );
    set(&mut b, "-R2", "track", 10.0);
    b
}

/// A tensão que o cursor dá a `load`.
fn divided(ohms: f64, below: f64, least: f64, load: f64) -> f64 {
    let [up, down] = [1.0 - below, below].map(|part| (part * ohms).max(least));
    let down = 1.0 / (1.0 / down + 1.0 / load);
    10.0 * down / (up + down)
}

#[test]
fn potenciometro() {
    let start = divider();
    // C08: 2,5 V em vazio e 1,42857 V com 2,5 kΩ.
    near("conta em vazio", divided(1e4, 0.25, 1e-6, 1e8), 2.5, 1e-3);
    near(
        "conta com carga",
        divided(1e4, 0.25, 1e-6, 2.5e3),
        1.42857,
        1e-5,
    );
    let check = |x: f64, kohms: f64, guard: f64, law: &str, load: f64| {
        let mut b = start.reopened("toml");
        set(&mut b, "-R2", "position", x);
        set(&mut b, "-R2", "track", kohms);
        set(&mut b, "-R2", "guard", guard);
        choose(&mut b, "-R2", "taper", law);
        set(&mut b, "-R1", "ohms", load);
        let volts = divided(kohms * 1e3, below(x / 100.0, law), guard, load);
        everywhere(&b, 300, |how, b| {
            let what = format!("{x} %, {kohms} kΩ, {guard} Ω, {law}, {load} Ω, {how}");
            let read = pole(b, "-R1").volts.dc;
            near(&what, read, volts, 1e-6 + 0.001 * volts);
            assert!(text(b, "-R2").starts_with(&format!("{x} %")), "{what}");
        });
    };
    for load in [1e8, 2.5e3] {
        for x in [0.0, 25.0, 100.0] {
            check(x, 10.0, 1e-6, "linear", load);
        }
    }
    for law in ["log", "reverse_log"] {
        for x in [0.0, 25.0, 50.0, 100.0] {
            check(x, 10.0, 1e-6, law, 2.5e3);
        }
    }
    for kohms in [1e-4, 1.0, 1e5] {
        check(50.0, kohms, 1e-6, "linear", 2.5e3);
    }
    // A proteção é o que sobra no fim do curso.
    for guard in [1.0, 1000.0] {
        check(0.0, 10.0, guard, "linear", 2.5e3);
        check(100.0, 10.0, guard, "linear", 2.5e3);
    }
    let mut b = start.reopened("toml");
    set(&mut b, "-R2", "position", 25.0);
    for ohms in [0.001, 10.0, 1e8] {
        let mut b = b.reopened("toml");
        b.change("-R2", Change::Fault("changed", true));
        set(&mut b, "-R2", "fault_ohms", ohms);
        let volts = divided(ohms, 0.25, 1e-6, 2.5e3);
        everywhere(&b, 300, |how, b| {
            near(how, pole(b, "-R1").volts.dc, volts, 1e-6 + 0.005 * volts);
        });
    }
    for x in [0.0, 50.0, 100.0] {
        let mut b = b.reopened("toml");
        b.change("-R2", Change::Fault("wrong_position", true));
        set(&mut b, "-R2", "fault_position", x);
        let volts = divided(1e4, x / 100.0, 1e-6, 2.5e3);
        everywhere(&b, 300, |how, b| {
            near(how, pole(b, "-R1").volts.dc, volts, 1e-6 + 0.001 * volts);
        });
    }
}

/// Muda o cursor, a luz ou a temperatura com a simulação a correr.
fn regulate(b: &mut Bench, tag: &str, value: f32) {
    let (sheet, id) = b.id_of(tag);
    let doc = &mut b.pages[sheet].doc;
    assert_eq!(drive_for(doc, id), Some(id));
    let item = doc.items.iter().find(|i| i.id == id).unwrap();
    let tenths = DriveView::of(item, &doc.sim.get(id)).tenths(value);
    set_drive_setpoint(doc, id, tenths);
}

#[test]
fn regula_se_com_a_simulacao_a_correr() {
    let mut b = divider();
    b.run(3);
    near("no fundo", pole(&b, "-R1").volts.dc, 0.0, 1e-6);
    for x in [25.0, 80.0, 0.0] {
        regulate(&mut b, "-R2", x);
        b.run(1);
        let volts = divided(1e4, f64::from(x) / 100.0, 1e-6, 2.5e3);
        near("cursor", pole(&b, "-R1").volts.dc, volts, 1e-5);
    }
    // Com o cursor avariado, o eixo já não faz nada.
    b.change("-R2", Change::Fault("wrong_position", true));
    regulate(&mut b, "-R2", 90.0);
    b.run(1);
    let stuck = divided(1e4, 0.5, 1e-6, 2.5e3);
    near("avariado", pole(&b, "-R1").volts.dc, stuck, 1e-4);

    let mut b = series(LDR, "-R2");
    b.run(3);
    regulate(&mut b, "-R2", 50.0);
    b.run(1);
    let ohms = lit(34_324.0, 183.0, 0.5, 0.7);
    amps("luz", pole(&b, "-R2").amps.dc, 24.0 / (1000.0 + ohms));

    let mut b = series(NTC, "-R2");
    set(&mut b, "-R2", "loss", 1.0);
    b.run(3);
    regulate(&mut b, "-R2", 100.0);
    b.run(1);
    near("a 100 °C", pole(&b, "-R2").amps.dc, 24.0 / 1327.8, 2e-4);
}

#[test]
fn potenciometro_duplo() {
    // Cada pista com a sua fonte e a sua carga: os dois circuitos não se tocam.
    let start = ladder(
        &[
            part(SOURCE, "-G1", "10", (60, 90), BOTH),
            part(RESISTOR, "-R1", "2,5 kΩ", (90, 120), &[102, BOTTOM]),
            part(
                DOUBLE,
                "-R2",
                "",
                (132, 96),
                &[TOP, 102, BOTTOM, 66, 102, 138],
            ),
            part(SOURCE, "-G2", "10", (204, 96), &[66, 138]),
        ],
        &[
            (TOP, 60, 132),
            (BOTTOM, 66, 132),
            (66, 150, 204),
            (138, 150, 210),
        ],
    );
    let check = |what: &str, x: f64, law: &str, tracks: [(f64, f64); 2], fault: Option<f64>| {
        let mut b = start.reopened("toml");
        set(&mut b, "-R2", "position", x);
        choose(&mut b, "-R2", "taper", law);
        for ((track, guard), (kohms, ohms)) in [("track", "guard"), ("track_2", "guard_2")]
            .into_iter()
            .zip(tracks)
        {
            set(&mut b, "-R2", track, kohms);
            set(&mut b, "-R2", guard, ohms);
        }
        let mut whole = tracks.map(|(kohms, _)| kohms * 1e3);
        if let Some(ohms) = fault {
            b.change("-R2", Change::Fault("changed", true));
            set(&mut b, "-R2", "fault_ohms", ohms);
            whole = [ohms; 2];
        }
        let part = below(x / 100.0, law);
        everywhere(&b, 300, |how, b| {
            let what = format!("{what}, {how}");
            let id = b.id_of("-R2").1;
            let all = &b.pages[0].doc.sim.electric.branches[&id];
            assert_eq!(all.len(), 4, "{what}");
            for (i, (ohms, (_, least))) in whole.into_iter().zip(tracks).enumerate() {
                // Sem carga no cursor, as duas metades dividem os 10 V.
                let [up, down] = [1.0 - part, part].map(|p| (p * ohms).max(least));
                let volts = 10.0 * down / (up + down);
                let read = all[2 * i + 1].volts.dc;
                near(&what, read, volts, 1e-5 + 0.001 * volts);
                let read = all[2 * i].amps.dc;
                amps(&what, read, 10.0 / (up + down));
            }
        });
    };
    let usual = [(10.0, 1e-6), (1.0, 1e-6)];
    for x in [0.0, 25.0, 100.0] {
        for law in ["linear", "log", "reverse_log"] {
            check("posição", x, law, usual, None);
        }
    }
    for kohms in [1e-4, 1e5] {
        check("pista 1", 25.0, "linear", [(kohms, 1e-6), usual[1]], None);
        check("pista 2", 25.0, "linear", [usual[0], (kohms, 1e-6)], None);
    }
    for guard in [1.0, 1000.0] {
        check("proteção 1", 0.0, "linear", [(10.0, guard), usual[1]], None);
        check("proteção 2", 0.0, "linear", [usual[0], (1.0, guard)], None);
    }
    for ohms in [0.001, 10.0, 1e8] {
        check("alterada", 25.0, "linear", usual, Some(ohms));
    }
    for x in [0.0, 50.0, 100.0] {
        let mut b = start.reopened("toml");
        set(&mut b, "-R2", "position", 25.0);
        b.change("-R2", Change::Fault("wrong_position", true));
        set(&mut b, "-R2", "fault_position", x);
        everywhere(&b, 300, |how, b| {
            let id = b.id_of("-R2").1;
            let all = &b.pages[0].doc.sim.electric.branches[&id];
            near(how, all[1].volts.dc, x / 10.0, 1e-4);
            near(how, all[3].volts.dc, x / 10.0, 1e-4);
        });
    }
}
