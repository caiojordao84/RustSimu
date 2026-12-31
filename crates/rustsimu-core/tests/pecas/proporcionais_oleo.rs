//! As válvulas proporcionais de óleo, as duas de alavanca e a bomba (FS130 e FS232 a FS241).
//!
//! Cada peça escreve aqui a conta dela, em bar e l/min, com o que o amplificador lhe pede. As
//! pressões vêm de `bloqueio_oleo/conta.rs`, que não sabe do programa.

use crate::bloqueio_oleo::conta::{case, valve, At, Case, Flow, Settings, Valve};
use crate::circuito_oleo::{
    self as oil, opening, reads, root, settles, value, Bar, End, Out, Setting,
};
use crate::comum::bancada::{near, Bench};
use crate::ensaio::{set, PART};
use crate::pressao_oleo::nozzle;
use crate::proporcionais::{amplifier, spool, AMPLIFIER, ASKED};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params;
use rustsimu_core::symbols::params::actuators::{DISPLACEMENT, LEAKAGE};
use rustsimu_core::symbols::params::flow::PRESSURE_BAND;
use rustsimu_core::symbols::params::oil_flow::{CHECK_RESISTANCE, TRANSITION, VALVE_LEAKAGE};
use rustsimu_core::symbols::params::oil_supply::{MAX_PRESSURE, RESISTANCE};
use rustsimu_core::symbols::params::proportional as p;
use rustsimu_core::symbols::pneu::proporcionais::Mostra;
use End::{Hose, Pump, Shut, Tank};

/// O amplificador de cada maneira de comandar.
const POSITION: i32 = 1158;
const ONE: i32 = 1159;
const TWO: i32 = 1160;

/// Uma válvula com o amplificador dela, e `volts` no pedido.
fn driven(
    class: &'static str,
    tipo: i32,
    volts: f64,
    model: fn(&Settings, &At) -> Vec<Flow>,
    cases: &[Case],
) -> Valve {
    Valve {
        besides: Some(Box::new(move |b| {
            amplifier(b, tipo, AMPLIFIER, volts, (300, 700))
        })),
        ..valve(class, model, cases)
    }
}

/// O pedido, de −1 a 1.
fn asked(s: &Settings) -> f64 {
    let items = &s.0.pages[0].doc.items;
    let source = items.iter().find(|i| i.tag == ASKED);
    source.map_or(0.0, |i| params::number(i, "volts").unwrap() / 10.0)
}

/// Uma aresta do carretel, com ele a `along` do centro para o lado que a abre.
fn edge(s: &Settings, at: &At, ways: [&'static str; 2], along: f64, overlap: &str) -> Flow {
    let start = s.n(overlap) / 100.0;
    let part = ((along - start) / (1.0 - start)).clamp(0.0, 1.0);
    let part = match s.chosen(p::GROOVE) {
        p::TRIANGULAR => part * part,
        _ => part,
    };
    at.q(ways, s.n(RESISTANCE), part)
}

fn four_three(s: &Settings, at: &At, x: f64, to_tank: &str) -> Vec<Flow> {
    let leak = s.n(VALVE_LEAKAGE);
    let ways = [
        (["P", "A"], x, p::OVERLAP[0]),
        (["B", "T"], x, to_tank),
        (["P", "B"], -x, p::OVERLAP[0]),
        (["A", "T"], -x, to_tank),
    ];
    let open = ways.map(|(ways, along, overlap)| edge(s, at, ways, along, overlap));
    open.into_iter()
        .chain(ways.map(|(ways, ..)| at.leak(ways, leak)))
        .collect()
}

const TO_A: Case = case(
    "de P para A",
    &[
        ("P", Pump(10.0, 200.0)),
        ("T", Tank),
        ("A", Hose(0.5)),
        ("B", Pump(6.0, 100.0)),
    ],
    0,
);
const TO_B: Case = case(
    "de P para B",
    &[
        ("P", Pump(10.0, 200.0)),
        ("T", Tank),
        ("A", Pump(6.0, 100.0)),
        ("B", Hose(0.5)),
    ],
    0,
);

/// Os dois lados e o centro, cada ajuste no mínimo e no máximo, e com o carretel travado ao centro.
fn directional(class: &'static str, tipo: i32, model: fn(&Settings, &At) -> Vec<Flow>) {
    for (volts, case) in [(6.0, TO_A), (-6.0, TO_B), (10.0, TO_A), (0.0, TO_A)] {
        driven(class, tipo, volts, model, &[case]).prove();
    }
    let turned = |volts: f64| driven(class, tipo, volts, model, &[]);
    for groove in ["rectangular", p::TRIANGULAR] {
        let mut b = turned(4.0).rig(TO_A.ends);
        b.change(PART, Change::Param(p::GROOVE, groove.into()));
        let expected = turned(4.0).expected(&b, TO_A.ends);
        settles(&format!("{class} {groove}"), &b, 1000, &expected);
    }
    stuck(class, tipo);
}

/// Travado, o carretel fica onde estava, com o pedido a mudar e a alimentação a faltar. Destravado,
/// vai para onde se pede.
fn stuck(class: &'static str, tipo: i32) {
    let mut b = oil::rig(class, TO_A.ends);
    amplifier(&mut b, tipo, AMPLIFIER, 7.0, (300, 700));
    b.run_ms(1000);
    near(class, spool(&b, PART), 70.0, 0.2);
    b.change(PART, Change::Fault(p::STUCK, true));
    for volts in [2.0, 0.0, 10.0] {
        set(&mut b, ASKED, "volts", volts);
        b.run_ms(500);
        near(&format!("{class} travado"), spool(&b, PART), 70.0, 0.2);
    }
    b.change(PART, Change::Fault(p::STUCK, false));
    b.run_ms(500);
    near(class, spool(&b, PART), 100.0, 0.2);
    set(&mut b, "-P9", "volts", 0.0);
    b.run_ms(500);
    near(
        &format!("{class} sem alimentação"),
        spool(&b, PART),
        0.0,
        0.2,
    );
}

/// FS232.
#[test]
fn direcional_de_resposta_rapida() {
    let model = |s: &Settings, at: &At| four_three(s, at, asked(s), p::OVERLAP[0]);
    directional("HPR43S", POSITION, model);
}

/// FS233.
#[test]
fn direcional_de_centro_fechado() {
    let model = |s: &Settings, at: &At| four_three(s, at, asked(s), p::OVERLAP[0]);
    directional("HPR43F", TWO, model);
}

/// FS234. Ao centro, A e B já descarregam um pouco para T.
#[test]
fn direcional_que_descarrega_ao_centro() {
    let model = |s: &Settings, at: &At| four_three(s, at, asked(s), p::OVERLAP[1]);
    directional("HPR43T", TWO, model);
}

/// Quanto demora o carretel: 63 % do caminho numa constante de tempo.
#[test]
fn o_carretel_nao_salta() {
    for (class, tipo, lag) in [
        ("HPR43S", POSITION, 0.004),
        ("HPR43F", TWO, 0.020),
        ("HPR43T", TWO, 0.020),
        ("HPRE", ONE, 0.020),
    ] {
        let ends: &[(&str, End)] = match class {
            "HPRE" => &[("A", Pump(10.0, 200.0)), ("B", Tank)],
            _ => TO_A.ends,
        };
        let mut b = oil::rig(class, ends);
        amplifier(&mut b, tipo, AMPLIFIER, 0.0, (300, 700));
        b.tick_ms = 10;
        b.run_ms(200);
        set(&mut b, ASKED, "volts", 10.0);
        // O pedido chega à válvula no passo seguinte ao da parte elétrica.
        b.run(1);
        let from = spool(&b, PART);
        b.run(1);
        let expected = 100.0 - (100.0 - from) * (-0.01_f64 / lag).exp();
        near(class, spool(&b, PART), expected, 0.5);
    }
}

/// FS235. A saída é a mesma restrição, que abre com a corrente.
#[test]
fn estranguladora() {
    let model = |s: &Settings, at: &At| {
        vec![
            edge(s, at, ["A", "B"], asked(s).max(0.0), p::OVERLAP[0]),
            at.leak(["A", "B"], s.n(VALVE_LEAKAGE)),
        ]
    };
    const FORWARD: Case = case(
        "de A para B",
        &[("A", Pump(10.0, 200.0)), ("B", Hose(0.5))],
        0,
    );
    const BACKWARD: Case = case(
        "de B para A",
        &[("B", Pump(10.0, 200.0)), ("A", Hose(0.5))],
        0,
    );
    for volts in [-5.0, 0.0, 1.0, 5.0, 10.0] {
        driven("HPRE", ONE, volts, model, &[FORWARD, BACKWARD]).prove();
    }
    stuck_throttle();
}

fn stuck_throttle() {
    const ENDS: &[(&str, End)] = &[("A", Pump(10.0, 200.0)), ("B", Hose(0.5))];
    let mut b = oil::rig("HPRE", ENDS);
    amplifier(&mut b, ONE, AMPLIFIER, 7.0, (300, 700));
    b.run_ms(500);
    b.change(PART, Change::Fault(p::STUCK, true));
    set(&mut b, ASKED, "volts", 0.0);
    b.run_ms(500);
    near("travada", spool(&b, PART), 70.0, 0.2);
    reads("travada", &b, &[(Out("B"), 10.0)]);
}

/// A pressão pedida, em bar: a do mínimo com pedido zero e a do máximo com 10 V.
fn wanted(s: &Settings) -> f64 {
    let unit = if s.0.pages[0].doc.items[0].qet_type.as_deref() == Some("HPRR3") {
        1.0
    } else {
        10.0
    };
    let [least, most] = p::SET.map(|key| s.n(key) * unit);
    let from = match unit == 1.0 {
        true => s.n(p::LEAST_CURRENT) / 100.0,
        false => 0.0,
    };
    let part = match from < 1.0 {
        true => ((asked(s) - from) / (1.0 - from)).clamp(0.0, 1.0),
        false => 0.0,
    };
    least + (most - least) * part
}

/// Os pedidos em que se provam as de pressão, um deles fora da gama.
const ASKS: [f64; 4] = [0.0, 3.0, 10.0, 12.0];

/// FS236. A pressão conta-se contra T.
#[test]
fn limitadora() {
    let model = |s: &Settings, at: &At| {
        let open = opening(at.p("P") - at.p("T") - wanted(s), s.bar(PRESSURE_BAND));
        vec![at.q(["P", "T"], s.n(RESISTANCE), open)]
    };
    const RELIEVING: Case = case("a descarregar", &[("P", Pump(10.0, 300.0)), ("T", Tank)], 0);
    const BACKED: Case = case(
        "com pressão em T",
        &[("P", Pump(10.0, 300.0)), ("T", Hose(0.2))],
        0,
    );
    const QUIET: Case = case(
        "abaixo do ajuste",
        &[("P", Pump(10.0, 20.0)), ("T", Tank)],
        0,
    );
    for volts in ASKS {
        driven("HPRL", ONE, volts, model, &[RELIEVING, BACKED, QUIET]).prove();
    }
}

/// FS237. A do piloto conta-se contra o dreno, e por ele sai o óleo de um bocal de 0,5 mm.
#[test]
fn limitadora_pilotada() {
    let model = |s: &Settings, at: &At| {
        let open = opening(at.p("P") - at.p("Y") - wanted(s), s.bar(PRESSURE_BAND));
        vec![
            at.q(["P", "T"], s.n(RESISTANCE), open),
            at.q(["P", "Y"], 1.0, nozzle(0.5) * open),
        ]
    };
    const RELIEVING: Case = case(
        "a descarregar",
        &[("P", Pump(10.0, 300.0)), ("T", Hose(0.2)), ("Y", Tank)],
        0,
    );
    const BACKED: Case = case(
        "com pressão no dreno",
        &[("P", Pump(10.0, 300.0)), ("T", Tank), ("Y", Hose(200.0))],
        0,
    );
    for volts in ASKS {
        driven("HPRLP", ONE, volts, model, &[RELIEVING, BACKED]).prove();
    }
}

/// FS238. Enche A até ao pedido, e deixa sair o que a carga empurra a mais.
#[test]
fn redutora_de_3_vias() {
    let model = |s: &Settings, at: &At| {
        let band = s.n(PRESSURE_BAND);
        let over = at.p("A") - at.p("T") - wanted(s);
        let resistance = s.n(RESISTANCE);
        vec![
            at.q(["P", "A"], resistance, 1.0 - opening(over, band)),
            at.q(
                ["A", "T"],
                resistance,
                opening(over - band - s.n(TRANSITION), band),
            ),
        ]
    };
    const REDUCING: Case = case(
        "a regular",
        &[("P", Pump(10.0, 150.0)), ("A", Hose(5.0)), ("T", Tank)],
        0,
    );
    const PUSHED: Case = case(
        "a carga empurra",
        &[
            // Mais do que o maior ajuste: o óleo de A não entra na bomba.
            ("P", Pump(10.0, 400.0)),
            ("A", Pump(5.0, 300.0)),
            ("T", Tank),
        ],
        0,
    );
    for volts in [0.0, 1.0, 5.0, 10.0] {
        driven("HPRR3", ONE, volts, model, &[REDUCING, PUSHED]).prove();
    }
}

/// FS239. O que sobra em A sai devagar pelo bocal do piloto, para o dreno.
#[test]
fn redutora_pilotada() {
    let model = |s: &Settings, at: &At| {
        let band = s.bar(PRESSURE_BAND);
        let over = at.p("A") - at.p("Y") - wanted(s);
        vec![
            at.q(["P", "A"], s.n(RESISTANCE), 1.0 - opening(over, band)),
            at.q(["A", "Y"], 1.0, nozzle(0.5) * opening(over - band, band)),
        ]
    };
    const REDUCING: Case = case(
        "a regular",
        &[("P", Pump(10.0, 150.0)), ("A", Hose(5.0)), ("Y", Tank)],
        0,
    );
    const PUSHED: Case = case(
        "a carga empurra",
        &[
            ("P", Pump(10.0, 400.0)),
            ("A", Pump(1.0, 300.0)),
            ("Y", Tank),
        ],
        0,
    );
    for volts in ASKS {
        driven("HPRR2", ONE, volts, model, &[REDUCING, PUSHED]).prove();
    }
}

/// O que se vê numa válvula de pressão: a marca no pedido e quanto está aberta.
#[test]
fn o_desenho_segue_a_pressao() {
    let drawn = |b: &Bench| Mostra::do_numero(b.stroke(PART));
    let mut b = oil::rig("HPRL", &[("P", Pump(10.0, 300.0)), ("T", Tank)]);
    amplifier(&mut b, ONE, AMPLIFIER, 5.0, (300, 700));
    b.run_ms(1000);
    // 50 bar de ajuste e 20 de faixa: a abertura em que 10 l/min pedem essa pressão.
    let bar = root([50.0, 70.0], |bar| {
        10.0 - (bar / 0.1_f64).sqrt() * opening(bar - 50.0, 20.0)
    });
    reads("a descarregar", &b, &[(Bar("P"), bar)]);
    near("marca", drawn(&b).marca, 0.5, 0.03);
    near("abertura", drawn(&b).outra, (bar - 50.0) / 20.0, 0.03);
    // A redutora: enche, segura e esvazia.
    for (load, house) in [(Hose(5.0), 2), (Shut, 1), (Pump(5.0, 300.0), 0)] {
        let ends = [("P", Pump(10.0, 150.0)), ("A", load), ("T", Tank)];
        let mut b = oil::rig("HPRR3", &ends);
        amplifier(&mut b, ONE, AMPLIFIER, 5.0, (300, 700));
        b.run_ms(2000);
        assert_eq!(drawn(&b).casa, house, "redutora");
    }
}

/// FS130. O caudal pelo pedido, com carga, em cada modo.
#[test]
fn bomba() {
    // Deslocamento em cm³, rotações por minuto e razões de vazão.
    fn flow(changes: &[Setting], by_speed: bool, part: f64) -> f64 {
        let n = |key: &str, sheet: f64| value(changes, key, sheet);
        let turns = [n(p::SPEED[0], 0.0), n(p::SPEED[1], 1320.0)];
        let ratio = [n(p::PART[0], 0.0), n(p::PART[1], 1.0)];
        let between = |[from, to]: [f64; 2]| from + (to - from) * part;
        let (turns, ratio) = match by_speed {
            true => (between(turns), ratio[1]),
            false => (turns[1], between(ratio)),
        };
        n(DISPLACEMENT, 1.6) / 1000.0 * turns * ratio
    }
    let table: &[&[Setting]] = &[
        &[],
        &[(DISPLACEMENT, 0.1)],
        &[(DISPLACEMENT, 10.0)],
        &[(DISPLACEMENT, 5000.0), (p::SPEED[1], 5.0)],
        &[(p::SPEED[0], 500.0)],
        &[(p::SPEED[0], 1320.0)],
        &[(p::SPEED[0], 5000.0), (DISPLACEMENT, 0.5)],
        &[(p::SPEED[1], 0.0)],
        &[(p::SPEED[1], 5000.0)],
        &[(p::PART[0], 0.25)],
        &[(p::PART[0], 1.0)],
        &[(p::PART[1], 0.0)],
        &[(p::PART[1], 0.5)],
        &[(MAX_PRESSURE, 0.01)],
        &[(MAX_PRESSURE, 40.0)],
        &[(LEAKAGE, 0.02)],
        &[(LEAKAGE, 10.0)],
    ];
    for by_speed in [false, true] {
        for volts in [0.0, 5.0, 10.0] {
            for changes in table {
                let ends = [("P", Hose(0.5)), ("S", Tank)];
                let mut b = oil::rig("HBPR", &ends);
                amplifier(&mut b, ONE, AMPLIFIER, volts, (300, 700));
                b.doc(0).items[0].set_fluid_links(AMPLIFIER, "");
                let mode = if by_speed {
                    p::BY_SPEED
                } else {
                    "displacement"
                };
                b.change(PART, Change::Param(p::PUMP_MODE, mode.into()));
                oil::with(&mut b, changes);
                let lpm = flow(changes, by_speed, volts / 10.0);
                let most = value(changes, MAX_PRESSURE, 6.0) * 10.0;
                let leak = value(changes, LEAKAGE, 0.0);
                let [bar, lpm] = crate::bombas::simple(lpm, most, leak, 0.5);
                let what = format!("bomba {mode}, {volts} V, {changes:?}");
                settles(&what, &b, 1000, &[(Bar("P"), bar), (Out("P"), lpm)]);
            }
        }
    }
    // O pedido entra e sai com a bomba a trabalhar.
    let mut b = oil::rig("HBPR", &[("P", Hose(0.5)), ("S", Tank)]);
    amplifier(&mut b, ONE, AMPLIFIER, 0.0, (300, 700));
    b.doc(0).items[0].set_fluid_links(AMPLIFIER, "");
    for part in [0.0, 1.0, 0.4, 0.0] {
        set(&mut b, ASKED, "volts", 10.0 * part);
        b.run_ms(1000);
        reads("a seguir o pedido", &b, &[(Out("P"), 2.112 * part)]);
    }
}

/// FS240. Ao centro, o óleo de P1 volta a T1; para um lado ou para o outro, o de P2 vai a A ou a B, e
/// a outra descarrega em T2.
fn lever_at(at: f64) {
    fn model(s: &Settings, at: &At) -> Vec<Flow> {
        let x = s.n(p::LEVER) / 100.0;
        let [idle, feeds, drains] = p::WAYS.map(|key| s.n(key));
        let leak = s.n(VALVE_LEAKAGE);
        let gaps = [["P2", "A"], ["P2", "B"], ["A", "T2"], ["B", "T2"]];
        // A retenção e a abertura vêm uma a seguir à outra: somam-se as resistências.
        let fed = |out, open: f64| match open > 0.0 {
            true => at.check(
                ["P2", out],
                s.n(CHECK_RESISTANCE) + feeds / (open * open),
                1.0,
            ),
            false => ("P2", out, 0.0),
        };
        let mut all = vec![
            at.q(["P1", "T1"], idle, 1.0 - x.abs()),
            fed("A", x),
            at.q(["B", "T2"], drains, x.max(0.0)),
            fed("B", -x),
            at.q(["A", "T2"], drains, (-x).max(0.0)),
        ];
        all.extend(gaps.map(|ways| at.leak(ways, leak)));
        all
    }
    const ENDS: &[(&str, End)] = &[
        ("P1", Pump(8.0, 200.0)),
        ("T1", Tank),
        ("P2", Pump(10.0, 200.0)),
        ("T2", Tank),
        ("A", Hose(0.5)),
        ("B", Pump(6.0, 100.0)),
    ];
    let lever = valve("HPRM", model, &[]);
    let start = (p::LEVER, at);
    let b = lever.measure(&format!("alavanca a {at}%"), ENDS, &[start]);
    near(
        "marca",
        Mostra::do_numero(b.stroke(PART)).marca,
        at / 100.0,
        0.03,
    );
    for key in [p::WAYS[0], p::WAYS[1], p::WAYS[2], CHECK_RESISTANCE] {
        for value in [1e-6, 1000.0] {
            let what = format!("alavanca a {at}%, {key} a {value}");
            lever.measure(&what, ENDS, &[start, (key, value)]);
        }
    }
    for value in [0.0, 10.0] {
        let what = format!("alavanca a {at}%, fuga de {value}");
        lever.measure(&what, ENDS, &[start, (VALVE_LEAKAGE, value)]);
    }
    let mut b = lever.rig(ENDS);
    set(&mut b, PART, p::LEVER, at);
    let expected = lever.expected(&b, ENDS);
    settles(&format!("alavanca a {at}%"), &b, 2000, &expected);
}

#[test]
fn seis_vias_ao_centro() {
    lever_at(0.0);
}

#[test]
fn seis_vias_para_a() {
    lever_at(30.0);
}

#[test]
fn seis_vias_toda_para_a() {
    lever_at(100.0);
}

#[test]
fn seis_vias_para_b() {
    lever_at(-50.0);
}

#[test]
fn seis_vias_toda_para_b() {
    lever_at(-100.0);
}

/// O que se liga ao bloco: a carga em A1 e A2, e B1 e B2 ao reservatório.
fn block(p: End, loads: [End; 2]) -> Bench {
    oil::rig(
        "HPRLS",
        &[
            ("P", p),
            ("T", Tank),
            ("LS", Shut),
            ("A1", loads[0]),
            ("B1", Tank),
            ("A2", loads[1]),
            ("B2", Tank),
        ],
    )
}

/// Põe as alavancas de um bloco (%), como na janela dele.
pub(super) fn levers(b: &mut Bench, at: [i32; 2]) {
    for (k, percent) in at.into_iter().enumerate() {
        let id = b.id_of(PART).1;
        rustsimu_core::sim::set_drive_direction(b.doc(0), id, k as u8);
        crate::ensaio::regulate(b, f64::from(percent));
    }
}

/// FS241. O caudal de cada secção vem só da alavanca dela, seja qual for a carga, enquanto a bomba
/// tiver com que; e a linha LS tem a pressão da maior.
#[test]
fn bloco_com_sensor_de_carga() {
    for most in [0.1, 10.0, 20.0] {
        for (at, loads) in [
            ([0, 0], [0.5, 0.5]),
            ([50, 0], [0.5, 0.5]),
            ([100, 100], [0.05, 0.2]),
            ([100, 25], [0.2, 0.05]),
            ([25, 100], [0.2, 0.05]),
        ] {
            let mut b = block(Pump(60.0, 200.0), loads.map(Hose));
            set(&mut b, PART, p::SECTION_FLOW, most);
            levers(&mut b, at);
            b.run_ms(3000);
            let lpm = at.map(|percent| most * f64::from(percent) / 100.0);
            let what = format!("{most} l/min, alavancas {at:?}");
            for (port, lpm) in ["A1", "A2"].into_iter().zip(lpm) {
                // O compensador perde uns centésimos da queda para se manter aberto.
                near(
                    &format!("{what}: {port}"),
                    -b.lpm_at(PART, port),
                    lpm,
                    lpm * 0.04 + 0.02,
                );
            }
            let bar = |k: usize| loads[k] * lpm[k] * lpm[k];
            let read = b.oil_bar(PART, "LS");
            near(
                &format!("{what}: LS"),
                read,
                bar(0).max(bar(1)),
                bar(0).max(bar(1)) * 0.1 + 0.3,
            );
        }
    }
    // Para o outro lado, o óleo vai a B.
    let mut b = block(Pump(60.0, 200.0), [Hose(0.5), Hose(0.5)]);
    levers(&mut b, [-60, 0]);
    b.run_ms(3000);
    near("para B1", -b.lpm_at(PART, "B1"), 6.0, 0.25);
    near("A1 parada", b.lpm_at(PART, "A1"), 0.0, 0.02);
}

/// Os pilotos do bloco: abaixo de 5 bar não mexem, e a 25 levam o carretel ao fim.
#[test]
fn bloco_com_pilotos() {
    for (port, bar, part, out) in [
        ("X11", 4.0, 0.0, "A1"),
        ("X11", 15.0, 0.5, "A1"),
        ("X11", 40.0, 1.0, "A1"),
        ("X12", 15.0, 0.5, "B1"),
        ("X21", 15.0, 0.5, "A2"),
        ("X22", 40.0, 1.0, "B2"),
    ] {
        let mut ends = vec![("P", Pump(60.0, 200.0)), ("T", Tank), ("LS", Shut)];
        ends.extend(
            ["A1", "B1", "A2", "B2"].map(|way| (way, if way == out { Hose(0.2) } else { Tank })),
        );
        ends.push((port, Pump(1.0, bar)));
        let mut b = oil::rig("HPRLS", &ends);
        b.run_ms(3000);
        let what = format!("{bar} bar em {port}");
        near(&what, -b.lpm_at(PART, out), 10.0 * part, 0.5 * part + 0.02);
    }
}
