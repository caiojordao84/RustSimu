//! Semicondutores: os ensaios C07, C21 a C30 e C35 de `Lote-C-criterios.md`, na bancada.
//!
//! Os valores esperados são os do documento, os das fórmulas escritas ao lado ou os de [`root`], que
//! acha o ponto de funcionamento à parte, por bissecção. A margem é de 1 % com o mesmo modelo.

use crate::comum::bancada::near;
use crate::ondas::{measure, sine, within};
use rustsimu_core::sim::solver::values::{
    Circuit, Curve, Element::*, Error, Igbt, Junction, Mosfet, Optocoupler, Source::Dc, THERMAL,
};
use std::f64::consts::{PI, SQRT_2};

const MODEL: f64 = 0.01;
const STEP: f64 = 1e-3;

/// Um díodo de queda fixa quase sem resistência.
fn ideal(threshold: f64) -> rustsimu_core::sim::solver::values::Element {
    Diode {
        threshold,
        ohms: 1e-6,
    }
}

/// O díodo de uso geral da ficha FS288: 0,7 V a 12,6 mA.
fn common() -> Junction {
    Junction::through(7.02767e-9, 0.7, 12.6e-3, SERIES).unwrap()
}
const SERIES: f64 = 0.0341512;

/// O ponto em que uma função crescente passa por zero.
fn root(mut low: f64, mut high: f64, f: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..200 {
        let middle = (low + high) / 2.0;
        if f(middle) > 0.0 {
            high = middle;
        } else {
            low = middle;
        }
    }
    low
}

/// Uma fonte e a massa.
fn fed(volts: f64) -> (Circuit, usize, usize) {
    let mut c = Circuit::default();
    let plus = c.node(Some(Dc(volts)));
    let ground = c.node(Some(Dc(0.0)));
    (c, plus, ground)
}

#[test]
fn c07_fonte_de_corrente_com_limite_de_tensao() {
    for (ohms, volts, amps, limited) in [
        (2e3, 4.0, 2e-3, false),
        (10e3, 5.0, 0.5e-3, true),
        (1e-3, 2e-6, 2e-3, false),
        (1e9, 5.0, 5e-9, true),
    ] {
        let mut c = Circuit::default();
        let (plus, minus) = (c.node(None), c.node(Some(Dc(0.0))));
        let source = c.current_source((plus, minus), 2e-3, 5.0).unwrap();
        let load = c.connect(plus, minus, Resistor(ohms)).unwrap();
        c.step(STEP).unwrap();
        let read = c.reading(load).unwrap();
        near("tensão", read.volts, volts, 1e-5_f64.max(1e-3 * volts));
        near("corrente", source.amps(&c), amps, 1e-8);
        assert_eq!(source.is_limited(&c), limited, "{ohms} Ohm");
    }
}

#[test]
fn c21_diodo_por_trocos() {
    for (volts, amps) in [(5.0, 4.3e-3), (-5.0, 0.0)] {
        let (mut c, plus, ground) = fed(volts);
        let middle = c.node(None);
        let r = c.connect(plus, middle, Resistor(1e3)).unwrap();
        c.connect(middle, ground, ideal(0.7)).unwrap();
        c.step(STEP).unwrap();
        near("corrente", c.reading(r).unwrap().amps, amps, 1e-7);
    }
}

#[test]
fn c22_curva_exponencial() {
    let junction = Junction {
        saturation: 1e-12,
        slope: THERMAL,
        breakdown: None,
    };
    let at = |volts: f64| {
        let (mut c, plus, ground) = fed(volts);
        let d = c.junction((plus, ground), junction, 0.0).unwrap();
        c.step(STEP).unwrap();
        c.entering(d).unwrap()[0]
    };
    within("a 0,5 V", at(0.5), 0.251e-3, MODEL);
    within("a 0,6 V", at(0.6), 12.032e-3, MODEL);
    let curve: Vec<f64> = (-20..=80).map(|i| at(0.01 * f64::from(i))).collect();
    assert!(curve.windows(2).all(|w| w[0] < w[1]), "não é monótona");
}

#[test]
fn diodo_de_curva_com_a_sua_resistencia() {
    // 24 V por 100 Ohm: a tensão do díodo é a raiz de U = n·VT·ln(I/Is + 1) + I·Rs.
    let n = (0.7 - 12.6e-3 * SERIES) / (12.6e-3_f64 / 7.02767e-9).ln_1p();
    let drop = |i: f64| n * (i / 7.02767e-9).ln_1p() + i * SERIES;
    let expected = root(0.0, 0.24, |i| i * 100.0 + drop(i) - 24.0);
    let (mut c, plus, ground) = fed(24.0);
    let middle = c.node(None);
    c.connect(plus, middle, Resistor(100.0)).unwrap();
    let d = c.junction((middle, ground), common(), SERIES).unwrap();
    c.step(STEP).unwrap();
    within("corrente", c.entering(d).unwrap()[0], expected, 1e-5);
}

#[test]
fn schottky_gasta_menos_do_que_o_de_uso_geral() {
    // 0,45 V a 1 A, com 0,1 Ohm e 10 µA de saturação.
    let schottky = Junction::through(1e-5, 0.45, 1.0, 0.1).unwrap();
    let drop = |junction, ohms| {
        let mut c = Circuit::default();
        let (a, k) = (c.node(None), c.node(Some(Dc(0.0))));
        c.connect(k, a, Current(1.0)).unwrap();
        c.connect(a, k, Resistor(1e6)).unwrap();
        c.junction((a, k), junction, ohms).unwrap();
        let read = c.connect(a, k, Resistor(1e6)).unwrap();
        c.step(STEP).unwrap();
        c.reading(read).unwrap().volts
    };
    within("Schottky", drop(schottky, 0.1), 0.45, 1e-4);
    let n = (0.7 - 12.6e-3 * SERIES) / (12.6e-3_f64 / 7.02767e-9).ln_1p();
    let expected = n * (1.0_f64 / 7.02767e-9).ln_1p() + SERIES;
    within("uso geral", drop(common(), SERIES), expected, 1e-4);
}

#[test]
fn c23_zener() {
    let run = |load: f64, curve: bool| {
        let (mut c, plus, ground) = fed(12.0);
        let out = c.node(None);
        c.connect(plus, out, Resistor(680.0)).unwrap();
        let load = c.connect(out, ground, Resistor(load)).unwrap();
        // O Zener tem o cátodo na saída.
        let amps: Box<dyn Fn(&Circuit) -> f64> = if curve {
            let zener = Junction::through(1e-10, 0.7, 9e-3, 0.0).unwrap();
            let d = c.junction((ground, out), zener.breaking_at(5.1, 5.047e-3), 0.0);
            let d = d.unwrap();
            Box::new(move |c| c.entering(d).unwrap()[1])
        } else {
            let d = c.connect(out, ground, ideal(5.1)).unwrap();
            Box::new(move |c| c.reading(d).unwrap().amps)
        };
        c.step(STEP).unwrap();
        (c.reading(load).unwrap().volts, amps(&c))
    };
    for curve in [false, true] {
        let (volts, amps) = run(1e3, curve);
        within("saída", volts, 5.1, 1e-3);
        within("Zener", amps, 5.047e-3, 1e-3);
        within("potência", volts * amps, 25.74e-3, 1e-3);
        let (volts, amps) = run(100.0, curve);
        within("fora da regulação", volts, 1.538, 1e-3);
        near("sem corrente", amps, 0.0, 1e-7);
    }
}

#[test]
fn tvs_dos_dois_sentidos_corta_um_pico() {
    // 200 V por 10 Ohm num supressor de 33 V a 1 mA, e o mesmo ao contrário.
    let clamp = Junction::through(1e-9, 0.8, 0.1, 0.0)
        .unwrap()
        .breaking_at(33.0, 1e-3);
    let forward = |i: f64| clamp.slope * (i / 1e-9).ln_1p();
    let expected = root(0.0, 20.0, |i| {
        i * 10.0 + 33.0 + THERMAL * (i / 1e-3).ln() + forward(i) - 200.0
    });
    for sign in [1.0, -1.0] {
        let (mut c, plus, ground) = fed(200.0 * sign);
        let (out, middle) = (c.node(None), c.node(None));
        let r = c.connect(plus, out, Resistor(10.0)).unwrap();
        c.junction((out, middle), clamp, 0.0).unwrap();
        c.junction((ground, middle), clamp, 0.0).unwrap();
        c.step(STEP).unwrap();
        within(
            "corrente",
            c.reading(r).unwrap().amps,
            sign * expected,
            1e-4,
        );
    }
    // Abaixo da rutura não conduz.
    let (mut c, plus, ground) = fed(24.0);
    let middle = c.node(None);
    c.junction((plus, middle), clamp, 0.0).unwrap();
    let d = c.junction((ground, middle), clamp, 0.0).unwrap();
    c.step(STEP).unwrap();
    near("repouso", c.entering(d).unwrap()[1], 0.0, 1e-7);
}

#[test]
fn c24_led() {
    for (volts, amps) in [(5.0, 9.091e-3), (-5.0, 0.0)] {
        let (mut c, plus, ground) = fed(volts);
        let middle = c.node(None);
        let r = c.connect(plus, middle, Resistor(330.0)).unwrap();
        c.connect(middle, ground, ideal(2.0)).unwrap();
        c.step(STEP).unwrap();
        near("corrente", c.reading(r).unwrap().amps, amps, 1e-6);
    }
}

#[test]
fn c25_meia_onda() {
    let mut c = Circuit::default();
    let (hot, ground) = (
        c.node(Some(sine(10.0 / SQRT_2, 50.0, 0.0))),
        c.node(Some(Dc(0.0))),
    );
    let out = c.node(None);
    c.connect(hot, out, ideal(0.0)).unwrap();
    let load = c.connect(out, ground, Resistor(1e3)).unwrap();
    let [m] = measure(&mut c, 50.0, (1, 2, 1000), |c| [c.reading(load).unwrap()]);
    within("média", m.volts.mean, 10.0 / PI, 0.005);
    within("eficaz", m.volts.rms, 5.0, 0.005);
}

/// Um transístor com o emissor à massa e a base alimentada em corrente. Devolve Ic, Ie e Vce.
fn stage(base: f64, pnp: bool, early: Option<f64>) -> [f64; 3] {
    let sign = if pnp { -1.0 } else { 1.0 };
    let (mut c, plus, ground) = fed(10.0 * sign);
    let (collector, b) = (c.node(None), c.node(None));
    let load = c.connect(plus, collector, Resistor(1e3)).unwrap();
    c.connect(ground, b, Current(base * sign)).unwrap();
    let curve = Curve::Bipolar {
        saturation: 1e-14,
        gain: 100.0,
        reverse_gain: 1.0,
        early,
        pnp,
    };
    let q = c.device(&[collector, b, ground], curve).unwrap();
    c.step(STEP).unwrap();
    let pins = c.entering(q).unwrap();
    near("Kirchhoff", pins.iter().sum(), 0.0, 1e-12);
    let load = c.reading(load).unwrap();
    [pins[0] * sign, -pins[2] * sign, 10.0 - load.volts * sign]
}

#[test]
fn c28_transistor_na_regiao_ativa() {
    for pnp in [false, true] {
        let [ic, ie, vce] = stage(20e-6, pnp, None);
        within("Ic", ic, 2e-3, 1e-3);
        within("Ie", ie, 2.02e-3, 1e-3);
        within("Vce", vce, 8.0, 1e-3);
    }
    // Com 64 V de Early, Ic = β·Ib·(1 + Vcb/64), e Vbe continua a ser o de 2 mA.
    let vbe = THERMAL * (2e-3_f64 / 1e-14).ln();
    let expected = root(1e-3, 9e-3, |i| {
        i - 2e-3 * (1.0 + (10.0 - 1e3 * i - vbe) / 64.0)
    });
    within("Early", stage(20e-6, false, Some(64.0))[0], expected, 1e-3);
}

#[test]
fn c29_transistor_em_comutacao() {
    for pnp in [false, true] {
        let [ic, _, vce] = stage(0.0, pnp, None);
        near("corte", vce, 10.0, 0.01);
        near("fuga", ic, 0.0, 2e-6);
        let [ic, _, vce] = stage(200e-6, pnp, None);
        within("saturação", ic, 9.8e-3, MODEL);
        // Ebers-Moll com βR = 1: Vce = VT·ln((2 + Ic/Ib) / (1 − Ic/(β·Ib))).
        let ratio = ic / 200e-6;
        let expected = THERMAL * ((2.0 + ratio) / (1.0 - ratio / 100.0)).ln();
        within("Vce saturado", vce, expected, MODEL);
        assert!(vce < 0.2, "acima de Vce(sat): {vce} V");
    }
}

#[test]
fn c30_mosfet() {
    for p_channel in [false, true] {
        let sign = if p_channel { -1.0 } else { 1.0 };
        let part = Mosfet {
            threshold: 2.0,
            ohms: 0.1,
            gate: 10.0,
            p_channel,
            body: common(),
        };
        let run = |supply: f64, gate: f64| {
            let (mut c, plus, ground) = fed(supply * sign);
            let (drain, g) = (c.node(None), c.node(Some(Dc(gate * sign))));
            let load = c.connect(plus, drain, Resistor(10.0)).unwrap();
            c.mosfet([drain, g, ground], part).unwrap();
            c.step(STEP).unwrap();
            let load = c.reading(load).unwrap();
            (load.amps * sign, supply - load.volts * sign)
        };
        near("bloqueado", run(12.0, 0.0).0, 0.0, 1e-6);
        let (amps, volts) = run(12.0, 10.0);
        within("ligado", amps, 1.18812, MODEL);
        within("Vds", volts, 118.812e-3, MODEL);
        // Ao contrário e sem porta, conduz o díodo de corpo.
        let n = (0.7 - 12.6e-3 * SERIES) / (12.6e-3_f64 / 7.02767e-9).ln_1p();
        let body = root(0.0, 1.2, |i| 10.0 * i + n * (i / 7.02767e-9).ln_1p() - 12.0);
        within("díodo de corpo", run(-12.0, 0.0).0, -body, 1e-3);
    }
}

#[test]
fn uma_porta_no_ar_nao_conduz() {
    let (mut c, plus, ground) = fed(12.0);
    let (drain, gate) = (c.node(None), c.node(None));
    let load = c.connect(plus, drain, Resistor(10.0)).unwrap();
    let part = Mosfet {
        threshold: 2.0,
        ohms: 0.1,
        gate: 10.0,
        p_channel: false,
        body: common(),
    };
    c.mosfet([drain, gate, ground], part).unwrap();
    c.step(STEP).unwrap();
    near("corrente", c.reading(load).unwrap().amps, 0.0, 1e-6);
}

#[test]
fn jfet_conduz_com_a_porta_a_zero() {
    // FS296: Vth = −3 V, β = 1,304 mA/V² (I = β·(Vgs − Vth)²), λ = 2,25e-3 por V.
    let run = |gate: f64| {
        let (mut c, plus, ground) = fed(15.0);
        let (drain, g) = (c.node(None), c.node(Some(Dc(gate))));
        let load = c.connect(plus, drain, Resistor(100.0)).unwrap();
        let curve = Curve::Fet {
            threshold: -3.0,
            beta: 2.0 * 1.304e-3,
            lambda: 2.25e-3,
            p_channel: false,
        };
        c.device(&[drain, g, ground], curve).unwrap();
        c.step(STEP).unwrap();
        c.reading(load).unwrap().amps
    };
    for gate in [0.0, -1.0] {
        let square = 1.304e-3 * (gate + 3.0_f64).powi(2);
        let expected = root(0.0, 0.1, |i| {
            i - square * (1.0 + 2.25e-3 * (15.0 - 100.0 * i))
        });
        within("dreno", run(gate), expected, 1e-4);
    }
    near("cortado", run(-4.0), 0.0, 1e-7);
}

#[test]
fn igbt_liga_uma_carga_de_potencia() {
    // 1,8 V a 20 A com 15 V na porta; limiar de 5 V.
    let part = Igbt {
        threshold: 5.0,
        volts: 1.8,
        amps: 20.0,
        gate: 15.0,
        diode: Some(common()),
    };
    let run = |supply: f64, ohms: f64, gate: f64| {
        let (mut c, plus, ground) = fed(supply);
        let (collector, g) = (c.node(None), c.node(Some(Dc(gate))));
        let load = c.connect(plus, collector, Resistor(ohms)).unwrap();
        c.igbt([collector, g, ground], part).unwrap();
        c.step(STEP).unwrap();
        let load = c.reading(load).unwrap();
        (load.amps, supply - load.volts)
    };
    // O ponto da folha de características: 301,8 V por 15 Ohm dão 20 A.
    let (amps, volts) = run(301.8, 15.0, 15.0);
    within("corrente nominal", amps, 20.0, 1e-3);
    within("Vce ligado", volts, 1.8, 1e-3);
    // A meia corrente: metade da queda na junção e metade no canal, cada uma pela sua lei.
    let beta = 20.0 / (10.0 * 0.9 - 0.9 * 0.9 / 2.0);
    let channel = |i: f64| 10.0 - (100.0 - 2.0 * i / beta).sqrt();
    let drop = |i: f64| 0.9 + THERMAL * (i / 20.0).ln() + channel(i);
    let expected = root(1.0, 20.0, |i| 30.0 * i + drop(i) - 300.0);
    let (amps, volts) = run(300.0, 30.0, 15.0);
    within("meia corrente", amps, expected, 1e-3);
    within("Vce a meia corrente", volts, drop(expected), MODEL);
    near("sem porta", run(300.0, 15.0, 0.0).0, 0.0, 1e-5);
    // Em inversa conduz o díodo em antiparalelo.
    assert!(run(-12.0, 10.0, 0.0).0 < -1.0);
}

#[test]
fn optoacoplador_separa_os_dois_lados() {
    let led = Junction::through(1e-12, 1.2, 10e-3, 2.0).unwrap();
    let part = Optocoupler {
        led,
        led_ohms: 2.0,
        transfer: 1.0,
        gain: 200.0,
        saturation: 1e-14,
    };
    // A saída está 400 V acima da entrada, e nada muda.
    for lift in [0.0, 400.0] {
        let run = |input: f64, ohms: f64| {
            let (mut c, plus, ground) = fed(input);
            let (top, bottom) = (c.node(Some(Dc(24.0 + lift))), c.node(Some(Dc(lift))));
            let (a, collector) = (c.node(None), c.node(None));
            let feed = c.connect(plus, a, Resistor(380.0)).unwrap();
            let load = c.connect(top, collector, Resistor(ohms)).unwrap();
            c.optocoupler([a, ground, collector, bottom], part).unwrap();
            c.step(STEP).unwrap();
            [feed, load].map(|b| c.reading(b).unwrap())
        };
        // 5 V por 380 Ohm dão 10 mA no LED (1,2 V), e com 100 % saem outros 10 mA.
        let [feed, load] = run(5.0, 1e3);
        within("LED", feed.amps, 10e-3, 1e-3);
        within("coletor", load.amps, 10e-3, 1e-3);
        // Com 10 kOhm satura: quase toda a tensão fica na carga.
        let [_, load] = run(5.0, 10e3);
        near("saturado", load.volts, 24.0, 0.3);
        // Apagado, e com a entrada trocada, não passa nada.
        for input in [0.0, -5.0] {
            near("apagado", run(input, 1e3)[1].amps, 0.0, 1e-5);
        }
    }
}

#[test]
fn c35_roda_livre() {
    // 10 V, 100 Ohm e 100 mH, com o díodo em paralelo com o conjunto.
    let (mut c, plus, ground) = fed(10.0);
    let (top, middle) = (c.node(None), c.node(None));
    let switch = c.connect(plus, top, Resistor(1e-6)).unwrap();
    c.connect(top, middle, Resistor(100.0)).unwrap();
    let coil = c.connect(middle, ground, Inductor(0.1)).unwrap();
    c.charge(coil, 0.1).unwrap();
    c.connect(ground, top, ideal(0.0)).unwrap();
    c.step(1e-6).unwrap();
    within("ligado", c.reading(coil).unwrap().amps, 0.1, 1e-3);
    c.replace(switch, Resistor(1e12)).unwrap();
    c.step(1e-9).unwrap();
    within("ao abrir", c.reading(coil).unwrap().amps, 0.1, 1e-3);
    for _ in 0..100 {
        c.step(1e-5).unwrap();
    }
    within("1 ms", c.reading(coil).unwrap().amps, 36.788e-3, 0.005);
}

#[test]
fn ponte_de_curvas_com_filtro() {
    // A ponte da C27 com díodos de curva: a ondulação desce com o condensador, sempre a 100 Hz.
    let ripple = |farads: f64| {
        let mut c = Circuit::default();
        let (a, b) = (c.node(None), c.node(None));
        let (hot, plus, minus) = (c.node(None), c.node(None), c.node(Some(Dc(0.0))));
        c.connect(hot, b, Voltage(sine(10.0 / SQRT_2, 50.0, 0.0)))
            .unwrap();
        c.connect(hot, a, Resistor(1.0)).unwrap();
        for (from, to) in [(a, plus), (b, plus), (minus, a), (minus, b)] {
            c.junction((from, to), common(), SERIES).unwrap();
        }
        let load = c.connect(plus, minus, Resistor(1e3)).unwrap();
        c.connect(plus, minus, Capacitor(farads)).unwrap();
        let mut run = |steps: usize| -> Vec<f64> {
            (0..steps)
                .map(|_| {
                    c.step(1e-4).unwrap();
                    c.reading(load).unwrap().volts
                })
                .collect()
        };
        run(2000);
        let wave = run(200);
        for (first, second) in wave[..100].iter().zip(&wave[100..]) {
            near("repete a 100 Hz", *second, *first, 2e-3);
        }
        let peak = wave.iter().copied().fold(f64::MIN, f64::max);
        assert!((8.4..9.2).contains(&peak), "pico de {peak} V");
        peak - wave.iter().copied().fold(f64::MAX, f64::min)
    };
    let (small, large) = (ripple(100e-6), ripple(220e-6));
    assert!(large < 0.55 * small, "{small} V e {large} V");
    // I/(2fC) é um limite por cima.
    assert!(small < 9.0 / 1e3 / (100.0 * 100e-6), "{small} V");
}

#[test]
fn uma_curva_impossivel_recusa_se() {
    let (mut c, plus, ground) = fed(1.0);
    assert!(Junction::through(1e-9, 0.1, 1.0, 10.0).is_none());
    let bad = Junction {
        saturation: -1.0,
        slope: THERMAL,
        breakdown: None,
    };
    assert_eq!(
        c.junction((plus, ground), bad, 0.0),
        Err(Error::InvalidValue)
    );
    assert_eq!(
        c.device(&[plus], Curve::Junction(common())),
        Err(Error::MissingPin)
    );
}

/// Muitos circuitos ao acaso: todos assentam, e a corrente que entra em cada nó é a que sai.
#[test]
fn circuitos_ao_acaso_assentam_e_cumprem_kirchhoff() {
    let mut seed = 7_u64;
    let mut pick = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed >> 20) as usize % n
    };
    let mut failed = Vec::new();
    for circuit in 0..2000 {
        let volts = [5.0, 12.0, 24.0, -24.0, 325.0][pick(5)];
        let (mut c, plus, ground) = fed(volts);
        let nodes: Vec<usize> = [plus, ground]
            .into_iter()
            .chain((0..5).map(|_| c.node(None)))
            .collect();
        let mut wires = Vec::new();
        for (i, &node) in nodes.iter().enumerate().skip(2) {
            for to in [nodes[pick(i)], nodes[pick(nodes.len())]] {
                if to != node {
                    let ohms = [10.0, 470.0, 1e4, 1e6][pick(4)];
                    let r = c.connect(node, to, Resistor(ohms)).unwrap();
                    wires.push((node, to, r));
                }
            }
        }
        let mut parts = Vec::new();
        for _ in 0..4 {
            let start = pick(7);
            let pins: Vec<usize> = (0..3).map(|k| nodes[(start + k * 2) % 7]).collect();
            let opposite = pick(2) == 1;
            let (pins, curve) = match pick(3) {
                0 => {
                    let zener = common().breaking_at(5.1, 5e-3);
                    (pins[..2].to_vec(), Curve::Junction(zener))
                }
                1 => (
                    pins,
                    Curve::Bipolar {
                        saturation: 1e-14,
                        gain: 120.0,
                        reverse_gain: 1.0,
                        early: Some(64.0),
                        pnp: opposite,
                    },
                ),
                _ => (
                    pins,
                    Curve::Fet {
                        threshold: 2.0,
                        beta: 1.0,
                        lambda: 0.01,
                        p_channel: opposite,
                    },
                ),
            };
            // Cada borne tem o seu fio, senão uma junção podia ficar presa a uma fonte ideal.
            let inner: Vec<usize> = pins.iter().map(|_| c.node(None)).collect();
            for (&outer, &inner) in pins.iter().zip(&inner) {
                c.connect(outer, inner, Resistor(1.0)).unwrap();
            }
            parts.push((pins.clone(), c.device(&inner, curve).unwrap()));
        }
        if let Err(e) = c.step(STEP) {
            failed.push((circuit, e));
            continue;
        }
        for &node in &nodes[2..] {
            let mut sum = 0.0;
            let mut biggest = 0.0_f64;
            let mut add = |amps: f64| {
                sum += amps;
                biggest = biggest.max(amps.abs());
            };
            for &(a, b, r) in &wires {
                let amps = c.reading(r).unwrap().amps;
                if a == node {
                    add(amps);
                }
                if b == node {
                    add(-amps);
                }
            }
            for (pins, d) in &parts {
                for (&pin, &amps) in pins.iter().zip(c.entering(*d).unwrap()) {
                    if pin == node {
                        add(amps);
                    }
                }
            }
            near("nó", sum, 0.0, 1e-7 + 1e-3 * biggest);
        }
    }
    assert!(failed.is_empty(), "{} sem conta: {failed:?}", failed.len());
}
