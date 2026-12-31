//! A parte elétrica dos proporcionais: o cartão de valores pedidos, o solenoide que mostra o curso e
//! os amplificadores (FS412, FS420 e FS586 a FS588).
//!
//! As rampas e as correntes esperadas são contas feitas aqui, à parte do programa.

use super::aparelhos::choose;
use super::controle::{drive, out, potential, rig, CARD, PART};
use super::ensaio::{fluid, set};
use super::passivos::{everywhere, pole};
use crate::comum::bancada::{near, Bench};
use rustsimu_core::symbols::pneu::proporcionais::Mostra;
use rustsimu_core::symbols::proportional as shown;

const GROUND: i32 = 3024;
pub(super) const AMPLIFIER: &str = "1Y1";
pub(super) const ASKED: &str = "-U9";
pub(super) const POWER: &str = "-P9";

/// Um amplificador alimentado a 24 V, com `volts` no pedido.
pub(super) fn amplifier(b: &mut Bench, tipo: i32, tag: &str, volts: f64, at: (i32, i32)) {
    // Mais do que um na mesma folha: as fontes de cada um levam o número dele.
    let name = |start: &str| match tag {
        AMPLIFIER => start.to_string(),
        _ => format!("{start}{tag}"),
    };
    b.native(tipo, tag, at);
    potential(b, &name(POWER), 24.0, (0, -24), (tag, "24V"));
    potential(b, &name(ASKED), volts, (-60, 0), (tag, "w"));
    let ((x, y), zero) = (b.port(tag, "0V"), name("-M9"));
    b.native(GROUND, &zero, (x, y + 24));
    b.wire((tag, "0V"), (&zero, "0"));
}

/// O que se vê na régua de uma peça elétrica, de −1 a 1.
fn ruler(b: &Bench, tag: &str) -> f64 {
    shown::Shown::unpack(b.stroke(tag)).level
}

fn is(what: &str, read: f64, expected: f64) {
    near(what, read, expected, 1e-4);
}

const VALUES: [&str; 8] = [
    "value_1", "value_2", "value_3", "value_4", "value_5", "value_6", "value_7", "value_8",
];
const RAMPS: [&str; 4] = ["ramp_1", "ramp_2", "ramp_3", "ramp_4"];

fn card(mode: &str, values: &[f64], ramps: [f64; 4]) -> Bench {
    let mut b = rig(1156, &CARD, &["I1", "I2", "I3"]);
    choose(&mut b, PART, "card_mode", mode);
    for (key, value) in VALUES.into_iter().zip(values) {
        set(&mut b, PART, key, *value);
    }
    for (key, value) in RAMPS.into_iter().zip(ramps) {
        set(&mut b, PART, key, value);
    }
    set(&mut b, PART, "used", values.len() as f64);
    b
}

#[track_caller]
fn at(what: &str, b: &Bench, ms: u64, volts: f64) {
    everywhere(b, ms, |how, b| {
        is(&format!("{what} aos {ms} ms, {how}"), out(b), volts);
    });
}

/// FS412. Cada valor dura o tempo dele, e depois do último volta-se ao primeiro.
#[test]
fn cartao_por_tempo() {
    let mut b = card("time", &[2.5, 5.0, -7.5], [0.0; 4]);
    for (ms, volts) in [
        (100, 2.5),
        (900, 2.5),
        (1100, 5.0),
        (2900, -7.5),
        (3100, 2.5),
    ] {
        at("sem rampa", &b, ms, volts);
    }
    set(&mut b, PART, "dwell", 0.5);
    at("meio segundo cada um", &b, 700, 5.0);
    // Dois segundos por volt: de 0 a 2,5 V passa um segundo, e o tempo conta a rampa.
    let b = card("time", &[2.0, -2.0], [0.2, 0.1, 0.3, 0.4]);
    for (ms, volts) in [
        (200, 1.0),
        (400, 2.0),
        (900, 2.0),
        (1100, 1.0),
        (1200, 0.0),
        (1500, -1.0),
        (1900, -2.0),
        // De −2 a 0 V são 0,8 s; os 0,2 s que sobram dão 1 V.
        (2400, -1.0),
        (2800, 0.0),
        (2900, 0.5),
        (3000, 1.0),
    ] {
        at("com as quatro rampas", &b, ms, volts);
    }
    // Um centésimo de segundo e uma hora em cada valor.
    let mut b = card("time", &[1.0, 9.0], [0.0; 4]);
    set(&mut b, PART, "dwell", 3600.0);
    at("uma hora", &b, 2000, 1.0);
    set(&mut b, PART, "dwell", 0.01);
    b.tick_ms = 10;
    b.run(1);
    is("um centésimo", out(&b), 1.0);
    b.run(1);
    is("o centésimo seguinte", out(&b), 9.0);
}

/// Assim que chega a um, vai para o outro: 0 → 4 → −4 → 4 a 0,1 s/V.
#[test]
fn cartao_ao_chegar() {
    let b = card("arrival", &[4.0, -4.0], [0.1; 4]);
    for (ms, volts) in [
        (200, 2.0),
        (400, 4.0),
        (600, 2.0),
        (1000, -2.0),
        (1200, -4.0),
        (2100, 3.0),
    ] {
        at("ao chegar", &b, ms, volts);
    }
}

/// As três entradas dizem o valor em binário, e ligam a partir de 15 V.
#[test]
fn cartao_pelas_entradas() {
    let values = [0.0, 1.0, -2.0, 3.0, -4.0, 5.0, 10.0, -10.0];
    let b = card("inputs", &values, [0.0; 4]);
    for (chosen, volts) in values.into_iter().enumerate() {
        let mut b = b.reopened("toml");
        let inputs = [0, 1, 2].map(|k| if chosen >> k & 1 == 1 { 24.0 } else { 0.0 });
        drive(&mut b, &inputs);
        at(&format!("entradas em {chosen}"), &b, 100, volts);
        b.run(2);
        let seen = shown::Shown::unpack(b.stroke(PART));
        assert_eq!(usize::from(seen.chosen), chosen);
        is("régua", seen.level, volts / 10.0);
    }
    // O sinal entra e sai com a simulação a correr, e a rampa parte de onde ia.
    let mut b = card("inputs", &[0.0, 10.0], [0.1; 4]);
    b.tick_ms = 50;
    for (volts, ms, expected) in [
        (14.9, 300, 0.0),
        (15.0, 500, 5.0),
        (24.0, 300, 8.0),
        (0.0, 400, 4.0),
        (24.0, 1000, 10.0),
    ] {
        drive(&mut b, &[volts]);
        b.run_ms(ms);
        is(&format!("I1 a {volts} V"), out(&b), expected);
    }
}

/// Abaixo de 20 V não trabalha, e quando a alimentação volta recomeça do princípio.
#[test]
fn cartao_sem_alimentacao() {
    let mut b = card("time", &[2.0, 6.0], [0.0; 4]);
    b.run_ms(1500);
    is("segundo valor", out(&b), 6.0);
    set(&mut b, "-P1", "volts", 19.9);
    b.run_ms(200);
    is("com 19,9 V", out(&b), 0.0);
    assert!(!b.active(PART));
    set(&mut b, "-P1", "volts", 20.0);
    b.run_ms(300);
    is("com 20 V", out(&b), 2.0);
    assert!(b.active(PART));
}

/// FS420. A corrente sobe com a constante de tempo da bobina, e o curso com ela.
#[test]
fn solenoide_com_curso() {
    let circuit = |volts: f64| {
        let mut b = Bench::new(1);
        b.native(1157, PART, (300, 300));
        potential(&mut b, "-U1", volts, (0, -24), (PART, "A1"));
        let (x, y) = b.port(PART, "A2");
        b.native(GROUND, "-M1", (x, y + 24));
        b.wire((PART, "A2"), ("-M1", "0"));
        b
    };
    // Tensão, tensão e corrente nominais: a corrente e a parte do curso.
    for (volts, rated, amps) in [
        (0.0, 12.0, 0.125),
        (6.0, 12.0, 0.125),
        (12.0, 12.0, 0.125),
        (24.0, 12.0, 0.125),
        (12.0, 0.1, 0.001),
        (24.0, 400.0, 100.0),
    ] {
        let mut b = circuit(volts);
        set(&mut b, PART, "rated_volts", rated);
        set(&mut b, PART, "nominal_amps", amps);
        everywhere(&b, 500, |how, b| {
            let what = format!("{volts} V em {rated} V e {amps} A, {how}");
            let read = pole(b, PART).amps.dc.abs();
            let expected = volts / rated * amps;
            near(&what, read, expected, 1e-6 + expected * 0.005);
            let part = (volts / rated).min(1.0);
            // Sem corrente, a marca não se vê.
            assert_eq!(b.active(PART), part > 0.0, "{what}");
            if part > 0.0 {
                near(&what, ruler(b, PART), 2.0 * part - 1.0, 0.03);
            }
        });
    }
    // O degrau: 1 − e^(−t/T), com um segundo de constante de tempo.
    let mut b = circuit(12.0);
    set(&mut b, PART, "coil_time", 1000.0);
    b.tick_ms = 10;
    b.run_ms(500);
    let expected = 0.125 * (1.0 - (-0.5_f64).exp());
    near("a meio", pole(&b, PART).amps.dc.abs(), expected, 0.002);
    set(&mut b, "-U1", "volts", 0.0);
    b.run_ms(5000);
    near("desligado", pole(&b, PART).amps.dc.abs(), 0.0, 1e-3);
    // Com o mínimo, um centésimo de milissegundo, chega logo.
    let mut b = circuit(12.0);
    set(&mut b, PART, "coil_time", 0.01);
    b.tick_ms = 10;
    b.run(1);
    near("logo", pole(&b, PART).amps.dc.abs(), 0.125, 1e-3);
}

/// Onde ficou o carretel de uma válvula, lido no circuito de óleo ou de ar (%).
pub(super) fn spool(b: &Bench, tag: &str) -> f64 {
    let (sheet, id) = b.id_of(tag);
    let mut all = b.pages[sheet].doc.sim.fluids.carreteis_continuos(id as u32);
    all.next().expect("um carretel").posicao() * 100.0
}

fn amplified(tipo: i32, class: &str, volts: f64) -> Bench {
    let mut b = Bench::new(1);
    fluid(&mut b, class, "1V1", (300, 300));
    amplifier(&mut b, tipo, AMPLIFIER, volts, (300, 700));
    b
}

/// O que a válvula recebe: a corrente em parte da máxima, com o degrau e a que a alimentação deixa.
fn asked(volts: f64, jump: f64, supply: f64, ohms: f64, most: f64) -> f64 {
    let part = (volts.abs() / 10.0).min(1.0);
    let part = match part > 0.0 {
        true => jump / 100.0 + (1.0 - jump / 100.0) * part,
        false => 0.0,
    };
    volts.signum() * part.min(supply / ohms / most)
}

#[track_caller]
fn moves(what: &str, b: &Bench, expected: f64) {
    everywhere(b, 1000, |how, b| {
        near(
            &format!("{what}, {how}"),
            spool(b, "1V1"),
            expected * 100.0,
            0.2,
        );
    });
}

/// O que se mede nos três: a corrente máxima, a resistência e a alimentação mais baixa, com `volts`
/// de pedido.
fn limits(tipo: i32, class: &str, most: f64, volts: f64) {
    let name = |what: &str| format!("{tipo}, {what}");
    // 24 V em 1 Ω dão 24 A; em 10 kΩ, 2,4 mA.
    for (amps, ohms) in [
        (0.01, 1.0),
        (0.1, 128.0),
        (most, 1.0),
        (0.1, 1e4),
        (0.01, 1e4),
        (0.05, 1000.0),
    ] {
        let mut b = amplified(tipo, class, volts);
        set(&mut b, AMPLIFIER, "most_amps", amps);
        set(&mut b, AMPLIFIER, "supply_ohms", ohms);
        let part = asked(volts, 0.0, 24.0, ohms, amps);
        moves(&name(&format!("{amps} A em {ohms} Ω")), &b, part);
    }
    for (least, supply, works) in [
        (20.0, 24.0, true),
        (20.0, 19.9, false),
        (20.0, 20.0, true),
        (0.1, 15.0, true),
        (300.0, 24.0, false),
        (300.0, 300.0, true),
    ] {
        let mut b = amplified(tipo, class, volts);
        set(&mut b, AMPLIFIER, "least_volts", least);
        set(&mut b, POWER, "volts", supply);
        let part = if works { volts / 10.0 } else { 0.0 };
        moves(&name(&format!("{supply} V com {least} V")), &b, part);
        let mut b = b.reopened("toml");
        b.run(5);
        assert_eq!(b.active(AMPLIFIER), works);
    }
    // A corrente que a alimentação dá é a da resistência da ficha.
    let mut b = amplified(tipo, class, volts);
    b.run(5);
    let ohms = if tipo == 1158 { 128.0 } else { 100.0 };
    let all = b.pages[0].doc.sim.electric.branches[&b.id_of(AMPLIFIER).1].clone();
    let given = all[0].amps.dc.abs();
    near(&name("alimentação"), given, 24.0 / ohms, 1e-4);
}

/// FS586. O carretel vai para onde o pedido diz, dos dois lados, e a régua mostra onde ele está.
#[test]
fn solenoide_com_posicao_controlada() {
    for volts in [-12.0, -10.0, -2.5, 0.0, 5.0, 10.0] {
        let b = amplified(1158, "HPR43S", volts);
        let part = asked(volts, 0.0, 24.0, 128.0, 0.1);
        moves(&format!("{volts} V"), &b, part);
        let mut b = b.reopened("toml");
        b.run(10);
        near("régua", ruler(&b, AMPLIFIER), part, 0.03);
    }
    limits(1158, "HPR43S", 10.0, 6.0);
    // Com o carretel travado, a régua mostra onde está e não o que se pediu.
    let mut b = amplified(1158, "HPR43S", 5.0);
    b.run_ms(500);
    b.change(
        "1V1",
        rustsimu_core::editing::properties::Change::Fault("spool_stuck", true),
    );
    set(&mut b, ASKED, "volts", -8.0);
    b.run_ms(500);
    near("travado", ruler(&b, AMPLIFIER), 0.5, 0.03);
}

/// FS587. Só anda para um lado, e o degrau conta assim que há pedido.
#[test]
fn amplificador_de_um_canal() {
    for jump in [0.0, 10.0, 25.0] {
        for volts in [-5.0, 0.0, 0.1, 5.0, 10.0, 12.0] {
            let mut b = amplified(1159, "HPRE", volts);
            set(&mut b, AMPLIFIER, "jump", jump);
            let part = asked(volts, jump, 24.0, 100.0, 0.1).max(0.0);
            moves(&format!("{volts} V, degrau de {jump}%"), &b, part);
        }
    }
    limits(1159, "HPRE", 30.0, 6.0);
}

/// FS588. O sinal do pedido escolhe o canal: o positivo é o primeiro.
#[test]
fn amplificador_de_dois_canais() {
    for jump in [0.0, 10.0, 25.0] {
        for volts in [-12.0, -5.0, 0.0, 2.0, 10.0] {
            let mut b = amplified(1160, "HPR43F", volts);
            set(&mut b, AMPLIFIER, "jump", jump);
            let part = asked(volts, jump, 24.0, 100.0, 0.1);
            moves(&format!("{volts} V, degrau de {jump}%"), &b, part);
        }
    }
    limits(1160, "HPR43F", 30.0, 6.0);
    limits(1160, "HPR43F", 30.0, -6.0);
    let mut b = amplified(1160, "HPR43F", -5.0);
    b.run_ms(500);
    near("régua", ruler(&b, AMPLIFIER), -0.5, 0.03);
    near(
        "marca da válvula",
        Mostra::do_numero(b.stroke("1V1")).marca,
        -0.5,
        0.03,
    );
}
