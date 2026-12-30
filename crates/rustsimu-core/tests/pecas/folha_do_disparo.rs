//! A folha de prova dos tirístores, do unijunção, dos fotodíodos e dos operacionais: um circuito
//! de uso corrente por página, e o que se deve ver com a simulação a correr.

use super::contas::root;
use super::ensaio::{set, write_proof};
use super::folha_da_rede::{check, ladder, page, part, proof, Page, BOTH};
use super::passivos::pole;
use crate::comum::bancada::{near, Bench, LAMP};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::SchematicItem;

const SOURCE: i32 = 3021;
const GROUND: i32 = 3024;
const PHASE: i32 = 3027;
const NEUTRAL: i32 = 3001;
const RESISTOR: i32 = 1050;
const CAPACITOR: i32 = 1080;
const BUTTON: i32 = 8000;
const BUTTON_CLOSED: i32 = 8001;
const LED: i32 = 1087;
const UNIJUNCTION: i32 = 1097;
const THYRISTOR: i32 = 1098;
const DIAC: i32 = 1099;
const TRIAC: i32 = 1100;
const PHOTODIODE: i32 = 1101;
const LIT: i32 = 1102;
const AMPLIFIER: i32 = 1103;
const SUPPLIED: i32 = 1104;
const TOP: i32 = 54;
const BOTTOM: i32 = 150;

fn with(mut bench: Bench, changes: &[(&str, &'static str, &str)]) -> Bench {
    for &(tag, key, value) in changes {
        bench.change(tag, Change::Param(key, value.into()));
    }
    bench
}

fn wires(mut b: Bench, lines: &[[i32; 4]]) -> Bench {
    let doc = b.doc(0);
    for &[x1, y1, x2, y2] in lines {
        let id = doc.next_id();
        let wire = SchematicItem::new_wire(id, 4000, x1, y1, x2, y2);
        doc.items.push(wire);
    }
    b
}

/// O tirístor liga com S1 e só larga quando S2 corta a corrente.
fn latched() -> Bench {
    ladder(
        &[
            part(SOURCE, "-G1", "24", (60, 90), BOTH),
            part(BUTTON_CLOSED, "-S2", "", (132, 60), &[TOP, 78]),
            part(LAMP, "-H1", "", (132, 84), &[78, 102]),
            part(THYRISTOR, "-V1", "", (132, 114), &[102, BOTTOM, 138]),
            part(BUTTON, "-S1", "", (186, 66), &[TOP, 84]),
            part(RESISTOR, "-R1", "1 kΩ", (186, 90), &[84, 138]),
        ],
        &[(TOP, 60, 186), (BOTTOM, 66, 132), (138, 138, 186)],
    )
}

/// Um regulador de luz: o condensador atrasa o disparo em cada meia onda.
fn dimmer(ohms: &'static str) -> Bench {
    let b = ladder(
        &[
            part(PHASE, "-L1", "", (72, 48), &[TOP]),
            part(NEUTRAL, "-N1", "", (72, 156), &[BOTTOM]),
            part(RESISTOR, "-R1", "529 Ω", (120, 66), &[TOP, 90]),
            part(TRIAC, "-V1", "", (120, 114), &[90, BOTTOM, 138]),
            part(DIAC, "-V2", "", (162, 126), &[114, 138]),
            part(RESISTOR, "-R2", ohms, (204, 96), &[90, 114]),
            part(CAPACITOR, "-C1", "", (204, 126), &[114, BOTTOM]),
        ],
        &[
            (TOP, 72, 120),
            (90, 120, 204),
            (114, 162, 204),
            (138, 126, 162),
            (BOTTOM, 72, 204),
        ],
    );
    with(b, &[("-C1", "farads", "0.1")])
}

/// Um oscilador: o condensador carrega até ao pico e descarrega de repente pela base 1.
fn oscillator() -> Bench {
    let b = ladder(
        &[
            part(SOURCE, "-G1", "12", (60, 90), BOTH),
            part(RESISTOR, "-R1", "100 kΩ", (120, 66), &[TOP, 108]),
            part(CAPACITOR, "-C1", "", (120, 126), &[108, BOTTOM]),
            part(RESISTOR, "-R2", "100 Ω", (174, 66), &[TOP, 90]),
            part(UNIJUNCTION, "-V1", "", (174, 102), &[90, 108, 126]),
            part(RESISTOR, "-R3", "47 Ω", (174, 132), &[126, BOTTOM]),
        ],
        &[(TOP, 60, 174), (BOTTOM, 66, 174), (108, 120, 165)],
    );
    with(b, &[("-C1", "farads", "10")])
}

/// A corrente do fotodíodo passa toda por R1: a saída dá-lhe a tensão que ela pede.
fn light_meter() -> Bench {
    let b = ladder(
        &[
            part(PHOTODIODE, "-V1", "", (90, 126), &[BOTTOM, 117]).upside_down(),
            part(AMPLIFIER, "-N1", "", (126, 114), &[117, 123, 120]),
            part(RESISTOR, "-R1", "1 MΩ", (156, 78), &[72, 96]),
            part(RESISTOR, "-R2", "10 kΩ", (186, 126), &[120, BOTTOM]),
            part(GROUND, "-M1", "", (108, 156), &[BOTTOM]),
        ],
        &[
            (117, 90, 126),
            (72, 108, 156),
            (96, 156, 186),
            (123, 108, 126),
            (120, 141, 186),
            (BOTTOM, 90, 186),
        ],
    );
    wires(
        b,
        &[
            [108, 72, 108, 117],
            [108, 123, 108, BOTTOM],
            [186, 96, 186, 120],
        ],
    )
}

/// A luz da própria lâmpada, medida numa resistência.
fn lamp_and_photodiode(volts: &'static str) -> Bench {
    ladder(
        &[
            part(SOURCE, "-G1", volts, (60, 90), BOTH),
            part(LIT, "-V1", "", (126, 114), &[TOP, BOTTOM, 96, BOTTOM]),
            part(RESISTOR, "-R1", "100 kΩ", (180, 72), &[60, 96]),
            part(SOURCE, "-G2", "5", (222, 90), &[BOTTOM, 60]),
        ],
        &[
            (TOP, 60, 114),
            (BOTTOM, 66, 222),
            (96, 126, 180),
            (60, 180, 228),
        ],
    )
}

/// −R2/R1 vezes a entrada.
fn inverting() -> Bench {
    let b = ladder(
        &[
            part(SOURCE, "-G1", "0.5", (60, 126), &[96, BOTTOM]),
            part(RESISTOR, "-R1", "10 kΩ", (90, 102), &[96, 117]),
            part(AMPLIFIER, "-N1", "", (126, 114), &[117, 123, 120]),
            part(RESISTOR, "-R2", "100 kΩ", (156, 78), &[72, 96]),
            part(RESISTOR, "-R3", "10 kΩ", (186, 126), &[120, BOTTOM]),
            part(GROUND, "-M1", "", (108, 156), &[BOTTOM]),
        ],
        &[
            (96, 60, 90),
            (117, 90, 126),
            (72, 108, 156),
            (96, 156, 186),
            (123, 108, 126),
            (120, 141, 186),
            (BOTTOM, 66, 186),
        ],
    );
    wires(
        b,
        &[
            [108, 72, 108, 117],
            [108, 123, 108, BOTTOM],
            [186, 96, 186, 120],
        ],
    )
}

/// Com S1, a entrada não inversora passa os 6 V do divisor e o LED acende.
fn comparator() -> Bench {
    let b = ladder(
        &[
            part(SOURCE, "-G1", "12", (48, 90), BOTH),
            part(RESISTOR, "-R1", "10 kΩ", (90, 66), &[TOP, 102]),
            part(RESISTOR, "-R2", "10 kΩ", (90, 126), &[117, BOTTOM]),
            part(BUTTON, "-S1", "", (114, 66), &[TOP, 90]),
            part(RESISTOR, "-R3", "10 kΩ", (114, 132), &[123, BOTTOM]),
            part(
                SUPPLIED,
                "-N1",
                "",
                (138, 114),
                &[117, 123, 120, TOP, BOTTOM],
            ),
            part(RESISTOR, "-R4", "1 kΩ", (186, 78), &[72, 96]),
            part(LED, "-V1", "", (186, 114), &[96, BOTTOM]),
        ],
        &[
            (TOP, 48, 144),
            (117, 90, 138),
            (123, 114, 138),
            (BOTTOM, 54, 186),
            (120, 153, 168),
            (72, 168, 186),
        ],
    );
    wires(
        b,
        &[[90, 102, 90, 117], [114, 90, 114, 123], [168, 72, 168, 120]],
    )
}

fn all() -> Vec<Page> {
    vec![
        page(
            "FS301 · S1 acende H1, que fica acesa; S2 apaga-a",
            latched(),
            &[],
        ),
        page(
            "FS302 e FS303 · regulador de luz: mude R2 e veja a potência de R1",
            dimmer("47 kΩ"),
            &[],
        )
        .after(20),
        page(
            "FS300 · C1 carrega e descarrega cerca de uma vez por segundo",
            oscillator(),
            &[],
        ),
        page(
            "FS304 e FS306 · a 100 lx, 2 µA em 1 MΩ dão 2 V",
            with(light_meter(), &[("-V1", "lux", "100")]),
            &[("-R2", "2 V · 200 µA · 400 µW")],
        ),
        page(
            "FS305 · a 12 V, a lâmpada dá 10 µA no fotodíodo",
            lamp_and_photodiode("12"),
            &[("-R1", "-1 V · -10 µA · 10 µW")],
        ),
        page(
            "FS306 · amplificador inversor: 0,5 V × −10",
            inverting(),
            &[("-R3", "-5 V · -500 µA · 2.5 mW")],
        ),
        page(
            "FS307 · comparador: carregue em S1 e o LED acende",
            comparator(),
            // A entrada do operacional, com 6,3 MΩ, ainda tira 5 mV ao divisor.
            &[("-R2", "5.995 V · 599.5 µA · 3.594 mW")],
        ),
    ]
}

#[test]
fn cada_pagina_le_o_que_diz() {
    check(all());
}

#[test]
fn o_tiristor_guarda_a_lampada_acesa() {
    let mut b = latched();
    b.run(5);
    assert!(!b.active("-H1"));
    for _ in 0..2 {
        b.press("-S1");
        b.run(2);
        b.release("-S1");
        b.run(20);
        assert!(b.active("-H1") && b.active("-V1"));
        b.press("-S2");
        b.run(2);
        b.release("-S2");
        b.run(20);
        assert!(!b.active("-H1") && !b.active("-V1"));
    }
}

/// O atraso do disparo sai do circuito R2-C1, resolvido à parte em passos de um microssegundo.
#[test]
fn o_regulador_de_luz_segue_o_atraso_do_condensador() {
    let mut last = f64::INFINITY;
    for ohms in [22e3, 47e3, 68e3] {
        let mut b = dimmer("47 kΩ");
        set(&mut b, "-R2", "ohms", ohms);
        b.run_ms(400);
        let watts = pole(&b, "-R1").wave.expect("uma onda cortada").watts;
        let expected = dimmed(ohms);
        near(&format!("{ohms} Ω"), watts, expected, 0.02 * expected);
        assert!(watts < last, "mais resistência, menos luz");
        last = watts;
    }
}

/// A potência em R1 de um TRIAC e um DIAC como interruptores: a queda de 1,2 V, a do DIAC
/// disparado, a porta de 0,8 V e o condensador que se descarrega por ela.
fn dimmed(ohms: f64) -> f64 {
    const DT: f64 = 1e-6;
    const LOAD: f64 = 529.0;
    let (mut volts, mut on, mut energy) = (0.0_f64, false, 0.0);
    let mut before = 0.0_f64;
    let steps = (0.4 / DT) as usize;
    for i in 1..=steps {
        let t = i as f64 * DT;
        let mains = 230.0 * 2.0_f64.sqrt() * (std::f64::consts::TAU * 50.0 * t).sin();
        if on && (before > 0.0) != (mains > 0.0) {
            on = false;
        }
        before = mains;
        // Ligado, sobra a queda do TRIAC (cerca de 0,95 V a meio ampere).
        let across = if on { 0.95 * mains.signum() } else { mains };
        volts += DT * (across - volts) / ((ohms + LOAD) * 0.1e-6);
        if !on && volts.abs() >= 32.0 {
            on = true;
            // O DIAC larga com pouca corrente, já perto da queda dele e da porta.
            volts = volts.signum() * 25.0_f64.min(volts.abs());
        }
        if steps - i < 20_000 {
            let amps = if on { (mains - across) / LOAD } else { 0.0 };
            energy += amps * amps * LOAD * DT;
        }
    }
    energy / 0.02
}

/// O período é o tempo de R1 levar C1 do vale ao pico, mais a descarga, que é curta.
#[test]
fn o_unijuncao_oscila() {
    let mut b = oscillator();
    b.tick_ms = 10;
    let (mut falls, mut last) = (Vec::new(), 0.0_f64);
    let (mut most, mut least) = (0.0_f64, f64::INFINITY);
    for tick in 0..500 {
        b.run(1);
        let volts = pole(&b, "-C1").volts.dc;
        (most, least) = (most.max(volts), least.min(volts));
        // Uma descarga pode apanhar dois passos: conta-se quando passa a meio.
        if last >= 4.0 && volts < 4.0 {
            falls.push(tick as f64 * 0.01);
            least = volts;
        }
        last = volts;
    }
    assert!(falls.len() >= 4, "{falls:?}");
    let period = (falls[falls.len() - 1] - falls[0]) / (falls.len() - 1) as f64;
    // Pico: 0,6 da tensão na barra, mais a junção do emissor a 5 µA.
    let bar = 12.0 * 7000.0 / 7147.0;
    let peak = 0.6 * bar + 12.0 * 47.0 / 7147.0 + 0.02585 * (5e-6_f64 / 1e-12).ln();
    near("pico", most, peak, 0.1);
    let expected = root(0.0, 10.0, |t| {
        12.0 - (12.0 - least) * (-t / 1.0).exp() - peak
    });
    near("período", period, expected, 0.02);
}

#[test]
fn o_comparador_acende_o_led() {
    let mut b = comparator();
    for _ in 0..2 {
        b.run(3);
        assert!(!b.active("-V1"));
        b.press("-S1");
        b.run(3);
        assert!(b.active("-V1"));
        b.release("-S1");
    }
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_do_disparo() {
    let title = "Tirístores, luz e operacionais";
    let file = "Prova tirístores, luz e operacionais.toml";
    write_proof("tirístores, luz e operacionais", &proof(title, file, all()));
}
