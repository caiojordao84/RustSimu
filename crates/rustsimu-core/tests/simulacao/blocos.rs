//! Os blocos de controlo, em diagrama e na rede elétrica, na bancada. São os ensaios E21 a E30 de
//! `Lote-E-criterios.md`, e as duas vistas da E09.

use crate::comum::bancada::near;
use rustsimu_core::sim::solver::blocks::{
    Block, Board, BoardFault, Diagram, DiagramFault, Kind, Placed, Rails, Wire,
};
use rustsimu_core::sim::solver::signals::{Quality, Sample, Span};
use rustsimu_core::sim::solver::values::{Circuit, Element::*, Source::Dc};

/// Um bloco com uma só entrada pesada.
fn scale(weight: f64, offset: f64) -> Kind {
    Kind::Sum {
        weights: [weight, 0.0, 0.0],
        offset,
    }
}

pub fn placed(kind: Kind, from: [Wire; 3]) -> Placed {
    Placed {
        block: Block::new(kind).unwrap(),
        from,
    }
}

fn after(block: usize) -> [Wire; 3] {
    [Wire::Block(block), Wire::Open, Wire::Open]
}

const OUTSIDE: [Wire; 3] = [Wire::Outside(0), Wire::Outside(1), Wire::Outside(2)];

/// Uma placa a ± 30 V, com as três entradas em fontes que se podem mudar.
pub struct Bench {
    pub c: Circuit,
    pub board: Board,
    sources: [usize; 3],
    pub inputs: [usize; 3],
    rails: Rails,
    pub zero: usize,
}

impl Bench {
    pub fn new(period: f64) -> Self {
        let mut c = Circuit::default();
        let [zero, plus, minus] = [0.0, 30.0, -30.0].map(|v| c.node(Some(Dc(v))));
        let inputs = [0; 3].map(|_| c.node(None));
        let sources = inputs.map(|n| c.connect(n, zero, Voltage(Dc(0.0))).unwrap());
        Self {
            board: Board::new(period, zero).unwrap(),
            c,
            sources,
            inputs,
            rails: Rails {
                plus: Some(plus),
                minus: Some(minus),
                efficiency: 1.0,
                least: 1.5,
            },
            zero,
        }
    }

    pub fn drive(&mut self, volts: [f64; 3]) {
        for (source, volts) in self.sources.iter().zip(volts) {
            self.c.replace(*source, Voltage(Dc(volts))).unwrap();
        }
    }

    /// Junta um bloco e devolve o nó da saída dele.
    pub fn add(&mut self, kind: Kind, inputs: [Option<usize>; 3]) -> usize {
        let (out, block) = (self.c.node(None), Block::new(kind).unwrap());
        (self.board)
            .add(&mut self.c, block, inputs, out, self.rails)
            .unwrap();
        out
    }
}

/// O mesmo bloco nas duas vistas, com as entradas de cada amostra. Têm de dar o mesmo, e devolve-se
/// a saída em cada uma.
pub fn both(kind: Kind, period: f64, samples: usize, input: impl Fn(f64) -> [f64; 3]) -> Vec<f64> {
    let used = kind.inputs();
    let mut from = [Wire::Open; 3];
    from[..used].copy_from_slice(&OUTSIDE[..used]);
    let mut diagram = Diagram::new(period, vec![placed(kind, from)]).unwrap();
    let mut bench = Bench::new(period);
    let inputs = bench.inputs;
    let nodes = [0, 1, 2].map(|i| (i < used).then_some(inputs[i]));
    let out = bench.add(kind, nodes);
    let mut seen = Vec::new();
    for k in 0..samples {
        let now = k as f64 * period;
        let values = input(now);
        assert_eq!(diagram.follow(now, &values.map(Sample::good)), 1);
        bench.drive(values);
        // Um passo de nada mete as entradas novas na rede antes da amostra.
        bench.c.step(1e-9 * period).unwrap();
        assert_eq!(bench.board.follow(&mut bench.c).unwrap(), 1);
        let (one, other) = (diagram.output(0), bench.board.output(0));
        near("as duas vistas", other.sample.value, one.sample.value, 2e-6);
        near("no fio", bench.c.volts(out), one.sample.value, 1e-5);
        assert_eq!(one.cut, other.cut, "aos {now} s");
        seen.push(one.sample.value);
        bench.c.step(period * (1.0 - 1e-9)).unwrap();
    }
    seen
}

/// Uma amostra por valor, na primeira entrada.
fn one_by_one(kind: Kind, values: &[f64]) -> Vec<f64> {
    both(kind, 0.01, values.len(), |t| {
        [values[(t / 0.01).round() as usize], 0.0, 0.0]
    })
}

fn all_near(what: &str, measured: &[f64], expected: &[f64]) {
    assert_eq!(measured.len(), expected.len());
    for (m, e) in measured.iter().zip(expected) {
        near(what, *m, *e, 1e-6);
    }
}

#[test]
fn e09_as_duas_vistas_leem_no_mesmo_instante() {
    for dt in [0.0007_f64, 0.002, 1.0] {
        for (change, first) in [(0.1, 0.1), (0.101, 0.11)] {
            let one = [Wire::Outside(0), Wire::Open, Wire::Open];
            let blocks = vec![placed(scale(1.0, 0.0), one)];
            let mut diagram = Diagram::new(0.01, blocks).unwrap();
            let mut bench = Bench::new(0.01);
            let input = [Some(bench.inputs[0]), None, None];
            bench.add(scale(1.0, 0.0), input);
            let (mut now, mut new, mut samples) = (0.0, [None; 2], [0; 2]);
            while now < 0.2 {
                let volts = if now >= change - 1e-9 { 5.0 } else { 1.0 };
                bench.drive([volts, 0.0, 0.0]);
                bench.c.step(1e-12).unwrap();
                samples[0] += diagram.follow(now, &[Sample::good(volts)]);
                samples[1] += bench.board.follow(&mut bench.c).unwrap();
                let seen = [diagram.output(0), bench.board.output(0)];
                for (new, seen) in new.iter_mut().zip(seen) {
                    if seen.sample.value > 4.9 && new.is_none() {
                        *new = Some(now);
                    }
                }
                let to_change = if now < change - 1e-9 {
                    change - now
                } else {
                    1.0
                };
                let step = dt.min(diagram.due(now)).min(to_change);
                bench.c.step(step - 1e-12).unwrap();
                now += step;
            }
            assert_eq!(samples, [20, 20], "uma amostra por período");
            for new in new {
                near("leitura nova", new.unwrap(), first, 1e-6);
            }
        }
    }
}

#[test]
fn e21_soma_ponderada() {
    let kind = Kind::Sum {
        weights: [2.0, -3.0, 0.0],
        offset: 0.0,
    };
    all_near("soma", &both(kind, 0.01, 1, |_| [4.0, 1.5, 9.0]), &[3.5]);
    // Com as entradas trocadas: 2 × 1,5 − 3 × 4.
    all_near(
        "trocadas",
        &both(kind, 0.01, 1, |_| [1.5, 4.0, 9.0]),
        &[-9.0],
    );
    let three = Kind::Sum {
        weights: [1.0; 3],
        offset: -0.5,
    };
    all_near(
        "as três",
        &both(three, 0.01, 1, |_| [1.0, 2.0, 4.0]),
        &[6.5],
    );
}

#[test]
fn e22_ganho_e_desvio() {
    let seen = one_by_one(scale(2.5, -5.0), &[0.0, 2.0, 4.0]);
    all_near("escala", &seen, &[-5.0, 0.0, 5.0]);
}

#[test]
fn e23_produto_e_quociente() {
    all_near(
        "produto",
        &both(Kind::Product, 0.01, 1, |_| [6.0, 0.5, 0.0]),
        &[3.0],
    );
    all_near(
        "quociente",
        &both(Kind::Quotient, 0.01, 1, |_| [6.0, 2.0, 0.0]),
        &[3.0],
    );
    // A divisão por zero diz-se onde aconteceu, e os blocos seguintes não recebem um NaN.
    let two = [Wire::Outside(0), Wire::Outside(1), Wire::Open];
    let integrator = Kind::Integrator {
        gain: 1.0,
        start: 2.0,
    };
    let blocks = vec![
        placed(Kind::Quotient, two),
        placed(scale(1.0, 1.0), after(0)),
        placed(integrator, after(1)),
    ];
    let mut diagram = Diagram::new(0.01, blocks).unwrap();
    for (k, divisor) in [2.0, 0.0, 0.0, 2.0].into_iter().enumerate() {
        let outside = [Sample::good(6.0), Sample::good(divisor)];
        diagram.follow(k as f64 * 0.01, &outside);
        let bad = divisor == 0.0;
        assert_eq!(diagram.faults(), if bad { vec![0] } else { vec![] });
        assert_eq!(diagram.output(0).sample.quality == Quality::Undefined, bad);
        assert_eq!(diagram.output(1).sample.is_good(), !bad);
        assert!((0..3).all(|i| diagram.output(i).sample.value.is_finite()));
    }
    // Só a primeira amostra foi somada: 2 + 4 × 0,01. Durante a falha, o integrador esperou.
    near("integrador", diagram.output(2).sample.value, 2.04, 1e-9);
}

#[test]
fn e24_limitador() {
    let kind = Kind::Limit {
        low: -3.0,
        high: 5.0,
    };
    let inputs = [-10.0, -3.0, 1.0, 5.0, 8.0];
    let seen = one_by_one(kind, &inputs);
    all_near("limitado", &seen, &[-3.0, -3.0, 1.0, 5.0, 5.0]);
    let block = Block::new(kind).unwrap();
    let cut = inputs.map(|x| {
        let sample = [Sample::good(x), Sample::default(), Sample::default()];
        block.output(&sample, 0.01).cut
    });
    assert_eq!(cut, [true, false, false, false, true]);
    // De uma gama para outra: −10 a 10 V em 0 a 10 V.
    let map = Kind::Map(Span::new([-10.0, 10.0], [0.0, 10.0]).unwrap());
    let seen = one_by_one(map, &[-12.0, -10.0, 0.0, 4.0, 11.0]);
    all_near("de gama a gama", &seen, &[0.0, 0.0, 5.0, 7.0, 10.0]);
}

#[test]
fn e25_zona_morta() {
    let seen = one_by_one(Kind::DeadZone(0.1), &[-0.4, -0.1, 0.0, 0.1, 0.4]);
    all_near("zona morta", &seen, &[-0.3, 0.0, 0.0, 0.0, 0.3]);
    // Não tem memória: a subir ou a descer, o mesmo valor dá o mesmo.
    let seen = one_by_one(Kind::DeadZone(0.1), &[0.4, 0.05, -0.4, 0.05]);
    all_near("sem memória", &seen, &[0.3, 0.0, -0.3, 0.0]);
}

#[test]
fn e26_rampa_assimetrica() {
    let kind = Kind::Ramp {
        up: 2.0,
        down: 4.0,
        start: 0.0,
    };
    let seen = both(kind, 0.01, 501, |t| {
        [if t < 2.999 { 8.0 } else { 0.0 }, 0.0, 0.0]
    });
    near("aos 3 s", seen[300], 6.0, 1e-6);
    near("aos 4 s", seen[400], 2.0, 1e-6);
    near("aos 4,5 s", seen[450], 0.0, 1e-6);
    near("aos 5 s", seen[500], 0.0, 1e-6);
    let jumps = seen.windows(2).map(|w| (w[1] - w[0]).abs());
    assert!(jumps.fold(0.0, f64::max) <= 0.04 + 1e-9);
}

#[test]
fn e27_integrador() {
    let kind = Kind::Integrator {
        gain: 0.5,
        start: 1.0,
    };
    // Reset dos 3,1 aos 3,5 s, com a entrada sempre em 2 V, salvo entre os 3 e os 3,1 s.
    let seen = both(kind, 0.01, 451, |t| {
        let (rest, reset) = ((2.999..3.099).contains(&t), (3.099..3.499).contains(&t));
        [
            if rest { 0.0 } else { 2.0 },
            f64::from(u8::from(reset)),
            0.0,
        ]
    });
    near("no princípio", seen[0], 1.0, 1e-9);
    near("aos 3 s", seen[300], 4.0, 1e-6);
    near("antes do reset", seen[309], 4.0, 1e-6);
    assert!(seen[310..=350].iter().all(|y| (y - 1.0).abs() < 1e-6));
    near("um segundo depois de largar", seen[450], 2.0, 1e-6);
}

#[test]
fn e28_derivada_filtrada() {
    for period in [0.001_f64, 0.005, 0.05] {
        let kind = Kind::Derivative {
            gain: 1.0,
            seconds: 0.05,
        };
        let at_50 = (0.05 / period).round() as usize;
        let seen = both(kind, period, at_50 + 1, |_| [1.0, 0.0, 0.0]);
        near("no salto", seen[0], 20.0, 1e-6);
        near("aos 50 ms", seen[at_50], 7.357_59, 1e-5);
    }
}

#[test]
fn e29_atraso_puro() {
    let pulse = |t: f64| [f64::from(u8::from((0.0099..0.0299).contains(&t))), 0.0, 0.0];
    let seen = both(Kind::Delay(5), 0.005, 16, pulse);
    let high: Vec<usize> = (0..16).filter(|&k| seen[k] > 0.5).collect();
    // De 35 ms (amostra 7) até 55 ms (amostra 11), sem a contar.
    assert_eq!(high, [7, 8, 9, 10]);
    // Durante uma pausa o tempo da simulação não anda, e a fila também não.
    let one = [Wire::Outside(0), Wire::Open, Wire::Open];
    let mut diagram = Diagram::new(0.005, vec![placed(Kind::Delay(5), one)]).unwrap();
    for (k, expected) in seen.iter().enumerate() {
        let now = k as f64 * 0.005;
        assert_eq!(diagram.follow(now, &[Sample::good(pulse(now)[0])]), 1);
        for _ in 0..50 {
            assert_eq!(diagram.follow(now, &[Sample::good(7.0)]), 0);
        }
        near(
            "com pausas",
            diagram.output(0).sample.value,
            *expected,
            1e-12,
        );
    }
}

#[test]
fn e30_amostragem_e_retencao() {
    let seen = both(Kind::Hold(0.02), 0.001, 61, |t| [t, 0.0, 0.0]);
    for (k, expected) in [
        (0, 0.0),
        (19, 0.0),
        (20, 0.02),
        (39, 0.02),
        (40, 0.04),
        (59, 0.04),
    ] {
        near("retenção", seen[k], expected, 1e-9);
    }
}

// --- O que as fichas têm a mais -------------------------------------------------------------------

#[test]
fn atrasos_de_primeira_e_segunda_ordem() {
    let step = |_| [2.0, 0.0, 0.0];
    let lag = Kind::Lag {
        gain: 3.0,
        seconds: 0.01,
    };
    // 6 × (1 − e⁻¹), e o mesmo com qualquer relógio.
    for (period, k) in [(0.001, 10), (0.01, 1)] {
        near("PT1", both(lag, period, 11, step)[k], 3.792_723, 1e-5);
    }
    // Valores de uma integração à parte, com 200 000 passos, para um e três T.
    let cases = [
        (0.5, [0.340_300, 1.124_355]),
        (1.0, [0.264_241, 0.800_852]),
        (1.0 + 1e-8, [0.264_241, 0.800_852]),
        (2.0, [0.177_737, 0.517_775]),
    ];
    for (damping, expected) in cases {
        let kind = Kind::SecondOrder {
            gain: 0.5,
            seconds: 0.01,
            damping,
        };
        for (period, each) in [(0.001, 10), (0.01, 1)] {
            let seen = both(kind, period, 3 * each + 1, step);
            near("PT2 em T", seen[each], expected[0], 1e-5);
            near("PT2 em 3T", seen[3 * each], expected[1], 1e-5);
        }
    }
    // O amortecimento máximo da ficha: 1 − e^(−t / 2000 T), quase.
    let slow = Kind::SecondOrder {
        gain: 0.5,
        seconds: 1e-5,
        damping: 1000.0,
    };
    near(
        "muito amortecido",
        both(slow, 0.001, 21, step)[20],
        0.632_12,
        1e-3,
    );
}

/// Uma placa com esta alimentação e esta carga, com a entrada em `volts`: a saída e o que cada
/// borne da alimentação fornece (A).
fn powered(plus: Option<f64>, minus: Option<f64>, volts: f64) -> (Sample, bool, f64, [f64; 2]) {
    let mut bench = Bench::new(0.01);
    let mut taken = [None; 2];
    let mut rail = |i: usize, volts: Option<f64>| {
        let volts = volts?;
        let node = bench.c.node(None);
        taken[i] = Some(
            bench
                .c
                .connect(node, bench.zero, Voltage(Dc(volts)))
                .unwrap(),
        );
        Some(node)
    };
    let (plus, minus) = (rail(0, plus), rail(1, minus));
    bench.rails = Rails {
        plus,
        minus,
        efficiency: 0.9,
        least: 1.5,
    };
    let input = [Some(bench.inputs[0]), None, None];
    let out = bench.add(scale(1.0, 0.0), input);
    bench.c.connect(out, bench.zero, Resistor(99.0)).unwrap();
    bench.drive([volts, 0.0, 0.0]);
    bench.c.step(1e-9).unwrap();
    for _ in 0..3 {
        bench.board.follow(&mut bench.c).unwrap();
        bench.c.step(0.01).unwrap();
    }
    let output = bench.board.output(0);
    let amps = taken.map(|b| b.map_or(0.0, |b| bench.c.reading(b).unwrap().amps.abs()));
    (output.sample, output.cut, bench.c.volts(out), amps)
}

#[test]
fn a_alimentacao_limita_a_saida() {
    // +15 V e −10 V deixam ± 10 V, a 90 %. A carga de 99 Ω com 1 Ω em série gasta 90 mA.
    let (sample, cut, volts, amps) = powered(Some(15.0), Some(-10.0), 12.0);
    near("limite de cima", sample.value, 9.0, 1e-6);
    assert!(cut);
    near("na carga", volts, 8.91, 1e-5);
    near("de A1", amps[0], 0.09, 1e-6);
    near("de A2", amps[1], 0.0, 1e-6);
    let (sample, _, _, amps) = powered(Some(15.0), Some(-10.0), -12.0);
    near("limite de baixo", sample.value, -9.0, 1e-6);
    near("de A1", amps[0], 0.0, 1e-6);
    near("de A2", amps[1], 0.09, 1e-6);
    let (sample, cut, ..) = powered(Some(15.0), Some(-10.0), 9.0);
    assert!(sample.is_good() && !cut);
    // Abaixo do mínimo não há saída, e com um borne só passa a tensão dele.
    let (sample, _, volts, _) = powered(Some(15.0), Some(-1.4), 5.0);
    assert_eq!(sample, Sample::with(0.0, Quality::NoSupply));
    near("sem alimentação", volts, 0.0, 1e-6);
    let (sample, ..) = powered(Some(15.0), None, 5.0);
    near("um borne só", sample.value, 15.0, 1e-6);
    assert_eq!(sample.quality, Quality::NoSupply);
}

#[test]
fn um_integrador_no_limite_volta_logo() {
    let mut bench = Bench::new(0.01);
    let kind = Kind::Integrator {
        gain: 10.0,
        start: 0.0,
    };
    let input = [Some(bench.inputs[0]), None, None];
    bench.add(kind, input);
    for k in 0..=200 {
        bench.drive([if k < 100 { 10.0 } else { -10.0 }, 0.0, 0.0]);
        bench.c.step(1e-9).unwrap();
        bench.board.follow(&mut bench.c).unwrap();
        // Chega a 30 V aos 0,3 s e fica; aos 1 s a entrada inverte, e 0,1 s depois está em 20 V.
        let expected = [(29, 29.0), (31, 30.0), (100, 30.0), (110, 20.0)];
        if let Some((_, volts)) = expected.iter().find(|e| e.0 == k) {
            near(
                "integrador",
                bench.board.output(0).sample.value,
                *volts,
                1e-6,
            );
        }
        bench.c.step(0.01 - 1e-9).unwrap();
    }
}

// --- A ordem e os anéis ---------------------------------------------------------------------------

#[test]
fn uma_cadeia_responde_na_mesma_amostra() {
    // Quatro blocos em fila, cada um a dobrar e a somar 1, colocados por qualquer ordem.
    for places in [[0, 1, 2, 3], [3, 2, 1, 0], [2, 0, 3, 1]] {
        let mut blocks = vec![placed(scale(2.0, 1.0), [Wire::Open; 3]); 4];
        for step in 0..4 {
            blocks[places[step]].from = match step {
                0 => [Wire::Outside(0), Wire::Open, Wire::Open],
                _ => after(places[step - 1]),
            };
        }
        let mut diagram = Diagram::new(0.01, blocks).unwrap();
        let mut bench = Bench::new(0.01);
        let nodes = [0; 4].map(|_| bench.c.node(None));
        for (place, rails) in (0..4).map(|p| (p, bench.rails)).collect::<Vec<_>>() {
            let step = places.iter().position(|&p| p == place).unwrap();
            let input = match step {
                0 => bench.inputs[0],
                _ => nodes[places[step - 1]],
            };
            let block = Block::new(scale(2.0, 1.0)).unwrap();
            (bench.board)
                .add(
                    &mut bench.c,
                    block,
                    [Some(input), None, None],
                    nodes[place],
                    rails,
                )
                .unwrap();
        }
        for (k, x) in [0.0, 0.5].into_iter().enumerate() {
            bench.drive([x, 0.0, 0.0]);
            bench.c.step(1e-9).unwrap();
            diagram.follow(k as f64 * 0.01, &[Sample::good(x)]);
            bench.board.follow(&mut bench.c).unwrap();
            // 16·x + 15.
            let last = places[3];
            near(
                "diagrama",
                diagram.output(last).sample.value,
                16.0 * x + 15.0,
                1e-9,
            );
            let volts = bench.board.output(last).sample.value;
            near("circuito", volts, 16.0 * x + 15.0, 1e-4);
            bench.c.step(0.01 - 1e-9).unwrap();
        }
    }
}

#[test]
fn e72_um_anel_sem_estado_e_recusado() {
    // y = 0,5·(2 − y) tem solução e y = 1 + y não; nenhum se resolve com um atraso às escondidas.
    for (weight, offset) in [(-0.5, 1.0), (1.0, 1.0)] {
        let alone = vec![placed(scale(weight, offset), after(0))];
        assert_eq!(
            Diagram::new(0.01, alone).err(),
            Some(DiagramFault::Loop(vec![0]))
        );
        let mut bench = Bench::new(0.01);
        let out = bench.c.node(None);
        let block = Block::new(scale(weight, offset)).unwrap();
        (bench.board)
            .add(
                &mut bench.c,
                block,
                [Some(out), None, None],
                out,
                bench.rails,
            )
            .unwrap();
        bench.c.step(1e-9).unwrap();
        assert_eq!(bench.board.follow(&mut bench.c), Err(BoardFault::Loop));
    }
    // Só se nomeiam os do anel: nem quem o alimenta, nem quem dele recebe.
    let sum = |from| placed(scale(1.0, 0.0), from);
    let blocks = vec![
        sum([Wire::Outside(0), Wire::Open, Wire::Open]),
        sum([Wire::Block(2), Wire::Block(0), Wire::Open]),
        sum(after(1)),
        sum(after(2)),
    ];
    assert_eq!(
        Diagram::new(0.01, blocks).err(),
        Some(DiagramFault::Loop(vec![1, 2]))
    );
    // Com um integrador no meio já não é um anel: y′ = 1 − y dá 1 − e⁻ᵗ.
    let error = Kind::Sum {
        weights: [1.0, -1.0, 0.0],
        offset: 0.0,
    };
    let integrator = Kind::Integrator {
        gain: 1.0,
        start: 0.0,
    };
    let blocks = vec![
        placed(integrator, after(1)),
        placed(error, [Wire::Outside(0), Wire::Block(0), Wire::Open]),
    ];
    let mut diagram = Diagram::new(0.001, blocks).unwrap();
    for k in 0..=1000 {
        diagram.follow(f64::from(k) * 0.001, &[Sample::good(1.0)]);
    }
    near(
        "anel com estado",
        diagram.output(0).sample.value,
        0.632_12,
        0.003,
    );
}

#[test]
fn blocos_e_ligacoes_que_nao_servem() {
    let bad = [
        Kind::Limit {
            low: 1.0,
            high: -1.0,
        },
        Kind::Lag {
            gain: 1.0,
            seconds: 0.0,
        },
        Kind::Ramp {
            up: 0.0,
            down: 1.0,
            start: 0.0,
        },
        Kind::Switch {
            on: 1.0,
            off: 2.0,
            low: 0.0,
            high: 1.0,
            starts_on: false,
        },
        scale(f64::NAN, 0.0),
    ];
    assert!(bad.into_iter().all(|kind| Block::new(kind).is_none()));
    let missing = vec![placed(scale(1.0, 0.0), after(4))];
    assert_eq!(
        Diagram::new(0.01, missing).err(),
        Some(DiagramFault::Wiring(0))
    );
    let extra = vec![placed(Kind::DeadZone(0.1), OUTSIDE)];
    assert_eq!(
        Diagram::new(0.01, extra).err(),
        Some(DiagramFault::Wiring(0))
    );
    assert_eq!(Diagram::new(0.0, vec![]).err(), Some(DiagramFault::Period));
}
