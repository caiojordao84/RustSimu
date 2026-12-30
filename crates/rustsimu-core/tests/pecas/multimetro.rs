//! O multímetro (RS1084): cada posição do seletor, os fusíveis e as resistências das entradas, nos
//! critérios C38 a C41.

use super::aparelhos::{choose, meter, shown, wired, RESISTOR, SOURCE};
use super::ensaio::set;
use super::passivos::{close, everywhere, text};
use crate::comum::bancada::Bench;
use rustsimu_core::model::instruments::Shown;

const METER: (i32, &str, &str) = (1084, "-P1", "");
const TIPS: [(&str, &str); 2] = [("-P1:V/Ω", "-X:1"), ("-P1:COM", "-X:2")];

/// O multímetro nas pontas de uma peça, com os nomes dos bornes dela.
fn across(part: (i32, &str, &str), [a, b]: [&str; 2], dial: &str) -> Bench {
    let (a, b) = (format!("{}:{a}", part.1), format!("{}:{b}", part.1));
    let mut bench = wired(&[part, METER], &[(TIPS[0].0, &a), (TIPS[1].0, &b)]);
    choose(&mut bench, "-P1", "dial", dial);
    bench
}

#[test]
fn multimetro_tensao() {
    let mut b = wired(
        &[
            (SOURCE, "-G1", "10"),
            (RESISTOR, "-R1", "10 MΩ"),
            (RESISTOR, "-R2", "10 MΩ"),
            METER,
        ],
        &[
            ("-G1:+", "-R1:R1"),
            ("-R1:R2", "-R2:R1"),
            ("-R2:R2", "-G1:-"),
            ("-P1:V/Ω", "-R2:R1"),
            ("-P1:COM", "-R2:R2"),
        ],
    );
    for megohms in [0.001, 10.0, 1000.0] {
        set(&mut b, "-P1", "input_ohms", megohms);
        let lower = 10.0 * megohms / (10.0 + megohms);
        everywhere(&b, 200, |what, b| {
            close(what, shown(b, "-P1"), 10.0 * lower / (10.0 + lower));
        });
    }
    // Desligado, a entrada não carrega o circuito e o visor fica apagado.
    choose(&mut b, "-P1", "dial", "off");
    b.run(3);
    assert_eq!(text(&b, "-P1"), "");
    let (_, id) = b.id_of("-R2");
    let volts = b.pages[0].doc.sim.electric.branches[&id][0].volts.dc;
    close("sem carga", volts, 5.0);

    // C40: a parte contínua numa posição e a alternada na outra.
    let mut b = wired(
        &[(3032, "-G1", ""), METER],
        &[("-G1:+", "-P1:V/Ω"), ("-G1:−", "-P1:COM")],
    );
    set(&mut b, "-G1", "amplitude", 10.0);
    set(&mut b, "-G1", "duty", 25.0);
    set(&mut b, "-G1", "hz", 100.0);
    for (dial, volts, name) in [("dc_volts", 2.5, "CC"), ("ac_volts", 4.330_13, "CA")] {
        choose(&mut b, "-P1", "dial", dial);
        everywhere(&b, 500, |what, b| {
            close(&format!("{dial}, {what}"), shown(b, "-P1"), volts);
            assert!(text(b, "-P1").ends_with(name), "{}", text(b, "-P1"));
        });
    }
}

/// Uma fonte, uma resistência e o multímetro em série pela entrada `jack`.
fn in_series(jack: &str, dial: &str, volts: &str, ohms: &str) -> Bench {
    let jack = format!("-P1:{jack}");
    let mut b = wired(
        &[(SOURCE, "-G1", volts), (RESISTOR, "-R1", ohms), METER],
        &[
            ("-G1:+", jack.as_str()),
            ("-P1:COM", "-R1:R1"),
            ("-R1:R2", "-G1:-"),
        ],
    );
    choose(&mut b, "-P1", "dial", dial);
    b
}

#[test]
fn multimetro_corrente() {
    let mut b = in_series("A", "amps", "1", "1 Ω");
    for ohms in [1e-6, 0.01, 1.0] {
        set(&mut b, "-P1", "a_ohms", ohms);
        everywhere(&b, 300, |what, b| {
            close(what, shown(b, "-P1"), 1.0 / (1.0 + ohms));
        });
    }
    let mut b = in_series("mA", "milliamps", "1", "100 Ω");
    for ohms in [1e-3, 1.0, 100.0] {
        set(&mut b, "-P1", "ma_ohms", ohms);
        everywhere(&b, 300, |what, b| {
            close(what, shown(b, "-P1"), 1.0 / (100.0 + ohms));
        });
    }
    // A corrente passa pela entrada seja qual for a posição do seletor: em tensão, é um curto.
    choose(&mut b, "-P1", "dial", "dc_volts");
    set(&mut b, "-P1", "ma_ohms", 1.0);
    b.run(3);
    let (_, id) = b.id_of("-R1");
    let amps = b.pages[0].doc.sim.electric.branches[&id][0].amps.dc;
    close("a entrada continua ligada", amps, 1.0 / 101.0);
}

#[test]
fn multimetro_fusiveis() {
    for (jack, dial, key, most, blown) in [
        (
            "mA",
            "milliamps",
            "fuse_ma",
            [1.0, 400.0, 10_000.0],
            "blown_ma",
        ),
        ("A", "amps", "fuse_a", [0.1, 10.0, 100.0], "blown_a"),
    ] {
        // 12 V sobre 1 Ω, mais a resistência da entrada.
        let mut b = in_series(jack, dial, "12", "1 Ω");
        set(&mut b, "-P1", "ma_ohms", 1.0);
        for most in most {
            set(&mut b, "-P1", key, most);
            let (rated, amps) = match jack {
                "mA" => (most / 1e3, 6.0),
                _ => (most, 12.0 / 1.01),
            };
            everywhere(&b, 500, |what, b| {
                if amps > rated {
                    assert!(shown(b, "-P1").abs() < 1e-6, "{what}, {rated} A");
                    assert!(text(b, "-P1").contains("fusível queimado"), "{what}");
                } else {
                    close(what, shown(b, "-P1"), amps);
                }
            });
        }
        // O fusível já queimado: não passa corrente nenhuma.
        for page in &mut b.pages {
            page.doc.reset_simulation_state();
        }
        b.change(
            "-P1",
            rustsimu_core::editing::properties::Change::Fault(blown, true),
        );
        everywhere(&b, 500, |what, b| {
            assert!(shown(b, "-P1").abs() < 1e-6, "{what}");
            assert!(text(b, "-P1").contains("fusível queimado"), "{what}");
        });
    }
}

#[test]
fn multimetro_resistencia() {
    for (value, ohms) in [
        ("1 Ω", 1.0),
        ("500 Ω", 500.0),
        ("10 kΩ", 1e4),
        ("1 MΩ", 1e6),
        ("20 MΩ", 2e7),
    ] {
        let b = across((RESISTOR, "-R1", value), ["R1", "R2"], "ohms");
        everywhere(&b, 1000, |what, b| {
            close(&format!("{value}, {what}"), shown(b, "-P1"), ohms);
        });
    }
    let mut b = wired(&[METER], &[]);
    choose(&mut b, "-P1", "dial", "ohms");
    b.run(10);
    assert_eq!(text(&b, "-P1"), "OL");
}

/// C39: o som liga abaixo de 30 Ω e só desliga acima de 40 Ω.
#[test]
fn multimetro_continuidade_e_diodo() {
    let mut b = across((RESISTOR, "-R1", "20 Ω"), ["R1", "R2"], "continuity");
    b.run(5);
    for (value, sounds) in [
        ("20 Ω", true),
        ("35 Ω", true),
        ("50 Ω", false),
        ("35 Ω", false),
    ] {
        b.set_value("-R1", value);
        b.run(3);
        assert_eq!(meter(&b, "-P1").ohms.continuity.sounds, sounds, "{value}");
        assert_eq!(text(&b, "-P1").contains("som"), sounds, "{value}");
    }
    // 0,7 V a 1 mA, e o díodo ao contrário.
    let mut b = across((3016, "-V1", ""), ["A", "K"], "diode");
    set(&mut b, "-V1", "ref_volts", 0.7);
    set(&mut b, "-V1", "ref_amps", 1.0);
    everywhere(&b, 500, |what, b| {
        close(what, shown(b, "-P1"), 0.7);
        assert_eq!(text(b, "-P1"), "0.700 V");
    });
    let b = across((3016, "-V1", ""), ["K", "A"], "diode");
    everywhere(&b, 500, |what, b| {
        assert_eq!(meter(b, "-P1").ohms.shown, Some(Shown::Over), "{what}");
    });
}

/// C41, e as outras escalas.
#[test]
fn multimetro_capacidade() {
    for uf in [1e-4, 0.01, 10.0, 1000.0] {
        let mut b = across((1080, "-C1", ""), ["1", "2"], "farads");
        set(&mut b, "-C1", "farads", uf);
        for tick in [20, 50, 100] {
            let mut copy = b.reopened("toml");
            copy.tick_ms = tick;
            copy.run_ms(3000);
            let what = format!("{uf} µF a {tick} ms");
            close(&what, shown(&copy, "-P1") * 1e6 / uf, 1.0);
            assert!(!text(&copy, "-P1").contains("paralelo"), "{what}");
        }
    }
    // Com uma resistência em paralelo, a subida curva-se, e o aparelho diz porquê.
    let mut b = wired(
        &[(1080, "-C1", ""), (RESISTOR, "-R1", "100 kΩ"), METER],
        &[
            ("-P1:V/Ω", "-C1:1"),
            ("-P1:COM", "-C1:2"),
            ("-R1:R1", "-C1:1"),
            ("-R1:R2", "-C1:2"),
        ],
    );
    set(&mut b, "-C1", "farads", 10.0);
    choose(&mut b, "-P1", "dial", "farads");
    b.run_ms(3000);
    assert!(
        text(&b, "-P1").contains("há outro caminho em paralelo"),
        "{}",
        text(&b, "-P1")
    );
}
