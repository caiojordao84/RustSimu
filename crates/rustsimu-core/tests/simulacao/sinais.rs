//! A cadeia de medida: a TAG, a escala, a saída elétrica e a aquisição, na bancada. São os ensaios
//! E01 a E20 de `Lote-E-criterios.md`.

use crate::comum::bancada::near;
use rustsimu_core::sim::solver::signals::{
    link, rename, Adc, Air, Body, Channel, CurrentOutput, Half, Lag, LinkFault, LoopInput,
    Pressure, Quality, Sample, Span, Transmitter, Unit, VoltageOutput,
};
use rustsimu_core::sim::solver::values::{Circuit, Element::*, Source::Dc};

const MILLIAMP: [f64; 2] = [0.004, 0.02];
const VOLTS: [f64; 2] = [0.0, 10.0];
/// As margens dos critérios: 0,5 % mais o piso da grandeza.
const AMPS_FLOOR: f64 = 1e-6;
const VOLTS_FLOOR: f64 = 1e-3;

fn span(from: [f64; 2], to: [f64; 2]) -> Span {
    Span::new(from, to).unwrap()
}

fn amps(what: &str, measured: f64, expected: f64) {
    near(what, measured, expected, 0.005 * expected + AMPS_FLOOR);
}

fn volts(what: &str, measured: f64, expected: f64) {
    near(
        what,
        measured,
        expected,
        0.005 * expected.abs() + VOLTS_FLOOR,
    );
}

fn body(id: usize, tag: &str, unit: Unit) -> Body<'_> {
    Body {
        id,
        scope: "",
        tag,
        unit,
    }
}

/// Um transmissor de dois fios a 24 V, com a carga até ao zero.
struct TwoWire {
    c: Circuit,
    part: Transmitter,
    out: CurrentOutput,
    load: usize,
}

impl TwoWire {
    fn new(from: [f64; 2], least: f64, ohms: f64) -> Self {
        let mut c = Circuit::default();
        let (plus, zero, out) = (c.node(Some(Dc(24.0))), c.node(Some(Dc(0.0))), c.node(None));
        let load = c.connect(out, zero, Resistor(ohms)).unwrap();
        Self {
            out: CurrentOutput::wire(&mut c, [plus, out], least).unwrap(),
            part: Transmitter {
                span: span(from, MILLIAMP),
                least_supply: least,
                on_failure: 0.0036,
            },
            load,
            c,
        }
    }

    /// Mede e devolve o que passa na carga: tensão e corrente.
    fn read(&mut self, read: Sample) -> (f64, f64) {
        let asked = self.part.signal(read, 24.0).value;
        self.out.drive(&mut self.c, asked).unwrap();
        self.c.step(0.001).unwrap();
        let load = self.c.reading(self.load).unwrap();
        (load.volts, load.amps)
    }
}

// --- A TAG e a cadeia de medida -------------------------------------------------------------------

#[test]
fn e01_ligacao_fisica_e_eletrica() {
    let bodies = [body(7, "-PT01", Unit::Pascal)];
    let mut pascal = 6e5;
    let mut wire = TwoWire::new([0.0, 10.0], 12.0, 250.0);
    // Só a pressão muda: a parte elétrica vai buscá-la pela TAG.
    for (bar, milliamps, across) in [(6.0, 13.6, 3.4), (2.5, 8.0, 2.0)] {
        assert_eq!(link(&bodies, "", "pt01", Unit::Bar), Ok(7));
        let read = Unit::Pascal.convert(pascal, Unit::Bar).unwrap();
        near("pressão", read, bar, 1e-9);
        let (v, i) = wire.read(Sample::good(read));
        amps("corrente", i, milliamps / 1000.0);
        volts("tensão", v, across);
        assert!(wire.out.sent(&wire.c).is_good());
        pascal = 2.5e5;
    }
}

#[test]
fn e02_isolamento_de_canais() {
    let bodies = [body(1, "PT01", Unit::Bar), body(2, "PT02", Unit::Bar)];
    let bar = |id| if id == 1 { 2.0 } else { 8.0 };
    let mut receivers = ["PT01", "PT02"];
    let mut wires = [250.0, 250.0].map(|r| TwoWire::new([0.0, 10.0], 12.0, r));
    let mut both = |receivers: [&str; 2]| {
        [0, 1].map(|i| {
            let id = link(&bodies, "", receivers[i], Unit::Bar).unwrap();
            wires[i].read(Sample::good(bar(id))).1
        })
    };
    for expected in [[0.0072, 0.0168], [0.0168, 0.0072]] {
        let read = both(receivers);
        amps("primeiro canal", read[0], expected[0]);
        amps("segundo canal", read[1], expected[1]);
        receivers.swap(0, 1);
    }
}

#[test]
fn e03_origem_em_falta() {
    let other = [body(3, "PT02", Unit::Bar)];
    let found = link(&other, "=A1", "PT01", Unit::Bar);
    assert_eq!(found, Err(LinkFault::Missing("=A1-PT01".into())));
    // Uma parte elétrica sem TAG também não tem sensor, mesmo que haja outro sem nome.
    let unnamed = [body(4, "", Unit::Bar)];
    assert!(link(&unnamed, "", " ", Unit::Bar).is_err());
    // Cada política dá o sinal dela, com o defeito à vista.
    for on_failure in [0.0036, 0.022] {
        let mut wire = TwoWire::new([0.0, 10.0], 12.0, 250.0);
        wire.part.on_failure = on_failure;
        let missing = Sample::with(0.0, Quality::Unlinked);
        assert_eq!(wire.part.signal(missing, 24.0).quality, Quality::Unlinked);
        amps("política de falha", wire.read(missing).1, on_failure);
        // E nenhuma se confunde com o princípio da escala.
        let input = LoopInput {
            span: wire.part.span,
        };
        assert!(!input.value(on_failure).is_good());
    }
}

#[test]
fn e04_origem_ambigua() {
    let [a, b] = [body(9, "PT01", Unit::Bar), body(4, "-pt01", Unit::Bar)];
    for bodies in [[a, b], [b, a]] {
        let found = link(&bodies, "", "PT01", Unit::Bar);
        assert_eq!(found, Err(LinkFault::Ambiguous(vec![4, 9])));
    }
}

#[test]
fn e05_tipo_incompativel() {
    let bodies = [
        body(1, "FT01", Unit::LitrePerMinute),
        body(2, "PT01", Unit::Pascal),
    ];
    let wrong = link(&bodies, "", "FT01", Unit::Bar);
    assert_eq!(wrong, Err(LinkFault::Unlike(1)));
    assert_eq!(Unit::LitrePerMinute.convert(1.0, Unit::Bar), None);
    // Caudal de massa e caudal de volume também são duas grandezas.
    assert!(link(&bodies, "", "FT01", Unit::KilogramPerSecond).is_err());
    assert_eq!(link(&bodies, "", "PT01", Unit::Bar), Ok(2));
    let cases = [
        (600_000.0, Unit::Pascal, 6.0, Unit::Bar),
        (0.6, Unit::Megapascal, 6.0, Unit::Bar),
        (60.0, Unit::LitrePerMinute, 0.001, Unit::CubicMetrePerSecond),
        (150.0, Unit::Millimetre, 0.15, Unit::Metre),
    ];
    for (value, from, expected, to) in cases {
        near(
            "conversão",
            from.convert(value, to).unwrap(),
            expected,
            1e-12,
        );
    }
}

#[test]
fn e06_ambito_e_copia() {
    let mut original = body(1, "LT01", Unit::Millimetre);
    let mut copy = body(2, "LT01", Unit::Millimetre);
    (original.scope, copy.scope) = ("=A1", "=A2");
    let bodies = [original, copy];
    let find = |scope: &str, tag: &str| link(&bodies, scope, tag, Unit::Millimetre);
    assert_eq!((find("=A1", "LT01"), find("=A2", "-LT01")), (Ok(1), Ok(2)));
    // Um sensor de outro âmbito só com o nome inteiro.
    assert!(matches!(find("=A3", "LT01"), Err(LinkFault::Missing(_))));
    assert_eq!(find("=A3", "=A1-LT01"), Ok(1));
    // Mudar o nome na cópia deixa o original como estava.
    let half = |id, scope: &str| Half {
        id,
        scope: scope.into(),
        tag: "LT01".into(),
    };
    let mut halves = [half(1, "=A1"), half(2, "=A2"), half(3, "=A2")];
    rename(&mut halves, "=A2", "LT01", "LT07").unwrap();
    assert_eq!(halves.map(|h| h.tag), ["LT01", "LT07", "LT07"]);
}

#[test]
fn e07_mudanca_de_nome() {
    let half = |id, scope: &str, tag: &str| Half {
        id,
        scope: scope.into(),
        tag: tag.into(),
    };
    let start = [
        half(1, "=A1", "-PT01"),
        half(2, "=A1", "pt01"),
        half(3, "=A2", "=A1-PT01"),
        half(4, "=A1", "PT-02"),
        half(5, "=A2", "PT01"),
    ];
    let mut halves = start.clone();
    rename(&mut halves, "=A1", "PT01", "PT10").unwrap();
    let tags = halves.clone().map(|h| h.tag);
    assert_eq!(tags, ["-PT10", "PT10", "=A1-PT10", "PT-02", "PT01"]);
    // Uma só associação, e o nome antigo já não encontra ninguém.
    let bodies = [Body {
        id: 1,
        scope: "=A1",
        tag: &halves[0].tag,
        unit: Unit::Bar,
    }];
    assert_eq!(link(&bodies, "=A1", &halves[1].tag, Unit::Bar), Ok(1));
    assert_eq!(link(&bodies, "=A2", &halves[2].tag, Unit::Bar), Ok(1));
    assert!(link(&bodies, "=A1", "PT01", Unit::Bar).is_err());
    // Um nome que já é de outra peça não se dá, e nada muda a meio.
    let taken = rename(&mut halves, "=A1", "PT10", "pt-02");
    assert_eq!(taken, Err(LinkFault::Taken(4)));
    assert_eq!(halves.clone().map(|h| h.tag), tags);
    // De volta ao nome antigo, fica cada metade ligada como antes.
    rename(&mut halves, "=A1", "PT10", "PT01").unwrap();
    let names = halves.map(|h| h.tag.to_uppercase());
    assert_eq!(names, start.map(|h| h.tag.to_uppercase()));
}

#[test]
fn e08_distribuicao_do_sinal() {
    // Dois blocos leem a mesma amostra.
    let mut channel = Channel::new(0.01, 1.0).unwrap();
    channel.offer(0.0, Some(120.0));
    assert_eq!([channel.read(0.004); 2], [Sample::good(120.0); 2]);
    // Duas cargas na mesma saída: 6 V com 100 Ω em série, em 1 kΩ e em 1 kΩ com 500 Ω ao lado.
    for (second, expected) in [(None, 6.0 * 1000.0 / 1100.0), (Some(500.0), 4.615_385)] {
        let mut c = Circuit::default();
        let (zero, out) = (c.node(Some(Dc(0.0))), c.node(None));
        let source = VoltageOutput::wire(&mut c, [zero, out], 100.0).unwrap();
        c.connect(out, zero, Resistor(1000.0)).unwrap();
        if let Some(ohms) = second {
            c.connect(out, zero, Resistor(ohms)).unwrap();
        }
        let sent = span([0.0, 200.0], VOLTS).signal(channel.read(0.004).value);
        source.drive(&mut c, sent.value);
        c.step(0.001).unwrap();
        near("saída carregada", c.volts(out), expected, 1e-5);
    }
}

/// Dá passos de `dt` até `end`, com o sensor a mudar em `change`, e devolve as leituras novas.
fn acquire(channel: &mut Channel, change: f64, end: f64, dt: f64) -> Vec<(f64, f64)> {
    let (mut now, mut seen) = (0.0, Vec::new());
    loop {
        let source = if now >= change - 1e-12 { 5.0 } else { 1.0 };
        if channel.offer(now, Some(source)) {
            // Uma segunda consulta no mesmo instante não faz avançar o canal.
            assert!(!channel.offer(now, Some(99.0)));
            seen.push((now, channel.last().unwrap().value));
        }
        if now >= end - 1e-12 {
            return seen;
        }
        let to_change = if now < change - 1e-12 {
            change - now
        } else {
            end
        };
        let wait = channel.due(now).min(to_change).min(end - now);
        now += dt.min(wait);
    }
}

#[test]
fn e09_simultaneidade() {
    for dt in [0.0003, 0.001, 0.007, 1.0] {
        for (change, first) in [(0.1, 0.1), (0.101, 0.11)] {
            let mut channel = Channel::new(0.01, 1.0).unwrap();
            let seen = acquire(&mut channel, change, 0.2, dt);
            assert_eq!(
                seen.len(),
                21,
                "uma leitura por período, com passos de {dt} s"
            );
            let new = seen.iter().find(|s| s.1 == 5.0).unwrap();
            near("primeira leitura nova", new.0, first, 1e-9);
        }
    }
    // Um passo maior do que o período não acumula leituras atrasadas.
    let mut channel = Channel::new(0.01, 1.0).unwrap();
    assert!(channel.offer(0.055, Some(1.0)));
    near("volta à grelha", channel.due(0.055), 0.005, 1e-12);
    assert!(Channel::new(0.0, 1.0).is_none());
}

#[test]
fn e10_perda_de_atualizacao() {
    let mut channel = Channel::new(0.01, 0.03).unwrap();
    assert_eq!(channel.read(0.0).quality, Quality::Expired);
    for i in 0..=8 {
        let now = f64::from(i) * 0.01;
        // O sensor cala-se depois dos 40 ms.
        let read = channel.offer(now, (i <= 4).then_some(f64::from(i)));
        assert_eq!(read, i <= 4);
        assert_eq!(channel.read(now).is_good(), i < 7, "aos {i}0 ms");
    }
    assert!(channel.read(0.0699).is_good());
    let last = channel.last().unwrap();
    assert_eq!(last.value, 4.0);
    near("instante da última", last.at, 0.04, 1e-12);
    // Quem a recebe não a toma por uma medida.
    let part = Transmitter {
        span: span([0.0, 10.0], VOLTS),
        least_supply: 12.0,
        on_failure: 0.0,
    };
    assert_eq!(
        part.signal(channel.read(0.07), 24.0).quality,
        Quality::Expired
    );
}

// --- Pressão, caudal e posição --------------------------------------------------------------------

#[test]
fn e11_pressao_relativa_e_absoluta() {
    let scale = span([0.0, 10.0], VOLTS);
    for (ambient, relative) in [(1.0, 2.0), (0.9, 2.1)] {
        let read = |p: Pressure| scale.signal(p.read(3.0, 0.0, ambient).unwrap()).value;
        volts("absoluta", read(Pressure::Absolute), 3.0);
        volts("relativa", read(Pressure::Gauge), relative);
    }
}

#[test]
fn e12_pressao_diferencial() {
    let scale = span([-2.0, 2.0], MILLIAMP);
    // A segunda tomada é a de referência.
    for (port, reference, expected) in [(5.0, 4.0, 0.016), (4.0, 5.0, 0.008), (4.0, 4.0, 0.012)] {
        for ambient in [0.9, 1.0] {
            let read = Pressure::Differential.read(port, reference, ambient);
            amps("diferença", scale.signal(read.unwrap()).value, expected);
        }
    }
}

#[test]
fn e13_vacuo() {
    let read = Pressure::Gauge.read(0.25, 0.0, 1.0).unwrap();
    near("vácuo", read, -0.75, 1e-12);
    volts("saída", span([-1.0, 0.0], VOLTS).signal(read).value, 2.5);
    for pressure in [Pressure::Absolute, Pressure::Gauge, Pressure::Differential] {
        assert_eq!(pressure.read(-0.1, 0.0, 1.0), None);
    }
}

#[test]
fn e14_caudal_com_sentido() {
    let [straight, turned] = [[-10.0, 10.0], [10.0, -10.0]].map(|to| span([-50.0, 50.0], to));
    for (flow, expected) in [(-25.0, -5.0), (0.0, 0.0), (40.0, 8.0)] {
        volts("direito", straight.signal(flow).value, expected);
        volts("invertido", turned.signal(flow).value, -expected);
        // Quem lê com a mesma escala volta a ter o caudal, sem outra inversão.
        let back = turned.value(turned.signal(flow).value);
        near("de volta", back.value, flow, 1e-9);
        assert!(back.is_good());
    }
}

#[test]
fn e15_ar_em_condicoes_de_referencia() {
    let air = |bar: f64, kelvin| Air {
        pascal: bar * 1e5,
        kelvin,
    };
    let (local, reference) = (air(3.0, 293.15), air(1.0, 293.15));
    let referred = local.flow_at(10.0, reference);
    near("caudal referido", referred, 30.0, 0.001);
    near(
        "massa",
        referred * reference.density(),
        10.0 * local.density(),
        1e-9,
    );
    // 3 bar a 20 °C: 3e5 / (287 × 293,15).
    near("densidade", local.density(), 3.565_738, 1e-5);
    // Uma referência mais fria é mais densa: 30 × 273,15 / 293,15.
    let cold = local.flow_at(10.0, air(1.0, 273.15));
    near("referência a 0 °C", cold, 27.953_266, 0.001);
}

#[test]
fn e16_posicao_linear() {
    let expected = [0.004, 0.008, 0.012, 0.016, 0.02];
    for (i, stroke) in [0.0, 50.0, 100.0, 150.0, 200.0].into_iter().enumerate() {
        let straight = span([0.0, 200.0], MILLIAMP).signal(stroke);
        let turned = span([0.0, 200.0], [0.02, 0.004]).signal(stroke);
        amps("direita", straight.value, expected[i]);
        amps("invertida", turned.value, expected[4 - i]);
        assert!(straight.is_good() && turned.is_good());
    }
    // Fora do curso, o sinal fica no limite e diz porquê, com a escala direita ou ao contrário.
    for to in [MILLIAMP, [0.02, 0.004]] {
        let scale = span([0.0, 200.0], to);
        assert_eq!(scale.signal(-1.0), Sample::with(to[0], Quality::Under));
        assert_eq!(scale.signal(201.0), Sample::with(to[1], Quality::Over));
    }
    assert!(Span::new([5.0, 5.0], VOLTS).is_none());
}

// --- A saída elétrica e a conversão ---------------------------------------------------------------

#[test]
fn e17_limite_eletrico_do_transmissor() {
    let cases = [
        (250.0, 0.02, Quality::Good),
        (600.0, 0.02, Quality::Good),
        // 24 V menos 12 V, em 750 Ω.
        (750.0, 0.016, Quality::Limited),
    ];
    for (ohms, expected, quality) in cases {
        let mut wire = TwoWire::new([0.0, 10.0], 12.0, ohms);
        amps("no laço", wire.read(Sample::good(10.0)).1, expected);
        assert_eq!(wire.out.sent(&wire.c).quality, quality, "com {ohms} Ω");
    }
    // Sem alimentação que chegue não há sinal nenhum, nem corrente ao contrário.
    let wire = TwoWire::new([0.0, 10.0], 12.0, 250.0);
    let off = wire.part.signal(Sample::good(5.0), 11.9);
    assert_eq!(off, Sample::with(0.0, Quality::NoSupply));
}

#[test]
fn e18_rutura_do_laco() {
    let mut wire = TwoWire::new([0.0, 10.0], 12.0, 250.0);
    let input = LoopInput {
        span: wire.part.span,
    };
    let zero = wire.read(Sample::good(0.0)).1;
    amps("zero da escala", zero, 0.004);
    let read = input.value(zero);
    near("medida", read.value, 0.0, 0.005);
    assert!(read.is_good());
    wire.c.replace(wire.load, Resistor(1e9)).unwrap();
    let open = wire.read(Sample::good(0.0)).1;
    near("laço aberto", open, 0.0, AMPS_FLOOR);
    assert_eq!(input.value(open).quality, Quality::Open);
    assert_eq!(wire.out.sent(&wire.c).quality, Quality::Open);
    // Um sinal de 0 a 10 V não tem como o dizer: zero é zero.
    let plain = LoopInput {
        span: span([0.0, 10.0], VOLTS),
    };
    assert!(plain.value(0.0).is_good());
}

#[test]
fn e19_dinamica_do_sensor() {
    for steps in [1, 7, 40] {
        let mut lag = Lag::new(0.04, 0.0);
        let mut run = |seconds: f64| {
            let dt = seconds / f64::from(steps);
            (0..steps).map(|_| lag.follow(10.0, dt)).last().unwrap()
        };
        volts("aos 40 ms", run(0.04), 6.321_21);
        near("aos 40 ms, com margem curta", run(0.0), 6.321_21, 1e-5);
        near("aos 200 ms", run(0.16), 9.932_62, 1e-5);
    }
    // Sem constante de tempo não há filtro.
    assert_eq!(Lag::new(0.0, 0.0).follow(10.0, 0.001), 10.0);
    // A escala e o transmissor não voltam a filtrar: o que sai do filtro é o que chega à saída.
    let part = Transmitter {
        span: span([0.0, 10.0], VOLTS),
        least_supply: 12.0,
        on_failure: 0.0,
    };
    let filtered = Lag::new(0.04, 0.0).follow(10.0, 0.04);
    let sent = part.signal(Sample::good(filtered), 24.0);
    near("na saída", sent.value, 6.321_21, 1e-5);
}

#[test]
fn e20_conversao_e_erro() {
    let adc = Adc {
        bits: 12,
        volts: VOLTS,
    };
    // 5 V são 2047,5 contagens: o empate sobe.
    assert_eq!(adc.count(5.0), (2048, Quality::Good));
    assert_eq!(adc.count(10.2), (4095, Quality::Over));
    assert_eq!(adc.count(-0.1), (0, Quality::Under));
    assert_eq!(adc.count(10.0), (4095, Quality::Good));
    let errors = (0..=10_000).map(|i| f64::from(i) / 1000.0);
    let worst = errors.map(|v| (adc.volts(adc.count(v).0) - v).abs());
    let worst = worst.fold(0.0, f64::max);
    // Meia contagem: 10 / 4095 / 2.
    assert!(worst <= 0.001_221_002, "erro de {worst} V");
    assert!(worst > 0.0012, "o pior caso tem de chegar a meia contagem");
}

/// Na ponta do curso o laço dá 20 mA mais um resto da conta: ainda é uma medida.
#[test]
fn o_fim_da_escala_ainda_e_medida() {
    let input = LoopInput {
        span: Span::new([0.0, 0.2], [1.0, 5.0]).unwrap(),
    };
    for (volts, value, quality) in [
        (5.000_002_3, 0.2, Quality::Good),
        (0.999_997_7, 0.0, Quality::Good),
        (5.01, 0.2, Quality::Over),
        (0.99, 0.0, Quality::Under),
        (0.5, 0.0, Quality::Open),
    ] {
        let read = input.value(volts);
        near("a posição", read.value, value, 1e-12);
        assert_eq!(read.quality, quality, "a {volts} V");
    }
}
