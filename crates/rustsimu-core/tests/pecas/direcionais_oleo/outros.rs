//! Os comandos que só uma configurável tem: quatro posições, pilotagem a óleo e servopilotagem.

use super::circuito::{matches, rig, solved, spool, touch, Ends, MAX_BAR, START};
use super::{ACROSS, SHUT, STRAIGHT};
use crate::circuito_oleo::{end_of, End};
use crate::comum::bancada::Bench;
use crate::ensaio::{fluid, set, PART};
use rustsimu_core::symbols::params::oil_supply::MAX_PRESSURE;
use rustsimu_core::symbols::params::valves as v;
use rustsimu_core::symbols::pneu::valvula::{ConfigValvula, Eletro, Lado};

/// N por cada bar em cada cm².
const N_PER_BAR_CM2: f64 = 10.0;

fn ends() -> Ends {
    vec![
        ("P", End::Pump(10.0, MAX_BAR)),
        ("T", End::Hose(1.0)),
        ("A", End::Hose(1.5)),
        ("B", End::Hose(2.0)),
    ]
}

/// Segura-se em cada uma, e uma alavanca leva-a de uma à outra.
pub fn four_positions() {
    let class = "VALV:M=OL;V=4;C=1-4.2-3/X/1-3/1-2.4-3;I=1;E=MAN:ALR;Q=20";
    let cfg = ConfigValvula::de_codigo(class).expect(class);
    assert!(cfg.com_entalhes(), "{cfg:?}");
    let joined = [STRAIGHT, SHUT, &[("P", "T")], ACROSS];
    let ends = ends();
    let check = |b: &mut Bench, position: usize| {
        b.run_ms(1500);
        assert_eq!(spool(b), position);
        let expected = solved(&ends, joined[position], START);
        matches(&format!("posição {position}"), b, &ends, &expected);
    };
    for held in 1..=4 {
        let mut b = rig(class, &ends, 0);
        set(&mut b, PART, v::HELD_POSITION, held as f64);
        check(&mut b, held - 1);
    }
    let mut b = rig(class, &ends, 0);
    check(&mut b, 1);
    for position in [0, 1, 2, 3, 2, 1] {
        touch(&mut b);
        check(&mut b, position);
    }
}

/// Dá esta pressão à bomba de uma via.
fn supply(b: &mut Bench, port: &str, bar: f64) {
    set(b, &end_of(port), MAX_PRESSURE, bar / 10.0);
}

/// A pressão na via 14 ou 12, vezes a área, contra a mola e o atrito.
pub fn piloted() {
    let pilot = Lado {
        eletro: Some(Eletro::Piloto),
        ..Lado::default()
    };
    let spring = Lado {
        mola: true,
        ..Lado::default()
    };
    for side in [0, 1] {
        let mut cfg = ConfigValvula::predefinida_4_2();
        (cfg.esquerdo, cfg.direito) = match side {
            0 => (pilot.clone(), spring.clone()),
            _ => (spring.clone(), pilot.clone()),
        };
        cfg.inicial = 1 - side;
        let port = ["14", "12"][side];
        let class = cfg.codigo();
        for (area, newtons) in [(1.0, 30.0), (0.01, 30.0), (100.0, 100.0), (1.0, 100.0)] {
            let bar = newtons / (area * N_PER_BAR_CM2);
            for (bar, moves) in [(bar * 1.05, true), (bar * 0.95, false)] {
                if !(1.0..=400.0).contains(&bar) {
                    continue;
                }
                let mut ends = ends();
                ends.push((port, End::Pump(1.0, bar)));
                let mut b = rig(&class, &ends, 0);
                set(&mut b, PART, v::PILOT_AREA[side], area);
                set(&mut b, PART, v::SPRING_FORCE, newtons);
                b.run_ms(2000);
                let to = if moves { side } else { 1 - side };
                assert_eq!(spool(&b), to, "{area} cm² a {bar} bar, lado {side}");
                supply(&mut b, port, 0.0);
                crate::circuito_oleo::attach(&mut b, port, "8Z1", End::Tank, 8);
                b.run_ms(2000);
                assert_eq!(spool(&b), 1 - side, "sem pressão volta");
            }
        }
    }
}

/// Servopilotada: o solenoide só abre a passagem, e é a pressão de P que empurra o carretel.
pub fn pilot_operated() {
    let mut cfg = ConfigValvula::predefinida_4_2();
    cfg.esquerdo.pilotada = true;
    let class = cfg.codigo();
    // (área, pressão em P, força do solenoide, força que abre a passagem, muda)
    for (area, bar, solenoid, opens, moves) in [
        (1.0, 100.0, 70.0, 15.0, true),
        (1.0, 3.15, 70.0, 15.0, true),
        (1.0, 2.85, 70.0, 15.0, false),
        (0.01, 315.0, 70.0, 15.0, true),
        (0.01, 285.0, 70.0, 15.0, false),
        (1.0, 100.0, 15.0, 15.0, true),
        (1.0, 100.0, 14.9, 15.0, false),
        (1.0, 100.0, 99.9, 100.0, false),
        (1.0, 100.0, 0.01, 0.01, true),
    ] {
        // Sem consumo, P fica à pressão da bomba nas duas posições.
        let mut b = rig(&class, &vec![("P", End::Pump(5.0, bar))], 1);
        for port in ["A", "B"] {
            let at = b.port(PART, port);
            fluid(&mut b, "HMANO", &format!("8M{port}"), (at.0, at.1));
        }
        set(&mut b, PART, v::SPOOL_AREA[0], area);
        set(&mut b, PART, v::SOLENOID_FORCE[0], solenoid);
        set(&mut b, PART, v::MIN_PILOT_FORCE, opens);
        b.run_ms(2000);
        assert_eq!(spool(&b), 1);
        b.switch("0S1", true);
        b.run_ms(2000);
        let what = format!("{area} cm² a {bar} bar, {solenoid} N de {opens}");
        assert_eq!(spool(&b), usize::from(!moves), "{what}");
    }
}
