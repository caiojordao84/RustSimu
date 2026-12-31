//! O comparador, o PID e a realimentação de estado na bancada: os ensaios E31 a E40 de
//! `Lote-E-criterios.md`.

use crate::blocos::both;
use crate::comum::bancada::near;
use rustsimu_core::sim::solver::blocks::{
    Gain, Kind, Measure, Mismatch, Mode, Motion, Pid, Rules, StateFeedback, Terms,
};
use rustsimu_core::sim::solver::signals::{Quality, Sample, Unit};

/// Uma amostra com o pedido e a medida bons.
fn sample(pid: &mut Pid, request: f64, read: f64, period: f64) -> Terms {
    pid.sample(request, Sample::good(read), true, period)
}

#[test]
fn e31_comparador_com_memoria() {
    let kind = Kind::Switch {
        on: 6.0,
        off: 4.0,
        low: 0.0,
        high: 10.0,
        starts_on: false,
    };
    let steps = [5.0, 6.0, 5.0, 4.0, 5.0];
    for each in [1, 20] {
        let samples = 5 * each;
        let seen = both(kind, 0.01, samples, |t| {
            [steps[(t / 0.01).round() as usize / each], 0.0, 0.0]
        });
        let expected = [0.0, 10.0, 10.0, 0.0, 0.0];
        for (k, volts) in seen.iter().enumerate() {
            near("comparador", *volts, expected[k / each], 1e-6);
        }
        let changes = seen.windows(2).filter(|w| w[0] != w[1]).count();
        assert_eq!(changes, 2, "com {each} amostras por valor");
    }
}

#[test]
fn e32_acao_proporcional() {
    for (reversed, expected) in [(false, [4.0, -4.0]), (true, [-4.0, 4.0])] {
        let pid = Pid::new(Rules {
            kp: 2.0,
            reversed,
            ..Rules::default()
        });
        let seen = both(Kind::Pid(pid), 0.01, 2, |t| {
            [if t < 0.005 { 5.0 } else { 1.0 }, 3.0, 0.0]
        });
        near("pedido acima", seen[0], expected[0], 1e-6);
        near("pedido abaixo", seen[1], expected[1], 1e-6);
    }
    // Ligado a um processo, a ação direta aproxima a medida do pedido e a inversa afasta-a.
    for (reversed, closer) in [(false, true), (true, false)] {
        let mut pid = Pid::new(Rules {
            kp: 2.0,
            reversed,
            ..Rules::default()
        });
        let mut x = 3.0;
        for _ in 0..100 {
            x += 0.01 * sample(&mut pid, 5.0, x, 0.01).out;
        }
        assert_eq!((x - 5.0f64).abs() < 2.0, closer);
    }
}

#[test]
fn e33_acao_integral_discreta() {
    let pid = Pid::new(Rules {
        kp: 0.0,
        ki: 3.0,
        ..Rules::default()
    });
    // Erro de 2 nas primeiras 50 amostras, e nenhum depois.
    let seen = both(Kind::Pid(pid), 0.01, 60, |t| {
        [if t < 0.495 { 2.0 } else { 0.0 }, 0.0, 0.0]
    });
    near("primeira saída", seen[0], 0.0, 1e-12);
    near("segunda", seen[1], 0.06, 1e-6);
    near("ao fim de 50", seen[50], 3.0, 1e-6);
    near("sem erro fica", seen[59], 3.0, 1e-6);
}

#[test]
fn e34_derivada_na_medida() {
    let mut pid = Pid::new(Rules {
        kp: 0.0,
        kd: 1.0,
        filter: 0.02,
        ..Rules::default()
    });
    let d = |pid: &mut Pid, r, x| sample(pid, r, x, 0.002).d;
    // Nem a primeira amostra nem um pedido novo dão impulso.
    near("arranque", d(&mut pid, 0.0, 0.05), 0.0, 1e-12);
    near("só o pedido", d(&mut pid, 0.1, 0.05), 0.0, 1e-12);
    // −0,01 / 0,022, e depois decai por 0,02 / 0,022.
    near("a medida", d(&mut pid, 0.1, 0.06), -0.454_545, 1e-6);
    near("a decair", d(&mut pid, 0.1, 0.06), -0.413_223, 1e-6);
}

#[test]
fn e35_saturacao_da_integral() {
    for (holds, first, integral) in [(true, -0.2, 0.0), (false, 1.0, 5.0)] {
        let mut pid = Pid::new(Rules {
            kp: 2.0,
            ki: 1.0,
            limits: [-1.0, 1.0],
            holds_at_limit: holds,
            ..Rules::default()
        });
        for _ in 0..500 {
            let terms = sample(&mut pid, 1.0, 0.0, 0.01);
            assert!(terms.out == 1.0 && terms.cut);
        }
        near("integral", pid.integral(), integral, 1e-9);
        near(
            "ao inverter",
            sample(&mut pid, -0.1, 0.0, 0.01).out,
            first,
            1e-9,
        );
    }
    // No limite, a integral ainda pode andar para dentro.
    let mut pid = Pid::new(Rules {
        kp: 0.0,
        ki: 1.0,
        offset: 2.0,
        limits: [-1.0, 1.0],
        ..Rules::default()
    });
    for _ in 0..100 {
        sample(&mut pid, -1.0, 0.0, 0.01);
    }
    near("para dentro", pid.integral(), -1.0, 1e-9);
}

#[test]
fn e36_manual_para_automatico() {
    // Com uma medida a subir 0,05 por amostra e já assente, a derivada dá −0,05; o erro de 0,15 dá
    // o P.
    let mut pid = Pid::new(Rules {
        kp: 1.0,
        ki: 1.0,
        kd: 0.01,
        ..Rules::default()
    });
    pid.manual(0.4);
    let mut x = 0.0;
    for _ in 0..20 {
        near("em manual", sample(&mut pid, 9.0, x, 0.01).out, 0.4, 1e-12);
        x += 0.05;
    }
    pid.automatic();
    assert_eq!(pid.mode(), Mode::Taking(0.4));
    let first = sample(&mut pid, x + 0.15, x, 0.01);
    for (what, measured, expected) in [
        ("P", first.p, 0.15),
        ("D", first.d, -0.05),
        ("I", first.i, 0.30),
        ("comando", first.out, 0.40),
    ] {
        near(what, measured, expected, 1e-9);
    }
    // A seguir é um PID como os outros: 0,3 + 0,15 × 0,01.
    near(
        "depois",
        sample(&mut pid, x + 0.15, x, 0.01).i,
        0.3015,
        1e-9,
    );
    assert_eq!(pid.mode(), Mode::Automatic);
}

#[test]
fn e37_perda_de_medida() {
    let mut pid = Pid::new(Rules {
        kp: 2.0,
        ki: 1.0,
        kd: 1.0,
        filter: 0.02,
        neutral: 0.5,
        ..Rules::default()
    });
    for k in 0..50 {
        sample(&mut pid, 1.0, 0.01 * f64::from(k), 0.01);
    }
    let kept = pid.integral();
    assert!(kept > 0.1);
    for quality in [Quality::Expired, Quality::Open, Quality::Over] {
        let lost = pid.sample(1.0, Sample::with(9.0, quality), true, 0.01);
        assert_eq!((lost.out, lost.quality), (0.5, quality));
    }
    // A medida volta com outro valor, mas só conta depois de confirmada.
    let waiting = sample(&mut pid, 1.0, 0.8, 0.01);
    assert_eq!((waiting.out, pid.mode()), (0.5, Mode::Failed));
    assert_eq!(pid.integral(), kept);
    pid.confirm();
    let back = sample(&mut pid, 1.0, 0.8, 0.01);
    near("a derivada recomeça", back.d, 0.0, 1e-12);
    near("sem pico", back.out, 2.0 * 0.2 + kept, 1e-12);
    // Confirmar com a medida ainda perdida não serve de nada.
    pid.sample(1.0, Sample::with(0.0, Quality::Open), true, 0.01);
    pid.confirm();
    pid.sample(1.0, Sample::with(0.0, Quality::Open), true, 0.01);
    assert_eq!(pid.mode(), Mode::Failed);
}

// --- Realimentação de estado ----------------------------------------------------------------------

fn law(request: f64, position: f64, speed: f64) -> StateFeedback {
    let gain = |state: &str, unit, gain| Gain {
        state: state.into(),
        unit,
        gain,
    };
    StateFeedback {
        request,
        gains: vec![
            gain("posição", Unit::Metre, position),
            gain("velocidade", Unit::MetrePerSecond, speed),
        ],
    }
}

fn measure(state: &str, unit: Unit, value: f64) -> Measure<'_> {
    Measure { state, unit, value }
}

#[test]
fn e38_estado_com_referencia() {
    let law = law(4.0, 4.0, 0.5);
    let (x, v) = (
        measure("posição", Unit::Metre, 0.08),
        measure("velocidade", Unit::MetrePerSecond, 0.02),
    );
    // 4 × 0,1 − 4 × 0,08 − 0,5 × 0,02, por qualquer ordem e noutra unidade.
    let mm = measure("posição", Unit::Millimetre, 80.0);
    for states in [[x, v], [v, x], [mm, v]] {
        near("comando", law.command(0.1, &states).unwrap(), 0.07, 1e-12);
    }
    let count = Mismatch::Count {
        wanted: 2,
        given: 1,
    };
    assert_eq!(law.command(0.1, &[x]), Err(count));
    let named = measure("aceleração", Unit::MetrePerSecond, 0.02);
    let missing = Mismatch::Missing("velocidade".into());
    assert_eq!(law.command(0.1, &[x, named]), Err(missing));
    let wrong = measure("velocidade", Unit::Metre, 0.02);
    let unlike = Mismatch::Unlike("velocidade".into());
    assert_eq!(law.command(0.1, &[x, wrong]), Err(unlike));
    // A velocidade e a aceleração tiradas da posição, em x = 3·t².
    let mut motion = Motion::default();
    for k in 0..=100 {
        motion.follow(3.0 * (f64::from(k) * 0.001).powi(2), 0.001);
    }
    near("velocidade", motion.speed(), 0.6, 0.004);
    near("aceleração", motion.acceleration(), 6.0, 1e-6);
}

/// Um duplo integrador com K = [6, 5] e N = 6, pedido de 1, do repouso: a posição em cada
/// milissegundo.
fn double_integrator(seconds: usize, disturbance: f64) -> Vec<f64> {
    let (law, dt) = (law(6.0, 6.0, 5.0), 0.001);
    let (mut x, mut v, mut seen) = (0.0, 0.0, vec![0.0]);
    for _ in 0..seconds * 1000 {
        let states = [
            measure("posição", Unit::Metre, x),
            measure("velocidade", Unit::MetrePerSecond, v),
        ];
        let a = law.command(1.0, &states).unwrap() + disturbance;
        // Exato com o comando parado durante a amostra.
        x += v * dt + a * dt * dt / 2.0;
        v += a * dt;
        seen.push(x);
    }
    seen
}

#[test]
fn e39_polos_em_malha_fechada() {
    let seen = double_integrator(10, 0.0);
    for k in [250, 500, 1000, 2000, 4000] {
        let t = k as f64 / 1000.0;
        // Só com os polos em −2 e −3 a resposta é esta.
        let expected = 1.0 - 3.0 * (-2.0 * t).exp() + 2.0 * (-3.0 * t).exp();
        near("posição", seen[k], expected, 0.005 * expected);
    }
    near("a 1 s", seen[1000], 0.693_57, 0.005 * 0.693_57);
    near("no fim", seen[10_000], 1.0, 1e-5);
}

#[test]
fn e40_perturbacao_no_controlo_de_estado() {
    near(
        "com perturbação",
        double_integrator(10, -0.6)[10_000],
        0.9,
        1e-5,
    );
}
