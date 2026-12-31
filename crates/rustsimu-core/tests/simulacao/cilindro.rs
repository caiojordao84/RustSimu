//! O cilindro que segue a posição pedida e resiste à carga: os ensaios E61 a E70 de
//! `Lote-E-criterios.md`.
//!
//! As referências da bancada reduzida são as dos critérios. As do circuito completo vêm de integrar
//! as mesmas equações noutro programa, por Runge–Kutta com passos de 25 µs.

use std::fmt::Write;

use crate::comum::bancada::near;
use crate::malha::{
    events, gains, metrics, Metrics, Reduced, Rig, Row, Setup, AIR, NOMINAL, OIL, PERIOD, SAMPLES,
    STEPS,
};
use fluidos::rede::{
    condutancia_orificio, Aresta, Camara, CarretelContinuo, Embolo, Perfil, Rede, Regra,
};
use rustsimu_core::sim::solver::blocks::Rules;

/// Uma resposta contra a referência: 0,5 % e 0,01 mm nas posições, e um milésimo de segundo a mais
/// do que uma amostra nos tempos.
fn like(m: &Metrics, over: f64, settle: f64, off: f64, recover: f64) {
    near("sobre-elevação", m.over, over, 0.005 * over + 0.01);
    near("acomodação", m.settle.unwrap(), settle, 0.003);
    near("desvio", m.off, off, 0.005 * off + 0.01);
    near("recuperação", m.recover.unwrap(), recover, 0.003);
}

const WITHOUT_I: Rules = Rules { ki: 0.0, ..NOMINAL };

// --- A bancada reduzida ---------------------------------------------------------------------------

#[test]
fn e61_e63_seguimento_e_carga_em_oleo() {
    let m = metrics(&OIL.run(NOMINAL, 0.05, events));
    like(&m, 2.124, 1.374, 1.616, 0.734);
    assert!(m.over <= 3.0 && m.settle.unwrap() <= 1.5);
    assert!(m.off <= 2.0 && m.recover.unwrap() <= 1.0 && m.last <= 0.05);
}

#[test]
fn e62_e64_seguimento_e_carga_em_ar() {
    let m = metrics(&AIR.run(NOMINAL, 0.05, events));
    like(&m, 3.831, 0.806, 15.202, 0.818);
    assert!(m.over <= 5.0 && m.settle.unwrap() <= 1.2);
    assert!(m.off <= 16.0 && m.recover.unwrap() <= 1.1 && m.last <= 0.05);
}

#[test]
fn e65_controlo_sem_integral() {
    for (plant, millimetres) in [(OIL, 98.0), (AIR, 95.0)] {
        let rows = plant.run(WITHOUT_I, 0.05, events);
        near("fica em", 1000.0 * rows[4000].place, millimetres, 0.02);
        assert_eq!(metrics(&rows).recover, None);
        let rows = plant.run(NOMINAL, 0.05, events);
        near("com integral", 1000.0 * rows[4000].place, 100.0, 0.05);
    }
}

#[test]
fn e66_equilibrio_sob_carga() {
    for (plant, command) in [(OIL, 0.10), (AIR, 0.25)] {
        let rows = plant.run(NOMINAL, 0.05, events);
        let end = &rows[4000];
        near(
            "Δp",
            (end.pressures[0] - end.pressures[1]) / 1e5,
            1.0,
            0.005,
        );
        near("velocidade", 1000.0 * end.speed, 0.0, 0.1);
        near("comando", end.terms.out, command, 0.002);
        near("carretel", end.spool, command, 0.002);
    }
}

#[test]
fn e69_ida_e_volta() {
    let there = |k| [if k < 250 { 0.05 } else { 0.1 }, 0.0];
    let back = |k| [if k < 250 { 0.15 } else { 0.1 }, 0.0];
    for plant in [OIL, AIR] {
        let run = |plant: Reduced, start, events: &dyn Fn(usize) -> [f64; 2]| {
            plant.run(NOMINAL, start, events)
        };
        let (out, home) = (run(plant, 0.05, &there), run(plant, 0.15, &back));
        for (a, b) in out.iter().zip(&home) {
            near("posições", a.place + b.place, 0.2, 1e-9);
            near("velocidades", a.speed + b.speed, 0.0, 1e-9);
            near("pressões", a.pressures[0] + b.pressures[0], 0.0, 1e-2);
            near("comandos", a.terms.out + b.terms.out, 0.0, 1e-9);
        }
        assert!(out.iter().any(|r| r.speed > 0.1));
    }
}

/// Com haste de um só lado, a ida e a volta não são iguais: com a mesma abertura e sem carga, a
/// velocidade a recolher é a de avançar vezes a raiz da relação das áreas.
#[test]
fn e69_haste_simples() {
    let speed = |command: f64, start: f64| {
        let mut net = Rede::de_oleo();
        let [p, t] = [0; 2].map(|_| net.atmosfera());
        net.volumes[p].kpa = 5100.0;
        let [a, b] = [0; 2].map(|_| net.volume(1000.0, 0.1));
        net.embolos.push(Embolo {
            camaras: vec![Camara::avanco(a, 10.0), Camara::retorno(b, 5.0, 100.0)],
            curso: 100.0,
            posicao: start,
            massa: 10.0,
            ..Embolo::default()
        });
        let edge = Aresta {
            de: 0,
            para: 0,
            positiva: true,
            perfil: Perfil::default(),
            cheia: condutancia_orificio(4.0, 0.65, 850.0),
            fuga: 0.0,
            regra: Regra::Livre,
        };
        let mut spool = CarretelContinuo::quatro_tres(0.0, edge);
        spool.poe(command);
        spool.liga(&mut net, &[p, t, a, b]);
        net.passo(1.0);
        net.embolos[0].velocidade
    };
    let (out, home) = (speed(0.5, 0.1), speed(-0.5, 0.9));
    // 2 mm² com 50 bar repartidos: K/A · √(P / (1 + r³)), com r = 0,5.
    near("a avançar", out, 13.297, 0.005 * 13.297);
    near("a recolher", home, -out * 0.5f64.sqrt(), 0.005 * 9.4);
}

// --- O circuito completo --------------------------------------------------------------------------

fn setup(oil: bool) -> Setup {
    Setup {
        oil,
        rules: gains(oil),
        limited: true,
        backwards: false,
        steps: STEPS,
    }
}

#[test]
fn e67_sinal_da_realimentacao() {
    for oil in [true, false] {
        let request = |_| [0.1, 0.0];
        let right = Rig::new(setup(oil)).run(1500, request);
        assert!(right[100].place > 0.055 && right[0].terms.out > 0.0);
        // Com o transmissor ao contrário, 50 mm lê-se 150, e o cilindro foge do pedido.
        let wrong = Setup {
            backwards: true,
            ..setup(oil)
        };
        let rows = Rig::new(wrong).run(1500, request);
        near("lê ao contrário", rows[0].read.value, 0.15, 1e-6);
        assert!(rows[100].place < 0.045);
        let end = &rows[1499];
        near("erro no fim", end.terms.error, -0.1, 1e-6);
        assert!(end.terms.error.abs() > rows[0].terms.error.abs());
        assert!(end.terms.cut && end.terms.out == -1.0);
        assert_eq!((end.place, end.speed), (0.0, 0.0), "encostado ao batente");
    }
}

#[test]
fn e68_pedido_fora_do_curso() {
    let request = |k| [if k < 1000 { 0.25 } else { 0.1 }, 0.0];
    for oil in [true, false] {
        let rows = Rig::new(setup(oil)).run(3000, request);
        assert!(rows.iter().all(|r| (0.0..=0.2).contains(&r.place)));
        let before = &rows[999];
        assert_eq!((before.request, before.used), (0.25, 0.2));
        near("no fim do curso", 1000.0 * before.place, 200.0, 1.0);
        assert!(rows[1000].terms.out < 0.0, "volta logo");
        // No ar, as pressões têm primeiro de trocar de lado.
        assert!(rows[1100].place < 0.195);
        near("no pedido novo", 1000.0 * rows[2999].place, 100.0, 1.0);
        assert!(before.terms.i.abs() < 1.0);
    }
    // Sem limitador nem bloqueio, a integral prende o comando do lado errado.
    let loose = Setup {
        limited: false,
        rules: Rules {
            holds_at_limit: false,
            ..NOMINAL
        },
        ..setup(true)
    };
    let rows = Rig::new(loose).run(1100, request);
    assert!(rows[999].terms.i > 5.0 && rows[1000].terms.out > 0.0);
}

/// Um degrau e uma carga no circuito completo, com o balanço de massa de cada câmara.
fn complete(oil: bool, integral: bool, steps: usize) -> Vec<Row> {
    let mut rules = gains(oil);
    if !integral {
        rules.ki = 0.0;
    }
    let mut rig = Rig::new(Setup {
        rules,
        steps,
        ..setup(oil)
    });
    let before = rig.held(oil);
    let rows = rig.run(SAMPLES, events);
    for ((now, before), entered) in rig.held(oil).iter().zip(before).zip(rig.entered) {
        near("balanço", now - before, entered, 0.001 * before);
    }
    rows
}

/// O circuito completo contra o contrato e contra a referência.
fn e70(oil: bool, integral: bool, reference: [f64; 4]) {
    // Com o passo a encolher, a resposta tem de ir ter à da referência.
    let [over, settle, off, recover] = reference;
    like(
        &metrics(&complete(oil, integral, 40)),
        over,
        settle,
        off,
        recover,
    );
    // O contrato cumpre-se com o passo de todos os dias.
    let rows = complete(oil, integral, STEPS);
    let m = metrics(&rows);
    // O pré-equilíbrio: nada mexe antes do pedido.
    assert!(rows[..250].iter().all(|r| (r.place - 0.05).abs() < 1e-6));
    assert!(m.over <= 5.0 && m.settle.unwrap() <= 2.5, "{m:?}");
    assert!(m.off <= 20.0 && m.recover.unwrap() <= 2.0, "{m:?}");
    assert!(m.last <= 0.5, "{m:?}");
    assert!(rows.iter().all(|r| r.read.is_good()));
    assert!(rows.iter().all(|r| r.place > 0.04 && r.place < 0.12));
    // A carga fica com 1 bar entre as câmaras, e o centro fechado aguenta-a sem comando.
    let end = &rows[4000];
    near("Δp", (end.pressures[0] - end.pressures[1]) / 1e5, 1.0, 0.05);
    near("carretel", end.spool, 0.0, 0.01);
}

#[test]
fn e70_oleo() {
    e70(true, true, [2.118, 1.350, 0.134, 0.0]);
}

#[test]
fn e70_oleo_sem_integral() {
    e70(true, false, [0.0, 0.498, 0.177, 0.0]);
}

#[test]
fn e70_ar() {
    e70(false, true, [3.306, 1.874, 11.507, 0.894]);
}

#[test]
fn e70_ar_sem_integral() {
    e70(false, false, [1.786, 0.706, 11.992, 0.474]);
}

/// As quatro curvas da E70 em CSV: `RUSTSIMU_PROVA=<pasta> cargo test -p rustsimu-core --test
/// simulacao escreve_as_curvas -- --ignored`.
#[test]
#[ignore = "escreve ficheiros para rever à vista"]
fn escreve_as_curvas() {
    let folder = std::path::PathBuf::from(std::env::var("RUSTSIMU_PROVA").expect("RUSTSIMU_PROVA"));
    std::fs::create_dir_all(&folder).unwrap();
    for (oil, integral) in [(true, true), (true, false), (false, true), (false, false)] {
        let mut rules = gains(oil);
        if !integral {
            rules.ki = 0.0;
        }
        let rows = complete(oil, integral, STEPS);
        let (fluid, edges) = match oil {
            true => ("oleo", ["P-A", "B-T", "P-B", "A-T"]),
            false => ("ar", ["1-4", "2-3", "1-2", "4-5"]),
        };
        let mut out = format!(
            "# E70 {fluid}; Kp {} Ki {} Kd {} Tf {} s; período {PERIOD} s; início 50 mm; 4 mm² por \
             aresta; {:?}\nt_s,pedido_mm,pedido_usado_mm,medida_mm,qualidade,posicao_mm,\
             velocidade_mm_s,erro_mm,P,I,D,saida_bruta,saida,sensor_mA,comando_V,carretel",
            rules.kp,
            rules.ki,
            rules.kd,
            rules.filter,
            metrics(&rows)
        );
        for what in ["area_mm2", "caudal_l_min"] {
            for edge in edges {
                write!(out, ",{what}_{edge}").unwrap();
            }
        }
        out.push_str(",pA_bar_abs,pB_bar_abs,carga_N\n");
        for (k, r) in rows.iter().enumerate() {
            let t = &r.terms;
            write!(out, "{:.3}", k as f64 * PERIOD).unwrap();
            let mm = |x: f64| 1000.0 * x;
            for x in [mm(r.request), mm(r.used), mm(r.read.value)] {
                write!(out, ",{x:.4}").unwrap();
            }
            write!(out, ",{:?}", r.read.quality).unwrap();
            let rest = [
                mm(r.place),
                mm(r.speed),
                mm(t.error),
                t.p,
                t.i,
                t.d,
                t.raw,
                t.out,
            ];
            let rest = rest.into_iter().chain([mm(r.amps), r.volts, r.spool]);
            let rest = rest.chain(r.areas).chain(r.flows);
            for x in rest.chain(r.pressures.map(|p| p / 1e5)).chain([r.load]) {
                write!(out, ",{x:.5}").unwrap();
            }
            out.push('\n');
        }
        let kind = if integral { "pid" } else { "pd" };
        std::fs::write(folder.join(format!("E70-{fluid}-{kind}.csv")), out).unwrap();
    }
}
