//! Tensões e correntes em contínua, alternada e trifásica, e transitórios.

use crate::comum::bancada::{example, near, Bench, SWITCH};
use rustsimu_core::sim::solver::values::{
    Circuit, Element, Element::*, Error, Imposes, Meter, Source::*, Terminals,
};

fn load(id: i32, element: Element) -> (Terminals, Element) {
    (Terminals { id, from: 0, to: 1 }, element)
}

#[test]
fn divisor_na_folha_com_interruptor() {
    let mut b = Bench::new(1);
    b.native(3008, "+", (105, 10));
    b.native(SWITCH, "S", (100, 50));
    let r1 = b.native(1050, "R1", (100, 140));
    let r2 = b.native(1050, "R2", (100, 240));
    b.native(3009, "-", (105, 350));
    b.wire(("+", "+"), ("S", "13"));
    b.wire(("S", "14"), ("R1", "R1"));
    b.wire(("R1", "R2"), ("R2", "R1"));
    b.wire(("R2", "R2"), ("-", "-"));
    let loads = [load(r1, Resistor(100.0)), load(r2, Resistor(200.0))];
    let mut meter = Meter::default();
    for closed in [false, true, false] {
        b.switch("S", closed);
        b.run(1);
        let before = b.doc(0).sim.clone();
        let r = meter.measure(b.doc(0), &loads, 0.001).unwrap();
        assert_eq!(b.doc(0).sim, before);
        let scale = if closed { 1.0 } else { 0.0 };
        near("R1", r[0].volts, 8.0 * scale, 1e-10);
        near("R2", r[1].volts, 16.0 * scale, 1e-10);
        for m in r {
            near("A", m.amps, 0.08 * scale, 1e-10);
        }
    }
}

#[test]
fn tres_fases_na_folha() {
    let mut b = Bench::new(1);
    b.native(3006, "F", (105, 10));
    let id = b.native(1051, "R", (100, 100));
    for (phase, pin) in [("L1", "U1"), ("L2", "V1"), ("L3", "W1")] {
        b.wire(("F", phase), ("R", pin));
    }
    b.wire(("R", "U2"), ("R", "V2"));
    b.wire(("R", "V2"), ("R", "W2"));
    b.run(1);
    let mut meter = Meter::default();
    let loads = [0, 1, 2].map(|i| {
        (
            Terminals {
                id,
                from: i,
                to: i + 3,
            },
            Resistor(100.0),
        )
    });
    let mut squares = [0.0; 3];
    for _ in 0..100 {
        let r = meter.measure(b.doc(0), &loads, 0.0002).unwrap();
        near("estrela", r.iter().map(|m| m.amps).sum(), 0.0, 1e-10);
        squares[0] += r[0].volts.powi(2);
        squares[1] += (r[0].volts - r[1].volts).powi(2);
        squares[2] += r[2].amps.powi(2);
    }
    let [phase, line, amps] = squares.map(|s| (s / 100.0).sqrt());
    near("fase", phase, 230.0, 1e-8);
    near("linha", line, 398.37168574, 1e-6);
    near("corrente", amps, 2.3, 1e-8);
}

#[test]
fn paralelo_e_polaridade() {
    let mut c = Circuit::default();
    let a = c.node(Some(Dc(12.0)));
    let b = c.node(None);
    let z = c.node(Some(Dc(0.0)));
    c.connect(a, b, Resistor(50.0)).unwrap();
    c.connect(b, z, Resistor(100.0)).unwrap();
    c.connect(z, b, Resistor(100.0)).unwrap();
    c.step(0.001).unwrap();
    for (i, current) in [0.12, 0.06, -0.06].into_iter().enumerate() {
        near("A", c.reading(i).unwrap().amps, current, 1e-10);
    }
}

#[test]
fn uma_constante_de_tempo_rc_e_rl() {
    for storage in [Capacitor(0.001), Inductor(10.0)] {
        for steps in [100, 500, 1000] {
            let mut c = Circuit::default();
            let a = c.node(Some(Dc(10.0)));
            let b = c.node(None);
            let z = c.node(Some(Dc(0.0)));
            c.connect(a, b, Resistor(100.0)).unwrap();
            c.connect(b, z, storage).unwrap();
            for _ in 0..steps {
                c.step(0.1 / f64::from(steps)).unwrap();
            }
            let r = c.reading(1).unwrap();
            let fraction = 1.0 - (-1.0_f64).exp();
            match storage {
                Capacitor(_) => near("V", r.volts, 10.0 * fraction, 0.02),
                _ => near("A", r.amps, 0.1 * fraction, 0.0002),
            }
        }
    }
}

#[test]
fn retificacao_de_meia_onda() {
    let mut c = Circuit::default();
    let a = c.node(Some(Sine {
        rms: 10.0,
        hz: 50.0,
        radians: 0.0,
    }));
    let b = c.node(None);
    let z = c.node(Some(Dc(0.0)));
    c.connect(
        a,
        b,
        Diode {
            threshold: 0.7,
            ohms: 1.0,
        },
    )
    .unwrap();
    c.connect(b, z, Resistor(99.0)).unwrap();
    for i in 1..=4 {
        c.step(0.005).unwrap();
        let expected = if i == 1 { 0.134421356 } else { 0.0 };
        // Cortado, um díodo ainda deixa passar 1 nA por volt.
        near("A", c.reading(1).unwrap().amps, expected, 2e-8);
    }
    let last = c.reading(1);
    assert_eq!(c.step(0.0), Err(Error::InvalidValue));
    assert_eq!(c.reading(1), last);
    assert_eq!(
        c.connect(a, b, Resistor(f64::NAN)),
        Err(Error::InvalidValue)
    );
}

/// A LE01 é um projeto do utilizador e não vai no repositório: corre-se à mão onde ela existe.
#[test]
#[ignore = "precisa de Projetos/Linha de estampagem LE01.toml, que fica fora do git"]
fn le01_com_cargas_de_ensaio() {
    let mut b = example("../../Projetos/Linha de estampagem LE01.toml");
    b.run(2);
    // Carga de ensaio conhecida em cada bobina e sinalizador, sem presumir a potência da peça.
    let mut meters: Vec<_> = b
        .pages
        .iter()
        .map(|page| {
            let loads: Vec<_> = page
                .doc
                .items
                .iter()
                .filter(|item| matches!(item.tipo, 9000 | 9003..=9005 | 9008 | 9009))
                .map(|item| load(item.id, Resistor(1000.0)))
                .collect();
            (Meter::default(), loads)
        })
        .collect();
    let count: usize = meters.iter().map(|(_, loads)| loads.len()).sum();
    assert!(count > 0);
    let start = std::time::Instant::now();
    let mut powered = false;
    for _ in 0..20 {
        for (page, (meter, loads)) in b.pages.iter_mut().zip(&mut meters) {
            for r in meter.measure(&mut page.doc, loads, 0.001).unwrap() {
                near("lei de Ohm", r.volts, 1000.0 * r.amps, 1e-8);
                powered |= r.amps.abs() > 0.001;
            }
        }
    }
    eprintln!(
        "LE01: {count} ramos, {:?} por amostra em todas as folhas",
        start.elapsed() / 20
    );
    assert!(powered);
}

#[test]
fn ponte_desequilibrada() {
    let mut c = Circuit::default();
    let a = c.node(Some(Dc(12.0)));
    let x = c.node(None);
    let y = c.node(None);
    let z = c.node(Some(Dc(0.0)));
    for (p, q, r) in [
        (a, x, 100.0),
        (x, z, 200.0),
        (a, y, 200.0),
        (y, z, 100.0),
        (x, y, 100.0),
    ] {
        c.connect(p, q, Resistor(r)).unwrap();
    }
    c.step(0.001).unwrap();
    // Thévenin visto da ponte: 8 - 4 V e duas vezes (100 || 200) em série.
    near("ponte", c.reading(4).unwrap().amps, 12.0 / 700.0, 1e-10);
}

#[test]
fn fontes_flutuantes_em_serie_e_curto_ideal() {
    let mut c = Circuit::default();
    let a = c.node(None);
    let b = c.node(None);
    let z = c.node(None);
    c.connect(a, b, Voltage(Dc(9.0))).unwrap();
    c.connect(b, z, Voltage(Dc(3.0))).unwrap();
    c.connect(a, z, Resistor(120.0)).unwrap();
    c.step(0.001).unwrap();
    near("fonte", c.reading(0).unwrap().amps, -0.1, 1e-12);
    near("carga", c.reading(2).unwrap().amps, 0.1, 1e-12);
    c.connect(a, z, Voltage(Dc(0.0))).unwrap();
    assert_eq!(c.step(0.001), Err(Error::Conflict));
    assert_eq!(c.conflicts(), [[0, 1, 3].map(Imposes::Branch)]);
    near(
        "última leitura válida",
        c.reading(2).unwrap().volts,
        12.0,
        1e-10,
    );
}

#[test]
fn fonte_bipolar_da_folha_com_tensao_de_ensaio() {
    let mut b = Bench::new(1);
    let source = b.native(3010, "G", (100, 20));
    let r = b.native(1050, "R", (100, 100));
    b.wire(("G", "+"), ("R", "R1"));
    b.wire(("G", "-"), ("R", "R2"));
    b.run(1);
    let mut meter = Meter::default();
    let loads = [load(source, Voltage(Dc(5.0))), load(r, Resistor(100.0))];
    let read = meter.measure(b.doc(0), &loads, 0.001).unwrap();
    near("corrente fornecida", read[0].amps, -0.05, 1e-10);
    near("corrente recebida", read[1].amps, 0.05, 1e-10);
}
