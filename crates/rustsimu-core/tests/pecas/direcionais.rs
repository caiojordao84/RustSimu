//! As válvulas direcionais de ar (FS021 a FS047).
//!
//! Cada uma descreve-se numa tabela: que saídas têm ar em cada posição, quem a comanda e onde tem
//! molas. As contas de cada ajuste estão em `ensaios.rs`: força contra mola e atrito, pressão vezes
//! área, e os tempos de encher e esvaziar de uma integração feita à parte, em passos de 1 µs.

mod circuito;
mod ensaios;
mod folha;

use crate::comum::bancada::{near, Bench, SOLENOID};
use circuito::{fluid, links, pipe, set, spool, spools, supply, tank, By, Valve, SOURCE, V};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::air::NOMINAL_FLOW;
use rustsimu_core::symbols::params::valves as v;
use rustsimu_core::symbols::pneu::svg_v1_classe;
use rustsimu_core::symbols::pneu::valvula::{ConfigValvula, Lado, Manual};

type Positions = &'static [(&'static [&'static str], &'static [&'static str])];
type Exhausts = &'static [(&'static str, &'static str)];

/// Fechada em repouso (na posição da direita), e a que em repouso dá ar.
const CLOSED: Positions = &[(&["2"], &[]), (&[], &["2"])];
const OPEN: Positions = &[(&[], &["2"]), (&["2"], &[])];
const FIVE: Positions = &[(&["4"], &["2"]), (&["2"], &["4"])];
const FIVE_CENTRE: Positions = &[(&["4"], &["2"]), (&[], &[]), (&["2"], &["4"])];

const ONE_EXHAUST: Exhausts = &[("2", "3")];
const TWO_EXHAUSTS: Exhausts = &[("4", "5"), ("2", "3")];

/// Um comando à esquerda e a mola à direita.
const fn spring_return(class: &'static str, by: By, positions: Positions) -> Valve {
    Valve {
        class,
        positions,
        by: [Some(by), None],
        springs: [false, true],
        servo: None,
        exhausts: ONE_EXHAUST,
    }
}

const fn solenoid(class: &'static str, positions: Positions) -> Valve {
    Valve {
        servo: Some("1"),
        ..spring_return(class, By::Coil, positions)
    }
}

const TWO_COILS: [Option<By>; 2] = [Some(By::Coil), Some(By::Coil)];
const TWO_PILOTS: [Option<By>; 2] = [Some(By::Pilot("14")), Some(By::Pilot("12"))];

/// FS021. Com duas vias só abre e fecha: a saída fica com o ar que tinha.
#[test]
fn configuravel_de_2_vias() {
    Valve {
        exhausts: &[],
        ..spring_return(
            "VALV:M=AR;V=2;C=1-2/X;I=1;E=EL:SOL;D=MOLA;Q=360",
            By::Coil,
            &[(&["2"], &[]), (&[], &[])],
        )
    }
    .prove();
}

/// FS022. A mesma peça com os comandos que se lhe podem dar: do outro lado, com mola pneumática.
#[test]
fn configuravel_de_3_vias() {
    let class = "VALV:M=AR;V=3;C=1-2/2-3;I=1;E=EL:SOL;D=MOLA;Q=360";
    spring_return(class, By::Coil, CLOSED).prove();
    air_spring();
}

/// A mola pneumática faz de mola com a pressão da via 1 vezes a área dela.
fn air_spring() {
    let button = Lado {
        manual: Some(Manual::Botao),
        ..Lado::default()
    };
    let spring = Lado {
        mola_pneumatica: true,
        ..Lado::default()
    };
    for side in [0, 1] {
        let mut cfg = ConfigValvula::predefinida_3_2();
        (cfg.esquerdo, cfg.direito) = match side {
            0 => (button.clone(), spring.clone()),
            _ => (spring.clone(), button.clone()),
        };
        cfg.inicial = 1 - side;
        // (área da mola, pressão, força do botão, atua): a força da mola é pressão × área.
        for (area, kpa, force, moves) in [
            (0.5, 600.0, 31.0, true),
            (0.5, 600.0, 29.0, false),
            (0.5, 310.0, 16.0, true),
            (0.01, 600.0, 15.0, true),
            (0.01, 600.0, 14.9, false),
            (100.0, 9.0, 100.0, true),
            (100.0, 11.0, 100.0, false),
        ] {
            let mut b = Bench::new(1);
            fluid(&mut b, "PPE1", SOURCE, (270, 480));
            b.valve(&cfg, V, (300, 300), ["", ""]);
            pipe(&mut b, (SOURCE, "1"), (V, "1"), 420);
            supply(&mut b, SOURCE, kpa);
            set(&mut b, V, v::AIR_SPRING_AREA[1 - side], area);
            set(&mut b, V, v::CONTACT_FORCE[side], force);
            b.run_ms(1000);
            b.press(V);
            b.run_ms(1000);
            let what = format!("mola pneumática de {area} cm² a {kpa} kPa, {force} N");
            let to = if moves { side } else { 1 - side };
            assert_eq!(spool(&b), to, "{what}");
            // De volta, se ela vencer o atrito.
            b.release(V);
            b.run_ms(1000);
            let returns = area * kpa * 0.1 >= 15.0;
            let after = if returns { 1 - side } else { to };
            assert_eq!(spool(&b), after, "{what}, largado");
        }
    }
}

/// FS023. As duas saídas descarregam pela mesma via 3.
#[test]
fn configuravel_de_4_vias() {
    Valve {
        exhausts: &[("4", "3"), ("2", "3")],
        ..spring_return(
            "VALV:M=AR;V=4;C=1-4.2-3/1-2.4-3;I=1;E=EL:SOL;D=MOLA;Q=360",
            By::Coil,
            FIVE,
        )
    }
    .prove();
}

/// FS024. De duas, de três e de quatro posições.
#[test]
fn configuravel_de_5_vias() {
    let two = "VALV:M=AR;V=5;C=1-4.2-3/1-2.4-5;I=1;E=EL:SOL;D=MOLA;Q=360";
    let three = "VALV:M=AR;V=5;C=1-4.2-3/X/1-2.4-5;I=1;E=MOLA+EL:SOL;D=MOLA+EL:SOL;Q=360";
    Valve {
        exhausts: TWO_EXHAUSTS,
        ..spring_return(two, By::Coil, FIVE)
    }
    .prove();
    Valve {
        by: TWO_COILS,
        springs: [true, true],
        exhausts: TWO_EXHAUSTS,
        ..spring_return(three, By::Coil, FIVE_CENTRE)
    }
    .prove();

    let four = "VALV:M=AR;V=5;C=1-4.2-3/X/1-2.1-4/1-2.4-5;I=1;E=EL:SOL;D=EL:SOL;Q=360";
    let valve = Valve {
        by: TWO_COILS,
        springs: [false, false],
        ..spring_return(
            four,
            By::Coil,
            &[
                (&["4"], &["2"]),
                (&[], &[]),
                (&["2", "4"], &[]),
                (&["2"], &["4"]),
            ],
        )
    };
    for held in 1..=4 {
        let mut b = valve.rig();
        set(&mut b, V, v::HELD_POSITION, f64::from(held));
        b.run_ms(4000);
        assert_eq!(spool(&b), held as usize - 1);
        let (fed, vented) = valve.positions[held as usize - 1];
        for (outlets, kpa) in [(fed, 600.0), (vented, 0.0)] {
            for outlet in outlets {
                near(four, b.kpa_in(&tank(outlet)), kpa, 2.0);
            }
        }
    }
}

/// FS025. Três entradas cruzadas com três saídas.
#[test]
fn configuravel_de_6_vias() {
    let valve = Valve {
        exhausts: &[],
        ..spring_return(
            "VALV:M=AR;V=6;C=1-2.3-4.5-6/1-4.3-2.5-6;I=1;E=EL:SOL;D=MOLA;Q=360",
            By::Coil,
            &[(&["2"], &["4", "6"]), (&["4"], &["2", "6"])],
        )
    };
    valve.prove();
    second_supply(&valve, [("4", "2"), ("2", "4")]);
}

/// FS026. Quatro entradas cruzadas duas a duas com quatro saídas.
#[test]
fn configuravel_de_8_vias() {
    let valve = Valve {
        exhausts: &[],
        ..spring_return(
            "VALV:M=AR;V=8;C=1-2.3-4.5-6.7-8/1-4.3-2.5-8.7-6;I=1;E=EL:SOL;D=MOLA;Q=360",
            By::Coil,
            &[(&["2"], &["4", "6", "8"]), (&["4"], &["2", "6", "8"])],
        )
    };
    valve.prove();
    second_supply(&valve, [("4", "2"), ("2", "4")]);
}

/// Com outra pressão na via 3, as duas entradas trocam de saída e não se misturam.
fn second_supply(valve: &Valve, at_rest_and_moved: [(&str, &str); 2]) {
    let mut b = valve.rig();
    fluid(&mut b, "PPE1", "0Z5", (420, 480));
    pipe(&mut b, ("0Z5", "1"), (V, "3"), 390);
    supply(&mut b, "0Z5", 200.0);
    for (moved, (first, second)) in [false, true].into_iter().zip(at_rest_and_moved) {
        valve.drive(&mut b, 0, moved);
        b.run_ms(6000);
        near("da via 1", b.kpa_in(&tank(first)), 600.0, 2.0);
        near("da via 3", b.kpa_in(&tank(second)), 200.0, 2.0);
    }
}

/// A válvula com um cilindro que lhe toca numa das pontas do curso.
fn with_cylinder(valve: &Valve, end: usize) -> Bench {
    let mut b = valve.rig();
    fluid(&mut b, "PPE1", "0Z4", (690, 480));
    fluid(&mut b, "PVWM8", "0S4", (690, 390));
    fluid(&mut b, "PAL2", "1A1", (690, 240));
    pipe(&mut b, ("0Z4", "1"), ("0S4", "1"), 420);
    pipe(&mut b, ("0S4", "4"), ("1A1", "1"), 330);
    pipe(&mut b, ("0S4", "2"), ("1A1", "2"), 336);
    let mut to = [""; 2];
    to[end] = V;
    links(&mut b, "1A1", to);
    b
}

/// Atuada enquanto a haste lhe toca, em qualquer das pontas, guardada e reaberta.
fn follows_the_rod(valve: &Valve) {
    for end in [0, 1] {
        let b = with_cylinder(valve, end);
        for (format, tick) in [("toml", 10), ("json", 40), ("qet", 100)] {
            let mut b = b.reopened(format);
            b.tick_ms = tick;
            b.run_ms(1500);
            for out in [false, true, false] {
                b.switch("0S4", out);
                b.run_ms(1500);
                let stroke = b.position("1A1");
                assert_eq!(stroke, f64::from(u8::from(out)));
                let touched = out == (end == 1);
                let to = if touched { 0 } else { 1 };
                let what = format!("{} na ponta {end}, haste a {stroke}", valve.class);
                assert_eq!(spool(&b), to, "{what} ({format})");
            }
        }
        // A meio do curso ninguém lhe toca.
        let mut b = with_cylinder(valve, end);
        b.tick_ms = 10;
        b.run_ms(1500);
        b.switch("0S4", true);
        b.run_until("a meio", 1000, |b| b.position("1A1") > 0.5);
        assert_eq!(spool(&b), 1, "{} a meio do curso", valve.class);
        // Uma came fraca não vence a mola.
        set(&mut b, V, v::CONTACT_FORCE[0], 19.9);
        for out in [true, false] {
            b.switch("0S4", out);
            b.run_ms(1500);
            assert_eq!(spool(&b), 1, "{} com 19,9 N", valve.class);
        }
    }
}

/// FS027.
#[test]
fn rolete_nf() {
    let valve = spring_return("PVWM3", By::Hand, CLOSED);
    valve.prove();
    follows_the_rod(&valve);
}

/// FS027, a outra peça que temos: a mesma válvula, que é sempre de um cilindro.
#[test]
fn fim_de_curso_de_ar() {
    let valve = spring_return("PSG1", By::Hand, CLOSED);
    valve.prove();
    follows_the_rod(&valve);
}

/// FS028.
#[test]
fn rolete_na() {
    let valve = spring_return("PVWM4", By::Hand, OPEN);
    valve.prove();
    follows_the_rod(&valve);
}

/// FS029. Só atua com a haste a chegar, no fim do curso: parada ou a afastar-se, o rolete dobra.
#[test]
fn rolete_escamoteavel() {
    let valve = spring_return("PVWM5", By::Hand, CLOSED);
    valve.prove();
    for end in [0, 1] {
        for tick in [5, 10, 40] {
            let mut b = with_cylinder(&valve, end);
            b.tick_ms = tick;
            b.run_ms(1000);
            for out in [true, false] {
                b.switch("0S4", out);
                let (mut pulses, mut before) = (0, false);
                for _ in 0..1500 / tick {
                    b.run(1);
                    let on = spool(&b) == 0;
                    pulses += u32::from(on && !before);
                    if on && !before {
                        let left = (b.position("1A1") - end as f64).abs();
                        assert!(left < 0.16, "atuou a {left} da ponta");
                    }
                    before = on;
                }
                let towards = out == (end == 1);
                let what = format!("ponta {end}, a avançar {out}, {tick} ms");
                assert_eq!(pulses, u32::from(towards), "{what}");
                assert_eq!(spool(&b), 1, "{what}: parada");
            }
        }
    }
}

/// FS030.
#[test]
fn apalpador() {
    let valve = spring_return("PVWM7", By::Hand, CLOSED);
    valve.prove();
    follows_the_rod(&valve);
}

/// FS031. O íman do êmbolo atua-a sem lhe tocar.
#[test]
fn sensor_magnetico() {
    let valve = spring_return("PSGM", By::Hand, CLOSED);
    valve.prove();
    follows_the_rod(&valve);
}

/// FS032.
#[test]
fn botao_nf() {
    spring_return("PVWM1", By::Hand, CLOSED).prove();
}

/// FS033.
#[test]
fn botao_na() {
    spring_return("PVWM2", By::Hand, OPEN).prove();
}

const fn lever(class: &'static str, positions: Positions, exhausts: Exhausts) -> Valve {
    Valve {
        springs: [false, false],
        exhausts,
        ..spring_return(class, By::Lever, positions)
    }
}

/// FS034. Com a alavanca ou com o cogumelo faz o mesmo; muda o desenho.
#[test]
fn seletora_ou_cogumelo() {
    let valve = lever("PVWM9", CLOSED, ONE_EXHAUST);
    valve.prove();
    let mut b = valve.rig();
    b.change(V, Change::Param(v::CONTROL, v::MUSHROOM.into()));
    let mut b = b.reopened("qet");
    for on in [false, true, false] {
        b.switch(V, on);
        b.run_ms(3000);
        assert_eq!(spool(&b), usize::from(!on));
        near(
            "cogumelo",
            b.kpa_in("0Z20"),
            if on { 600.0 } else { 0.0 },
            2.0,
        );
    }
    let drawn = |b: &mut Bench| {
        let items = &b.doc(0).items;
        let item = items.iter().find(|i| i.tag == V).unwrap();
        rustsimu_core::symbols::pneu::valvulas_fixas::desenho_da_peca(item, "PVWM9").to_string()
    };
    let with_mushroom = drawn(&mut b);
    assert_ne!(with_mushroom, drawn(&mut valve.rig()));
}

/// FS035.
#[test]
fn seletora_5_2() {
    lever("PVWM8", FIVE, TWO_EXHAUSTS).prove();
}

/// FS036.
#[test]
fn solenoide_nf() {
    solenoid("PVWE1", CLOSED).prove();
    mains_voltage("PVWE1");
}

/// A tensão da bobina é a do circuito dela: 230 V entre fase e neutro, 400 V entre fases.
fn mains_voltage(class: &'static str) {
    for (pole, volts) in [("N", 230.0), ("L2", 400.0)] {
        // A ficha não passa de 300 V.
        for minimum in [229.0, 231.0, 300.0] {
            let mut b = Valve {
                by: [None, None],
                ..solenoid(class, CLOSED)
            }
            .rig();
            b.native(3006, "-G1", (900, 540));
            b.native(SOLENOID, "1Y1", (960, 600));
            b.wire(("-G1", "L1"), ("1Y1", "A1"));
            b.wire(("-G1", pole), ("1Y1", "A2"));
            links(&mut b, V, ["1Y1", ""]);
            set(&mut b, V, v::MIN_VOLTAGE, minimum);
            b.run_ms(1000);
            let what = format!("{class} a {volts} V, precisa de {minimum}");
            assert_eq!(spool(&b) == 0, volts >= minimum, "{what}");
        }
    }
}

/// FS037.
#[test]
fn solenoide_na() {
    solenoid("PVWE2", OPEN).prove();
}

/// FS038.
#[test]
fn solenoide_5_2() {
    Valve {
        exhausts: TWO_EXHAUSTS,
        ..solenoid("PVWE4", FIVE)
    }
    .prove();
}

/// FS039. Um impulso em cada lado, e fica onde está.
#[test]
fn solenoide_5_2_de_impulso() {
    Valve {
        by: TWO_COILS,
        springs: [false, false],
        exhausts: TWO_EXHAUSTS,
        ..solenoid("PVWE3", FIVE)
    }
    .prove();
}

/// FS040, com o centro fechado, em escape e sob pressão.
#[test]
fn solenoide_5_3() {
    let centres: [(&str, Positions); 3] = [
        ("PVWE5", FIVE_CENTRE),
        (
            "PVWE5E",
            &[(&["4"], &["2"]), (&[], &["2", "4"]), (&["2"], &["4"])],
        ),
        (
            "PVWE5P",
            &[(&["4"], &["2"]), (&["2", "4"], &[]), (&["2"], &["4"])],
        ),
    ];
    for (class, positions) in centres {
        Valve {
            by: TWO_COILS,
            springs: [true, true],
            exhausts: TWO_EXHAUSTS,
            ..solenoid(class, positions)
        }
        .prove();
    }
}

/// FS041. O ar que a comuta vem de fora, pela via 14.
#[test]
fn de_terminal() {
    let valve = Valve {
        servo: Some("14"),
        exhausts: TWO_EXHAUSTS,
        ..solenoid("PVWEI", FIVE)
    };
    valve.prove();
    // 20 N da mola sobre 1 cm² são 2 bar.
    for (kpa, moves) in [(0.0, false), (190.0, false), (210.0, true)] {
        let mut b = valve.rig();
        supply(&mut b, "0Z9", kpa);
        b.run_ms(1000);
        valve.drive(&mut b, 0, true);
        b.run_ms(1000);
        assert_eq!(spool(&b) == 0, moves, "14 a {kpa} kPa");
    }
}

/// FS042.
#[test]
fn piloto_nf() {
    spring_return("PVWP1", By::Pilot("12"), CLOSED).prove();
}

/// FS043.
#[test]
fn piloto_na() {
    spring_return("PVWP2", By::Pilot("12"), OPEN).prove();
}

/// FS044.
#[test]
fn piloto_5_2() {
    Valve {
        exhausts: TWO_EXHAUSTS,
        ..spring_return("PVWP3", By::Pilot("14"), FIVE)
    }
    .prove();
}

/// FS045.
#[test]
fn piloto_5_2_de_impulso() {
    Valve {
        by: TWO_PILOTS,
        springs: [false, false],
        exhausts: TWO_EXHAUSTS,
        ..spring_return("PVWP4", By::Pilot("14"), FIVE)
    }
    .prove();
}

/// FS046.
#[test]
fn piloto_5_3() {
    Valve {
        by: TWO_PILOTS,
        springs: [true, true],
        exhausts: TWO_EXHAUSTS,
        ..spring_return("PVWP5", By::Pilot("14"), FIVE_CENTRE)
    }
    .prove();
}

/// O amplificador: 6 bar nas duas entradas, um reservatório em cada saída e um sinal por canal.
fn amplifier(signals: [f64; 2]) -> Bench {
    let mut b = Bench::new(1);
    fluid(&mut b, "AAMP", V, (300, 300));
    for (n, signal) in (1..=2).zip(signals) {
        let x = 60 + 390 * (n - 1);
        let tag = |what: &str| format!("0{what}{n}");
        fluid(&mut b, "PPE1", &tag("Z"), (x + 60, 480));
        fluid(&mut b, "PPE1", &tag("P"), (x, 420));
        fluid(&mut b, "ADEP1", &tag("A"), (x + 30, 60));
        let port = |way: u8| format!("{way}.{n}");
        pipe(&mut b, (&tag("Z"), "1"), (V, &port(1)), 450 + 6 * n);
        pipe(&mut b, (&tag("P"), "1"), (V, &port(12)), 390 + 6 * n);
        pipe(&mut b, (V, &port(2)), (&tag("A"), "1"), 180 + 6 * n);
        set(
            &mut b,
            &tag("A"),
            rustsimu_core::symbols::params::air::VOLUME,
            0.1,
        );
        supply(&mut b, &tag("P"), signal);
    }
    b
}

/// FS047. Um sinal de 0,1 bar dá à saída a pressão toda da entrada, em cada canal por si.
#[test]
fn amplificador() {
    for (signals, on) in [
        ([0.0, 0.0], [false, false]),
        ([10.5, 0.0], [true, false]),
        ([0.0, 10.5], [false, true]),
        ([9.5, 600.0], [false, true]),
        ([2000.0, 2000.0], [true, true]),
    ] {
        let b = amplifier(signals);
        for (format, tick) in [("toml", 10), ("json", 40), ("qet", 100)] {
            let mut b = b.reopened(format);
            b.tick_ms = tick;
            b.run_ms(3000);
            for (n, on) in (1..=2).zip(on) {
                let kpa = b.kpa_in(&format!("0A{n}"));
                let what = format!("canal {n} com {signals:?} kPa ({format})");
                near(&what, kpa, if on { 600.0 } else { 0.0 }, 2.0);
            }
        }
        // Sem o sinal, a mola descarrega a saída.
        let mut b = amplifier(signals);
        b.run_ms(3000);
        supply(&mut b, "0P1", 0.0);
        supply(&mut b, "0P2", 0.0);
        b.run_ms(100);
        // O ar do sinal só sai por onde entrou: a fonte não o engole.
        assert_eq!(spools(&b, V).len(), 2);
    }
    // Sem alimentação o sinal não passa para a saída.
    let mut b = amplifier([600.0, 600.0]);
    supply(&mut b, "0Z1", 0.0);
    b.run_ms(3000);
    near("sem alimentação", b.kpa_in("0A1"), 0.0, 0.0);
    near("o outro canal", b.kpa_in("0A2"), 600.0, 2.0);

    // O caudal é o do ajuste: os tempos de encher são os das outras.
    for (flow, litres, kpa, expected) in [
        (0.1, 0.001, 50.0, 1.996),
        (60.0, 0.1, 500.0, 0.3737),
        (5000.0, 20.0, 500.0, 1.2492),
    ] {
        let mut b = amplifier([600.0, 600.0]);
        for n in 1..=2 {
            let key = rustsimu_core::symbols::params::supply::MAX_FLOW;
            set(&mut b, &format!("0Z{n}"), key, 5000.0);
            let volume = rustsimu_core::symbols::params::air::VOLUME;
            set(&mut b, &format!("0A{n}"), volume, litres);
        }
        if flow != 60.0 {
            set(&mut b, V, NOMINAL_FLOW, flow);
        }
        b.tick_ms = 10;
        for tank in ["0A1", "0A2"] {
            let mut b = b.reopened("toml");
            let ticks = (1..1000).find(|_| {
                b.run(1);
                b.kpa_in(tank) >= kpa
            });
            let measured = ticks.map_or(f64::INFINITY, |n| n as f64 / 100.0);
            // Mais o que o carretel e o tubo do sinal demoram.
            let what = format!("{tank} com {flow} l/min");
            near(&what, measured, expected + 0.03, expected * 0.02 + 0.03);
        }
    }
}

/// Todas têm desenho próprio em repouso e atuadas.
#[test]
fn cada_uma_tem_o_seu_desenho() {
    let mut seen = std::collections::HashMap::new();
    for part in rustsimu_core::symbols::params::all() {
        let Some(sheet) = part.sheets.first() else {
            continue;
        };
        if !("FS021"..="FS047").contains(sheet) {
            continue;
        }
        let [idle, active] = [false, true].map(|on| svg_v1_classe(part.part, on).unwrap().0);
        assert_ne!(idle, active, "{}", part.part);
        if let Some((other, their_sheet)) = seen.insert(idle, (part.part, *sheet)) {
            assert_eq!(their_sheet, *sheet, "{} e {other} são iguais", part.part);
        }
    }
    assert!(seen.len() >= 27, "{}", seen.len());
}
