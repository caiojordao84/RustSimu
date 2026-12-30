//! A prova do que guarda, leva e trata o óleo (FS137 a FS151): reservatório, mangueira,
//! acumuladores, filtro, permutadores, multiplicador, distribuidores e tubos.
//!
//! As contas são as de `circuito_oleo.rs`, e a do gás de um acumulador: `p·Vⁿ` não muda.

use crate::circuito_oleo::{
    attach, balance, end_of, opening, pumped, read, reads, rig, root, settles, through, value,
    with, Bar, Drawn, End, Out, Setting,
};
use crate::comum::bancada::{near, Bench};
use crate::ensaio::{fluid, lay, pipe, set, FORMATS, PART};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::TUBO;
use rustsimu_core::symbols::params::actuators::LEAKAGE;
use rustsimu_core::symbols::params::air::VOLUME;
use rustsimu_core::symbols::params::flow::CRACKING_PRESSURE;
use rustsimu_core::symbols::params::oil_supply as p;
use rustsimu_core::symbols::params::supply::{CLOGGED, PRECHARGE};
use std::f64::consts::TAU;
use End::{Hose, Pump, Shut, Tank};

/// FS137. Recebe e dá todo o óleo que for preciso, sempre sem pressão.
#[test]
fn reservatorio() {
    for lpm in [0.0, 3.0, 500.0] {
        let mut b = rig("HTANQ", &[("T", Pump(lpm, 60.0))]);
        b.run_ms(1000);
        near("recebe", b.lpm_at(&end_of("T"), "P"), -lpm, lpm * 0.01);
        reads("sem pressão", &b, &[(Bar("T"), 0.0)]);
    }
    let mut b = rig("HTANQ", &[]);
    fluid(&mut b, "HBOMB", "0P1", (420, 201));
    fluid(&mut b, "HMANG", "0Z1", (480, 60));
    fluid(&mut b, "HTANQ", "0Z2", (510, 90));
    pipe(&mut b, ("0P1", "S"), (PART, "T"), 270);
    pipe(&mut b, ("0P1", "P"), ("0Z1", "1"), 150);
    pipe(&mut b, ("0Z1", "2"), ("0Z2", "T"), 60);
    for format in FORMATS {
        let mut b = b.reopened(format);
        b.run_ms(1000);
        near("dá", b.lpm_at("0P1", "S"), 2.112, 0.02);
        reads("sem pressão", &b, &[(Bar("T"), 0.0)]);
    }
}

/// A pressão que uma peça em linha faz com 4 l/min, dados por uma bomba que não passa de 100 bar.
fn in_line(class: &str, resistance: f64, change: impl Fn(&mut Bench)) {
    let lpm = |bar: f64| pumped(4.0, bar, 100.0);
    let bar = root([0.0, 100.0], |bar| lpm(bar) - through(bar, 0.0, resistance));
    for (from, to) in [("1", "2"), ("2", "1")] {
        let mut b = rig(class, &[(from, Pump(4.0, 100.0)), (to, Tank)]);
        change(&mut b);
        let what = format!("{class} de {from} para {to}, {resistance}");
        settles(
            &what,
            &b,
            1500,
            &[(Bar(from), bar), (Out(to), lpm(bar)), (Bar(to), 0.0)],
        );
    }
}

fn resistances(class: &str, start: f64) {
    in_line(class, start, |_| ());
    for resistance in [1e-6, 1.0, 1000.0] {
        in_line(class, resistance, |b| {
            set(b, PART, p::RESISTANCE, resistance)
        });
    }
}

/// FS138. Perde pressão como um tubo comprido, e desengatada fecha as duas pontas.
#[test]
fn mangueira() {
    resistances("HMANG", 0.1);
    let mut b = rig("HMANG", &[("1", Pump(4.0, 100.0)), ("2", Tank)]);
    b.run_ms(1000);
    for _ in 0..2 {
        b.switch(PART, true);
        b.run_ms(1000);
        reads(
            "solta",
            &b,
            &[(Bar("1"), 100.0), (Out("2"), 0.0), (Drawn, 1.0)],
        );
        b.switch(PART, false);
        b.run_ms(1000);
        reads(
            "engatada",
            &b,
            &[(Bar("1"), 1.6), (Out("2"), 4.0), (Drawn, 0.0)],
        );
    }
}

/// O óleo num acumulador (cm³) com esta pressão (bar): o resto é o gás, que se encolheu.
fn gas(changes: &[Setting], exponent: f64, bar: f64) -> f64 {
    let litres = value(changes, VOLUME, 0.32);
    let empty = value(changes, PRECHARGE, 1.0) * 10.0 + 1.0;
    let n = value(changes, p::POLYTROPIC, exponent);
    litres * 1000.0 * (1.0 - (empty / (bar + 1.0)).min(1.0).powf(1.0 / n))
}

/// O óleo guardado ao fim de uns segundos: na entrada perde-se 0,011 bar por l²/min².
fn filled(changes: &[Setting], lpm: f64, seconds: f64) -> f64 {
    let empty = value(changes, PRECHARGE, 1.0) * 10.0 + 1.0;
    let n = value(changes, p::POLYTROPIC, 1.4);
    let cm3 = value(changes, VOLUME, 0.32) * 1000.0;
    let mut oil = 0.0;
    for _ in 0..100_000 {
        let bar = empty * (1.0 - oil / cm3).max(1e-9).powf(-n) - 1.0;
        let enters = through(60.0, bar, 0.011).clamp(0.0, lpm);
        oil += enters * 1000.0 / 60.0 * seconds / 100_000.0;
    }
    oil
}

fn accumulator(class: &str) {
    let cases: &[(&[Setting], f64)] = &[
        (&[], 2.0),
        (&[(VOLUME, 0.01)], 2.0),
        (&[(VOLUME, 100.0)], 500.0),
        (&[(PRECHARGE, 0.0)], 2.0),
        (&[(PRECHARGE, 40.0)], 2.0),
        (&[(p::POLYTROPIC, 0.5)], 2.0),
        (&[(p::POLYTROPIC, 3.0)], 2.0),
    ];
    for &(changes, lpm) in cases {
        let mut b = rig(class, &[("1", Pump(lpm, 60.0))]);
        with(&mut b, changes);
        for (format, tick) in FORMATS.into_iter().zip([100, 50, 10]) {
            let mut b = b.reopened(format);
            b.tick_ms = tick;
            b.run_ms(16_000);
            let what = format!("{class} {changes:?} ({format})");
            let expected = filled(changes, lpm, 16.0);
            near(&what, read(&b, Bar("1")), 60.0, 0.7);
            near(&what, b.oil_in(PART), expected, expected * 0.01 + 0.02);
        }
    }
    // A encher: o óleo que a bomba deu está todo lá, e a pressão é a do gás que sobra.
    let mut b = rig(class, &[("1", Pump(2.0, 200.0))]);
    b.tick_ms = 10;
    b.run_ms(3000);
    let oil = b.oil_in(PART);
    near("a encher", oil, 100.0, 1.0);
    let bar = root([-1000.0, 0.0], |x| gas(&[], 1.4, -x) - oil);
    near("a pressão do gás", read(&b, Bar("1")), -bar, 0.5);
    // Parada a bomba, segura a pressão; com uma saída, devolve o óleo.
    let mut b = rig(class, &[("1", Pump(2.0, 60.0))]);
    attach(&mut b, "1", "8Z1", Hose(10.0), 5);
    b.switch("8Z1", true);
    b.run_ms(12_000);
    set(&mut b, &end_of("1"), p::PUMP_FLOW, 0.0);
    let full = b.oil_in(PART);
    b.run_ms(5000);
    near("segura", b.oil_in(PART), full, full * 0.01);
    b.switch("8Z1", false);
    b.run_ms(60_000);
    near("devolve", b.oil_in(PART), 0.0, 0.5);
}

/// FS139.
#[test]
fn acumulador_geral() {
    accumulator("HACUG");
}

/// FS140.
#[test]
fn acumulador_de_gas() {
    accumulator("HACUM");
}

/// FS141. A alavanca liga o acumulador ao circuito, fecha-o ou esvazia-o, e a limitadora protege-o
/// sempre.
#[test]
fn acumulador_com_bloco() {
    let cases: &[(&[Setting], f64)] = &[
        (&[], 2.0),
        (&[(VOLUME, 0.01)], 2.0),
        (&[(VOLUME, 100.0), (PRECHARGE, 7.5)], 20.0),
        (&[(PRECHARGE, 0.0)], 2.0),
        (&[(PRECHARGE, 40.0)], 2.0),
        (&[(CRACKING_PRESSURE, 0.0)], 2.0),
        (&[(CRACKING_PRESSURE, 35.0)], 2.0),
    ];
    for &(changes, lpm) in cases {
        let mut b = rig("HACBL", &[("P", Pump(lpm, 390.0)), ("T", Tank)]);
        with(&mut b, changes);
        for format in FORMATS {
            let mut b = b.reopened(format);
            let what = format!("bloco {changes:?} ({format})");
            b.run_ms(1000);
            reads(&what, &b, &[(Bar("P"), 390.0), (Drawn, 0.0)]);
            near("fechado", b.oil_in(PART), 0.0, 0.0);
            b.switch(PART, true);
            b.run_ms(if lpm > 10.0 { 60_000 } else { 20_000 });
            // Pela limitadora passa o que a bomba dá: abre só o bastante.
            let opens = value(changes, CRACKING_PRESSURE, 8.0) * 10.0;
            let inside = root([-1.0, 400.0], |bar| {
                lpm - opening(bar - opens, 1.0) * through(bar, 0.0, 0.001)
            });
            let oil = gas(changes, 1.4, inside);
            // Na passagem da alavanca perde-se um centésimo de bar por l²/min².
            let expected = [(Bar("P"), inside + 0.01 * lpm * lpm), (Drawn, 1.0)];
            reads(&what, &b, &expected);
            near(&what, b.oil_in(PART), oil, oil * 0.02 + 0.05);
            // Outro toque: o circuito fica fechado e o acumulador esvazia-se.
            b.switch(PART, false);
            b.run_ms(20_000);
            reads(&what, &b, &[(Bar("P"), 390.0), (Drawn, 2.0)]);
            near("vazio", b.oil_in(PART), 0.0, 0.05);
            b.switch(PART, true);
            b.run_ms(500);
            reads(&what, &b, &[(Drawn, 0.0)]);
        }
    }
}

/// FS142. Perde pouco; entupido, perde o que a avaria diz.
#[test]
fn filtro() {
    resistances("HFILT", 0.001);
    let clog = |b: &mut Bench| b.change(PART, Change::Fault(CLOGGED, true));
    in_line("HFILT", 1.0, clog);
    for resistance in [1e-6, 1000.0] {
        in_line("HFILT", resistance, |b| {
            clog(b);
            set(b, PART, p::CLOGGED_RESISTANCE, resistance);
        });
    }
    let mut b = rig("HFILT", &[("1", Pump(4.0, 100.0)), ("2", Tank)]);
    b.run_ms(500);
    near("limpo", b.stroke(PART) as f64, 0.0, 0.0);
    clog(&mut b);
    b.run_ms(500);
    near("entupido", b.stroke(PART) as f64, 1.0, 0.0);
}

/// O óleo passa por outro permutador antes, a esta temperatura.
fn exchanger(class: &str, before: Option<(&str, f64)>) -> Bench {
    let mut b = rig(class, &[("2", Hose(0.1))]);
    match before {
        None => attach(&mut b, "1", "9Z1", Pump(2.0, 100.0), 3),
        Some((other, celsius)) => {
            fluid(&mut b, other, "8Z1", (450, 60));
            set(&mut b, "8Z1", p::OUTLET_TEMPERATURE, celsius);
            fluid(&mut b, "HUNIS", "9Z1", (420, 90));
            pipe(&mut b, ("8Z1", "2"), (PART, "1"), 222);
            pipe(&mut b, ("9Z1", "P"), ("8Z1", "1"), 60);
        }
    }
    b
}

fn leaves_at(what: &str, b: &Bench, celsius: f64) {
    for (format, tick) in FORMATS.into_iter().zip([100, 50, 10]) {
        let mut b = b.reopened(format);
        b.tick_ms = tick;
        b.run_ms(20_000);
        near(
            &format!("{what} ({format})"),
            b.oil_celsius(PART, "2"),
            celsius,
            0.6,
        );
    }
}

/// FS143. Só arrefece: o óleo mais frio do que o ajuste passa como veio.
#[test]
fn resfriador() {
    resistances("HARRE", 0.001);
    leaves_at(
        "ajuste da ficha",
        &exchanger("HARRE", Some(("HAQUE", 80.0))),
        35.0,
    );
    for celsius in [5.0, 60.0, 90.0] {
        let mut b = exchanger("HARRE", Some(("HAQUE", 80.0)));
        set(&mut b, PART, p::OUTLET_TEMPERATURE, celsius);
        leaves_at(&format!("resfriador a {celsius} °C"), &b, celsius.min(80.0));
    }
}

/// FS144. Só aquece, e a pressão que se perde também aquece o óleo.
#[test]
fn aquecedor() {
    resistances("HAQUE", 0.001);
    leaves_at("ajuste da ficha", &exchanger("HAQUE", None), 45.0);
    for celsius in [5.0, 60.0, 90.0] {
        let mut b = exchanger("HAQUE", None);
        set(&mut b, PART, p::OUTLET_TEMPERATURE, celsius);
        leaves_at(&format!("aquecedor a {celsius} °C"), &b, celsius.max(25.0));
    }
    // 80 bar perdidos a 2 l/min: a energia de cada litro, a dividir por 870 kg/m³ e 2 kJ/(kg·°C).
    let mut b = exchanger("HMANG", Some(("HAQUE", 45.0)));
    set(&mut b, PART, p::RESISTANCE, 20.0);
    set(&mut b, "9Z1", p::MAX_PRESSURE, 10.0);
    let warmer = 80.0 * 100_000.0 / (870.0 * 2000.0);
    leaves_at("a perda de pressão", &b, 45.0 + warmer);
}

/// A pressão à entrada e à saída de um multiplicador, e o óleo que sai, com 4 l/min até 50 bar.
fn intensified(changes: &[Setting], load: Option<f64>) -> [f64; 3] {
    let v = |key, sheet| value(changes, key, sheet);
    let (ratio, leak) = (v(p::RATIO, 4.0), v(LEAKAGE, 0.0005));
    let start = v(p::START_PRESSURE, 2.0) * 10.0;
    let enters = |flow: f64| root([-1.0, 50.0], |bar| pumped(4.0, bar, 50.0) - flow);
    let leaves = |flow: f64| {
        root([-1.0, 5000.0], |bar| {
            flow - leak * bar - load.map_or(0.0, |r| through(bar, 0.0, r))
        })
    };
    // Pela retenção, só com a pressão da entrada.
    let straight = root([0.0, 4.0], |flow| {
        enters(flow) - 0.2 - 0.001 * flow * flow - leaves(flow)
    });
    let bar = leaves(straight);
    let inlet = bar + 0.2 + 0.001 * straight * straight;
    if inlet < start {
        return [inlet, bar, straight - leak * bar];
    }
    let flow = root([0.0, 4.0 / ratio], |flow| {
        let inlet = enters(ratio * flow);
        let open = opening(inlet - start, 1.0).max(1e-9);
        let fed = inlet - 0.001 * (ratio * flow / open).powi(2);
        // O atrito do veio, em bar no andar da saída, que tem 1 cm³ por volta.
        let speed = flow * 1000.0 / 60.0 * TAU;
        let friction = 1e-4 * speed / (0.1 / TAU);
        ratio * fed - friction - 0.2 - 0.001 * flow * flow - leaves(flow)
    });
    // Sem saída nenhuma, para onde os dois lados se seguram.
    let bar = leaves(flow).min(ratio * 50.0 - 0.2);
    // Se a bomba já não dá mais, a entrada fica com a pressão que a saída lhe pede.
    let speed = flow * 1000.0 / 60.0 * TAU;
    let fed = (bar + 0.2 + 0.001 * flow * flow + 1e-4 * speed / (0.1 / TAU)) / ratio;
    let inlet = root([start, 50.0], |x| {
        let open = opening(x - start, 1.0).max(1e-9);
        fed + 0.001 * (ratio * flow / open).powi(2) - x
    });
    [inlet, bar, flow - leak * bar]
}

/// FS145. Troca caudal por pressão; abaixo da pressão de início, passa direto.
#[test]
fn multiplicador() {
    let cases: &[(&[Setting], Option<f64>)] = &[
        (&[], None),
        (&[], Some(500.0)),
        // Sem carga que chegue, a entrada não tem pressão para o pôr a trabalhar.
        (&[], Some(0.1)),
        (&[(p::RATIO, 1.1)], None),
        (&[(p::RATIO, 20.0)], None),
        (&[(p::START_PRESSURE, 0.1)], Some(500.0)),
        (&[(p::START_PRESSURE, 10.0)], None),
        (&[(LEAKAGE, 0.0)], None),
        (&[(LEAKAGE, 1.0)], None),
    ];
    for &(changes, load) in cases {
        let mut b = rig(
            "HMULT",
            &[
                ("IN", Pump(4.0, 50.0)),
                ("H", load.map_or(Shut, Hose)),
                ("R", Tank),
            ],
        );
        with(&mut b, changes);
        let [inlet, bar, flow] = intensified(changes, load);
        let what = format!("multiplicador {changes:?}, carga {load:?}");
        settles(
            &what,
            &b,
            6000,
            &[(Bar("IN"), inlet), (Bar("H"), bar), (Out("H"), flow)],
        );
    }
    // Com pressão no retorno, a saída volta para a entrada.
    for (back, expected) in [(Tank, 49.8), (Pump(0.5, 30.0), 0.0)] {
        let ends = [("H", Pump(0.5, 50.0)), ("IN", Tank), ("R", back)];
        let mut b = rig("HMULT", &ends);
        b.run_ms(3000);
        near("pressão no retorno", read(&b, Bar("H")), expected, 0.5);
    }
}

/// Entra por uma via e reparte-se pelas outras: cada via perde metade da resistência.
fn distributor(class: &str, ways: &[&'static str]) {
    for resistance in [0.04, 1e-6, 1000.0] {
        for &from in [ways[0], ways[1]].iter() {
            let outs: Vec<&'static str> = ways.iter().copied().filter(|w| *w != from).collect();
            let load = |k: usize| [0.1, 0.4, 1.0, 5.0][k];
            let mut ends = vec![(from, Pump(6.0, 100.0))];
            ends.extend(outs.iter().enumerate().map(|(k, w)| (*w, Hose(load(k)))));
            let mut b = rig(class, &ends);
            set(&mut b, PART, p::RESISTANCE, resistance);
            let half = resistance / 2.0;
            // Do meio até ao reservatório é uma resistência só.
            let out = |hub: f64, k: usize| through(hub, 0.0, half + load(k));
            let leaves = |hub: f64| (0..outs.len()).map(|k| out(hub, k)).sum::<f64>();
            let inlet = |lpm: f64| root([0.0, 100.0], |bar| pumped(6.0, bar, 100.0) - lpm);
            let hub = root([0.0, 100.0], |hub| {
                let lpm = leaves(hub);
                if lpm < 5.999_999 {
                    inlet(lpm) - half * lpm * lpm - hub
                } else {
                    6.0 - lpm
                }
            });
            let mut expected = vec![(Bar(from), hub + half * leaves(hub).powi(2))];
            for (k, port) in outs.iter().enumerate() {
                expected.push((Out(port), out(hub, k)));
            }
            if class == "HDISM" {
                expected.push((Drawn, (hub * 100.0).round()));
            }
            let what = format!("{class} por {from}, {resistance}");
            for (format, tick) in FORMATS.into_iter().zip([100, 50, 10]) {
                let mut b = b.reopened(format);
                b.tick_ms = tick;
                b.run_ms(2000);
                for &(which, value) in &expected {
                    let margin = match which {
                        Drawn => value * 0.01 + 1.0,
                        _ => value * 0.01 + 0.1,
                    };
                    near(
                        &format!("{what} ({format}) {which:?}"),
                        read(&b, which),
                        value,
                        margin,
                    );
                }
            }
        }
    }
}

/// FS146.
#[test]
fn distribuidor_em_t() {
    distributor("HDIS3", &["1", "2", "3"]);
}

/// FS147.
#[test]
fn distribuidor_de_quatro_saidas() {
    distributor("HDIS4", &["1", "2", "3", "4", "5"]);
}

/// FS148. O manómetro mostra a pressão do meio.
#[test]
fn distribuidor_com_manometro() {
    distributor("HDISM", &["1", "2", "3", "4", "5"]);
}

/// FS149, FS150 e FS151. Uma via liga-se onde um tubo lhe toca, uma derivação nasce a meio de um
/// tubo, e dois tubos que só se cruzam não se ligam.
#[test]
fn conexao_tubo_e_derivacao_de_oleo() {
    use rustsimu_core::export::{export_to_dxf, export_to_svg, ExportOptions};
    let mut b = Bench::new(1);
    fluid(&mut b, "HUNIS", "0P1", (60, 240));
    for (tag, at) in [("0Z3", (180, 120)), ("0Z4", (120, 60)), ("0Z5", (150, 60))] {
        fluid(&mut b, "HACUG", tag, at);
    }
    for [x1, y1, x2, y2] in [
        [60, 240, 60, 150],
        [60, 150, 180, 150],
        [180, 150, 180, 120],
        [120, 150, 120, 60],
        [150, 180, 150, 60],
    ] {
        lay(&mut b, &[(x1, y1), (x2, y2)]);
    }
    for format in FORMATS {
        let mut b = b.reopened(format);
        let tubes = b.doc(0).items.iter().filter(|i| i.is_wire());
        assert_eq!(tubes.filter(|i| i.tipo == TUBO).count(), 5, "{format}");
        b.run_ms(20_000);
        for (tag, bar) in [("0Z3", 60.0), ("0Z4", 60.0), ("0Z5", 0.0)] {
            near(&format!("{tag} {format}"), b.oil_bar(tag, "1"), bar, 0.7);
        }
        near("na via", b.kpa_at("0P1", "P"), 6000.0, 70.0);
        // Cheios, nada passa.
        near("cheios", b.lpm_at("0P1", "P"), 0.0, 0.05);
    }
    let whole = b.doc(0).clone();
    let mut bare = whole.clone();
    bare.items.retain(|i| !i.is_wire());
    let options = ExportOptions::default();
    let svg = [&whole, &bare].map(|d| export_to_svg(d, None, options).len());
    let dxf = [&whole, &bare].map(|d| export_to_dxf(d, None, options).len());
    assert!(svg[0] > svg[1] && dxf[0] > dxf[1], "os tubos exportam-se");
}

/// Um tubo comprido não perde pressão: a que há numa ponta é a da outra.
#[test]
fn um_tubo_de_oleo_nao_perde_pressao() {
    let mut b = rig("HMANG", &[("1", Pump(4.0, 100.0)), ("2", Hose(1.0))]);
    b.run_ms(1000);
    let [through_it] = balance(|&[bar], _| 4.0 - through(bar, 0.0, 1.1));
    near("à entrada", read(&b, Bar("1")), through_it, 0.2);
    near(
        "na outra ponta",
        b.oil_bar(&end_of("2"), "1"),
        read(&b, Bar("2")),
        1e-6,
    );
}
