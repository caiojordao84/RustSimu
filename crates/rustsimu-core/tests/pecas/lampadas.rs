//! O sinaleiro, as lâmpadas, os zumbadores e os sensores de força e Hall (FS313, FS317 e FS423 a
//! FS427), com cada ajuste no mínimo, no valor inicial e no máximo e com cada avaria (C48).
//!
//! A frio, um filamento tem a resistência U²/P vezes a razão R fria / R quente.

use super::aparelhos::{choose, wired, RESISTOR, SOURCE};
use super::ensaio::set;
use super::luz_e_operacionais::heat;
use super::passivos::{close, everywhere, pole, text};
use crate::comum::bancada::Bench;
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::ItemSimState;
use rustsimu_core::sim::set_drive_setpoint;

const HALL: i32 = 1118;

fn on_source(tipo: i32, volts: &str, [plus, minus]: [&str; 2]) -> Bench {
    let (plus, minus) = (format!("-H1:{plus}"), format!("-H1:{minus}"));
    wired(
        &[(SOURCE, "-G1", volts), (tipo, "-H1", "")],
        &[("-G1:+", &plus), ("-G1:-", &minus)],
    )
}

/// A corrente que a fonte dá (A).
fn drawn(b: &Bench) -> f64 {
    let (sheet, id) = b.id_of("-G1");
    let given = b.pages[sheet].doc.sim.electric.sources.get(&id);
    given.map_or(0.0, |r| r.amps.dc.abs())
}

fn state(b: &Bench) -> ItemSimState {
    let (sheet, id) = b.id_of("-H1");
    b.pages[sheet].doc.sim.get(id)
}

fn fault(b: &mut Bench, key: &'static str, on: bool) {
    b.change("-H1", Change::Fault(key, on));
}

/// A fonte dá esta corrente, e a peça está ou não a trabalhar.
fn draws(what: &str, b: &Bench, amps: f64, lit: bool) {
    everywhere(b, 300, |how, b| {
        close(&format!("{what}, {how}"), drawn(b), amps);
        assert_eq!(b.active("-H1"), lit, "{what}, {how}");
    });
}

/// As avarias de uma lâmpada de um filamento, com `volts` e `watts` nominais.
fn lamp_faults(b: &mut Bench, supply: f64, volts: f64, watts: f64) {
    let ohms = volts * volts / watts;
    draws("sã", b, supply / ohms, true);
    fault(b, "open", true);
    draws("rompida", b, 0.0, false);
    fault(b, "open", false);
    fault(b, "poor_contact", true);
    for contact in [0.001, 50.0, 1000.0] {
        set(b, "-H1", "contact_ohms", contact);
        let amps = supply / (ohms + contact);
        let share = amps * amps * ohms / watts;
        draws("mau contacto", b, amps, share >= 0.01);
    }
    fault(b, "poor_contact", false);
    fault(b, "wrong_volts", true);
    for wrong in [0.1, 30.0, 400.0] {
        set(b, "-H1", "fault_volts", wrong);
        let ohms = wrong * wrong / watts;
        let share = (supply / wrong).powi(2);
        draws("tensão incorreta", b, supply / ohms, share >= 0.01);
    }
    fault(b, "wrong_volts", false);
    fault(b, "wrong_watts", true);
    for wrong in [0.1, 1.0, 10_000.0] {
        set(b, "-H1", "fault_watts", wrong);
        draws("potência alterada", b, supply * wrong / volts.powi(2), true);
    }
    fault(b, "wrong_watts", false);
    // Em curto, a corrente é a que a resistência do curto deixa.
    let healthy = drawn_after(b);
    fault(b, "shorted", true);
    let mut copy = b.reopened("toml");
    copy.run(3);
    assert!(drawn(&copy) > 100.0 * healthy && !copy.active("-H1"));
    fault(b, "shorted", false);
    draws("outra vez sã", b, supply / ohms, true);
}

fn drawn_after(b: &Bench) -> f64 {
    let mut copy = b.reopened("toml");
    copy.run(3);
    drawn(&copy)
}

/// FS423: pela resistência e pela tensão mínima.
#[test]
fn sinaleiro_pela_resistencia() {
    let mut b = on_source(9008, "24", ["X1", "X2"]);
    choose(&mut b, "-H1", "by", "ohms");
    for ohms in [0.01, 193.5, 1e4] {
        set(&mut b, "-H1", "load_ohms", ohms);
        draws("resistência", &b, 24.0 / ohms, true);
    }
    for (least, lit) in [
        (0.1, true),
        (5.0, true),
        (24.0, true),
        (25.0, false),
        (300.0, false),
    ] {
        set(&mut b, "-H1", "least_volts", least);
        draws("tensão mínima", &b, 24.0 / 1e4, lit);
    }
}

/// FS424, e C48: 24 V e 6 W são 96 Ω; a 12 V, 1,5 W.
#[test]
fn sinaleiro_pela_potencia() {
    let mut b = on_source(9008, "24", ["X1", "X2"]);
    choose(&mut b, "-H1", "by", "power");
    set(&mut b, "-H1", "rated_volts", 24.0);
    set(&mut b, "-H1", "rated_watts", 6.0);
    draws("nominal", &b, 0.25, true);
    set(&mut b, "-G1", "volts", 12.0);
    draws("a metade", &b, 0.125, true);
    b.run(3);
    assert!(state(&b).glow[0] < 4, "a metade da tensão brilha menos");
    set(&mut b, "-G1", "volts", 24.0);
    b.run(3);
    assert_eq!(state(&b).glow[0], 4);
    for volts in [0.1, 12.0, 400.0] {
        set(&mut b, "-H1", "rated_volts", volts);
        for watts in [0.1, 5.0, 10_000.0] {
            set(&mut b, "-H1", "rated_watts", watts);
            let lit = (24.0 / volts).powi(2) >= 0.01;
            draws("ajustes", &b, 24.0 * watts / volts.powi(2), lit);
        }
    }
    let mut b = on_source(9008, "12", ["X1", "X2"]);
    choose(&mut b, "-H1", "by", "power");
    lamp_faults(&mut b, 12.0, 12.0, 5.0);
}

/// O filamento frio deixa passar mais corrente, e assenta na temperatura da potência que gasta.
#[test]
fn sinaleiro_que_aquece() {
    let mut b = on_source(9008, "12", ["X1", "X2"]);
    choose(&mut b, "-H1", "by", "power");
    choose(&mut b, "-H1", "model", "warms");
    for cold in [0.001, 0.1, 1.0] {
        set(&mut b, "-H1", "cold", cold);
        for supply in [6.0, 12.0] {
            set(&mut b, "-G1", "volts", supply);
            let level = heat(supply, 12.0, cold);
            let ohms = 28.8 * (cold + (1.0 - cold) * level.min(1.0));
            draws("quente", &b, supply / ohms, true);
        }
    }
    set(&mut b, "-H1", "cold", 0.1);
    b.tick_ms = 1;
    b.run(1);
    assert!(drawn(&b) > 3.0 * 12.0 / 28.8, "a frio: {}", drawn(&b));
}

/// FS425: a mesma lâmpada, com a carcaça ligada à terra.
#[test]
fn lampada_com_terra() {
    let mut b = on_source(1122, "230", ["X1", "X2"]);
    lamp_faults(&mut b, 230.0, 230.0, 50.0);
    for volts in [0.1, 400.0] {
        set(&mut b, "-H1", "rated_volts", volts);
        for watts in [0.1, 10_000.0] {
            set(&mut b, "-H1", "rated_watts", watts);
            draws("ajustes", &b, 230.0 * watts / volts.powi(2), true);
        }
    }
    // Com a fuga, a corrente do PE soma-se à da lâmpada.
    let mut b = wired(
        &[
            (SOURCE, "-G1", "10"),
            (1122, "-H1", ""),
            (RESISTOR, "-R1", "9 Ω"),
        ],
        &[
            ("-G1:+", "-H1:X1"),
            ("-G1:-", "-H1:X2"),
            ("-H1:PE", "-R1:R1"),
            ("-R1:R2", "-G1:-"),
        ],
    );
    let own = 10.0 * 50.0 / 230f64.powi(2);
    draws("sem fuga", &b, own, false);
    fault(&mut b, "leak", true);
    for ohms in [1e-4, 1.0, 1000.0] {
        set(&mut b, "-H1", "leak_ohms", ohms);
        draws("fuga", &b, own + 10.0 / (9.0 + ohms), false);
    }
}

/// A mesma fuga vista por um diferencial: abre-o, e sem ela ele fica fechado.
#[test]
fn fuga_da_lampada_no_diferencial() {
    for (leaks, format) in [(false, "toml"), (true, "json"), (true, "qet")] {
        let mut b = super::folha_dos_aparelhos::leaking();
        fault(&mut b, "leak", leaks);
        let mut b = b.reopened(format);
        b.run(1);
        b.switch("-Q1", true);
        b.run(3);
        let (sheet, id) = b.id_of("-Q1");
        let breaker = b.pages[sheet].doc.sim.get(id);
        assert_eq!((breaker.fault, breaker.manual_latched), (leaks, !leaks));
        assert_eq!(b.active("-H1"), !leaks);
    }
}

/// FS426: dois filamentos com um borne comum, cada um com a sua potência e as suas avarias.
#[test]
fn lampada_de_dois_filamentos() {
    let both = || {
        wired(
            &[(SOURCE, "-G1", "12"), (1123, "-H1", "")],
            &[("-G1:+", "-H1:1"), ("-G1:+", "-H1:2"), ("-G1:-", "-H1:COM")],
        )
    };
    let [first, second] = [21.0 / 12.0, 5.0 / 12.0];
    let lit = |what: &str, b: &Bench, amps: f64, on: [bool; 2]| {
        everywhere(b, 500, |how, b| {
            close(&format!("{what}, {how}"), drawn(b), amps);
            assert_eq!(state(b).glow.map(|g| g > 0), on, "{what}, {how}");
        });
    };
    for model in ["warms", "constant"] {
        let mut b = both();
        choose(&mut b, "-H1", "model", model);
        lit("os dois", &b, first + second, [true; 2]);
        for (key, amps, on) in [
            ("open", second, [false, true]),
            ("open_2", first, [true, false]),
        ] {
            fault(&mut b, key, true);
            lit(key, &b, amps, on);
            fault(&mut b, key, false);
        }
        for (key, value, other) in [
            ("wrong_watts", "fault_watts", second),
            ("wrong_watts_2", "fault_watts_2", first),
        ] {
            fault(&mut b, key, true);
            for watts in [0.1, 1.0, 10_000.0] {
                set(&mut b, "-H1", value, watts);
                lit(key, &b, other + watts / 12.0, [true; 2]);
            }
            fault(&mut b, key, false);
        }
        for key in ["shorted", "shorted_2"] {
            fault(&mut b, key, true);
            let mut copy = b.reopened("toml");
            copy.run(3);
            assert!(drawn(&copy) > 1000.0, "{key}: {}", drawn(&copy));
            fault(&mut b, key, false);
        }
        for cold in [0.001, 1.0] {
            set(&mut b, "-H1", "cold", cold);
            set(&mut b, "-H1", "cold_2", cold);
            lit(
                "à tensão nominal o frio não conta",
                &b,
                first + second,
                [true; 2],
            );
        }
        // Mil vezes mais resistência a frio: nunca chega a aquecer.
        set(&mut b, "-H1", "cold", 1000.0);
        set(&mut b, "-H1", "cold_2", 1000.0);
        let warms = model == "warms";
        let part = if warms { 1.0 / 999.0 } else { 1.0 };
        lit("frio", &b, (first + second) * part, [!warms; 2]);
        set(&mut b, "-H1", "cold", 0.1);
        set(&mut b, "-H1", "cold_2", 0.1);
        for (key, other) in [("rated_watts", second), ("rated_watts_2", first)] {
            let mut b = b.reopened("toml");
            for watts in [0.1, 10_000.0] {
                set(&mut b, "-H1", key, watts);
                lit(key, &b, other + watts / 12.0, [true; 2]);
            }
        }
    }
    let mut b = both();
    choose(&mut b, "-H1", "model", "constant");
    for volts in [0.1, 400.0] {
        set(&mut b, "-H1", "rated_volts", volts);
        let amps = 12.0 * 26.0 / volts.powi(2);
        lit("tensão nominal", &b, amps, [volts < 100.0; 2]);
    }
}

/// FS427: o zumbador e a sirene.
#[test]
fn zumbador() {
    for tipo in [9011, 9013] {
        let mut b = on_source(tipo, "24", ["X1", "X2"]);
        choose(&mut b, "-H1", "by", "ohms");
        for ohms in [0.01, 100.0, 1e4] {
            set(&mut b, "-H1", "load_ohms", ohms);
            draws("resistência", &b, 24.0 / ohms, true);
        }
        for (least, on) in [(0.1, true), (5.0, true), (300.0, false)] {
            set(&mut b, "-H1", "least_volts", least);
            draws("tensão mínima", &b, 24.0 / 1e4, on);
        }
    }
}

/// Muda o valor de uma peça que se regula na folha, com a simulação a correr.
fn turn(b: &mut Bench, tenths: i32) {
    let (sheet, id) = b.id_of("-H1");
    set_drive_setpoint(&mut b.pages[sheet].doc, id, tenths);
}

/// FS313: a condutância sobe a direito com a força.
#[test]
fn sensor_de_forca() {
    let mut b = on_source(1117, "10", ["1", "2"]);
    let between = |newtons: f64, [f0, f1]: [f64; 2], [r0, r1]: [f64; 2]| {
        let part = ((newtons - f0) / (f1 - f0)).clamp(0.0, 1.0);
        10.0 * (1.0 / r0 + part * (1.0 / r1 - 1.0 / r0)) / 1e3
    };
    let ohms = [900.0, 11.1];
    for newtons in [0.0, 0.25, 1.0, 10_000.0] {
        set(&mut b, "-H1", "newtons", newtons);
        draws("força", &b, between(newtons, [0.0, 1.0], ohms), false);
    }
    set(&mut b, "-H1", "newtons", 50.0);
    for forces in [[0.0, 100.0], [20.0, 10_000.0]] {
        set(&mut b, "-H1", "force_1", forces[0]);
        set(&mut b, "-H1", "force_2", forces[1]);
        for ohms in [[1e5, 1.0], [900.0, 11.1], [1.0, 1e5]] {
            set(&mut b, "-H1", "force_ohms_1", ohms[0]);
            set(&mut b, "-H1", "force_ohms_2", ohms[1]);
            draws("curva", &b, between(50.0, forces, ohms), false);
        }
    }
    // A área diz a pressão, e não muda a resistência.
    let mut b = on_source(1117, "10", ["1", "2"]);
    set(&mut b, "-H1", "newtons", 1.0);
    for area in [0.01, 0.25, 1000.0] {
        set(&mut b, "-H1", "area", area);
        draws("área", &b, between(1.0, [0.0, 1.0], ohms), false);
    }
    // Com a simulação a correr, a força muda-se no controlo da peça.
    b.run(3);
    turn(&mut b, 500);
    b.run(3);
    close("0,5 N", drawn(&b), between(0.5, [0.0, 1.0], ohms));
}

/// O sensor Hall com uma resistência de carga na saída.
fn hall() -> Bench {
    wired(
        &[
            (SOURCE, "-G1", "12"),
            (HALL, "-H1", ""),
            (RESISTOR, "-R1", "1 kΩ"),
        ],
        &[
            ("-G1:+", "-H1:1"),
            ("-G1:-", "-H1:2"),
            ("-H1:3", "-R1:R1"),
            ("-R1:R2", "-G1:-"),
        ],
    )
}

/// FS317: oito dentes, com intervalos da largura deles. A saída liga ao dente.
#[test]
fn sensor_hall() {
    let own = |volts: f64, watts: f64| 12.0 * watts / volts.powi(2);
    let b = hall();
    let mut b = b.reopened("toml");
    b.run(1);
    let count = b.active("-H1");
    assert!(count, "a zero graus há um dente à frente");
    for (degrees, tooth) in [
        (0.0, true),
        (11.0, true),
        (12.0, false),
        (33.0, false),
        (34.0, true),
        (360.0, true),
    ] {
        let mut b = hall();
        set(&mut b, "-H1", "degrees", degrees);
        let load = if tooth { 0.012 } else { 0.0 };
        everywhere(&b, 200, |what, b| {
            close(
                &format!("{degrees}°, {what}"),
                drawn(b),
                own(12.0, 0.1) + load,
            );
        });
    }
    // A alimentação do sensor.
    for volts in [0.1, 12.0, 400.0] {
        for watts in [0.1, 1000.0] {
            let mut b = hall();
            set(&mut b, "-H1", "degrees", 22.0);
            set(&mut b, "-H1", "rated_volts", volts);
            set(&mut b, "-H1", "rated_watts", watts);
            everywhere(&b, 200, |what, b| close(what, drawn(b), own(volts, watts)));
        }
    }
    // A rodar, a saída está ligada metade do tempo, nos dois sentidos.
    for rpm in [-8000.0, 750.0, 8000.0] {
        let mut b = hall();
        set(&mut b, "-H1", "rpm", rpm);
        let mut b = b.reopened("json");
        b.tick_ms = 100;
        b.run(5);
        let amps = pole(&b, "-R1").amps.dc.abs();
        crate::comum::bancada::near(&format!("{rpm} 1/min"), amps, 0.006, 0.000_12);
    }
    let shown = text(&b, "-H1");
    assert!(shown.contains("1/min"), "{shown}");
}
