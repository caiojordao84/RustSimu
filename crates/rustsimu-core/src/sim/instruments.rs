//! Os aparelhos de medida: o que cada um faz às tensões e às correntes que a rede lhe dá.
//!
//! Não conhecem a folha. Recebem leituras com o tempo da simulação, por isso uma pausa ou outro
//! ritmo não mudam o que mostram.

pub mod panel;
pub mod screen;
pub mod sensors;
pub mod settings;
pub(in crate::sim) mod sheet;
pub mod tester;

pub use crate::model::instruments::{
    Capacimeter, Channel, Continuity, Coupling, Edge, Energy, Gauge, Measures, Mode, Power, Scope,
    Shown, Stopwatch, Sweep, Trace, Trigger,
};
pub use sensors::{ForceSensor, ToothedWheel};
pub use sheet::is_instrument;
pub use tester::{Probe, Tester};
