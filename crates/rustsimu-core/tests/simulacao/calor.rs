//! Termístores, varístor e LDR na bancada.
//!
//! Os valores vêm de uma conta à parte: a curva pelos pontos dados, e o aquecimento por Runge-Kutta
//! de quarta ordem com um passo muito mais curto do que o do programa.

use crate::ondas::{sine, within};
use rustsimu_core::sim::solver::values::{
    Circuit, Curve, Element::*, Filament, LightOhms, Lit, Source::Dc, Thermistor, Varistor,
};

const NTC: [(f64, f64); 4] = [(-40., 147_560.), (0., 15_040.), (20., 5855.), (120., 187.9)];
const PTC: [(f64, f64); 3] = [(-40., 105.), (20., 63.), (80., 22_000.)];

fn ntc(ambient: f64) -> Thermistor {
    Thermistor::new(&NTC, ambient, 15.0, 0.0156).unwrap()
}

fn ptc(ambient: f64) -> Thermistor {
    Thermistor::new(&PTC, ambient, 5.0, 7.5e-4).unwrap()
}

#[test]
fn a_curva_passa_pelos_pontos_sem_ondas() {
    for (celsius, ohms) in NTC.into_iter().chain([
        (-20., 43_651.849),
        (10., 9268.244),
        (25., 4695.849),
        (60., 1187.113),
        (100., 327.777),
        (140., 113.299),
    ]) {
        within(
            &format!("NTC a {celsius} °C"),
            ntc(22.0).ohms(celsius),
            ohms,
            1e-6,
        );
    }
    for (celsius, ohms) in PTC.into_iter().chain([
        (-60., 211.984),
        (0., 63.7456),
        (40., 194.3809),
        (60., 1928.5329),
        (100., 194_293.07),
    ]) {
        within(
            &format!("PTC a {celsius} °C"),
            ptc(22.0).ohms(celsius),
            ohms,
            1e-6,
        );
    }
    // Um NTC nunca sobe com o calor.
    let along: Vec<f64> = (-60..200).map(|t| ntc(22.0).ohms(t as f64)).collect();
    assert!(along.windows(2).all(|r| r[1] < r[0]));
}

#[test]
fn a_ordem_dos_pontos_nao_conta_e_os_repetidos_tambem_nao() {
    let mut mixed = PTC.to_vec();
    mixed.reverse();
    mixed.push((-40., 105.));
    let other = Thermistor::new(&mixed, 22.0, 5.0, 7.5e-4).unwrap();
    assert_eq!(other, ptc(22.0));
    assert!(Thermistor::new(&[], 22.0, 5.0, 7.5e-4).is_none());
    assert!(Thermistor::new(&PTC, 22.0, 0.0, 7.5e-4).is_none());
    assert!(Thermistor::new(&[(20., -5.)], 22.0, 5.0, 7.5e-4).is_none());
}

/// 24 V, uma resistência em série e o termístor: a corrente em cada instante pedido.
fn heating(part: Thermistor, series: f64, dt: f64, times: &[f64]) -> Vec<f64> {
    let mut c = Circuit::default();
    let line = c.node(Some(Dc(24.0)));
    let ground = c.node(Some(Dc(0.0)));
    let middle = c.node(None);
    let load = c.connect(line, middle, Resistor(series)).unwrap();
    c.thermistor((middle, ground), part).unwrap();
    let mut out = Vec::new();
    for &until in times {
        while c.seconds() < until - dt / 2.0 {
            c.step(dt).unwrap();
        }
        out.push(c.reading(load).unwrap().amps);
    }
    out
}

#[test]
fn ntc_aquece_e_deixa_passar_mais() {
    let found = heating(ntc(22.0), 1000.0, 0.02, &[5., 15., 60., 300.]);
    let expected = [3.979411e-3, 4.258549e-3, 4.612071e-3, 4.642881e-3];
    for (found, expected) in found.into_iter().zip(expected) {
        within("corrente", found, expected, 5e-3);
    }
}

#[test]
fn ptc_aquece_e_corta_a_corrente() {
    let found = heating(ptc(22.0), 100.0, 5e-4, &[0.05, 0.1, 0.5, 60.]);
    let expected = [78.75299e-3, 28.26538e-3, 3.784044e-3, 1.703566e-3];
    for (found, expected) in found.into_iter().zip(expected) {
        within("corrente", found, expected, 5e-3);
    }
}

#[test]
fn varistor_segura_a_tensao_nos_dois_sentidos() {
    // 100 V por 1 kΩ num varístor de 39 V a 1 mA e expoente 30: V = 39·(I/1 mA)^(1/30).
    for sign in [1.0, -1.0] {
        let mut c = Circuit::default();
        let line = c.node(Some(Dc(100.0 * sign)));
        let ground = c.node(Some(Dc(0.0)));
        let middle = c.node(None);
        let load = c.connect(line, middle, Resistor(1e3)).unwrap();
        let part = Varistor {
            volts: 39.0,
            amps: 1e-3,
            exponent: 30.0,
        };
        c.device(&[middle, ground], Curve::Varistor(part)).unwrap();
        c.step(1e-3).unwrap();
        let read = c.reading(load).unwrap();
        // Bisseção à parte.
        let (mut low, mut high) = (0.0, 0.1_f64);
        for _ in 0..80 {
            let amps = 0.5 * (low + high);
            match 1e3 * amps + 39.0 * (amps / 1e-3).powf(1.0 / 30.0) > 100.0 {
                true => high = amps,
                false => low = amps,
            }
        }
        within("corrente", read.amps * sign, low, 1e-5);
    }
}

#[test]
fn varistor_aguenta_uma_sobretensao_sem_resistencia() {
    let mut c = Circuit::default();
    let line = c.node(Some(sine(2000.0, 50.0, 0.0)));
    let ground = c.node(Some(Dc(0.0)));
    let middle = c.node(None);
    c.connect(line, middle, Resistor(1e-3)).unwrap();
    let part = Varistor {
        volts: 39.0,
        amps: 1e-3,
        exponent: 100.0,
    };
    let d = c.device(&[middle, ground], Curve::Varistor(part)).unwrap();
    for _ in 0..400 {
        c.step(1e-4).unwrap();
        assert!(c.entering(d).unwrap()[0].is_finite());
    }
}

const LIGHT: LightOhms = LightOhms {
    dark: 34_324.0,
    bright: 183.0,
    exponent: 0.7,
};

#[test]
fn a_luz_baixa_a_resistencia_de_um_ldr() {
    // 1/R = 1/34324 + (1/183 − 1/34324)·E^0,7
    for (light, ohms) in [
        (0.0, 34_324.0),
        (0.1, 897.96562),
        (0.5, 296.29783),
        (1.0, 183.0),
    ] {
        within("LDR", LIGHT.siemens(light).recip(), ohms, 1e-5);
    }
}

#[test]
fn a_lampada_ilumina_o_ldr() {
    let lamp = |share| Filament {
        // 12 V e 2,4 W.
        ohms: 60.0,
        watts: 2.4,
        cold: 0.1,
        lit: Lit::Ohms(LIGHT, share),
    };
    let ohms = |volts: f64, share: f64| {
        let mut c = Circuit::default();
        let [supply, line] = [volts, 5.0].map(|v| c.node(Some(Dc(v))));
        let ground = c.node(Some(Dc(0.0)));
        let middle = c.node(None);
        let load = c.connect(line, middle, Resistor(1e3)).unwrap();
        let pins = [supply, ground, middle, ground];
        c.device(&pins, Curve::Filament(lamp(share))).unwrap();
        for _ in 0..2000 {
            c.step(5e-3).unwrap();
        }
        5.0 / c.reading(load).unwrap().amps - 1e3
    };
    within("apagada", ohms(0.0, 1.0), 34_324.0, 1e-4);
    within("a 12 V", ohms(12.0, 1.0), 183.0, 1e-3);
    within("a 12 V, meio tapada", ohms(12.0, 0.5), 296.29783, 1e-3);
    within("a 12 V, toda tapada", ohms(12.0, 0.0), 34_324.0, 1e-4);
}

/// Nos cantos dos ajustes há peças que embalam num só passo: a conta acaba sempre, e a corrente não
/// passa da que a resistência em série deixa.
#[test]
fn os_termistores_assentam_nos_cantos_dos_ajustes() {
    for points in [&NTC[..], &PTC[..]] {
        for loss in [1e-5, 1e-3, 1.0] {
            for seconds in [1e-3, 1.0, 1000.0] {
                for ohms in [1e-3, 10.0, 1e3, 1e6] {
                    for source in [Dc(1.0), Dc(-400.0), sine(230.0, 50.0, 30.0)] {
                        let what = format!("{loss} W/K, {seconds} s, {ohms} Ω, {source:?}");
                        let mut c = Circuit::default();
                        let line = c.node(Some(source));
                        let ground = c.node(Some(Dc(0.0)));
                        let middle = c.node(None);
                        let load = c.connect(line, middle, Resistor(ohms)).unwrap();
                        let part = Thermistor::new(points, 22.0, seconds, loss).unwrap();
                        c.thermistor((middle, ground), part).unwrap();
                        for _ in 0..60 {
                            c.step(4e-4).expect(&what);
                            let amps = c.reading(load).unwrap().amps;
                            let most = 400.0 / ohms * (1.0 + 1e-6);
                            assert!(amps.abs() <= most, "{what}: {amps} A");
                        }
                    }
                }
            }
        }
    }
}
