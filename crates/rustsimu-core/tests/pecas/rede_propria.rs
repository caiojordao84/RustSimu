//! As peças da rede sem ficha de terceiros: alimentações com vários condutores (RS3003, RS3005,
//! RS3007 e RS3011), ponte retificadora (RS3013), transformador trifásico (RS3017) e fonte
//! trifásica (RS3018).
//!
//! Os valores esperados saem da soma das fases, da equação do díodo resolvida ponto a ponto e das
//! equações de dois enrolamentos acoplados.

use super::contas::{root, Diode};
use super::ensaio::set;
use super::folha_da_rede::{ladder, part};
use super::passivos::{close, everywhere, pole, text};
use crate::comum::bancada::{example, near, Bench};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::Potential;
use std::f64::consts::{SQRT_2, TAU};

const RESISTOR: i32 = 1050;
const BRIDGE: i32 = 3013;
const THREE: i32 = 3017;
const SUPPLY: i32 = 3018;

/// Monta as peças e liga cada borne à linha com o número dado. Cada linha passa por cima e por
/// baixo das peças; a primeira peça é a alimentação, por cima de todas.
pub(super) fn grid(parts: &[(i32, &'static str, &'static str, &[usize])], lines: usize) -> Bench {
    let high = |k: usize| 57 + 3 * k as i32;
    let low = |k: usize| 129 + 3 * k as i32;
    let riser = |k: usize| 72 + 36 * parts.len() as i32 + 3 * k as i32;
    let mut all = Vec::new();
    for (i, &(tipo, tag, value, nets)) in parts.iter().enumerate() {
        let tops = match tipo {
            _ if i == 0 => nets.len(),
            SUPPLY => 4,
            _ => nets.len() / 2,
        };
        let ends: Vec<i32> = (nets.iter().enumerate())
            .map(|(pin, &net)| if pin < tops { high(net) } else { low(net) })
            .collect();
        let at = (72 + 36 * i as i32, if i == 0 { 42 } else { 99 });
        all.push(part(tipo, tag, value, at, ends.leak()));
    }
    let mut wires = Vec::new();
    for k in 0..lines {
        wires.extend([(high(k), 66, riser(k)), (low(k), 66, riser(k))]);
    }
    let mut b = ladder(&all, &wires);
    let doc = b.doc(0);
    for k in 0..lines {
        let id = doc.next_id();
        let (x, y, z) = (riser(k), high(k), low(k));
        let wire = rustsimu_core::model::SchematicItem::new_wire(id, 4000, x, y, x, z);
        doc.items.push(wire);
    }
    b
}

fn broken(b: &mut Bench, tag: &str, wire: &str) {
    b.change(tag, Change::Fault("broken_wire", true));
    b.change(tag, Change::Param("wire", wire.into()));
}

/// Cada alimentação com uma carga entre cada fase e o neutro ou, sem neutro, entre fases.
#[test]
fn alimentacoes_de_varios_condutores() {
    type Loads = &'static [(&'static str, usize, usize, f64)];
    let to_neutral = |n: usize| -> Loads {
        match n {
            1 => &[("-R1", 0, 1, 1.0)],
            _ => &[("-R1", 0, 3, 1.0), ("-R2", 1, 3, 1.0), ("-R3", 2, 3, 1.0)],
        }
    };
    let between: Loads = &[
        ("-R1", 0, 1, 1.732_050_8),
        ("-R2", 1, 2, 1.732_050_8),
        ("-R3", 2, 0, 1.732_050_8),
    ];
    let cases: [(i32, &[&str], Loads); 4] = [
        (3003, &["l1", "n"], to_neutral(1)),
        (3011, &["l1", "n", "pe"], to_neutral(1)),
        (3005, &["l1", "l2", "l3", "pe"], between),
        (3007, &["l1", "l2", "l3", "n", "pe"], to_neutral(3)),
    ];
    for (tipo, wires, loads) in cases {
        let nets: Vec<usize> = (0..wires.len()).collect();
        let mut parts: Vec<(i32, &str, &str, Vec<usize>)> = vec![(tipo, "-G1", "", nets)];
        for &(tag, a, z, _) in loads {
            parts.push((RESISTOR, tag, "1 kΩ", vec![a, z]));
        }
        let parts: Vec<_> = (parts.iter())
            .map(|p| (p.0, p.1, p.2, p.3.as_slice()))
            .collect();
        let start = grid(&parts, wires.len());
        // Sem mexer nos ajustes, os 230 V de sempre, e nada escrito na folha.
        for (rms, hz) in [(230.0, 50.0), (0.0, 50.0), (400.0, 1.0), (24.0, 100.0)] {
            let mut b = start.reopened("toml");
            set(&mut b, "-G1", "rms", rms);
            set(&mut b, "-G1", "hz", hz);
            everywhere(&b, 300, |how, b| {
                for &(tag, .., step) in loads {
                    let what = format!("{tipo} {how} {rms} V {hz} Hz {tag}");
                    close(&what, pole(b, tag).shown_volts(), rms * step);
                    close(&what, pole(b, tag).shown_amps(), rms * step / 1000.0);
                }
                let shown = text(b, "-G1");
                let usual = rms == 230.0 && hz == 50.0;
                let expected = format!("{rms} V · {hz} Hz");
                assert_eq!(shown, if usual { "" } else { &expected }, "{tipo} {how}");
            });
        }
        // Cada condutor interrompido: quem dependia dele fica sem corrente.
        for (cut, &wire) in wires.iter().enumerate() {
            let mut b = start.reopened("toml");
            broken(&mut b, "-G1", wire);
            everywhere(&b, 300, |how, b| {
                for (pin, _) in wires.iter().enumerate() {
                    let ends = loads.iter().any(|l| l.1 == pin || l.2 == pin);
                    if pin == cut && !ends {
                        let there = b.supply_at("-G1", "PE");
                        assert_eq!(there, Potential::None, "{tipo} {how} sem {wire}");
                    }
                }
                let lost = |l: &(&str, usize, usize, f64)| l.1 == cut || l.2 == cut;
                for l in loads {
                    let what = format!("{tipo} {how} sem {wire} {}", l.0);
                    let expected = match lost(l) {
                        false => 230.0 * l.3,
                        // As duas cargas da fase que falta ficam em série entre as outras duas.
                        true if tipo == 3005 => 230.0 * l.3 / 2.0,
                        // Sem neutro, três cargas iguais continuam em equilíbrio.
                        true if tipo == 3007 && wire == "n" => 230.0,
                        true => 0.0,
                    };
                    near(&what, pole(b, l.0).shown_volts(), expected, 0.01);
                }
            });
        }
    }
}

/// Um diferencial com a fase da saída ligada à terra da própria alimentação: dispara, e com a
/// terra interrompida não.
#[test]
fn terra_interrompida_nao_dispara_o_diferencial() {
    let start = grid(
        &[
            (3011, "-G1", "", &[0, 1, 2]),
            (6005, "-Q1", "", &[0, 1, 2, 3]),
        ],
        4,
    );
    for (cut, trips) in [(false, true), (true, false)] {
        for format in super::ensaio::FORMATS {
            let mut b = start.reopened(format);
            if cut {
                broken(&mut b, "-G1", "pe");
            }
            b.switch("-Q1", true);
            b.run(3);
            assert_eq!(b.active("-Q1"), !trips, "{format}, terra cortada: {cut}");
        }
    }
}

const COMMON: Diode = Diode {
    volts: 0.7,
    amps: 12.6e-3,
    saturation: 7.02767e-9,
    ohms: 0.0341512,
};

/// Os valores médios à saída de uma ponte com uma carga resistiva, e o eficaz da tensão.
/// `ways` diz se cada semionda passa, e por quantos díodos.
fn rectified(d: &Diode, rms: f64, load: f64, ways: [Option<f64>; 2]) -> (f64, f64) {
    const POINTS: usize = 20_000;
    let (mut mean, mut square) = (0.0, 0.0);
    for i in 0..POINTS {
        let v = rms * SQRT_2 * (TAU * (i as f64 + 0.5) / POINTS as f64).sin();
        if let Some(count) = ways[usize::from(v < 0.0)] {
            let v = v.abs();
            let amps = root(0.0, v / load, |i| count * d.at(i) + i * load - v);
            mean += amps * load;
            square += (amps * load).powi(2);
        }
    }
    (mean / POINTS as f64, (square / POINTS as f64).sqrt())
}

fn bridge(load: &'static str) -> Bench {
    grid(
        &[
            (3003, "-G1", "", &[0, 1]),
            (BRIDGE, "-V1", "", &[0, 1, 2, 3]),
            (RESISTOR, "-R1", load, &[2, 3]),
        ],
        4,
    )
}

fn within(what: &str, value: f64, expected: f64) {
    near(what, value, expected, (expected.abs() * 0.01).max(1e-4));
}

#[test]
fn ponte_retificadora() {
    let start = bridge("100 Ω");
    let full = [Some(2.0); 2];
    let check = |b: &Bench, d: &Diode, rms: f64, ways| {
        let (mean, square) = rectified(d, rms, 100.0, ways);
        everywhere(b, 300, |how, b| {
            let what = format!("{how}, {rms} V, {d:?}, {ways:?}");
            let r = pole(b, "-R1");
            within(&what, r.volts.dc, mean);
            within(&what, r.shown_volts(), square);
            within(&what, r.amps.dc, mean / 100.0);
        });
    };
    for rms in [2.0, 12.0, 230.0, 400.0] {
        let mut b = start.reopened("toml");
        set(&mut b, "-R1", "max_watts", 1e5);
        set(&mut b, "-G1", "rms", rms);
        check(&b, &COMMON, rms, full);
    }
    // Cada ajuste no mínimo e no máximo, com 24 V à entrada.
    let mut low = start.reopened("toml");
    set(&mut low, "-G1", "rms", 24.0);
    let with = |key: &'static str, value: f64, d: Diode| {
        let mut b = low.reopened("toml");
        set(&mut b, "-V1", key, value);
        check(&b, &d, 24.0, full);
    };
    for volts in [0.1, 5.0] {
        with("ref_volts", volts, Diode { volts, ..COMMON });
    }
    for ma in [1.0, 10_000.0] {
        let amps = ma / 1e3;
        with("ref_amps", ma, Diode { amps, ..COMMON });
    }
    for ohms in [0.001, 50.0] {
        with("series_ohms", ohms, Diode { ohms, ..COMMON });
    }
    for saturation in [1e-15, 1e-4] {
        with(
            "saturation",
            saturation,
            Diode {
                saturation,
                ..COMMON
            },
        );
    }
    // O que a folha escreve é o valor médio.
    let (mean, _) = rectified(&COMMON, 230.0, 100.0, full);
    let mut b = start.reopened("toml");
    b.run(3);
    assert_eq!(
        text(&b, "-V1"),
        format!("{mean:.1} V · {:.3} A", mean / 100.0)
    );
}

/// Em contínua, dá a mesma polaridade à saída, ligada de um lado ou do outro.
#[test]
fn ponte_em_continua() {
    let amps = root(0.0, 1.0, |i| 2.0 * COMMON.at(i) + i * 100.0 - 24.0);
    for nets in [[0, 1], [1, 0]] {
        let mut b = grid(
            &[
                (3010, "-G1", "", &nets),
                (BRIDGE, "-V1", "", &[0, 1, 2, 3]),
                (RESISTOR, "-R1", "100 Ω", &[2, 3]),
            ],
            4,
        );
        everywhere(&b, 300, |how, b| {
            within(how, pole(b, "-R1").volts.dc, amps * 100.0);
        });
        b.run(2);
        assert_eq!(b.supply_at("-V1", "+"), Potential::DcPos);
        assert_eq!(b.supply_at("-V1", "-"), Potential::DcNeg);
    }
}

#[test]
fn avarias_da_ponte() {
    let mut start = bridge("100 Ω");
    set(&mut start, "-G1", "rms", 24.0);
    // Um díodo interrompido: falta a semionda em que ele conduzia.
    for (which, ways) in [
        ("1", [None, Some(2.0)]),
        ("2", [Some(2.0), None]),
        ("3", [Some(2.0), None]),
        ("4", [None, Some(2.0)]),
    ] {
        let mut b = start.reopened("toml");
        b.change("-V1", Change::Fault("open", true));
        b.change("-V1", Change::Param("open_diode", which.into()));
        let (mean, _) = rectified(&COMMON, 24.0, 100.0, ways);
        everywhere(&b, 300, |how, b| {
            within(
                &format!("{how} sem o {which}"),
                pole(b, "-R1").volts.dc,
                mean,
            );
        });
    }
    // Em curto-circuito, uma das semiondas passa pelo díodo vizinho sem carga nenhuma.
    let peak = 24.0 * SQRT_2;
    let most = root(0.0, 2000.0, |i| COMMON.at(i) + i * 1e-3 - peak);
    for which in ["1", "2", "3", "4"] {
        let mut b = start.reopened("toml");
        b.change("-V1", Change::Fault("shorted", true));
        b.change("-V1", Change::Param("shorted_diode", which.into()));
        everywhere(&b, 300, |how, b| {
            let (sheet, id) = b.id_of("-V1");
            let all = &b.pages[sheet].doc.sim.electric.branches[&id];
            let amps = all.iter().map(|r| r.shown_amps()).fold(0.0, f64::max);
            // Meia onda quase sinusoidal: o eficaz fica perto de metade do pico.
            let part = amps / most;
            assert!((0.45..0.5).contains(&part), "{how} com o {which}: {amps} A");
            let over = text(b, "-V1").contains("potência acima da máxima");
            assert!(over, "{how}: não avisa");
        });
    }
}

/// Acima da tensão de rutura, os díodos deixam passar nos dois sentidos.
#[test]
fn rutura_da_ponte() {
    for (volts, breaks) in [(1000.0, false), (100.0, true)] {
        let mut b = bridge("1 MΩ");
        set(&mut b, "-V1", "break_volts", volts);
        everywhere(&b, 100, |how, b| {
            let (sheet, id) = b.id_of("-V1");
            let all = &b.pages[sheet].doc.sim.electric.branches[&id];
            let amps = all.iter().map(|r| r.shown_amps()).fold(0.0, f64::max);
            assert_eq!(amps > 1.0, breaks, "{how}, rutura a {volts} V: {amps} A");
        });
    }
}

/// Um curto-circuito na saída é um curto-circuito na entrada: o disjuntor da rede abre.
#[test]
fn curto_na_saida_da_ponte() {
    let mut b = grid(
        &[
            (3003, "-G1", "", &[0, 1]),
            (6002, "-Q1", "", &[0, 1, 2, 3]),
            (BRIDGE, "-V1", "", &[2, 3, 4, 4]),
        ],
        5,
    );
    b.switch("-Q1", true);
    b.run(3);
    assert!(!b.active("-Q1"));
}

/// O secundário e o primário de um enrolamento com carga, por `V1 = (R1 + jωL1)·I1 − jωM·I2` e
/// `0 = −jωM·I1 + (R2 + jωL2 + R)·I2`. Devolve a tensão na carga, com o ângulo (rad) em relação à
/// do primário, e a corrente do primário.
struct Core {
    henries: f64,
    turns: (f64, f64),
    coupling: f64,
    wire: f64,
}

impl Core {
    fn loaded(&self, volts: f64, load: f64) -> ((f64, f64), f64) {
        let w = TAU * 50.0;
        let n = self.turns.0 / self.turns.1;
        let (x1, x2) = (w * self.henries, w * self.henries / (n * n));
        let m = self.coupling * (x1 * x2).sqrt();
        let (r1, r2) = (self.wire, self.wire / (n * n) + load);
        // O determinante é (r1 + jx1)(r2 + jx2) + m².
        let (re, im) = (r1 * r2 - x1 * x2 + m * m, r1 * x2 + r2 * x1);
        let size = re.hypot(im);
        let second = volts * m / size;
        // I2 = jm·V / det.
        let angle = std::f64::consts::FRAC_PI_2 - im.atan2(re);
        ((second * load, angle), volts * r2.hypot(x2) / size)
    }
}

const START: Core = Core {
    henries: 0.595,
    turns: (600.0, 600.0),
    coupling: 0.99,
    wire: 10.0,
};

/// Três cargas em triângulo no secundário, e uma no primário para comparar o ângulo.
fn three_phase(value: &'static str) -> Bench {
    let mut b = grid(
        &[
            (3004, "-G1", "", &[0, 1, 2]),
            (THREE, "-T1", value, &[0, 1, 2, 3, 4, 5]),
            (RESISTOR, "-R1", "300 Ω", &[3, 4]),
            (RESISTOR, "-R2", "300 Ω", &[4, 5]),
            (RESISTOR, "-R3", "300 Ω", &[5, 3]),
            (RESISTOR, "-R4", "10 kΩ", &[0, 1]),
        ],
        6,
    );
    for r in ["-R1", "-R2", "-R3"] {
        set(&mut b, r, "max_watts", 1e5);
    }
    b
}

/// Cada grupo: a tensão de cada enrolamento primário, a carga que cada secundário vê, a tensão
/// entre fases por cada volt do secundário, e o avanço da ligação (graus).
const GROUPS: [(&str, f64, f64, f64, f64); 4] = [
    ("yy0", 1.0, 100.0, 1.732_050_808, 0.0),
    ("dd0", 1.732_050_808, 300.0, 1.0, 0.0),
    ("dy11", 1.732_050_808, 100.0, 1.732_050_808, 30.0),
    ("yd11", 1.0, 300.0, 1.0, 30.0),
];

fn transforms(b: &Bench, core: &Core, group: usize, ms: u64) {
    let (name, volts, load, step, ahead) = GROUPS[group];
    let mut b = b.reopened("toml");
    b.change("-T1", Change::Param("group", name.into()));
    let ((second, angle), first) = core.loaded(230.0 * volts, load);
    everywhere(&b, ms, |how, b| {
        let what = format!("{name} {how} {:?} {}", core.turns, core.coupling);
        for r in ["-R1", "-R2", "-R3"] {
            close(&what, pole(b, r).shown_volts(), second * step);
        }
        close(&what, pole(b, "-T1").shown_amps(), first);
        let of = |tag: &str| {
            let v = pole(b, tag).volts;
            v.im.atan2(v.re).to_degrees()
        };
        let turned = (of("-R1") - of("-R4") - ahead - angle.to_degrees() + 540.0) % 360.0 - 180.0;
        near(&what, turned, 0.0, 1.0);
    });
}

#[test]
fn transformador_trifasico() {
    let start = three_phase("");
    for group in 0..4 {
        transforms(&start, &START, group, 800);
        let mut b = start.reopened("toml");
        set(&mut b, "-T1", "turns_2", 200.0);
        let turns = (600.0, 200.0);
        transforms(&b, &Core { turns, ..START }, group, 800);
    }
}

#[test]
fn ajustes_do_transformador_trifasico() {
    let start = three_phase("");
    let with = |key: &'static str, value: f64, core: Core| {
        let mut b = start.reopened("toml");
        set(&mut b, "-T1", "henries", core.henries * 1e3);
        set(&mut b, "-T1", "winding", core.wire);
        set(&mut b, "-T1", key, value);
        transforms(&b, &core, 0, 800);
    };
    for turns in [200.0, 5e4] {
        let turns = (turns, 600.0);
        with("turns_1", turns.0, Core { turns, ..START });
    }
    // Com mais indutância, a ligação demora mais a assentar: menos, com mais resistência.
    for (mh, wire) in [(1e-3, 10.0), (1e4, 100.0)] {
        let henries = mh / 1e3;
        let core = Core {
            henries,
            wire,
            ..START
        };
        with("henries", mh, core);
    }
    for coupling in [0.5, 1.0] {
        with("coupling", coupling, Core { coupling, ..START });
    }
    for (henries, wire) in [(1e-5, 0.001), (0.595, 1e4)] {
        let core = Core {
            henries,
            wire,
            ..START
        };
        with("winding", wire, core);
    }
}

/// As duas tensões escritas no valor são entre fases, em qualquer grupo.
#[test]
fn tensoes_escritas_no_transformador() {
    let start = three_phase("400/230V");
    for (group, ..) in GROUPS {
        let mut b = start.reopened("toml");
        b.change("-T1", Change::Param("group", group.into()));
        for r in ["-R1", "-R2", "-R3"] {
            set(&mut b, r, "ohms", 1e6);
        }
        everywhere(&b, 800, |how, b| {
            let volts = pole(b, "-R1").shown_volts();
            near(
                &format!("{group} {how}"),
                volts,
                230.0 * 398.37 / 400.0,
                1.0,
            );
        });
    }
}

/// Sem uma fase não há secundário trifásico, e a cor dos fios diz-o.
#[test]
fn secundario_isolado_e_falta_de_fase() {
    let start = grid(
        &[
            (3005, "-G1", "", &[0, 1, 2, 6]),
            (THREE, "-T1", "", &[0, 1, 2, 3, 4, 5]),
            (1000, "-M1", "", &[3, 4, 5]),
        ],
        7,
    );
    for (cut, runs) in [(false, true), (true, false)] {
        for format in super::ensaio::FORMATS {
            let mut b = start.reopened(format);
            if cut {
                broken(&mut b, "-G1", "l2");
            }
            b.run(5);
            assert_eq!(b.active("-M1"), runs, "{format}, sem L2: {cut}");
            assert_eq!(b.active("-T1"), runs, "{format}, sem L2: {cut}");
        }
    }
}

/// A fonte trifásica com 1 Ω em cada fase e uma carga à saída.
fn supply() -> Bench {
    grid(
        &[
            (3005, "-G1", "", &[0, 1, 2, 3]),
            (RESISTOR, "-R1", "1 Ω", &[0, 4]),
            (RESISTOR, "-R2", "1 Ω", &[1, 5]),
            (RESISTOR, "-R3", "1 Ω", &[2, 6]),
            (SUPPLY, "-G2", "", &[4, 5, 6, 3, 7, 8]),
            (RESISTOR, "-R4", "10 Ω", &[7, 8]),
        ],
        9,
    )
}

#[test]
fn fonte_trifasica() {
    let start = supply();
    let gives = |b: &Bench, rms: f64, volts: f64, efficiency: f64| {
        // Por fase: a fonte absorve P/3 à tensão que lhe chega, U = E − I·1 Ω.
        let third = volts * volts / 10.0 / efficiency / 3.0;
        let amps = (rms - (rms * rms - 4.0 * third).sqrt()) / 2.0;
        everywhere(b, 300, |how, b| {
            let what = format!("{how}, {rms} V, {volts} V, {efficiency}");
            close(&what, pole(b, "-R4").volts.dc, volts);
            for r in ["-R1", "-R2", "-R3"] {
                close(&what, pole(b, r).shown_amps(), amps);
            }
            assert_eq!(b.active("-G2"), volts > 0.0, "{what}");
        });
    };
    let with = |changes: &[(&str, &'static str, f64)]| {
        let mut b = start.reopened("toml");
        set(&mut b, "-R4", "max_watts", 1e5);
        for &(tag, key, value) in changes {
            set(&mut b, tag, key, value);
        }
        b
    };
    gives(&with(&[]), 230.0, 24.0, 0.9);
    gives(&with(&[("-G2", "volts", 0.0)]), 230.0, 0.0, 0.9);
    gives(&with(&[("-G2", "volts", 400.0)]), 230.0, 400.0, 0.9);
    gives(&with(&[("-G2", "efficiency", 0.1)]), 230.0, 24.0, 0.1);
    gives(&with(&[("-G2", "efficiency", 1.0)]), 230.0, 24.0, 1.0);
    // Entre fases há 1,732 vezes a tensão de fase: 90 V são 52 V por fase.
    let starts = |b: &Bench, on: bool, what: &str| {
        everywhere(b, 300, |how, b| {
            assert_eq!(b.active("-G2"), on, "{what} {how}");
            let volts = pole(b, "-R4").volts.dc;
            near(what, volts, if on { 24.0 } else { 0.0 }, 0.01);
        });
    };
    starts(&with(&[("-G1", "rms", 53.0)]), true, "53 V");
    starts(&with(&[("-G1", "rms", 51.0)]), false, "51 V");
    starts(&with(&[("-G1", "hz", 31.0)]), true, "31 Hz");
    starts(&with(&[("-G1", "hz", 29.0)]), false, "29 Hz");
    let limits = [("-G2", "min_rms", 390.0), ("-G2", "min_hz", 50.0)];
    starts(&with(&limits), true, "390 V e 50 Hz");
    starts(&with(&[("-G2", "min_rms", 690.0)]), false, "690 V");
    starts(&with(&[("-G2", "min_hz", 100.0)]), false, "100 Hz");
    starts(
        &with(&[("-G2", "min_rms", 10.0), ("-G1", "rms", 24.0)]),
        true,
        "mínimo de 10 V",
    );
    // Sem uma das fases, não dá nada.
    let mut b = start.reopened("toml");
    broken(&mut b, "-G1", "l3");
    starts(&b, false, "sem L3");
    // A tensão também se escreve no valor, como na fonte monofásica.
    let mut b = start.reopened("toml");
    b.set_value("-G2", "48VCC");
    b.run(3);
    near("48VCC", pole(&b, "-R4").volts.dc, 48.0, 0.01);
}

/// O exemplo «Fonte de 24 V com Filtro»: a tensão à saída, a ondulação, e o tempo que o condensador
/// segura o relé depois de faltar a rede.
#[test]
fn exemplo_da_fonte_com_filtro() {
    let start = example("../../Projetos/Fonte de 24 V com Filtro.toml");
    let warnings = rustsimu_core::project::checks::inspect(Default::default(), &start.pages);
    assert_eq!(warnings.len(), 0, "a verificação não encontra nada");
    for format in super::ensaio::FORMATS {
        let mut b = start.reopened(format);
        b.tick_ms = 10;
        let click = |b: &mut Bench, tag: &str, ms: u64| {
            b.press(tag);
            b.run_ms(ms);
            b.release(tag);
        };
        click(&mut b, "-F1", 0);
        b.run_ms(1000);
        assert!(!b.active("-K1") && b.active("-H2") && !b.active("-H1"));
        click(&mut b, "-S1", 100);
        b.run_ms(1000);
        assert!(b.active("-K1") && b.active("-H1") && !b.active("-H2"));

        // 24 V com 15 % de margem, como pede um relé.
        let volts = pole(&b, "-C1").volts.dc;
        near(&format!("{format}: tensão"), volts, 24.0, 24.0 * 0.15);
        let (sheet, id) = b.id_of("-P1");
        let scope = &b.pages[sheet].doc.sim.meters[&id];
        let scope = scope.scope.as_ref().expect("já mediu");
        let trace = scope.trace().expect("há um traço");
        let ripple = trace.measure(&trace.volts[0]).peak_to_peak();
        // Sem rede, desce como RC até aos 70 % com que a bobina larga.
        click(&mut b, "-F1", 0);
        b.run(1);
        let c1 = pole(&b, "-C1");
        let ohms = c1.volts.dc / c1.amps.dc.abs();
        // Entre dois picos, o condensador dá a corrente durante uma parte de cada 10 ms.
        let most = volts / ohms * 0.01 / 0.01;
        assert!(
            (0.6 * most..most).contains(&ripple),
            "{format}: ondulação de {ripple} V, no máximo {most}"
        );

        let ms = (2..100)
            .find(|_| {
                b.run(1);
                !b.active("-K1")
            })
            .expect("o relé larga") as f64
            * 10.0;
        let expected = 0.01 * ohms * (volts / (0.7 * 24.0)).ln() * 1000.0;
        near(&format!("{format}: segura o relé"), ms, expected, 20.0);
        assert!(!b.active("-H1") && b.active("-H2"));
    }
}
