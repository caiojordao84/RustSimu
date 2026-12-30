//! Os medidores de ar: manómetros, indicador de pressão e medidores de vazão (FS114 a FS120).

use crate::comum::bancada::{near, Bench};
use crate::ensaio::{end_of, rig, set, End, FORMATS, PART};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::air::NOMINAL_FLOW;
use rustsimu_core::symbols::params::flow::SWITCH_PRESSURE;
use rustsimu_core::symbols::params::meters as p;
use rustsimu_core::symbols::params::supply::PRESSURE;
use rustsimu_core::symbols::pneu::symbols::leitura_manometro;
use End::{Air, Empty};

/// O que se lê na peça, depois de assentar, em cada formato.
#[track_caller]
fn reads(what: &str, class: &str, b: &Bench, expected: &str) {
    for format in FORMATS {
        for tick in [10, 50, 100] {
            let mut b = b.reopened(format);
            b.tick_ms = tick;
            b.run_ms(3000);
            let text = leitura_manometro(class, b.stroke(PART));
            assert_eq!(text, expected, "{what} ({format}, {tick} ms)");
        }
    }
}

/// FS114.
#[test]
fn manometro() {
    let gauge = |kpa: f64| rig("152841", &[("1", Air(kpa))]);
    for (kpa, text) in [
        (0.0, "0.00"),
        (30.0, "0.03"),
        (600.0, "0.60"),
        (-60.0, "-0.06"),
        (2000.0, "2.00"),
    ] {
        reads(&format!("{kpa} kPa"), "152841", &gauge(kpa), text);
    }
    // Descalibrado: a inclinação vezes a pressão, mais o que lê a zero.
    for (zero, slope, kpa, text) in [
        (0.5, 1.0, 600.0, "1.10"),
        (0.0, 1.0, 600.0, "0.60"),
        (0.0, 0.5, 600.0, "0.30"),
        (0.1, -10.0, 100.0, "-0.90"),
        (0.0, 10.0, 600.0, "6.00"),
        (100.0, 1.0, 600.0, "100.60"),
        (0.5, 1.0, 0.0, "0.50"),
    ] {
        let mut b = gauge(kpa);
        b.change(PART, Change::Fault(p::OFF_SCALE, true));
        set(&mut b, PART, p::ZERO_OFFSET, zero);
        set(&mut b, PART, p::SLOPE, slope);
        reads(&format!("{zero} {slope}"), "152841", &b, text);
        // Só engana quem lê: a pressão no tubo é a mesma.
        b.run_ms(2000);
        near("no tubo", b.kpa_at(PART, "1"), kpa, 1.0);
    }
}

/// FS115.
#[test]
fn manometro_diferencial() {
    for (one, two, text) in [
        (600.0, 400.0, "0.20"),
        (400.0, 600.0, "-0.20"),
        (500.0, 500.0, "0.00"),
        (0.0, -60.0, "0.06"),
    ] {
        let b = rig("PMAND", &[("1", Air(one)), ("2", Air(two))]);
        reads(&format!("{one} {two}"), "PMAND", &b, text);
    }
    // Com a segunda tomada solta, mede contra a atmosfera; e por dentro não passa ar.
    let mut b = rig("PMAND", &[("1", Air(300.0))]);
    reads("solta", "PMAND", &b, "0.30");
    b = rig("PMAND", &[("1", Air(600.0)), ("2", Empty)]);
    b.run_ms(5000);
    near("não passa", b.kpa_in(&end_of("2")), 0.0, 0.0);
}

/// FS116.
#[test]
fn indicador_de_pressao() {
    for (setting, below, above) in [
        (0.3, 290.0, 310.0),
        (0.3, 299.0, 300.0),
        (2.0, 1980.0, 2000.0),
        (0.0, -5.0, 5.0),
        (-0.06, -65.0, -55.0),
    ] {
        for format in FORMATS {
            for tick in [10, 50, 100] {
                let mut b = rig("PIND", &[("1", Air(below))]);
                set(&mut b, PART, SWITCH_PRESSURE, setting);
                let mut b = b.reopened(format);
                b.tick_ms = tick;
                let mut now = |kpa: f64| {
                    set(&mut b, &end_of("1"), PRESSURE, kpa / 1000.0);
                    b.run_ms(3000);
                    b.active(PART)
                };
                let seen = [now(below), now(above), now(below)];
                assert_eq!(
                    seen,
                    [false, true, false],
                    "{setting} ({format}, {tick} ms)"
                );
            }
        }
    }
    // No mínimo, -1 bar, até o vácuo o acende.
    let mut b = rig("PIND", &[("1", Air(-90.0))]);
    set(&mut b, PART, SWITCH_PRESSURE, -0.1);
    b.run_ms(1000);
    assert!(b.active(PART));
}

/// Uma peça que passa ar da fonte para a sala, e o que ela mede. O nominal é o que passa de 7 para
/// 6 bar absolutos; para a sala passa 1 / 0,6054 vezes mais (ISO 6358, com 0,3 de razão crítica).
fn measures(class: &str) {
    let meter = |nominal: f64| {
        let mut b = rig(class, &[("1", Air(600.0)), ("2", Empty)]);
        set(&mut b, PART, NOMINAL_FLOW, nominal);
        b
    };
    for nominal in [0.1, 100.0, 500.0] {
        let expected = nominal / 0.6054;
        let mut b = meter(nominal);
        b.run_ms(1000);
        let bars = (b.kpa_at(PART, "1") + 100.0) / 700.0;
        near(
            &format!("{class} {nominal}"),
            b.lpm_at(PART, "1"),
            expected * bars,
            expected * 0.01,
        );
        near(
            "sai",
            b.lpm_at(PART, "2"),
            -b.lpm_at(PART, "1"),
            expected * 0.01,
        );
    }
    // Um medidor mede o que passa e pouco trava: com 5000 à frente de um estrangulador, quem manda
    // é o estrangulador.
    let mut b = rig(class, &[("1", Air(600.0)), ("2", Empty)]);
    b.run_ms(1000);
    let through = b.lpm_at(PART, "1");
    let text = leitura_manometro(class, b.stroke(PART));
    near(class, text.parse().unwrap(), through, 0.6);
    assert!(b.active(PART), "{class} a passar ar");
    // Ao contrário lê o mesmo.
    let mut back = rig(class, &[("1", Empty), ("2", Air(600.0))]);
    back.run_ms(1000);
    near("ao contrário", back.lpm_at(PART, "2"), through, 1.0);
    assert_eq!(leitura_manometro(class, back.stroke(PART)), text);
    // O máximo da ficha passa mais do que o inicial.
    let mut wide = meter(5000.0);
    wide.run_ms(1000);
    assert!(wide.lpm_at(PART, "1") > 1.3 * through, "{class} 5000");
    totals(class);
    // Parado, nada.
    let mut b = rig(class, &[("1", Air(0.0)), ("2", Empty)]);
    b.run_ms(1000);
    assert_eq!(
        (b.stroke(PART), b.active(PART)),
        (0, false),
        "{class} parado"
    );
}

/// O total de ar: 100 l/min nominais são 165,2 à saída para a sala, 5,506 l em dois segundos. Os
/// 10 ml do tubo, a encher, juntam-lhe 60 ml, e o que passa antes de ele encher tira pouco.
fn totals(class: &str) {
    for format in FORMATS {
        for tick in [10, 50, 100] {
            let mut b = rig(class, &[("1", Air(600.0)), ("2", Empty)]);
            set(&mut b, PART, NOMINAL_FLOW, 100.0);
            b.change(PART, Change::Param(p::SHOWS, p::TOTAL.into()));
            let mut b = b.reopened(format);
            b.tick_ms = tick;
            b.run_ms(2000);
            let read: f64 = leitura_manometro(class, b.stroke(PART)).parse().unwrap();
            near(
                &format!("{class} total ({format}, {tick} ms)"),
                read,
                5.5,
                0.11,
            );
            // Sem ar, o que passou fica escrito.
            set(&mut b, &end_of("1"), PRESSURE, 0.0);
            b.run_ms(1000);
            let after: f64 = leitura_manometro(class, b.stroke(PART)).parse().unwrap();
            near("fica", after, read, 0.15);
        }
    }
}

/// FS119.
#[test]
fn medidor_de_vazao() {
    measures("PVAZ");
}

/// FS120.
#[test]
fn medidor_de_vazao_com_visor() {
    measures("PVAZD");
}
