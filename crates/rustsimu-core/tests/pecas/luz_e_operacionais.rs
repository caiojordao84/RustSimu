//! O fotodíodo, o fotodíodo com lâmpada e os dois operacionais (FS304 a FS307), com cada ajuste no
//! mínimo, no valor inicial e no máximo.
//!
//! Os valores esperados saem das fórmulas escritas aqui, resolvidas à parte.

use super::contas::{root, VT};
use super::disparo::everywhere;
use super::ensaio::set;
use super::folha_da_rede::{ladder, part, Part};
use super::passivos::{close, pole};
use super::semicondutores::state;
use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::properties::Change;

const SOURCE: i32 = 3022;
const GROUND: i32 = 3024;
const GENERATOR: i32 = 3036;
const PHASE: i32 = 3027;
const NEUTRAL: i32 = 3001;
const RESISTOR: i32 = 1050;
const PHOTODIODE: i32 = 1101;
const LIT: i32 = 1102;
const AMPLIFIER: i32 = 1103;
const SUPPLIED: i32 = 1104;
const TOP: i32 = 54;
const BOTTOM: i32 = 150;

/// Um fotodíodo às escuras deixa passar `dark` ao contrário; com luz, mais `light` (A).
#[derive(Clone, Copy)]
struct Photo {
    dark: f64,
    light: f64,
}

impl Photo {
    /// A corrente do ânodo para o cátodo, com `volts` por `ohms`.
    fn amps(&self, volts: f64, ohms: f64) -> f64 {
        let of = |v: f64| self.dark * (v / VT).exp_m1() - self.light;
        let most = volts.abs() + ohms * (self.dark + self.light) + 1.0;
        let across = root(-most, most.min(4.0), |v| of(v) - (volts - v) / ohms);
        of(across)
    }
}

/// O fotodíodo com G1 por R1. O circuito fecha por fora: 0 V por 1 Ω é um curto-circuito.
fn photo(tipo: i32) -> Bench {
    let mut parts = vec![
        part(SOURCE, "-G1", "", (72, 48), &[TOP]),
        part(RESISTOR, "-R1", "", (132, 66), &[TOP, 102]),
        part(GROUND, "-M1", "", (132, 156), &[BOTTOM]),
    ];
    let mut lines = vec![(TOP, 72, 132)];
    if tipo == PHOTODIODE {
        parts.push(part(tipo, "-V1", "", (132, 114), &[102, BOTTOM]));
    } else {
        parts.push(part(
            tipo,
            "-V1",
            "",
            (132, 114),
            &[96, BOTTOM, 102, BOTTOM],
        ));
        parts.push(part(SOURCE, "-G2", "", (96, 90), &[96]));
        lines.extend([(96, 96, 120), (BOTTOM, 120, 132)]);
    }
    ladder(&parts, &lines)
}

/// Em curto-circuito, em aberto, e ao contrário com 5 V: as três coisas para que serve.
#[track_caller]
fn photo_reads(what: &str, b: &Bench, p: Photo) {
    everywhere(b, |how, b| {
        for (volts, ohms) in [(0.0, 1.0), (0.0, 1e5), (-5.0, 1e3), (5.0, 1e3)] {
            set(b, "-G1", "volts", volts);
            set(b, "-R1", "ohms", ohms);
            b.run(3);
            let amps = p.amps(volts, ohms);
            let what = format!("{what}, {how}: {volts} V por {ohms} Ω");
            let read = pole(b, "-V1").amps.dc;
            near(&what, read, amps, 1e-10 + 0.005 * amps.abs());
        }
    });
}

#[test]
fn fotodiodo() {
    let start = photo(PHOTODIODE);
    let check = |lux: f64, dark: f64, short: f64| {
        let mut b = start.reopened("toml");
        set(&mut b, "-V1", "lux", lux);
        set(&mut b, "-V1", "dark", dark);
        set(&mut b, "-V1", "short_amps", short);
        let photo = Photo {
            dark: dark / 1e6,
            light: short / 1e6 * lux / 100.0,
        };
        photo_reads(&format!("{lux} lx, {dark} µA, {short} µA"), &b, photo);
    };
    for lux in [0.0, 100.0, 100_000.0] {
        check(lux, 1e-3, 2.0);
    }
    for dark in [1e-6, 1000.0] {
        check(100.0, dark, 2.0);
    }
    for short in [0.001, 1000.0] {
        check(100.0, 1e-3, short);
    }
    let mut b = start;
    set(&mut b, "-V1", "lux", 1000.0);
    set(&mut b, "-G1", "volts", -5.0);
    set(&mut b, "-R1", "ohms", 1000.0);
    photo_faults(&b);
}

/// Interrompido não passa nada; em curto-circuito, passam os 5 mA da resistência.
fn photo_faults(b: &Bench) {
    for (fault, amps) in [("open", 0.0), ("shorted", -5e-3)] {
        let mut b = b.reopened("toml");
        b.change("-V1", Change::Fault(fault, true));
        everywhere(&b, |how, b| {
            b.run(3);
            let read = pole(b, "-R1").amps.dc;
            near(
                &format!("{fault}, {how}"),
                read,
                amps,
                1e-8 + 1e-3 * amps.abs(),
            );
        });
    }
}

/// A parte da potência nominal que o filamento tem com `volts`, a aquecer desde o frio.
pub(super) fn heat(volts: f64, rated: f64, cold: f64) -> f64 {
    let part = (volts / rated).powi(2);
    let missing = |heat: f64| heat * (cold + (1.0 - cold) * heat.min(1.0)) - part;
    // Com a resistência a descer com o calor, há duas temperaturas: a que se atinge é a mais baixa.
    let most = if cold > 1.0 {
        cold / (2.0 * (cold - 1.0))
    } else {
        2.0
    };
    root(0.0, most.max(part), missing)
}

#[test]
fn fotodiodo_com_lampada() {
    let start = photo(LIT);
    #[derive(Clone, Copy)]
    struct Lamp {
        volts: f64,
        rated: f64,
        watts: f64,
        cold: f64,
        cover: f64,
        dark: f64,
        short: f64,
    }
    let usual = Lamp {
        volts: 12.0,
        rated: 12.0,
        watts: 2.4,
        cold: 0.1,
        cover: 0.0,
        dark: 1e-3,
        short: 10.0,
    };
    let check = |what: &str, p: Lamp| {
        let mut b = start.reopened("toml");
        for (key, value) in [
            ("rated_volts", p.rated),
            ("rated_watts", p.watts),
            ("cold", p.cold),
            ("cover", p.cover),
            ("dark", p.dark),
            ("short_amps", p.short),
        ] {
            set(&mut b, "-V1", key, value);
        }
        set(&mut b, "-G2", "volts", p.volts);
        let heat = heat(p.volts, p.rated, p.cold);
        let photo = Photo {
            dark: p.dark / 1e6,
            light: p.short / 1e6 * heat * (1.0 - p.cover),
        };
        photo_reads(what, &b, photo);
        b.run(3);
        // A lâmpada gasta a potência que o filamento tem, e vê-se acesa.
        let (sheet, id) = b.id_of("-V1");
        let lamp = b.pages[sheet].doc.sim.electric.branches[&id][1];
        close(what, lamp.watts(), heat * p.watts);
        assert_eq!(state(&b, "-V1").glow[0] > 0, heat > 0.05, "{what}");
    };
    check("inicial", usual);
    // Metade da tensão dá mais de um quarto da luz: o filamento está mais frio.
    check(
        "a 6 V",
        Lamp {
            volts: 6.0,
            ..usual
        },
    );
    check(
        "apagada",
        Lamp {
            volts: 0.0,
            ..usual
        },
    );
    for rated in [0.1, 400.0] {
        check(
            "tensão nominal",
            Lamp {
                rated,
                volts: 0.9 * rated,
                ..usual
            },
        );
    }
    for watts in [0.1, 10_000.0] {
        check("potência nominal", Lamp { watts, ..usual });
    }
    for cold in [0.001, 1.0, 1000.0] {
        check(
            "resistência a frio",
            Lamp {
                cold,
                volts: 9.0,
                ..usual
            },
        );
    }
    for cover in [0.5, 1.0] {
        check("cobertura", Lamp { cover, ..usual });
    }
    for dark in [1e-6, 1000.0] {
        check("corrente de escuro", Lamp { dark, ..usual });
    }
    for short in [0.001, 1000.0] {
        check("corrente de curto", Lamp { short, ..usual });
    }
    let mut b = start;
    set(&mut b, "-G1", "volts", -5.0);
    set(&mut b, "-R1", "ohms", 1000.0);
    set(&mut b, "-G2", "volts", 12.0);
    photo_faults(&b);
    // O fotodíodo avariado não apaga a lâmpada, e a lâmpada fundida deixa-o às escuras.
    for fault in ["open", "shorted", "lamp_blown"] {
        let mut b = b.reopened("toml");
        b.change("-V1", Change::Fault(fault, true));
        everywhere(&b, |how, b| {
            b.run(3);
            let lit = state(b, "-V1").glow[0] > 0;
            assert_eq!(lit, fault != "lamp_blown", "{fault}, {how}");
            if fault == "lamp_blown" {
                let amps = Photo {
                    dark: 1e-9,
                    light: 0.0,
                }
                .amps(-5.0, 1000.0);
                near(how, pole(b, "-R1").amps.dc, amps, 1e-10);
            }
        });
    }
}

/// Em alternada, o filamento aquece com o valor eficaz e não acompanha a onda.
#[test]
fn a_lampada_aquece_em_alternada() {
    let mut b = ladder(
        &[
            part(PHASE, "-L1", "", (102, 48), &[TOP]),
            part(NEUTRAL, "-N1", "", (96, 156), &[BOTTOM]),
            part(LIT, "-V1", "", (132, 114), &[TOP, BOTTOM, 102, 144]),
            part(RESISTOR, "-R1", "", (174, 114), &[102, 144]),
        ],
        &[
            (TOP, 102, 120),
            (BOTTOM, 96, 120),
            (102, 132, 174),
            (144, 132, 174),
        ],
    );
    set(&mut b, "-V1", "rated_volts", 230.0);
    set(&mut b, "-R1", "ohms", 1.0);
    everywhere(&b, |how, b| {
        b.run_ms(4000);
        let read = pole(b, "-V1").amps.dc;
        near(how, read, -10e-6, 0.01 * 10e-6);
        assert!(state(b, "-V1").glow[0] > 0, "{how}");
        // A frio, um décimo da resistência: ao fim de 10 ms ainda não está quente.
        let mut b = b.reopened("toml");
        b.tick_ms = 10;
        b.run_ms(10);
        let read = -pole(&b, "-V1").amps.dc;
        assert!((5e-6..9e-6).contains(&read), "{how}: {read}");
    });
}

/// Um operacional com R1 da entrada (G1) à entrada inversora, R2 na realimentação e R3 na saída. A
/// entrada não inversora está à massa. O dos bornes tem G2 no positivo e G3 no negativo.
fn inverting(tipo: i32) -> Bench {
    inverts(tipo, part(SOURCE, "-G1", "", (72, 90), &[96]))
}

fn inverts(tipo: i32, input: Part) -> Bench {
    let mut parts = vec![
        input,
        part(RESISTOR, "-R1", "", (90, 102), &[96, 120]),
        // A realimentação passa por cima do triângulo.
        part(RESISTOR, "-R2", "", (150, 72), &[66, 90]),
        part(RESISTOR, "-R3", "", (180, 126), &[120, BOTTOM]),
        part(GROUND, "-M1", "", (120, 156), &[BOTTOM]),
    ];
    let mut lines = vec![
        (96, 72, 90),
        (66, 120, 150),
        (90, 150, 180),
        (BOTTOM, 78, 180),
    ];
    if tipo == AMPLIFIER {
        parts.push(part(tipo, "-N1", "", (126, 114), &[117, 123, 120]));
    } else {
        parts.push(part(
            tipo,
            "-N1",
            "",
            (126, 114),
            &[117, 123, 120, 108, 132],
        ));
        parts.push(part(SOURCE, "-G2", "", (132, 102), &[108]));
        parts.push(part(SOURCE, "-G3", "", (144, 138), &[132]));
        lines.push((132, 132, 144));
    }
    // A entrada inversora a R1 e a R2, a não inversora à massa, a saída a R2 e a R3.
    lines.extend([
        (120, 90, 120),
        (117, 120, 126),
        (123, 120, 126),
        (120, 141, 180),
    ]);
    let mut b = ladder(&parts, &lines);
    let doc = b.doc(0);
    for [x1, y1, x2, y2] in [
        [120, 66, 120, 117],
        [120, 117, 120, 120],
        [120, 123, 120, 150],
        [180, 90, 180, 120],
    ] {
        let id = doc.next_id();
        let wire = rustsimu_core::model::SchematicItem::new_wire(id, 4000, x1, y1, x2, y2);
        doc.items.push(wire);
    }
    b
}

/// Os ajustes de um operacional, em unidades SI.
#[derive(Clone, Copy)]
struct Amplifier {
    linear: bool,
    gain: f64,
    input: f64,
    output: f64,
    most: f64,
    least: f64,
    upper: f64,
    lower: f64,
    offset: f64,
}

const START: Amplifier = Amplifier {
    linear: false,
    gain: 200_000.0,
    input: 6.3e6,
    output: 10.0,
    most: 15.0,
    least: -15.0,
    upper: 92.0,
    lower: 83.0,
    offset: 0.0,
};

impl Amplifier {
    /// A tensão na saída do circuito inversor, com `volts` à entrada e as três resistências.
    fn out(&self, volts: f64, [r1, r2, r3]: [f64; 3], pins: bool) -> f64 {
        // Com a saída de dentro em `e`, a tensão de fora e a da entrada inversora.
        let inner = |e: f64| {
            let (a, b, c) = (1.0 / r1, 1.0 / r2, 1.0 / self.input);
            let out_only = 1.0 / self.output + 1.0 / r3 + b;
            // a(vi − v) + b(vo − v) = c·v  e  (e − vo)/Ro = vo/R3 + b(vo − v)
            let v = (a * volts + b * e / self.output / out_only) / (a + b + c - b * b / out_only);
            ((e / self.output + b * v) / out_only, v)
        };
        let (middle, half) = (
            (self.most + self.least) / 2.0,
            (self.most - self.least) / 2.0,
        );
        // A dos bornes conta a saída a partir do meio da alimentação.
        let zero = if pins { middle } else { 0.0 };
        let wanted = |e: f64| zero + self.gain * (self.offset - inner(e).1) - e;
        let e = root(-1e9, 1e9, |e| -wanted(e));
        let e = match self.linear {
            true => e,
            false => e.clamp(
                middle - self.lower / 100.0 * half,
                middle + self.upper / 100.0 * half,
            ),
        };
        inner(e).0
    }

    fn write(&self, b: &mut Bench) {
        let model = if self.linear { "linear" } else { "real" };
        b.change("-N1", Change::Param("model", model.into()));
        for (key, value) in [
            ("gain", self.gain),
            ("input_ohms", self.input / 1e6),
            ("output_ohms", self.output),
            ("upper", self.upper),
            ("lower", self.lower),
            ("offset", self.offset),
        ] {
            set(b, "-N1", key, value);
        }
    }
}

fn amplifier(tipo: i32) {
    let pins = tipo == SUPPLIED;
    let start = inverting(tipo);
    const OHMS: [f64; 3] = [10e3, 100e3, 1e3];
    let check = |what: &str, p: Amplifier| {
        let mut b = start.reopened("toml");
        p.write(&mut b);
        for (tag, ohms) in ["-R1", "-R2", "-R3"].into_iter().zip(OHMS) {
            set(&mut b, tag, "ohms", ohms);
        }
        if pins {
            set(&mut b, "-G2", "volts", p.most);
            set(&mut b, "-G3", "volts", p.least);
        } else {
            set(&mut b, "-N1", "most", p.most);
            set(&mut b, "-N1", "least", p.least);
        }
        everywhere(&b, |how, b| {
            // Linear, no limite de baixo, outra vez linear, no de cima, e a zero.
            for volts in [0.2, 5.0, 0.2, -5.0, 0.0] {
                set(b, "-G1", "volts", volts);
                b.run(3);
                let what = format!("{what}, {how}: {volts} V");
                let out = p.out(volts, OHMS, pins);
                near(
                    &what,
                    pole(b, "-R3").volts.dc,
                    out,
                    1e-4 + 0.005 * out.abs(),
                );
                // A peça mostra a tensão da saída em relação à massa, e a corrente que dá.
                let read = pole(b, "-N1");
                near(&what, read.volts.dc, out, 1e-4 + 0.005 * out.abs());
                let amps = pole(b, "-R3").amps.dc - pole(b, "-R2").amps.dc;
                near(&what, -read.amps.dc, amps, 1e-7 + 0.005 * amps.abs());
            }
        });
    };
    check("inicial", START);
    check(
        "linear",
        Amplifier {
            linear: true,
            ..START
        },
    );
    for gain in [1.0, 1e7] {
        check("ganho", Amplifier { gain, ..START });
    }
    for input in [1e3, 1e9] {
        check("entrada", Amplifier { input, ..START });
    }
    for output in [1.0, 1000.0] {
        check("saída", Amplifier { output, ..START });
    }
    for (most, least) in [
        (400.0, -400.0),
        (15.0, 0.0),
        (0.0, -15.0),
        (400.0, 390.0),
        (-390.0, -400.0),
    ] {
        check(
            "alimentação",
            Amplifier {
                most,
                least,
                ..START
            },
        );
    }
    for upper in [1.0, 100.0] {
        check("limite de cima", Amplifier { upper, ..START });
    }
    for lower in [1.0, 100.0] {
        check("limite de baixo", Amplifier { lower, ..START });
    }
    for offset in [-10.0, 0.1, 10.0] {
        check("desvio", Amplifier { offset, ..START });
    }
    slews(tipo);
    let mut b = start.reopened("toml");
    set(&mut b, "-G1", "volts", 0.2);
    set(&mut b, "-R3", "ohms", 1e6);
    if pins {
        set(&mut b, "-G2", "volts", 15.0);
        set(&mut b, "-G3", "volts", -15.0);
    }
    for fault in ["open", "stuck"] {
        let mut b = b.reopened("toml");
        b.change("-N1", Change::Fault(fault, true));
        everywhere(&b, |how, b| {
            b.run(3);
            // Interrompida, só lá chega a entrada, pelas resistências. Presa, dá 13,8 V.
            let [r1, r2, r3] = ["-R1", "-R2", "-R3"].map(|tag| {
                let read = pole(b, tag);
                (read.volts.dc / read.amps.dc).abs()
            });
            let out = match fault {
                "open" => 0.2 * r3 / (r1 + r2 + r3),
                // Pela resistência da saída e pelas outras duas, até aos 0,2 V da entrada.
                _ => 0.2 + 13.6 * (r1 + r2) / (r1 + r2 + 10.0),
            };
            let what = format!("{fault}, {how}");
            near(&what, pole(b, "-R3").volts.dc, out, 1e-6 + 0.005 * out);
        });
    }
}

/// A saída não muda mais depressa do que a taxa: um seno que peça mais sai em triângulo, e chega só
/// até onde a taxa o leva num quarto de período.
fn slews(tipo: i32) {
    let start = inverts(tipo, part(GENERATOR, "-G1", "", (72, 90), &[96, BOTTOM]));
    for (rate, hz, limited) in [
        (0.01, 1000.0, true),
        (0.5, 20_000.0, true),
        (1e5, 1000.0, false),
    ] {
        let mut b = start.reopened("toml");
        set(&mut b, "-N1", "slew", rate);
        set(&mut b, "-G1", "hz", hz);
        set(&mut b, "-G1", "amplitude", 1.2);
        set(&mut b, "-R1", "ohms", 1e3);
        set(&mut b, "-R2", "ohms", 1e4);
        // Sem carga, a resistência da saída não conta.
        set(&mut b, "-R3", "ohms", 1e6);
        if tipo == SUPPLIED {
            set(&mut b, "-G2", "volts", 15.0);
            set(&mut b, "-G3", "volts", -15.0);
        }
        let rms = match limited {
            true => rate * 1e6 / (4.0 * hz) / 3.0_f64.sqrt(),
            false => 12.0 / 2.0_f64.sqrt(),
        };
        everywhere(&b, |how, b| {
            b.run(3);
            let what = format!("{rate} V/µs a {hz} Hz, {how}");
            near(&what, pole(b, "-R3").shown_volts(), rms, 0.01 * rms);
        });
    }
}

#[test]
fn operacional() {
    amplifier(AMPLIFIER);
}

#[test]
fn operacional_com_alimentacao() {
    amplifier(SUPPLIED);
    // Sem alimentação não dá nada.
    let mut b = inverting(SUPPLIED);
    set(&mut b, "-G1", "volts", 1.0);
    set(&mut b, "-G2", "volts", 0.0);
    set(&mut b, "-G3", "volts", 0.0);
    set(&mut b, "-R3", "ohms", 1.0);
    everywhere(&b, |how, b| {
        b.run(3);
        near(how, pole(b, "-N1").amps.dc, 0.0, 1e-9);
    });
}
