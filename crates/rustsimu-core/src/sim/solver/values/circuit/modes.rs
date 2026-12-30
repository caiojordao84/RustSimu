//! O passo de um circuito com peças que se lembram: parte-se ao meio à volta de cada disparo, e
//! repete-se a conta quando uma delas muda de modo.

use super::super::memory::{Lit, OFF};
use super::super::{Error, Reading, Source};
use super::{Branch, Circuit, Controls, Curve, Device, POINTS};

/// Vezes que se parte um passo ao meio à procura do instante em que uma peça dispara ou larga.
const HALVINGS: u32 = 6;
/// Vezes que uma peça com memória pode mudar de modo num passo.
const MOST_CHANGES: u32 = 6;
/// Voltas dadas à temperatura de um filamento num circuito parado.
const MOST_WARMING: u32 = 100;

/// O circuito num instante, para voltar a ele.
struct Moment {
    seconds: f64,
    volts: Vec<f64>,
    branches: Vec<Reading>,
    windings: Vec<[Reading; 2]>,
    devices: Vec<Device>,
    angles: Vec<(usize, f64)>,
}

/// Se um modo de disparo é o de quem conduz, e para que lado.
fn way_of(mode: f64) -> i8 {
    if mode == OFF {
        0
    } else {
        mode.signum() as i8
    }
}

impl Circuit {
    pub(super) fn step_in_parts(&mut self, dt: f64) -> Result<(), Error> {
        // Sem nada que dependa do tempo, o instante de uma mudança não altera o que vem depois.
        let timed = self.stores() || self.takes_time(dt);
        let halvings = if timed { HALVINGS } else { 0 };
        let start = self.moment();
        self.start_loads();
        self.whole = Some((self.seconds, dt));
        let done = self.halve(dt, halvings);
        self.whole = None;
        if done.is_err() {
            self.back_to(start);
        }
        done
    }

    /// Dá o passo e, se alguma peça mudou de modo a meio, volta atrás e dá-o em duas metades.
    fn halve(&mut self, dt: f64, times: u32) -> Result<(), Error> {
        let start = self.moment();
        let modes = |c: &Self| -> Vec<f64> { c.devices.iter().map(|d| d.state.mode).collect() };
        let before = modes(self);
        let done = self.solve_step(dt);
        if times == 0 || done.is_ok() && !self.fired && modes(self) == before {
            return done;
        }
        self.back_to(start);
        self.halve(dt / 2.0, times - 1)?;
        self.halve(dt / 2.0, times - 1)
    }

    /// Se alguma peça não acaba em `dt` o que começou: um filamento a aquecer, ou um operacional que
    /// não tem tempo de levar a saída de um limite ao outro.
    pub fn takes_time(&self, dt: f64) -> bool {
        let slow = |d: &Device| (d.curve.amplifier()).is_some_and(|a| a.is_slow(d.at, dt));
        self.warms() || self.devices.iter().any(slow)
    }

    /// Se há um termístor ou uma lâmpada sozinha, que se seguem a aquecer também em contínua. A lâmpada
    /// que ilumina outra peça aparece já quente.
    pub fn heats(&self) -> bool {
        self.devices.iter().any(|d| match d.curve {
            Curve::Filament(f) => f.lit == Lit::Nothing,
            Curve::Thermistor(_) => true,
            _ => false,
        })
    }

    /// Se há um filamento ou um termístor.
    pub fn warms(&self) -> bool {
        let warms = |d: &Device| matches!(d.curve, Curve::Filament(_) | Curve::Thermistor(_));
        self.devices.iter().any(warms)
    }

    pub(super) fn stores(&self) -> bool {
        self.branches.iter().any(Branch::stores)
    }

    /// Tudo o que um passo muda.
    fn moment(&self) -> Moment {
        Moment {
            seconds: self.seconds,
            volts: self.volts.clone(),
            branches: self.branches.iter().map(|b| b.last).collect(),
            windings: self.transformers.iter().map(|t| t.last).collect(),
            devices: self.devices.clone(),
            angles: self.angles.clone(),
        }
    }

    fn back_to(&mut self, start: Moment) {
        self.seconds = start.seconds;
        self.volts = start.volts;
        for (b, last) in self.branches.iter_mut().zip(start.branches) {
            b.last = last;
        }
        for (t, last) in self.transformers.iter_mut().zip(start.windings) {
            t.last = last;
        }
        (self.devices, self.angles) = (start.devices, start.angles);
    }

    /// O valor de uma fonte numa das contas do passo. Num bocado de um passo, os dois valores que
    /// se conhecem dão uma reta.
    pub(super) fn driven(&self, source: Source, stage: usize, at: f64) -> f64 {
        match (source, self.whole) {
            (Source::Step([first, end]), Some((start, dt))) => {
                let part = ((at - start) / dt).max(POINTS[0]);
                first + (part - POINTS[0]) / (1.0 - POINTS[0]) * (end - first)
            }
            _ => source.during(stage, at),
        }
    }

    /// Pergunta a cada peça com memória se o modo dela ainda serve. Diz se alguma mudou. Com a
    /// conta presa (`stuck`), só os operacionais podem mudar.
    pub(super) fn change_modes(
        &mut self,
        (first, stuck): (usize, bool),
        volts: &[Vec<f64>; 2],
        points: &mut [[Controls; 2]],
        changes: &mut [(f64, u32)],
    ) -> bool {
        let mut changed = false;
        for i in 0..self.devices.len() {
            let d = &self.devices[i];
            let Some(memory) = d.curve.memory().filter(|_| !stuck || !d.curve.is_latch()) else {
                continue;
            };
            if self.resting && changes[i].1 < MOST_WARMING {
                if let Some(level) = memory.closer(d.across(&volts[1]), d.state) {
                    self.devices[i].state.level = level;
                    (changes[i].1, changed) = (changes[i].1 + 1, true);
                }
            }
            let d = &self.devices[i];
            let spent = changes[i].1 >= MOST_CHANGES;
            let restless = spent && d.curve.amplifier().is_some_and(|a| a.may_run_away(d.state));
            if spent && !restless {
                continue;
            }
            let u = d.across(&volts[1]);
            // Quem já mudou de mais, ou não deixa a conta assentar, fica num limite.
            let unstable = restless || stuck || self.runs_away(i, first);
            let new = memory.next(u, d.state, d.window[1], changes[i].0, unstable);
            let old = std::mem::replace(&mut self.devices[i].state.mode, new);
            if old == new {
                continue;
            }
            // Só o corte e a condução contam: engatar não muda a corrente.
            if way_of(old) != way_of(new) || !self.devices[i].curve.is_latch() {
                changed = true;
                changes[i] = (old, changes[i].1 + 1);
                if self.devices[i].curve.is_latch() {
                    self.fired = true;
                    // A curva de quem conduz começa do zero, e não da tensão que bloqueava.
                    points[i].iter_mut().for_each(|at| at[0] = 0.0);
                }
            }
        }
        changed
    }

    /// Se a malha de um operacional no modo linear se afasta do ponto em que está: empurra-se a
    /// saída um volt e vê-se se as entradas a empurram ainda mais.
    fn runs_away(&self, device: usize, first: usize) -> bool {
        let d = &self.devices[device];
        let Some(amplifier) = d.curve.amplifier().filter(|a| a.may_run_away(d.state)) else {
            return false;
        };
        let Some((.., factors)) = self.factors.last() else {
            return false;
        };
        let size = factors.size() / (2 - first);
        if size == 0 {
            // Todos os bornes estão presos a fontes: nada volta às entradas.
            return false;
        }
        let row = |pin: usize| self.rows[d.pins[pin]];
        let mut x = vec![0.0; factors.size()];
        let push = 1.0 / amplifier.output_ohms;
        for block in x.chunks_mut(size) {
            // A corrente a mais volta pelo último borne.
            for (pin, push) in [(2, push), (d.pins.len() - 1, -push)] {
                if let Some(i) = row(pin) {
                    block[i] += push;
                }
            }
        }
        factors.solve(&mut x);
        let end = &x[factors.size() - size..];
        let moved = |pin: usize| row(pin).map_or(0.0, |i| end[i]);
        amplifier.gain * (moved(1) - moved(0)) < -1.0
    }
}
