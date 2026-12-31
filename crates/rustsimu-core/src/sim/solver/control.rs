//! O comando e a proteção no tempo: relés, temporizadores, disparos, segurança, acionamentos e
//! automóvel.
//!
//! Cada peça recebe o que mede e quanto tempo passa com isso, e diz o estado no fim. `due` diz quanto
//! falta para ela mudar se a entrada ficar como está: quem dá os passos corta-os aí, com [`next`], e
//! os instantes saem certos com passos de qualquer tamanho.

mod drives;
mod position;
mod protection;
mod relay;
mod safety;
mod stepper;
mod timing;
mod vehicle;

pub use drives::{Firing, Inverter, Ramp, SoftStart, VoltsPerHertz};
pub use position::Deviation;
pub use protection::{
    mean_square, Fuse, Heating, Magnetic, Overload, Phase, PhaseMonitor, Trip, WindowRms,
};
pub use relay::{Changeover, Coil, Fault, Interlock, Limits, Reed, Relay};
pub use safety::{Safety, SafetyTimes};
pub use stepper::StepDriver;
pub use timing::{Impulse, OffDelay, OnDelay};
pub use vehicle::{
    Feed, Flasher, Key, KeyTable, Lights, Probe, Sensed, ThermalSwitch, ToothedWheel, Wipe, Wiper,
};

/// Dois instantes a menos disto são o mesmo (s).
const SAME: f64 = 1e-12;

/// O passo a dar: até ao primeiro acontecimento, e nunca mais do que `limit` (s).
pub fn next(limit: f64, dues: &[Option<f64>]) -> f64 {
    let waits = dues.iter().flatten().copied().filter(|&s| s > SAME);
    waits.fold(limit, f64::min)
}

/// Uma condição que tem de durar. Se se interrompe, a contagem recomeça.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
struct Held(f64);

impl Held {
    /// Diz se a condição já durou `after` segundos.
    fn follow(&mut self, on: bool, dt: f64, after: f64) -> bool {
        self.0 = if on { self.0 + dt } else { 0.0 };
        on && self.0 >= after - SAME
    }

    fn due(&self, on: bool, after: f64) -> Option<f64> {
        (on && self.0 < after - SAME).then_some(after - self.0)
    }
}

/// Um tempo ou um limiar que se pode usar.
fn usable(values: &[f64]) -> bool {
    values.iter().all(|x| x.is_finite() && *x >= 0.0)
}
