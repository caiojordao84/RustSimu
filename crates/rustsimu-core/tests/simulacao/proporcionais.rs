//! Do pedido em tensão à posição do carretel, na bancada: os ensaios E51 a E55, E59 e E60 de
//! `Lote-E-criterios.md`. As passagens, os reguladores e a bomba estão nos ensaios da `fluidos`.

use crate::comum::bancada::near;
use fluidos::rede::{
    condutancia_orificio, Aresta, Camara, CarretelContinuo, Embolo, Perfil, Rede, Regra,
};
use rustsimu_core::sim::solver::control::Deviation;
use rustsimu_core::sim::solver::proportional::{Amplifier, CoilOutput, SetpointCard, Solenoids};
use rustsimu_core::sim::solver::signals::{Quality, Sample, Span};
use rustsimu_core::sim::solver::values::{Circuit, Element::*, Source::Dc};

/// 0,2 A/V até 1,6 A, a 24 V.
const AMPLIFIER: Amplifier = Amplifier {
    gain: 0.2,
    most: 1.6,
    jump: 0.0,
    least_supply: 20.0,
};

#[test]
fn e51_cartao_de_referencia() {
    let stroke = Span::new([0.0, 200.0], [0.0, 10.0]).unwrap();
    let mut card = SetpointCard::new(vec![2.5, 5.0, 7.5], [0.0; 4], 20.0);
    for (chosen, millimetres) in [(0, 50.0), (2, 150.0), (1, 100.0)] {
        let asked = card.follow(chosen, 24.0, 0.01);
        near("pedido", asked.value, millimetres / 20.0, 1e-9);
        near(
            "posição",
            stroke.value(asked.value).value,
            millimetres,
            1e-9,
        );
    }
    // O zero da posição e o neutro da válvula são sinais diferentes na mesma gama.
    let valve = Span::new([-1.0, 1.0], [0.0, 10.0]).unwrap();
    near("0 mm", stroke.signal(0.0).value, 0.0, 1e-12);
    near("neutro", valve.signal(0.0).value, 5.0, 1e-12);
    // Uma posição do cartão que não existe não é um pedido de zero.
    assert_eq!(card.follow(9, 24.0, 0.01).quality, Quality::Unlinked);
}

#[test]
fn e52_comando_bipolar() {
    for signals in [[0.0, 10.0], [0.004, 0.02]] {
        let valve = Span::new([-1.0, 1.0], signals).unwrap();
        let middle = (signals[0] + signals[1]) / 2.0;
        for (signal, position) in [(signals[0], -1.0), (middle, 0.0), (signals[1], 1.0)] {
            let asked = valve.value(signal);
            near("carretel", asked.value, position, 1e-9);
            assert!(asked.is_good());
        }
    }
    // 0 V com alimentação é um pedido; sem ela não é pedido nenhum.
    let mut card = SetpointCard::new(vec![0.0], [0.0; 4], 20.0);
    assert!(card.follow(0, 24.0, 0.01).is_good());
    let off = card.follow(0, 0.0, 0.01);
    assert_eq!(off, Sample::with(0.0, Quality::NoSupply));
    let command = AMPLIFIER.command(off, 24.0);
    assert_eq!(command.amps.quality, Quality::NoSupply);
    assert!(AMPLIFIER.command(Sample::good(0.0), 24.0).amps.is_good());
}

#[test]
fn e53_amplificador_de_corrente() {
    for (volts, amps, cut) in [
        (-10.0, -1.6, true),
        (-4.0, -0.8, false),
        (0.0, 0.0, false),
        (10.0, 1.6, true),
    ] {
        let command = AMPLIFIER.command(Sample::good(volts), 24.0);
        near("corrente", command.amps.value, amps, 1e-12);
        assert_eq!(command.cut, cut, "a {volts} V");
        // Com 12 Ω os 24 V chegam; com 20 Ω só dão para 1,2 A.
        for (ohms, reach) in [(12.0, 1.6f64), (20.0, 1.2)] {
            let mut c = Circuit::default();
            let (zero, out) = (c.node(Some(Dc(0.0))), c.node(None));
            let load = c.connect(out, zero, Resistor(ohms)).unwrap();
            let source = c.current_source((out, zero), 0.0, 24.0).unwrap();
            source.drive(&mut c, command.amps.value).unwrap();
            c.step(0.001).unwrap();
            let expected = amps.clamp(-reach, reach);
            near("na carga", c.reading(load).unwrap().amps, expected, 0.005);
            assert_eq!(source.is_limited(&c), amps.abs() > reach);
        }
    }
    // Dois canais: cada sentido na sua bobina, e nunca as duas.
    let channels = |volts| AMPLIFIER.channels(Sample::good(volts), 24.0);
    assert_eq!(channels(4.0), [0.8, 0.0]);
    assert_eq!(channels(-4.0), [0.0, 0.8]);
    // O salto das fichas: 25 % da corrente máxima logo que o pedido sai do zero.
    let jumps = Amplifier {
        jump: 0.25,
        gain: 0.16,
        ..AMPLIFIER
    };
    for (volts, amps) in [(0.0, 0.0), (0.001, 0.400_12), (5.0, 1.0), (10.0, 1.6)] {
        let command = jumps.command(Sample::good(volts), 24.0);
        near("com salto", command.amps.value, amps, 1e-6);
        assert!(!command.cut);
    }
}

/// Uma bobina de 12 Ω e 120 mH.
fn coil(c: &mut Circuit, a: usize, b: usize) -> [usize; 2] {
    let inside = c.node(None);
    let ohms = c.connect(a, inside, Resistor(12.0)).unwrap();
    [ohms, c.connect(inside, b, Inductor(0.12)).unwrap()]
}

#[test]
fn e54_solenoide_rl() {
    for dt in [0.0005, 0.001, 0.0025] {
        let mut c = Circuit::default();
        let (plus, zero) = (c.node(Some(Dc(12.0))), c.node(Some(Dc(0.0))));
        // Um amperímetro de 1 mΩ em série.
        let after = c.node(None);
        let meter = c.connect(plus, after, Resistor(0.001)).unwrap();
        let [ohms, _] = coil(&mut c, after, zero);
        let mut run = |seconds: f64| {
            for _ in 0..(seconds / dt).round() as usize {
                c.step(dt).unwrap();
            }
            (c.reading(meter).unwrap().amps, c.reading(ohms).unwrap())
        };
        near("aos 10 ms", run(0.01).0, 0.632_12, 0.005 * 0.632_12);
        let (amps, heat) = run(0.19);
        near("em regime", amps, 1.0, 0.005);
        near("perda", heat.volts * heat.amps, 12.0, 0.06);
    }
}

#[test]
fn e55_solenoides_opostos() {
    let pair = Solenoids {
        newton_per_amp: [20.0, 20.0],
        spring: 10_000.0,
        stroke: 0.002,
    };
    near("força", pair.force([0.8, 0.3]), 10.0, 1e-9);
    near("deslocamento", pair.rest([0.8, 0.3]), 0.001, 1e-9);
    near("em parte do curso", pair.target([0.8, 0.3]), 0.5, 1e-9);
    near("ao contrário", pair.rest([0.3, 0.8]), -0.001, 1e-9);
    near("o batente", pair.rest([5.0, 0.0]), 0.002, 1e-12);
    // Iguais anulam-se na força, e aquecem na mesma: 2 × 12 Ω × 0,5².
    near("equilíbrio", pair.force([0.5, 0.5]), 0.0, 1e-12);
    let mut c = Circuit::default();
    let (plus, zero) = (c.node(Some(Dc(6.0))), c.node(Some(Dc(0.0))));
    let coils = [0; 2].map(|_| c.connect(plus, zero, Resistor(12.0)).unwrap());
    c.step(0.001).unwrap();
    let watts = coils
        .map(|b| c.reading(b).unwrap())
        .map(|r| r.volts * r.amps);
    near("calor", watts.iter().sum(), 6.0, 0.03);
}

/// O cartão, o amplificador, a bobina, o carretel e um cilindro de óleo, passo a passo.
struct Chain {
    card: SetpointCard,
    c: Circuit,
    supply: usize,
    out: CoilOutput,
    inductor: usize,
    spool: CarretelContinuo,
    oil: Rede,
    first: usize,
}

const STEP: f64 = 0.001;

impl Chain {
    fn new() -> Self {
        let mut c = Circuit::default();
        let (plus, zero, a) = (c.node(None), c.node(Some(Dc(0.0))), c.node(None));
        let supply = c.connect(plus, zero, Voltage(Dc(24.0))).unwrap();
        let [_, inductor] = coil(&mut c, a, zero);
        let out = CoilOutput::wire(&mut c, [plus, zero, a], 1.0).unwrap();
        let edge = Aresta {
            de: 0,
            para: 0,
            positiva: true,
            perfil: Perfil::default(),
            cheia: condutancia_orificio(1.0, 0.65, 850.0),
            fuga: 0.0,
            regra: Regra::Livre,
        };
        let spool = CarretelContinuo::quatro_tres(0.02, edge);
        let mut oil = Rede::de_oleo();
        let [p, t] = [0; 2].map(|_| oil.atmosfera());
        oil.volumes[p].kpa = 2600.0;
        let [a, b] = [0; 2].map(|_| oil.volume(1350.0, 0.1));
        oil.embolos.push(Embolo {
            camaras: vec![Camara::avanco(a, 10.0), Camara::retorno(b, 10.0, 50.0)],
            curso: 50.0,
            massa: 10.0,
            atrito: [4.0, 0.0],
            ..Embolo::default()
        });
        Self {
            card: SetpointCard::new(vec![0.0, 10.0], [0.5; 4], 20.0),
            first: spool.liga(&mut oil, &[p, t, a, b]),
            c,
            supply,
            out,
            inductor,
            spool,
            oil,
        }
    }

    /// Um passo, com esta alimentação e o cartão no pedido de 10 V. Devolve o pedido.
    fn step(&mut self, supply: f64) -> f64 {
        let amplifier = Amplifier {
            gain: 0.1,
            most: 1.0,
            ..AMPLIFIER
        };
        let asked = self.card.follow(1, supply, STEP);
        let amps = amplifier.command(asked, supply).amps.value;
        (self.c.replace(self.supply, Voltage(Dc(supply)))).unwrap();
        self.out.drive(&mut self.c, amps).unwrap();
        self.c.step(STEP).unwrap();
        let magnet = Solenoids {
            newton_per_amp: [20.0, 0.0],
            spring: 10_000.0,
            stroke: 0.002,
        };
        self.spool.pedido = magnet.target([self.amps(), 0.0]);
        self.spool.anda(STEP);
        self.spool.aplica(&mut self.oil, self.first);
        self.oil.passo(STEP);
        asked.value
    }

    fn amps(&self) -> f64 {
        self.c.reading(self.inductor).unwrap().amps
    }
}

#[test]
fn e59_rampa_de_comando() {
    let mut chain = Chain::new();
    let mut asked = 0.0;
    for _ in 0..3000 {
        asked = chain.step(24.0);
    }
    near("antes do corte", asked, 6.0, 1e-6);
    let before = (chain.amps(), chain.spool.posicao());
    near("na bobina", before.0, 0.6, 0.003);
    near("o carretel", before.1, 0.6, 0.012);
    let place = chain.oil.embolos[0].posicao;
    // 1 mm² a 12,5 bar são 35,25 cm³/s; com a abertura a crescer 0,2 por segundo durante 3 s, menos
    // os 30 ms da bobina e do carretel, o cilindro de 10 cm² e 50 cm de curso anda isto.
    near("o cilindro", place, 0.0622, 0.0006);
    // Sem alimentação o pedido cai logo; a corrente e o carretel não.
    assert_eq!(chain.step(0.0), 0.0);
    assert!(chain.amps() > 0.5 && chain.spool.posicao() > 0.5);
    for _ in 1..10 {
        chain.step(0.0);
    }
    // Com L/R de 10 ms, resta 1/e.
    near("aos 10 ms", chain.amps(), before.0 * 0.367_88, 0.005 * 0.6);
    assert!(chain.spool.posicao() > 0.3);
    for _ in 0..990 {
        chain.step(0.0);
    }
    near("corrente no fim", chain.amps(), 0.0, 1e-4);
    near("carretel ao centro", chain.spool.posicao(), 0.0, 1e-4);
    // O cilindro trava onde chegou: nem volta ao princípio, nem continua.
    let stopped = chain.oil.embolos[0].posicao;
    assert!(stopped >= place);
    for _ in 0..1000 {
        chain.step(0.0);
    }
    near(
        "fica onde está",
        chain.oil.embolos[0].posicao,
        stopped,
        1e-4,
    );
}

#[test]
fn e60_realimentacao_do_carretel() {
    let mut spool = CarretelContinuo::novo(0.02, Vec::new());
    spool.poe(0.2);
    spool.preso = true;
    spool.pedido = 0.6;
    for dt in [0.0007, 0.01, 1.0] {
        let (mut alarm, mut now) = (Deviation::new(0.1, 0.1), 0.0);
        loop {
            let error = spool.pedido - spool.posicao();
            near("erro", error, 0.4, 1e-12);
            let step = alarm.due(error).map_or(dt, |s| s.min(dt));
            spool.anda(step);
            now += step;
            if alarm.follow(error, step) {
                break;
            }
        }
        near("dispara", now, 0.1, 1e-9);
        near("posição mostrada", spool.posicao(), 0.2, 1e-12);
        // Fica disparado até alguém o repor.
        assert!(alarm.follow(0.0, 1.0));
        alarm.reset();
        assert!(!alarm.follow(0.0, 1.0));
    }
    // Um desvio de 50 ms não dispara, nem dois com uma pausa no meio.
    let mut alarm = Deviation::new(0.1, 0.1);
    for (error, seconds) in [(0.4, 0.05), (0.0, 0.01), (-0.4, 0.09), (0.1, 5.0)] {
        assert!(!alarm.follow(error, seconds));
    }
}
