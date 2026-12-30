//! Comando, contactos e temporização: os ensaios D31 a D40 de `Lote-D-criterios.md`, na bancada.
//!
//! O H24 é o relé de referência do documento: 24 V, 240 Ω, atrai a 18 V ao fim de 15 ms e larga a
//! 6 V ao fim de 8 ms. Os instantes medem-se com passos cortados em cada acontecimento.

use crate::comum::bancada::near;
use crate::ondas::sine;
use rustsimu_core::sim::solver::control::{
    next, Changeover, Coil, Fault, Impulse, Interlock, Limits, OffDelay, OnDelay, Reed, Relay,
    WindowRms,
};
use rustsimu_core::sim::solver::values::{Circuit, Element::*, Source::Dc};

pub const H24: Limits = Limits {
    pull: 18.0,
    pull_after: 0.015,
    drop: 6.0,
    drop_after: 0.008,
};
pub const H24_OHMS: f64 = 240.0;
pub const CLOSED: f64 = 1e-6;
pub const OPEN: f64 = 1e9;

pub fn contact(closed: bool) -> rustsimu_core::sim::solver::values::Element {
    Resistor(if closed { CLOSED } else { OPEN })
}

/// Aplica uma tensão durante um tempo e devolve os instantes em que a bobina mudou.
pub fn hold(coil: &mut Coil, now: &mut f64, volts: f64, seconds: f64, limit: f64) -> Vec<f64> {
    let (end, mut changes) = (*now + seconds, Vec::new());
    while end - *now > 1e-12 {
        let dt = next(limit.min(end - *now), &[coil.due(volts)]);
        let was = coil.attracted();
        *now += dt;
        if coil.follow(volts, dt) != was {
            changes.push(*now);
        }
    }
    changes
}

#[test]
fn d31_atracao_e_queda() {
    let (mut coil, mut now) = (Coil::new(H24), 0.0);
    let steps = [
        (0.0, false),
        (17.0, false),
        (19.0, true),
        (12.0, true),
        (7.0, true),
        (5.0, false),
    ];
    for (volts, attracted) in steps {
        hold(&mut coil, &mut now, volts, 0.1, 0.001);
        assert_eq!(coil.attracted(), attracted, "a {volts} V");
    }
    // Os limiares são inclusivos, e a polaridade não conta.
    for (volts, attracted) in [(-18.0, true), (-6.1, true), (6.0, false)] {
        hold(&mut coil, &mut now, volts, 0.1, 0.001);
        assert_eq!(coil.attracted(), attracted, "a {volts} V");
    }
}

#[test]
fn d32_atrasos_da_bobina() {
    // Os instantes não dependem do passo.
    for limit in [0.0001, 0.0007, 0.004, 1.0] {
        let (mut coil, mut now) = (Coil::new(H24), 0.0);
        let on = hold(&mut coil, &mut now, 24.0, 0.1, limit);
        let off = hold(&mut coil, &mut now, 0.0, 0.1, limit);
        assert_eq!((on.len(), off.len()), (1, 1));
        near("fecha", on[0], 0.015, 1e-9);
        near("reabre", off[0], 0.108, 1e-9);
        // Cortada mal acaba de atrair, ainda demora os 8 ms a largar.
        let start = now;
        let on = hold(&mut coil, &mut now, 24.0, 0.015, limit);
        let off = hold(&mut coil, &mut now, 0.0, 0.1, limit);
        near("fecha", on[0] - start, 0.015, 1e-9);
        near("larga", off[0] - start, 0.023, 1e-9);
        // Dois impulsos de 10 ms, com uma pausa: a contagem recomeça.
        for (volts, seconds) in [(24.0, 0.01), (0.0, 0.001), (24.0, 0.01), (0.0, 0.05)] {
            assert!(hold(&mut coil, &mut now, volts, seconds, limit).is_empty());
        }
    }
}

#[test]
fn d33_carga_da_bobina() {
    let mut c = Circuit::default();
    let supply = c.node(Some(Dc(24.0)));
    let zero = c.node(Some(Dc(0.0)));
    let inside = c.node(None);
    let series = c.connect(supply, inside, Resistor(120.0)).unwrap();
    let winding = c.connect(inside, zero, Resistor(H24_OHMS)).unwrap();
    let mut coil = Coil::new(H24);
    let mut run = |c: &mut Circuit| {
        for _ in 0..100 {
            c.step(0.001).unwrap();
            coil.follow(c.reading(winding).unwrap().volts, 0.001);
        }
        (c.reading(winding).unwrap(), coil.attracted())
    };
    let (r, attracted) = run(&mut c);
    near("tensão", r.volts, 16.0, 0.001);
    assert!(!attracted);
    c.replace(series, Resistor(CLOSED)).unwrap();
    let (r, attracted) = run(&mut c);
    near("tensão", r.volts, 24.0, 0.001);
    near("corrente", r.amps, 0.1, 0.0001);
    near("potência", r.volts * r.amps, 2.4, 0.001);
    assert!(attracted);
}

#[test]
fn d34_contacto_inversor() {
    for limit in [0.0001, 0.0015, 0.05] {
        let mut contacts = Changeover::new(0.002);
        assert!(contacts.closed_at_rest() && !contacts.closed_when_attracted());
        for attracted in [true, false, true] {
            let from = [contacts.closed_at_rest(), contacts.closed_when_attracted()];
            assert_ne!(from[0], from[1]);
            // O contacto que estava fechado abre logo; o outro só fecha 2 ms depois.
            contacts.follow(attracted, 0.0);
            let mut open = 0.0;
            while !contacts.closed_at_rest() && !contacts.closed_when_attracted() {
                let dt = next(limit, &[contacts.due()]);
                contacts.follow(attracted, dt);
                open += dt;
                assert!(!(contacts.closed_at_rest() && contacts.closed_when_attracted()));
            }
            near("os dois abertos", open, 0.002, 1e-9);
            assert_eq!(contacts.closed_when_attracted(), attracted);
        }
        // Voltar para trás a meio do percurso também não junta os dois.
        contacts.follow(false, 0.0);
        contacts.follow(false, 0.001);
        contacts.follow(true, 0.0);
        assert!(!contacts.closed_at_rest() && !contacts.closed_when_attracted());
        near("recomeça", contacts.due().unwrap(), 0.002, 1e-12);
    }
}

/// Marcha NA em paralelo com o auxiliar, paragem NF em série, e a bobina do H24.
struct Latch {
    c: Circuit,
    relay: Relay,
    supply: usize,
    start: usize,
    stop: usize,
    auxiliary: usize,
    winding: usize,
}

impl Latch {
    fn new() -> Self {
        let mut c = Circuit::default();
        let source = c.node(Some(Dc(24.0)));
        let zero = c.node(Some(Dc(0.0)));
        let [bus, after, top] = [0; 3].map(|_| c.node(None));
        let supply = c.connect(source, bus, contact(true)).unwrap();
        let stop = c.connect(bus, after, contact(true)).unwrap();
        let start = c.connect(after, top, contact(false)).unwrap();
        let auxiliary = c.connect(after, top, contact(false)).unwrap();
        let winding = c.connect(top, zero, Resistor(H24_OHMS)).unwrap();
        Self {
            c,
            relay: Relay::new(H24, 0.0),
            supply,
            start,
            stop,
            auxiliary,
            winding,
        }
    }

    /// Põe um contacto numa posição durante um tempo.
    fn put(&mut self, branch: usize, closed: bool, seconds: f64) -> bool {
        self.c.replace(branch, contact(closed)).unwrap();
        for _ in 0..(seconds / 0.001_f64).round() as usize {
            self.c.step(0.001).unwrap();
            let volts = self.c.reading(self.winding).unwrap().volts;
            self.relay.follow(volts, 0.001);
            let auxiliary = contact(self.relay.no());
            self.c.replace(self.auxiliary, auxiliary).unwrap();
        }
        self.relay.no()
    }
}

#[test]
fn d35_autoalimentacao() {
    let mut m = Latch::new();
    assert!(!m.put(m.start, false, 0.2), "arrancou sem ordem");
    assert!(m.put(m.start, true, 0.05));
    assert!(m.put(m.start, false, 1.0), "não se segurou");
    assert!(!m.put(m.stop, false, 0.05), "não parou");
    assert!(!m.put(m.stop, true, 1.0), "arrancou ao largar a paragem");
    assert!(m.put(m.start, true, 0.05) && m.put(m.start, false, 0.5));
    assert!(!m.put(m.supply, false, 1.0), "ficou sem alimentação");
    assert!(!m.put(m.supply, true, 1.0), "arrancou ao voltar a rede");
    assert!(m.put(m.start, true, 0.05), "não obedeceu à ordem nova");
    // Com os dois botões premidos, manda a paragem.
    m.put(m.start, true, 0.05);
    assert!(!m.put(m.stop, false, 0.05));
}

/// Dois contactores, cada um com o NF do outro em série e com encravamento mecânico.
struct Reverser {
    c: Circuit,
    relays: [Relay; 2],
    buttons: [usize; 2],
    crossed: [usize; 2],
    windings: [usize; 2],
    interlock: Interlock,
}

impl Reverser {
    fn new(second_first: bool) -> Self {
        let mut c = Circuit::default();
        let source = c.node(Some(Dc(24.0)));
        let zero = c.node(Some(Dc(0.0)));
        let mut branches = [[0; 3]; 2];
        for i in if second_first { [1, 0] } else { [0, 1] } {
            let [a, b] = [c.node(None), c.node(None)];
            branches[i] = [
                c.connect(source, a, contact(false)).unwrap(),
                c.connect(a, b, contact(true)).unwrap(),
                c.connect(b, zero, Resistor(H24_OHMS)).unwrap(),
            ];
        }
        let of = |k: usize| [branches[0][k], branches[1][k]];
        Self {
            c,
            relays: [Relay::new(H24, 0.002); 2],
            buttons: of(0),
            crossed: of(1),
            windings: of(2),
            interlock: Interlock::default(),
        }
    }

    fn put(&mut self, asked: [bool; 2], seconds: f64) -> [bool; 2] {
        for (button, asked) in self.buttons.into_iter().zip(asked) {
            self.c.replace(button, contact(asked)).unwrap();
        }
        for _ in 0..(seconds / 0.0005_f64).round() as usize {
            self.c.step(0.0005).unwrap();
            let closed = self.relays.map(|r| !r.nc());
            let free = self.interlock.follow(asked, closed);
            for (i, relay) in self.relays.iter_mut().enumerate() {
                let volts = self.c.reading(self.windings[i]).unwrap().volts;
                relay.follow(if free[i] { volts } else { 0.0 }, 0.0005);
            }
            for i in [0, 1] {
                let other = contact(self.relays[1 - i].nc());
                self.c.replace(self.crossed[i], other).unwrap();
            }
            let both = self.relays.iter().all(Relay::no);
            assert!(!both, "os dois contactores fechados");
        }
        self.relays.map(|r| r.no())
    }
}

#[test]
fn d36_inversores_interbloqueados() {
    for second_first in [false, true] {
        let mut m = Reverser::new(second_first);
        assert_eq!(m.put([true, true], 0.2), [false, false]);
        assert!(m.interlock.conflict());
        // Largar um dos dois não faz arrancar o outro: o pedido dele já foi recusado.
        assert_eq!(m.put([true, false], 0.2), [false, false]);
        assert_eq!(m.put([false, false], 0.1), [false, false]);
        assert!(!m.interlock.conflict());
        for first in [0, 1] {
            let only = [first == 0, first == 1];
            assert_eq!(m.put(only, 0.1), only);
            assert!(!m.interlock.conflict());
            // Com um fechado, o pedido do outro não faz nada, a não ser o aviso.
            assert_eq!(m.put([true, true], 0.2), only);
            assert!(m.interlock.conflict());
            assert_eq!(m.put([false, false], 0.1), [false, false]);
        }
    }
}

#[test]
fn d36_um_contactor_ainda_fechado_impede_o_outro() {
    // O pedido de K1 já caiu, mas ele ainda não abriu, ou está colado: K2 espera por ele.
    let mut interlock = Interlock::default();
    for _ in 0..3 {
        let free = interlock.follow([false, true], [true, false]);
        assert_eq!(free, [false, false]);
    }
    assert!(!interlock.conflict());
    let free = interlock.follow([false, true], [false, false]);
    assert_eq!(free, [false, true]);
}

/// Dá uma entrada a um temporizador, por troços, e devolve os instantes em que a saída muda.
fn edges(
    parts: &[(bool, f64)],
    limit: f64,
    mut due: impl FnMut(bool) -> Option<f64>,
    mut follow: impl FnMut(bool, f64) -> bool,
) -> Vec<(bool, f64)> {
    let (mut now, mut was, mut out) = (0.0, false, Vec::new());
    for &(input, end) in parts {
        let mut dt = 0.0;
        loop {
            now += dt;
            let on = follow(input, dt);
            if on != was {
                out.push((on, now));
                was = on;
            }
            if end - now < 1e-12 {
                break;
            }
            dt = next(limit.min(end - now), &[due(input)]);
        }
    }
    out
}

#[track_caller]
fn same_edges(found: &[(bool, f64)], expected: &[(bool, f64)]) {
    assert_eq!(found.len(), expected.len(), "{found:?}");
    for (f, e) in found.iter().zip(expected) {
        assert_eq!(f.0, e.0, "{found:?}");
        near("instante", f.1, e.1, 1e-9);
    }
}

#[test]
fn d37_temporizador_ao_ligar() {
    let input = [(true, 1.9), (false, 3.0), (true, 6.0), (false, 7.0)];
    for limit in [0.013, 0.1, 10.0] {
        let timer = std::cell::Cell::new(OnDelay::new(2.0));
        let follow = |on, dt| {
            let mut t = timer.get();
            t.follow(on, dt);
            timer.set(t);
            t.on()
        };
        let found = edges(&input, limit, |on| timer.get().due(on), follow);
        same_edges(&found, &[(true, 5.0), (false, 6.0)]);
    }
}

#[test]
fn d38_temporizador_ao_desligar() {
    let input = [(true, 2.0), (false, 2.5), (true, 4.0), (false, 7.0)];
    for limit in [0.013, 0.1, 10.0] {
        let timer = std::cell::Cell::new(OffDelay::new(1.0));
        let follow = |on, dt| {
            let mut t = timer.get();
            t.follow(on, dt);
            timer.set(t);
            t.on()
        };
        let found = edges(&input, limit, |on| timer.get().due(on), follow);
        same_edges(&found, &[(true, 0.0), (false, 5.0)]);
    }
}

#[test]
fn d39_rele_de_impulso() {
    let mut relay = Impulse::default();
    let mut changes = 0;
    for (input, on) in [
        (false, false),
        (true, true),
        (false, true),
        (true, false),
        (false, false),
    ] {
        for _ in 0..100 {
            let was = relay.on();
            relay.follow(input);
            changes += usize::from(relay.on() != was);
        }
        assert_eq!(relay.on(), on);
    }
    assert_eq!(changes, 2);
}

pub fn reed() -> Reed {
    Reed {
        close: 10.0,
        open: 5.0,
        closed: false,
    }
}

#[test]
fn d40_contacto_reed() {
    for way in [1.0, -1.0] {
        let mut reed = reed();
        for (field, closed) in [(0.0, false), (12.0, true), (8.0, true), (4.0, false)] {
            assert_eq!(reed.follow(way * field), closed, "a {field} mT");
        }
        // Subir só até 8 mT não o fecha, e nos 5 mT certos ainda não abre.
        assert!(!reed.follow(way * 8.0));
        assert!(reed.follow(way * 10.0) && reed.follow(way * 5.0));
    }
}

#[test]
fn d40_reed_num_cilindro() {
    use fluidos::motor::{Dispositivo, Medidas, MotorFluidos};
    const FACE: f64 = 15.0;
    const SIDE: f64 = 10.0;
    const AT: f64 = 100.0;
    // Onde o campo do íman passa por um valor: conta à parte, por bissecção na expressão do dipolo.
    let distance = |field: f64| {
        let (mut near, mut far) = (0.0_f64, SIDE / 2.0_f64.sqrt());
        for _ in 0..60 {
            let x = (near + far) / 2.0;
            let r = (SIDE * SIDE + x * x).sqrt();
            let there = FACE * SIDE.powi(3) * (SIDE * SIDE - 2.0 * x * x) / r.powi(5);
            if there > field {
                near = x;
            } else {
                far = x;
            }
        }
        near
    };
    let mut air = MotorFluidos::novo();
    air.dispositivos.push(Dispositivo::Fonte { id: 1, no: 10 });
    air.dispositivos.push(Dispositivo::Escape { id: 2, no: 20 });
    let sizes = Medidas {
        curso_mm: 200.0,
        ..Medidas::default()
    };
    let rod = Dispositivo::cilindro(5, [Some(10), Some(20)], sizes.cilindro());
    air.dispositivos.push(rod);
    for node in [10, 20] {
        air.garante_no(node);
    }
    let place = |air: &MotorFluidos| f64::from(air.pistao(5).unwrap().pos_pm) / 1000.0 * 200.0;
    let (mut reed, mut found, mut step) = (reed(), Vec::new(), 0.0_f64);
    for _ in 0..5000 {
        let (before, was) = (place(&air), reed.closed);
        air.passo_dt(0.001);
        let now = place(&air);
        step = step.max(now - before);
        if reed.follow(Reed::field(FACE, SIDE, now - AT)) != was {
            found.push(now);
        }
    }
    near("fim do curso", place(&air), 200.0, 0.2);
    assert_eq!(found.len(), 2, "{found:?}");
    // Fecha antes de o íman chegar, e abre mais longe do que fechou.
    near("fecha", found[0], AT - distance(10.0), step + 0.2);
    near("abre", found[1], AT + distance(5.0), step + 0.2);
}

#[test]
fn uma_bobina_de_alternada_segue_o_valor_eficaz() {
    // 230 V a 50 Hz: a tensão passa por zero 100 vezes por segundo, e a bobina não larga.
    let limits = Limits {
        pull: 184.0,
        drop: 80.0,
        ..H24
    };
    let (mut coil, mut rms) = (Coil::new(limits), WindowRms::new(0.02));
    let (dt, source) = (0.0002, sine(230.0, 50.0, 0.0));
    let mut attracted = 0;
    for i in 1..=5000 {
        let volts = rms.follow(source.at(f64::from(i) * dt), dt);
        attracted += usize::from(coil.follow(volts, dt));
        assert!(i < 400 || coil.attracted());
    }
    near("valor eficaz", rms.value(), 230.0, 0.5);
    assert!(attracted > 4600);
    // Sem tensão, larga ao fim do período da medida e dos 8 ms.
    let steps = (0..500).take_while(|_| coil.follow(rms.follow(0.0, dt), dt));
    near("larga", steps.count() as f64 * dt, 0.02, 0.01);
}

#[test]
fn uma_avaria_separa_os_contactos_da_bobina() {
    let mut relay = Relay::new(H24, 0.002);
    let run = |relay: &mut Relay, volts: f64| {
        for _ in 0..100 {
            relay.follow(volts, 0.001);
        }
        (relay.coil.attracted(), relay.nc(), relay.no())
    };
    assert_eq!(run(&mut relay, 24.0), (true, false, true));
    relay.fault = Some(Fault::Welded);
    assert_eq!(run(&mut relay, 0.0), (false, false, true));
    relay.fault = None;
    assert_eq!(run(&mut relay, 0.0), (false, true, false));
    // Um contacto aberto não se cola: só o que chegou a fechar.
    relay.fault = Some(Fault::Welded);
    assert_eq!(run(&mut relay, 0.0), (false, true, false));
    relay.fault = Some(Fault::Stuck);
    assert_eq!(run(&mut relay, 24.0), (true, true, false));
}

#[test]
fn limiares_trocados_nao_servem() {
    assert!(H24.is_valid());
    for (pull, drop, pull_after) in [(6.0, 18.0, 0.0), (18.0, 18.0, 0.0), (18.0, 6.0, -1.0)] {
        let limits = Limits {
            pull,
            drop,
            pull_after,
            ..H24
        };
        assert!(!limits.is_valid());
    }
}
