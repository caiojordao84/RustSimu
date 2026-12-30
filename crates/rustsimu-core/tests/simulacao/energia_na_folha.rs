//! Condensadores, bobinas e transformadores na folha: os ensaios C11 a C20 e C58 de
//! `Lote-C-criterios.md`, a vários ritmos da simulação.
//!
//! Os valores esperados são os do documento ou os das fórmulas escritas ao lado.

use crate::comum::bancada::{near, LAMP};
use crate::ondas::{turn, within};
use crate::rede::Net;
use rustsimu_core::model::network::Level;
use rustsimu_core::model::{Potential, ProjectPage, SchematicItem};
use rustsimu_core::symbols::params;
use std::f64::consts::{FRAC_1_SQRT_2, SQRT_2, TAU};

const SOURCE: i32 = 3021;
const RESISTOR: i32 = 1050;
const CAPACITOR: i32 = 1080;
const POLARIZED: i32 = 1081;
const COIL: i32 = 1082;
const RELAY: i32 = 9000;
const SWITCH: i32 = 8000;
const PWM: i32 = 3032;
const GENERATOR: i32 = 3035;
const DIODE: i32 = 3016;
const PHASE: i32 = 3027;
const NEUTRAL: i32 = 3001;
const TRANSFORMER: i32 = 3012;
const AC: f64 = 0.005;

type Part<'a> = (i32, &'a str, &'a str, &'a [usize]);

/// Um circuito com estes ajustes, parado no princípio.
fn net(parts: &[Part], changes: &[(&str, &'static str, &str)], ms: u64) -> Net {
    let mut net = Net::new(parts);
    for &(tag, key, value) in changes {
        net.set(tag, key, value);
    }
    net.0.tick_ms = ms;
    restart(&mut net);
    net
}

fn restart(net: &mut Net) {
    net.0.doc(0).sim.reset();
}

fn wait(net: &mut Net, ms: u64) {
    assert_eq!(ms % net.0.tick_ms, 0);
    net.0.run((ms / net.0.tick_ms) as usize);
}

fn degrees(level: Level) -> f64 {
    level.im.atan2(level.re).to_degrees()
}

/// Uma impedância ou uma tensão complexa.
type Z = (f64, f64);

fn mul((a, b): Z, (c, d): Z) -> Z {
    (a * c - b * d, a * d + b * c)
}

fn over(a: Z, (c, d): Z) -> Z {
    let n = c * c + d * d;
    mul(a, (c / n, -d / n))
}

fn plus((a, b): Z, (c, d): Z) -> Z {
    (a + c, b + d)
}

fn size((a, b): Z) -> f64 {
    a.hypot(b)
}

#[test]
fn c11_em_serie_e_em_paralelo() {
    let mut n = net(
        &[
            (SOURCE, "-G1", "12", &[1, 0]),
            (RESISTOR, "-R1", "1k", &[1, 2]),
            (CAPACITOR, "-C1", "", &[2, 3]),
            (CAPACITOR, "-C2", "", &[3, 0]),
        ],
        &[("-C1", "farads", "10"), ("-C2", "farads", "20")],
        50,
    );
    wait(&mut n, 500);
    within("10 µF", n.pole("-C1").volts.dc, 8.0, AC);
    within("20 µF", n.pole("-C2").volts.dc, 4.0, AC);
    let mut n = net(
        &[
            (SOURCE, "-G1", "12", &[1, 0]),
            (RESISTOR, "-R1", "1k", &[1, 2]),
            (CAPACITOR, "-C1", "", &[2, 0]),
            (CAPACITOR, "-C2", "", &[2, 0]),
        ],
        &[("-C1", "farads", "10"), ("-C2", "farads", "20")],
        10,
    );
    wait(&mut n, 30);
    let rise = 1.0 - (-1.0_f64).exp();
    within("τ dos dois juntos", n.pole("-C1").volts.dc, 12.0 * rise, AC);
}

#[test]
fn c12_a_carga_nao_depende_do_ritmo() {
    for ms in [5, 10, 20, 50, 100] {
        let mut n = net(
            &[
                (SOURCE, "-G1", "10", &[1, 0]),
                (RESISTOR, "-R1", "1 kΩ", &[1, 2]),
                (CAPACITOR, "-C1", "", &[2, 0]),
            ],
            &[("-C1", "farads", "100")],
            ms,
        );
        wait(&mut n, 100);
        let (c, r) = (n.pole("-C1"), n.pole("-R1"));
        within("τ", c.volts.dc, 6.32121, AC);
        within("corrente", c.amps.dc, 3.67879e-3, AC);
        within("a mesma na resistência", r.amps.dc, c.amps.dc, 1e-6);
        wait(&mut n, 400);
        within("5 τ", n.pole("-C1").volts.dc, 9.93262, AC);
    }
}

#[test]
fn c13_a_descarga_parte_da_tensao_inicial() {
    for ms in [10, 50, 100] {
        let mut n = net(
            &[
                (CAPACITOR, "-C1", "", &[1, 0]),
                (RESISTOR, "-R1", "1 kΩ", &[1, 0]),
            ],
            &[("-C1", "farads", "100"), ("-C1", "start_volts", "10")],
            ms,
        );
        wait(&mut n, 100);
        within("τ", n.pole("-C1").volts.dc, 3.67879, AC);
        within("sai do condensador", n.pole("-C1").amps.dc, -3.67879e-3, AC);
    }
}

#[test]
fn c14_a_corrente_de_uma_bobina_sobe_aos_poucos() {
    let circuit = |winding: &str, ms| {
        net(
            &[
                (SOURCE, "-G1", "10", &[1, 0]),
                (RESISTOR, "-R1", "100", &[1, 2]),
                (COIL, "-L1", "", &[2, 0]),
            ],
            &[("-L1", "winding", winding)],
            ms,
        )
    };
    let mut n = circuit("0", 1);
    wait(&mut n, 1);
    within("τ", n.pole("-L1").amps.dc, 63.212e-3, AC);
    wait(&mut n, 20);
    within("no fim", n.pole("-L1").amps.dc, 0.1, AC);
    near("sem resistência", n.pole("-L1").volts.dc, 0.0, 1e-5);
    let mut n = circuit("25", 100);
    wait(&mut n, 100);
    within("com a do fio", n.pole("-L1").amps.dc, 10.0 / 125.0, AC);
    within("e a queda nela", n.pole("-L1").volts.dc, 2.0, AC);
}

#[test]
fn c16_filtro_rc() {
    for ms in [10, 50, 100] {
        let mut n = net(
            &[
                (GENERATOR, "-G1", "", &[1, 0]),
                (RESISTOR, "-R1", "1k", &[1, 2]),
                (CAPACITOR, "-C1", "", &[2, 0]),
            ],
            &[
                ("-G1", "amplitude", &SQRT_2.to_string()),
                ("-G1", "hz", "159.155"),
            ],
            ms,
        );
        wait(&mut n, 200);
        let (c, r) = (n.pole("-C1"), n.pole("-R1"));
        assert!(c.wave.is_none(), "é um seno");
        within("no condensador", c.volts.shown(), FRAC_1_SQRT_2, AC);
        within("na resistência", r.volts.shown(), FRAC_1_SQRT_2, AC);
        let input = degrees(c.volts + r.volts);
        near("fase", turn(degrees(c.volts), input), -45.0, 1.0);
        near("fase", turn(degrees(r.volts), input), 45.0, 1.0);
        near("não gasta", c.watts(), 0.0, 1e-5);
    }
}

#[test]
fn c17_ressonancia_em_serie() {
    for (hz, amps) in [("159.155", 0.1), ("100", 0.0103_7)] {
        // I = U / |R + j(ωL − 1/ωC)|.
        let w = TAU * hz.parse::<f64>().unwrap();
        let expected = 1.0 / 10.0_f64.hypot(w * 0.1 - 1.0 / (w * 10e-6));
        near("a conta à parte", expected, amps, amps * 0.01);
        for ms in [50, 100] {
            let mut n = net(
                &[
                    (GENERATOR, "-G1", "", &[1, 0]),
                    (RESISTOR, "-R1", "10", &[1, 2]),
                    (COIL, "-L1", "", &[2, 3]),
                    (CAPACITOR, "-C1", "", &[3, 0]),
                ],
                &[
                    ("-G1", "amplitude", &SQRT_2.to_string()),
                    ("-G1", "hz", hz),
                    ("-L1", "winding", "0"),
                    ("-C1", "farads", "10"),
                ],
                ms,
            );
            wait(&mut n, 400);
            let (l, c) = (n.pole("-L1"), n.pole("-C1"));
            within("corrente", l.amps.shown(), expected, AC);
            within("bobina", l.volts.shown(), expected * w * 0.1, AC);
            let opposite = turn(degrees(l.volts), degrees(c.volts)).abs();
            near("em oposição", opposite, 180.0, 1.0);
        }
    }
}

#[test]
fn c18_ressonancia_em_paralelo() {
    // Com a fonte em zero, a corrente da bobina começa com uma parte contínua, que um pouco de
    // resistência no fio gasta.
    let mut n = net(
        &[
            (GENERATOR, "-G1", "", &[1, 0]),
            (RESISTOR, "-R1", "1k", &[1, 0]),
            (COIL, "-L1", "", &[1, 0]),
            (CAPACITOR, "-C1", "", &[1, 0]),
        ],
        &[
            ("-G1", "amplitude", &SQRT_2.to_string()),
            ("-G1", "hz", "159.155"),
            ("-L1", "winding", "0.1"),
            ("-C1", "farads", "10"),
        ],
        100,
    );
    wait(&mut n, 8000);
    within("bobina", n.pole("-L1").amps.shown(), 0.01, AC);
    within("condensador", n.pole("-C1").amps.shown(), 0.01, AC);
    let id = n.0.id_of("-G1").1;
    let given = n.0.doc(0).sim.electric.sources[&id].amps.shown();
    // O fio da bobina gasta mais 10 µA.
    near("a fonte", given, 1.01e-3, 1.01e-3 * 0.01);
}

#[test]
fn c19_amortecimento() {
    // C = 10 µF e L = 100 mH: a resistência crítica é 200 Ω.
    let volts = |r: f64, t: f64| {
        let (a, w2) = (r / 0.2, 1.0 / (0.1 * 10e-6));
        let d = a * a - w2;
        let decay = (-a * t).exp();
        if d.abs() < 1e-6 {
            10.0 * (1.0 - decay * (1.0 + a * t))
        } else if d < 0.0 {
            let w = (-d).sqrt();
            10.0 * (1.0 - decay * ((w * t).cos() + a / w * (w * t).sin()))
        } else {
            let w = d.sqrt();
            10.0 * (1.0 - decay * ((w * t).cosh() + a / w * (w * t).sinh()))
        }
    };
    for (ohms, over) in [("20", true), ("200", false), ("400", false)] {
        for ms in [1, 2, 10] {
            let mut n = net(
                &[
                    (SOURCE, "-G1", "10", &[1, 0]),
                    (RESISTOR, "-R1", ohms, &[1, 2]),
                    (COIL, "-L1", "", &[2, 3]),
                    (CAPACITOR, "-C1", "", &[3, 0]),
                ],
                &[("-L1", "winding", "0"), ("-C1", "farads", "10")],
                ms,
            );
            let mut most = 0.0_f64;
            for k in 1..=(20 / ms) {
                n.0.run(1);
                let v = n.pole("-C1").volts.dc;
                let t = (k * ms) as f64 / 1000.0;
                let what = format!("{ohms} Ω aos {} ms", k * ms);
                near(&what, v, volts(ohms.parse().unwrap(), t), 10.0 * AC);
                most = most.max(v);
            }
            if ms == 1 {
                assert_eq!(most > 10.05, over, "{ohms} Ω: {most}");
            }
        }
    }
}

const COUPLED: &[Part] = &[
    (PHASE, "-L1", "", &[1]),
    (NEUTRAL, "-N1", "", &[0]),
    (TRANSFORMER, "-T1", "", &[1, 0, 2, 3]),
    (RESISTOR, "-R1", "12", &[2, 3]),
];

#[test]
fn c20_transformador_quase_ideal() {
    let mut n = net(
        COUPLED,
        &[
            ("-L1", "rms", "120"),
            ("-T1", "henries", "10000"),
            ("-T1", "turns_1", "500"),
            ("-T1", "turns_2", "50"),
            ("-T1", "coupling", "1"),
            ("-T1", "winding", "0.001"),
        ],
        100,
    );
    // Só o que magnetiza o núcleo demora a assentar, e aqui não chega ao secundário.
    wait(&mut n, 200);
    let load = n.pole("-R1");
    within("secundário", load.shown_volts(), 12.0, AC);
    within("corrente", load.shown_amps(), 1.0, AC);
    within("potência", load.watts(), 12.0, AC);
    assert!(n.0.active("-T1"));
}

/// O circuito equivalente, resolvido aqui com números complexos: a tensão na carga e a corrente
/// do primário.
fn loaded(volts: f64, l1: f64, n: f64, k: f64, wire: f64, load: f64) -> (f64, f64) {
    let w = TAU * 50.0;
    let l2 = l1 / (n * n);
    let m = k * (l1 * l2).sqrt();
    // V = (R1 + jωL1) I1 − jωM I2 ; 0 = (R2 + R + jωL2) I2 − jωM I1.
    let z1 = (wire, w * l1);
    let z2 = (wire / (n * n) + load, w * l2);
    let zm = (0.0, w * m);
    let square = mul(zm, zm);
    let all = plus(z1, over((-square.0, -square.1), z2));
    let i1 = over((volts, 0.0), all);
    let i2 = over(mul(zm, i1), z2);
    (size(i2) * load, size(i1))
}

#[test]
fn transformador_com_fugas_sob_carga() {
    for (load, k) in [
        ("12", "0.9"),
        ("100", "0.9"),
        ("100", "0.5"),
        ("1M", "0.99"),
    ] {
        for ms in [50, 100] {
            let mut n = net(
                COUPLED,
                &[("-T1", "turns_2", "200"), ("-T1", "coupling", k)],
                ms,
            );
            n.0.set_value("-R1", load);
            restart(&mut n);
            wait(&mut n, 1000);
            let ohms = if load == "1M" {
                1e6
            } else {
                load.parse().unwrap()
            };
            let (volts, amps) = loaded(230.0, 0.595, 3.0, k.parse().unwrap(), 10.0, ohms);
            let what = format!("{load} Ω, k = {k}, {ms} ms");
            within(&what, n.pole("-R1").shown_volts(), volts, AC);
            within(&what, n.pole("-T1").shown_amps(), amps, AC);
        }
    }
}

#[test]
fn um_transformador_diz_as_tensoes_no_valor() {
    let mut n = net(COUPLED, &[], 100);
    n.0.set_value("-T1", "230/24V");
    n.0.set_value("-R1", "1M");
    restart(&mut n);
    wait(&mut n, 1000);
    within("em vazio", n.pole("-R1").shown_volts(), 24.0, AC);
    n.set("-T1", "turns_2", "600");
    wait(&mut n, 1000);
    within("com as espiras", n.pole("-R1").shown_volts(), 207.0, AC);
}

#[test]
fn em_continua_um_transformador_so_da_um_impulso() {
    let mut n = net(
        &[
            (SOURCE, "-G1", "24", &[1, 0]),
            (TRANSFORMER, "-T1", "", &[1, 0, 2, 3]),
            (LAMP, "-H1", "24 V", &[2, 3]),
        ],
        &[],
        100,
    );
    n.0.set_value("-T1", "230/24V");
    restart(&mut n);
    wait(&mut n, 1500);
    near("secundário", n.pole("-H1").volts.dc, 0.0, 1e-3);
    within("só a resistência do fio", n.pole("-T1").amps.dc, 2.4, AC);
    assert!(!n.0.active("-H1") && !n.0.active("-T1"));
}

#[test]
fn um_condensador_atrasa_a_queda_de_um_rele() {
    // 24 V e 3 W são 192 Ω; com 10 mF, a bobina larga a 70 % ao fim de RC ln(1/0,7) = 685 ms.
    for ms in [5, 20, 50] {
        let mut n = net(
            &[
                (SOURCE, "-G1", "24", &[1, 0]),
                (SWITCH, "-S1", "", &[1, 2]),
                (RELAY, "-K1", "24 V", &[2, 0]),
                (CAPACITOR, "-C1", "", &[2, 0]),
            ],
            &[("-C1", "farads", "10000")],
            ms,
        );
        n.0.switch("-S1", true);
        n.0.run(4);
        assert!(n.0.active("-K1"));
        n.0.switch("-S1", false);
        let mut held = 0;
        while n.0.active("-K1") {
            n.0.run(1);
            held += ms;
            assert!(held < 2000, "não larga");
        }
        near("atraso", held as f64, 685.0, ms as f64 + 1.0);
        let doc = &n.0.pages[0].doc;
        let live =
            |i: &&SchematicItem| i.is_wire() && doc.sim.get(i.id).potential == Potential::DcPos;
        assert!(
            doc.items.iter().filter(live).count() > 3,
            "os fios têm tensão"
        );
    }
}

#[test]
fn um_pwm_rapido_com_filtro_da_o_valor_medio() {
    // 1 kΩ e 100 µF: τ de 100 ms, muito mais do que um período.
    for hz in ["1000", "10000"] {
        for ms in [10, 50, 100] {
            let mut n = net(
                &[
                    (PWM, "-G1", "", &[1, 0]),
                    (RESISTOR, "-R1", "1k", &[1, 2]),
                    (CAPACITOR, "-C1", "", &[2, 0]),
                ],
                &[
                    ("-G1", "amplitude", "10"),
                    ("-G1", "hz", hz),
                    ("-G1", "duty", "30"),
                    ("-C1", "farads", "100"),
                ],
                ms,
            );
            wait(&mut n, 100);
            let what = format!("{hz} Hz a {ms} ms");
            let rise = 1.0 - (-1.0_f64).exp();
            within(&what, n.pole("-C1").volts.dc, 3.0 * rise, AC);
            wait(&mut n, 900);
            within(&what, n.pole("-C1").volts.dc, 3.0, AC);
        }
    }
}

#[test]
fn um_gerador_lento_muda_dentro_do_passo() {
    // Triângulo de 1 Hz num RC de 100 ms: em regime, a descer ou a subir, atrasa-se de τ.
    let mut seen = Vec::new();
    for ms in [10, 50, 100] {
        let mut n = net(
            &[
                (GENERATOR, "-G1", "", &[1, 0]),
                (RESISTOR, "-R1", "1k", &[1, 2]),
                (CAPACITOR, "-C1", "", &[2, 0]),
            ],
            &[
                ("-G1", "wave", "sine"),
                ("-G1", "amplitude", "10"),
                ("-C1", "farads", "100"),
            ],
            ms,
        );
        wait(&mut n, 2700);
        let wt = TAU * 0.1;
        let expected = 10.0 / (1.0 + wt * wt).sqrt() * (TAU * 2.7 - wt.atan()).sin();
        near("aos 2,7 s", n.pole("-C1").volts.dc, expected, 0.05);
        seen.push(n.pole("-C1").volts.dc);
    }
    near("a qualquer ritmo", seen[0], seen[2], 0.02);
}

#[test]
fn c58_ponte_com_filtro() {
    let parts: &[Part] = &[
        (PHASE, "-L1", "", &[1]),
        (NEUTRAL, "-N1", "", &[2]),
        (DIODE, "-D1", "", &[1, 3]),
        (DIODE, "-D2", "", &[2, 3]),
        (DIODE, "-D3", "", &[0, 1]),
        (DIODE, "-D4", "", &[0, 2]),
        (POLARIZED, "-C1", "", &[3, 0]),
        (RESISTOR, "-R1", "1k", &[3, 0]),
    ];
    // A mesma ponte à parte, com passos muito pequenos: ou os díodos levam o condensador, ou ele
    // se descarrega na resistência.
    let (mut v, mut mean) = (0.0_f64, 0.0);
    let n = 200_000;
    for i in 0..10 * n {
        let t = f64::from(i) / f64::from(n) / 50.0;
        let top = 230.0 * SQRT_2 * (TAU * 50.0 * t).sin().abs() - 1.4;
        v = (v - v / (1000.0 * 100e-6) / f64::from(n) / 50.0).max(top);
        if i >= 9 * n {
            mean += v / f64::from(n);
        }
    }
    for ms in [50, 100] {
        let mut net = net(parts, &[("-C1", "farads", "100")], ms);
        wait(&mut net, 400);
        within("média", net.pole("-R1").volts.dc, mean, AC);
        assert!(!net.read("-C1").contains("invertida"));
    }
}

#[test]
fn avisos_de_um_condensador() {
    let parts: &[Part] = &[
        (SOURCE, "-G1", "24", &[0, 1]),
        (RESISTOR, "-R1", "10", &[1, 2]),
        (POLARIZED, "-C1", "", &[2, 0]),
    ];
    let mut n = net(parts, &[], 100);
    wait(&mut n, 200);
    assert!(n.read("-C1").starts_with("polaridade invertida"));
    n.set("-G1", "volts", "0.9");
    assert!(!n.read("-C1").contains("invertida"));
    let parts: &[Part] = &[
        (SOURCE, "-G1", "24", &[1, 0]),
        (CAPACITOR, "-C1", "", &[1, 0]),
    ];
    let mut n = net(parts, &[("-C1", "rated_volts", "16")], 100);
    wait(&mut n, 100);
    assert!(n.read("-C1").starts_with("tensão acima da nominal"));
    n.set("-C1", "rated_volts", "25");
    assert!(!n.read("-C1").contains("nominal"));
}

#[test]
fn em_varias_folhas_o_tempo_conta_uma_so_vez() {
    let mut n = net(
        &[
            (SOURCE, "-G1", "10", &[1, 0]),
            (RESISTOR, "-R1", "1 kΩ", &[1, 2]),
            (CAPACITOR, "-C1", "", &[2, 0]),
        ],
        &[("-C1", "farads", "100")],
        50,
    );
    n.0.pages
        .push(ProjectPage::new(2, "Folha 2", Default::default()));
    wait(&mut n, 100);
    within("τ", n.pole("-C1").volts.dc, 6.32121, AC);
}

#[test]
fn os_fios_de_um_transformador_tem_a_cor_de_cada_lado() {
    let mut n = net(COUPLED, &[], 100);
    wait(&mut n, 300);
    let at = |pin: &str| n.0.supply_at("-T1", pin);
    use Potential::{L1, N};
    assert_eq!(["1", "2", "3", "4"].map(at), [L1, N, L1, N]);
}

#[test]
fn um_secundario_pode_ir_ao_neutro_por_qualquer_das_pontas() {
    use Potential::{L1, N};
    let free = {
        let mut n = net(COUPLED, &[], 100);
        wait(&mut n, 300);
        n.pole("-R1").shown_volts()
    };
    for (pins, colours) in [
        ([1, 0, 0, 3], [L1, N, N, L1]),
        ([1, 0, 2, 0], [L1, N, L1, N]),
    ] {
        let load = [pins[2], pins[3]];
        let parts = [
            (PHASE, "-L1", "", &[1_usize][..]),
            (NEUTRAL, "-N1", "", &[0]),
            (TRANSFORMER, "-T1", "", &pins),
            (RESISTOR, "-R1", "12", &load),
        ];
        let mut n = net(&parts, &[], 100);
        wait(&mut n, 300);
        assert_eq!(
            ["1", "2", "3", "4"].map(|p| n.0.supply_at("-T1", p)),
            colours
        );
        within("na carga", n.pole("-R1").shown_volts(), free, AC);
    }
}

#[test]
fn um_secundario_em_curto_pede_corrente_ao_primario() {
    // As duas pontas no neutro, e as duas unidas só por um fio, dão o mesmo.
    let amps = |pins: [usize; 4]| {
        let parts = [
            (PHASE, "-L1", "", &[1_usize][..]),
            (NEUTRAL, "-N1", "", &[0]),
            (TRANSFORMER, "-T1", "", &pins),
        ];
        let mut n = net(&parts, &[], 100);
        wait(&mut n, 300);
        n.pole("-T1").shown_amps()
    };
    // 600 e 200 espiras, 595 mH, 0,9 e 10 Ω; o fio do secundário tem 10 Ω / 9.
    let (_, expected) = loaded(230.0, 0.595, 3.0, 0.9, 10.0, 0.0);
    within("no neutro", amps([1, 0, 0, 0]), expected, AC);
    within("por um fio", amps([1, 0, 2, 2]), expected, AC);
}

#[test]
fn as_espiras_que_vem_da_tensao_escrita_leem_se_bem() {
    let mut n = net(COUPLED, &[], 100);
    n.0.set_value("-T1", "230/24V");
    let item = n.0.pages[0].doc.items.iter().find(|i| i.tag == "-T1");
    let item = item.unwrap();
    let params = params::of(item).unwrap();
    let turns = params::text(item, params.param("turns_2").unwrap());
    assert_eq!(turns, "69.565");
}
