//! O voltímetro, o amperímetro, o ohmímetro, os wattímetros e o cronómetro (FS308, FS310 a FS312,
//! FS421, FS422 e FS439), com cada ajuste no mínimo, no valor inicial e no máximo.
//!
//! Os valores esperados saem da lei de Ohm e das médias das ondas, e são os dos critérios C36 a
//! C38, C40, C46 e C47.

use super::ensaio::set;
use super::passivos::{close, everywhere, text};
use crate::comum::bancada::{Bench, SWITCH};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::instruments::{Meter, Shown};
use rustsimu_core::model::SchematicItem;
use rustsimu_core::sim::instruments::settings;

pub(super) const SOURCE: i32 = 3021;
pub(super) const RESISTOR: i32 = 1050;
const PHASE: i32 = 3027;
const NEUTRAL: i32 = 3001;
const COIL: i32 = 1082;

/// As peças numa fila, com a etiqueta e o valor, e as ligações entre bornes («-R1:R2»). Cada
/// rede tem uma linha só dela por cima das peças e outra por baixo.
pub(super) fn wired(parts: &[(i32, &str, &str)], wires: &[(&str, &str)]) -> Bench {
    const ROW: i32 = 600;
    let mut b = Bench::new(1);
    for (k, &(tipo, tag, value)) in parts.iter().enumerate() {
        b.native(tipo, tag, (300 + 60 * k as i32, ROW));
        if tipo == SOURCE {
            choose(&mut b, tag, "volts", value);
        } else if !value.is_empty() {
            b.set_value(tag, value);
        }
    }
    let mut nets: Vec<Vec<&str>> = Vec::new();
    for &(from, to) in wires {
        let mut net = vec![from, to];
        nets.retain(|other| {
            let joined = other.iter().any(|pin| [from, to].contains(pin));
            if joined {
                net.extend(other);
            }
            !joined
        });
        nets.push(net);
    }
    for (k, net) in nets.iter().enumerate() {
        let (left, over, under) = (
            30 + 6 * k as i32,
            ROW - 60 - 6 * k as i32,
            ROW + 60 + 6 * k as i32,
        );
        let mut lines = vec![[left, over, left, under]];
        for pin in net {
            let (tag, name) = pin.split_once(':').unwrap();
            let (x, y) = b.port(tag, name);
            let lane = if y > ROW { under } else { over };
            lines.extend([[x, y, x, lane], [x, lane, left, lane]]);
        }
        let doc = b.doc(0);
        for [x1, y1, x2, y2] in lines {
            let id = doc.next_id();
            let wire = SchematicItem::new_wire(id, 4000, x1, y1, x2, y2);
            doc.items.push(wire);
        }
    }
    b
}

pub(super) fn choose(b: &mut Bench, tag: &str, key: &'static str, value: &str) {
    b.change(tag, Change::Param(key, value.into()));
}

pub(super) fn meter(b: &Bench, tag: &str) -> Meter {
    let (sheet, id) = b.id_of(tag);
    let meters = &b.pages[sheet].doc.sim.meters;
    meters.get(&id).cloned().unwrap_or_default()
}

/// O valor no visor.
pub(super) fn shown(b: &Bench, tag: &str) -> f64 {
    let (sheet, id) = b.id_of(tag);
    let items = &b.pages[sheet].doc.items;
    let item = items.iter().find(|i| i.id == id).unwrap();
    settings::main_value(item, &meter(b, tag)).unwrap_or(f64::NAN)
}

/// Um gerador de onda retangular: de 0 a `volts`, com a parte `duty` do tempo em cima.
fn pulses(b: &mut Bench, volts: f64, duty: f64, hz: f64) {
    set(b, "-G1", "amplitude", volts);
    set(b, "-G1", "duty", duty);
    set(b, "-G1", "hz", hz);
}

#[test]
fn voltimetro() {
    // C36: a entrada do aparelho fica em paralelo com o que ele mede.
    let mut b = wired(
        &[
            (SOURCE, "-G1", "10"),
            (RESISTOR, "-R1", "10 MΩ"),
            (RESISTOR, "-R2", "10 MΩ"),
            (1119, "-P1", ""),
        ],
        &[
            ("-G1:+", "-R1:R1"),
            ("-R1:R2", "-R2:R1"),
            ("-R2:R2", "-G1:-"),
            ("-P1:+", "-R2:R1"),
            ("-P1:-", "-R2:R2"),
        ],
    );
    for megohms in [0.001, 1.0, 10.0] {
        set(&mut b, "-P1", "input_ohms", megohms);
        let lower = 10.0 * megohms / (10.0 + megohms);
        everywhere(&b, 200, |what, b| {
            close(what, shown(b, "-P1"), 10.0 * lower / (10.0 + lower));
        });
    }
    b.run(3);
    assert_eq!(text(&b, "-P1"), "3.333 V CC");
    // Sem fonte, zero.
    set(&mut b, "-G1", "volts", 0.0);
    b.run(3);
    close("sem fonte", shown(&b, "-P1"), 0.0);
}

/// C40: 0 a 10 V durante um quarto do tempo.
#[test]
fn voltimetro_modos() {
    let mut b = wired(
        &[(3032, "-G1", ""), (1119, "-P1", "")],
        &[("-G1:+", "-P1:+"), ("-G1:−", "-P1:-")],
    );
    pulses(&mut b, 10.0, 25.0, 100.0);
    let modes = [
        ("mean", 2.5, "CC"),
        ("rms", 5.0, "ef."),
        ("ac", 4.330_13, "CA"),
        ("auto", 5.0, "ef."),
    ];
    for (mode, volts, name) in modes {
        choose(&mut b, "-P1", "mode", mode);
        everywhere(&b, 500, |what, b| {
            close(&format!("{mode}, {what}"), shown(b, "-P1"), volts);
            assert!(text(b, "-P1").ends_with(name), "{}", text(b, "-P1"));
        });
    }
    // O valor instantâneo é o da onda no fim do passo.
    choose(&mut b, "-P1", "mode", "instant");
    pulses(&mut b, 10.0, 50.0, 1.0);
    for (ms, volts) in [(200, 10.0), (800, 0.0)] {
        everywhere(&b, ms, |what, b| {
            close(what, shown(b, "-P1"), volts);
        });
    }
    // O visor só muda no fim de cada intervalo.
    choose(&mut b, "-P1", "mode", "mean");
    for (interval, after) in [(0.001, 100), (0.1, 100), (2.0, 2000)] {
        set(&mut b, "-P1", "interval", interval);
        let mut copy = b.reopened("toml");
        copy.tick_ms = 50;
        copy.run_ms(after - 50);
        let early = shown(&copy, "-P1").is_nan();
        assert_eq!(early, interval > 0.05, "antes do fim de {interval} s");
        copy.run_ms(50);
        assert!(shown(&copy, "-P1").is_finite(), "ao fim de {interval} s");
    }
    set(&mut b, "-P1", "interval", 100.0);
    b.tick_ms = 1000;
    b.run(99);
    assert!(shown(&b, "-P1").is_nan());
    b.run(1);
    close("100 s", shown(&b, "-P1"), 5.0);
}

#[test]
fn amperimetro() {
    // C37: a resistência do aparelho fica em série com a carga.
    let mut b = wired(
        &[
            (SOURCE, "-G1", "1"),
            (RESISTOR, "-R1", "1 Ω"),
            (1120, "-P1", ""),
        ],
        &[("-G1:+", "-P1:+"), ("-P1:-", "-R1:R1"), ("-R1:R2", "-G1:-")],
    );
    for ohms in [1e-6, 1e-3, 0.1, 10.0] {
        set(&mut b, "-P1", "shunt_ohms", ohms);
        everywhere(&b, 200, |what, b| {
            close(what, shown(b, "-P1"), 1.0 / (1.0 + ohms));
        });
    }
    for (most, over) in [(0.001, true), (1000.0, false), (1e5, false)] {
        set(&mut b, "-P1", "most_amps", most);
        everywhere(&b, 200, |what, b| {
            let warned = text(b, "-P1").contains("corrente acima da máxima");
            assert_eq!(warned, over, "{what}: {}", text(b, "-P1"));
        });
    }
    // Ligado diretamente à fonte, a corrente é a do aparelho, e ele avisa.
    let mut b = wired(
        &[(SOURCE, "-G1", "10"), (1120, "-P1", "")],
        &[("-G1:+", "-P1:+"), ("-P1:-", "-G1:-")],
    );
    b.run(3);
    close("em curto", shown(&b, "-P1"), 10_000.0);
    assert!(text(&b, "-P1").contains("corrente acima da máxima"));
}

#[test]
fn amperimetro_modos() {
    let mut b = wired(
        &[
            (3032, "-G1", ""),
            (RESISTOR, "-R1", "10 Ω"),
            (1120, "-P1", ""),
        ],
        &[("-G1:+", "-P1:+"), ("-P1:-", "-R1:R1"), ("-R1:R2", "-G1:−")],
    );
    set(&mut b, "-P1", "shunt_ohms", 1e-6);
    pulses(&mut b, 10.0, 25.0, 100.0);
    for (mode, amps) in [
        ("mean", 0.25),
        ("rms", 0.5),
        ("ac", 0.433_013),
        ("auto", 0.5),
    ] {
        choose(&mut b, "-P1", "mode", mode);
        everywhere(&b, 500, |what, b| {
            close(&format!("{mode}, {what}"), shown(b, "-P1"), amps);
        });
    }
    choose(&mut b, "-P1", "mode", "instant");
    pulses(&mut b, 10.0, 50.0, 1.0);
    for (ms, amps) in [(200, 1.0), (800, 0.0)] {
        everywhere(&b, ms, |what, b| {
            close(what, shown(b, "-P1"), amps);
        });
    }
    choose(&mut b, "-P1", "mode", "mean");
    pulses(&mut b, 10.0, 25.0, 100.0);
    b.tick_ms = 500;
    for (interval, ticks) in [(0.001, 1), (0.1, 1), (100.0, 200)] {
        set(&mut b, "-P1", "interval", interval);
        let mut copy = b.reopened("toml");
        copy.tick_ms = 500;
        copy.run(ticks - 1);
        assert!(shown(&copy, "-P1").is_nan());
        copy.run(1);
        close("no fim do intervalo", shown(&copy, "-P1"), 0.25);
    }
}

#[test]
fn ohmimetro() {
    // C38: duas resistências de 1 kΩ em paralelo.
    let mut b = wired(
        &[
            (1112, "-P1", ""),
            (RESISTOR, "-R1", "1 kΩ"),
            (RESISTOR, "-R2", "1 kΩ"),
        ],
        &[
            ("-P1:+", "-R1:R1"),
            ("-P1:-", "-R1:R2"),
            ("-R1:R1", "-R2:R1"),
            ("-R1:R2", "-R2:R2"),
        ],
    );
    for (key, all) in [
        ("test_volts", [0.1, 9.0, 1.5]),
        ("series_ohms", [1.0, 1000.0, 47.0]),
    ] {
        for value in all {
            set(&mut b, "-P1", key, value);
            everywhere(&b, 500, |what, b| {
                close(&format!("{key} {value}, {what}"), shown(b, "-P1"), 500.0);
                // A corrente é a da pilha com a resistência em série.
                let (sheet, id) = b.id_of("-P1");
                let pole = b.pages[sheet].doc.sim.electric.poles[&(id, 0, 1)];
                let own = |key| {
                    let doc = &b.pages[sheet].doc;
                    let item = doc.items.iter().find(|i| i.id == id).unwrap();
                    rustsimu_core::symbols::params::number(item, key).unwrap()
                };
                let amps = own("test_volts") / (own("series_ohms") * 1e3 + 500.0);
                close(what, -pole.amps.dc, amps);
            });
        }
    }
    // Aberto.
    let mut open = wired(
        &[(1112, "-P1", ""), (RESISTOR, "-R1", "1 kΩ")],
        &[("-P1:+", "-R1:R1")],
    );
    open.run(5);
    assert_eq!(meter(&open, "-P1").ohms.shown, Some(Shown::Over));
    assert_eq!(text(&open, "-P1"), "OL");
}

#[test]
fn ohmimetro_num_circuito_com_tensao() {
    // Com o interruptor fechado há 5 V na resistência: o aparelho avisa e não liga a pilha.
    let mut b = wired(
        &[
            (SOURCE, "-G1", "10"),
            (SWITCH, "-S1", ""),
            (RESISTOR, "-R1", "1 kΩ"),
            (RESISTOR, "-R2", "1 kΩ"),
            (1112, "-P1", ""),
        ],
        &[
            ("-G1:+", "-S1:13"),
            ("-S1:14", "-R1:R1"),
            ("-R1:R2", "-R2:R1"),
            ("-R2:R2", "-G1:-"),
            ("-P1:+", "-R2:R1"),
            ("-P1:-", "-R2:R2"),
        ],
    );
    b.run(5);
    close("desligado", shown(&b, "-P1"), 1000.0);
    b.switch("-S1", true);
    b.run(3);
    assert_eq!(meter(&b, "-P1").ohms.shown, Some(Shown::Live));
    assert_eq!(text(&b, "-P1"), "circuito com tensão");
    let (_, id) = b.id_of("-R2");
    let volts = b.pages[0].doc.sim.electric.branches[&id][0].volts.dc;
    close("a tensão do circuito não muda", volts, 5.0);
    b.switch("-S1", false);
    b.run(5);
    close("outra vez desligado", shown(&b, "-P1"), 1000.0);
}

/// C46: 100 V e 2 A, com a corrente atrasada 60°.
fn lagging(tipo: i32, reversed: bool) -> Bench {
    let (inlet, outlet) = if reversed {
        ("-P1:I-", "-P1:I+")
    } else {
        ("-P1:I+", "-P1:I-")
    };
    let mut b = wired(
        &[
            (PHASE, "-G1", ""),
            (NEUTRAL, "-N1", ""),
            (tipo, "-P1", ""),
            (COIL, "-L1", ""),
        ],
        &[
            ("-G1:L1", inlet),
            (outlet, "-L1:1"),
            ("-L1:2", "-N1:N"),
            ("-P1:U+", "-G1:L1"),
            ("-P1:U-", "-N1:N"),
        ],
    );
    set(&mut b, "-G1", "rms", 100.0);
    // 50 Ω a 60°: 25 Ω de fio e 43,301 Ω de reatância a 50 Hz.
    set(&mut b, "-L1", "winding", 25.0);
    let henries = 50.0 * 60f64.to_radians().sin() / (std::f64::consts::TAU * 50.0);
    set(&mut b, "-L1", "henries", henries * 1e3);
    b
}

fn power(b: &Bench, tag: &str) -> [f64; 3] {
    let p = settings::power_shown(&meter(b, tag)).expect("já mediu");
    [p.watts, p.apparent, p.reactive]
}

#[test]
fn wattimetro() {
    for (reversed, sign) in [(false, 1.0), (true, -1.0)] {
        let b = lagging(1115, reversed);
        everywhere(&b, 500, |what, b| {
            let [watts, apparent, reactive] = power(b, "-P1");
            close(what, watts, sign * 100.0);
            close(what, apparent, 200.0);
            close(what, reactive, sign * 173.205);
        });
    }
    let mut b = lagging(1115, false);
    b.run(5);
    assert!(text(&b, "-P1").contains("cos φ 0.5"), "{}", text(&b, "-P1"));
    b.tick_ms = 1000;
    for (interval, ticks) in [(0.001, 1), (0.1, 1), (100.0, 100)] {
        set(&mut b, "-P1", "interval", interval);
        let mut copy = b.reopened("toml");
        copy.tick_ms = 1000;
        copy.run(ticks - 1);
        assert!(shown(&copy, "-P1").is_nan());
        copy.run(1);
        close("no fim do intervalo", shown(&copy, "-P1") / 100.0, 1.0);
    }
}

/// Com um díodo, a corrente só passa em metade do tempo: a potência é metade, e a aparente cai
/// com a raiz.
#[test]
fn wattimetro_com_uma_onda_cortada() {
    let mut b = wired(
        &[
            (3032, "-G1", ""),
            (RESISTOR, "-R1", "10 Ω"),
            (1115, "-P1", ""),
        ],
        &[
            ("-G1:+", "-P1:I+"),
            ("-P1:I-", "-R1:R1"),
            ("-R1:R2", "-G1:−"),
            ("-P1:U+", "-G1:+"),
            ("-P1:U-", "-G1:−"),
        ],
    );
    pulses(&mut b, 10.0, 25.0, 100.0);
    everywhere(&b, 500, |what, b| {
        let [watts, apparent, _] = power(b, "-P1");
        close(what, watts, 2.5);
        close(what, apparent, 2.5);
    });
}

#[test]
fn fator_de_potencia() {
    let b = lagging(1114, false);
    everywhere(&b, 500, |what, b| {
        close(what, shown(b, "-P1"), 0.5);
        assert_eq!(text(b, "-P1"), "cos φ 0.500");
    });
    let mut b = lagging(1114, true);
    b.run(5);
    close("ao contrário", shown(&b, "-P1"), -0.5);
    // Sem corrente não há fator de potência.
    set(&mut b, "-G1", "rms", 0.0);
    b.run(5);
    assert_eq!(text(&b, "-P1"), "cos φ —");
}

#[test]
fn wattimetro_trifasico() {
    // Três resistências diferentes em estrela: 230²/100 + 230²/50 + 230²/200 W.
    let watts = 230.0f64.powi(2) * (1.0 / 100.0 + 1.0 / 50.0 + 1.0 / 200.0);
    let star = |neutral: bool| {
        let mut wires = vec![
            ("-G1:L1", "-P1:L1"),
            ("-G2:L2", "-P1:L2"),
            ("-G3:L3", "-P1:L3"),
            ("-P1:T1", "-R1:R1"),
            ("-P1:T2", "-R2:R1"),
            ("-P1:T3", "-R3:R1"),
            ("-R1:R2", "-N1:N"),
            ("-R2:R2", "-N1:N"),
            ("-R3:R2", "-N1:N"),
        ];
        if neutral {
            wires.push(("-P1:N", "-N1:N"));
        }
        let ohms = if neutral {
            ["100 Ω", "50 Ω", "200 Ω"]
        } else {
            ["100 Ω"; 3]
        };
        wired(
            &[
                (3027, "-G1", ""),
                (3028, "-G2", ""),
                (3029, "-G3", ""),
                (NEUTRAL, "-N1", ""),
                (1116, "-P1", ""),
                (RESISTOR, "-R1", ohms[0]),
                (RESISTOR, "-R2", ohms[1]),
                (RESISTOR, "-R3", ohms[2]),
            ],
            &wires,
        )
    };
    everywhere(&star(true), 500, |what, b| {
        close(what, shown(b, "-P1"), watts);
    });
    // Sem o neutro ligado ao aparelho, a carga equilibrada mede-se na mesma.
    let mut b = star(false);
    everywhere(&b, 500, |what, b| {
        close(what, shown(b, "-P1"), 3.0 * 230.0f64.powi(2) / 100.0);
    });
    for (interval, ticks) in [(0.001, 1), (0.1, 1), (100.0, 100)] {
        set(&mut b, "-P1", "interval", interval);
        let mut copy = b.reopened("toml");
        copy.tick_ms = 1000;
        copy.run(ticks - 1);
        assert!(shown(&copy, "-P1").is_nan());
        copy.run(1);
        assert!(shown(&copy, "-P1").is_finite());
    }
}

/// C47: 60 W durante 120 s, e o cronómetro ao lado.
#[test]
fn cronometro() {
    let bench = || {
        let mut b = wired(
            &[
                (SOURCE, "-G1", "24"),
                (1115, "-P1", ""),
                (RESISTOR, "-R1", "9.6 Ω"),
                (1121, "-P2", ""),
                (SWITCH, "-S1", ""),
                (SWITCH, "-S2", ""),
                (SWITCH, "-S3", ""),
            ],
            &[
                ("-G1:+", "-P1:I+"),
                ("-P1:I-", "-R1:R1"),
                ("-R1:R2", "-G1:-"),
                ("-P1:U+", "-R1:R1"),
                ("-P1:U-", "-G1:-"),
                ("-P2:+", "-G1:+"),
                ("-P2:-", "-G1:-"),
                ("-S1:13", "-G1:+"),
                ("-S2:13", "-G1:+"),
                ("-S3:13", "-G1:+"),
                ("-S1:14", "-P2:ON"),
                ("-S2:14", "-P2:OFF"),
                ("-S3:14", "-P2:RST"),
            ],
        );
        set(&mut b, "-G1", "volts", 24.0);
        b
    };
    for tick in [50, 100, 1000] {
        let mut b = bench();
        b.tick_ms = tick;
        b.run(1);
        let before = meter(&b, "-P1").energy.joules;
        b.switch("-S1", true);
        b.run(1);
        b.run_ms(120_000 - tick);
        b.switch("-S2", true);
        let energy = meter(&b, "-P1").energy;
        close("energia", energy.joules - before, 7200.0);
        close("em Wh", energy.watt_hours(), energy.joules / 3600.0);
        b.run(1);
        let watch = meter(&b, "-P2").watch;
        assert!(!watch.running);
        let step = tick as f64 / 1000.0;
        crate::comum::bancada::near("tempo", watch.seconds, 120.0, step + 1e-9);
        // Parado, fica com o tempo que tinha, até o reporem.
        b.run(3);
        close("retido", meter(&b, "-P2").watch.seconds, watch.seconds);
        b.switch("-S3", true);
        b.run(1);
        close("a zero", meter(&b, "-P2").watch.seconds, 0.0);
    }
    // Abaixo da tensão mínima, o sinal não conta.
    for (least, counts) in [(0.1, true), (15.0, true), (30.0, false)] {
        let mut b = bench();
        set(&mut b, "-P2", "least_volts", least);
        b.switch("-S1", true);
        everywhere(&b, 1000, |what, b| {
            assert!(
                !meter(b, "-P2").watch.running,
                "{what}: ao arrancar já estava ligado"
            );
        });
        b.run(5);
        assert_eq!(meter(&b, "-P2").watch.running, counts, "{least} V");
    }
}
