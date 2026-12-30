//! As peças da rede com valores: o que cada uma dá e pede na folha, e não só numa bancada.
//!
//! Uma lâmpada sem valor escrito é de 24 V e 6 W, 96 Ω; numa rede de 230 V, de 230 V e 6 W.

use super::ensaio::{set, FORMATS};
use super::fontes::{bipolar, converter, join, plug, reference};
use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::network::BranchReading;

const LAMP_OHMS: f64 = 96.0;
const MAINS_LAMP_OHMS: f64 = 230.0 * 230.0 / 6.0;

fn pole(b: &Bench, tag: &str) -> BranchReading {
    let (sheet, id) = b.id_of(tag);
    let branches = &b.pages[sheet].doc.sim.electric.branches;
    branches.get(&id).map(|r| r[0]).unwrap_or_default()
}

fn amps(b: &Bench, tag: &str) -> f64 {
    pole(b, tag).amps.shown()
}

/// O mesmo circuito, guardado e reaberto nos três formatos e a três ritmos.
fn everywhere(b: &Bench, check: impl Fn(&str, &Bench)) {
    for format in FORMATS {
        for ms in [10, 50, 100] {
            let mut copy = b.reopened(format);
            copy.tick_ms = ms;
            copy.run(2);
            check(&format!("{format} a {ms} ms"), &copy);
        }
    }
}

#[test]
fn fonte_constante_sob_carga() {
    let mut b = bipolar(3021);
    everywhere(&b, |what, b| near(what, amps(b, "-H1"), 0.125, 1e-9));
    // Uma segunda carga não baixa a tensão, e a fonte dá a corrente das duas.
    b.native(1050, "-R1", (216, 120));
    b.set_value("-R1", "48 Ω");
    join(&mut b, ("-R1", 0), ("-H1", 0));
    join(&mut b, ("-R1", 1), ("-H1", 1));
    everywhere(&b, |what, b| {
        near(what, pole(b, "-H1").volts.dc, 12.0, 1e-9);
        near(what, amps(b, "-R1"), 0.25, 1e-9);
        let id = b.id_of("-G1").1;
        let given = b.pages[0].doc.sim.electric.sources[&id].amps.dc;
        near(what, given, 0.375, 1e-9);
    });
    b.change("-G1", Change::Fault("wrong_voltage", true));
    for volts in [0.0, 2.0, 24.0] {
        set(&mut b, "-G1", "fault_volts", volts);
        b.run(2);
        near("avaria", amps(&b, "-H1"), volts / LAMP_OHMS, 1e-9);
        assert_eq!(b.active("-H1"), volts >= 2.4, "{volts} V");
    }
}

#[test]
fn potencial_na_folha() {
    let mut b = reference(3022, 3024);
    for (volts, lit) in [
        (-24.0, true),
        (-1.0, false),
        (0.0, false),
        (1.0, false),
        (5.0, true),
    ] {
        set(&mut b, "-G1", "volts", volts);
        everywhere(&b, |what, b| {
            near(what, amps(b, "-H1"), volts / LAMP_OHMS, 1e-9);
            assert_eq!(b.active("-H1"), lit, "{what}, {volts} V");
        });
    }
    // Entre 24 e 5 V há 19 V, e não um curto.
    let mut b = reference(3034, 3022);
    everywhere(&b, |what, b| {
        near(what, amps(b, "-H1"), 19.0 / LAMP_OHMS, 1e-9);
        assert!(b.active("-H1"), "{what}");
    });
    set(&mut b, "-V1", "volts", 24.0);
    b.run(2);
    assert!(!b.active("-H1"), "a mesma tensão dos dois lados");
}

#[test]
fn borne_ou_potencial() {
    let mut b = reference(3023, 3024);
    everywhere(&b, |what, b| near(what, amps(b, "-H1"), 0.125, 1e-9));
    for key in ["supply", "enabled"] {
        b.change("-G1", Change::Param(key, "0".into()));
        b.run(2);
        near(key, amps(&b, "-H1"), 0.0, 1e-9);
        assert!(!b.active("-H1"), "{key}");
        b.change("-G1", Change::Param(key, "1".into()));
    }
    b.change("-G1", Change::Fault("wrong_voltage", true));
    set(&mut b, "-G1", "fault_volts", 1.0);
    b.run(2);
    near("avaria", amps(&b, "-H1"), 1.0 / LAMP_OHMS, 1e-9);
    assert!(!b.active("-H1"));
}

#[test]
fn fonte_ca_cc_com_rendimento() {
    let mut b = converter(true);
    // 12 V numa lâmpada de 96 Ω são 1,5 W.
    for eta in [0.1, 0.9, 1.0] {
        set(&mut b, "-G1", "efficiency", eta);
        everywhere(&b, |what, b| {
            near(what, amps(b, "-H1"), 0.125, 1e-9);
            near(what, pole(b, "-G1").watts(), 1.5 / eta, 1e-6);
            near(what, amps(b, "-G1"), 1.5 / eta / 230.0, 1e-8);
        });
    }
    for (key, enough, short) in [("min_rms", 230.0, 231.0), ("min_hz", 50.0, 51.0)] {
        for (least, lit) in [(short, false), (enough, true)] {
            set(&mut b, "-G1", key, least);
            b.run(2);
            assert_eq!(b.active("-H1"), lit, "{key} {least}");
        }
    }
}

#[test]
fn tomada_com_resistencia() {
    let mut b = plug();
    everywhere(&b, |what, b| {
        near(what, amps(b, "-H1"), 230.0 / MAINS_LAMP_OHMS, 1e-9);
        assert!(b.active("-H1"), "{what}");
    });
    b.change("-X1", Change::Fault("changed", true));
    for (ohms, lit) in [(0.001, true), (100.0, true), (1000.0, true), (1e8, false)] {
        set(&mut b, "-X1", "fault_ohms", ohms);
        // A resistência está nos dois condutores.
        let expected = 230.0 / (MAINS_LAMP_OHMS + 2.0 * ohms);
        everywhere(&b, |what, b| {
            near(what, amps(b, "-H1"), expected, 1e-8);
            assert_eq!(b.active("-H1"), lit, "{what}, {ohms} Ω");
        });
    }
}

#[test]
fn conversor_cc_cc() {
    let mut b = converter(false);
    // 5 V em 96 Ω são 260 mW, que a 24 V são 10,85 mA.
    let watts = 25.0 / LAMP_OHMS;
    everywhere(&b, |what, b| {
        near(what, amps(b, "-H1"), 5.0 / LAMP_OHMS, 1e-9);
        near(what, amps(b, "-G1"), watts / 24.0, 1e-8);
    });
    for (volts, lit) in [(0.01, false), (0.9, false), (1.0, true), (-24.0, false)] {
        set(&mut b, "-V1", "volts", volts);
        b.run(2);
        assert_eq!(b.active("-H1"), lit, "entrada a {volts} V");
    }
}

#[test]
fn resistor() {
    let mut b = bipolar(3021);
    b.native(1050, "-R1", (216, 120));
    join(&mut b, ("-R1", 0), ("-H1", 0));
    join(&mut b, ("-R1", 1), ("-H1", 1));
    everywhere(&b, |what, b| near(what, amps(b, "-R1"), 0.12, 1e-9));
    for ohms in [0.001, 100.0, 1e8] {
        set(&mut b, "-R1", "ohms", ohms);
        everywhere(&b, |what, b| {
            near(what, amps(b, "-R1"), 12.0 / ohms, 12.0 / ohms * 1e-6);
            near(what, amps(b, "-H1"), 0.125, 1e-6);
        });
    }
    b.change("-R1", Change::Fault("changed", true));
    for ohms in [0.001, 100.0, 1e8] {
        set(&mut b, "-R1", "fault_ohms", ohms);
        everywhere(&b, |what, b| {
            near(what, amps(b, "-R1"), 12.0 / ohms, 12.0 / ohms * 1e-6)
        });
    }
    b.change("-R1", Change::Fault("open", true));
    everywhere(&b, |what, b| {
        near(what, amps(b, "-R1"), 0.0, 0.0);
        assert!(b.active("-H1"), "{what}");
    });
    let item = b.doc(0).items.iter().find(|i| i.tag == "-R1").unwrap();
    assert!(
        !item.params.contains_key("changed"),
        "uma falha tira a outra"
    );
}
