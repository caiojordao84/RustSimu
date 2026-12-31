//! A parte elétrica de uma válvula proporcional: o cartão que faz o pedido, o amplificador que o
//! passa a corrente e os solenoides que a passam a força.
//!
//! O carretel, a área de cada passagem e o caudal estão na crate `fluidos`. Cada grandeza tem o seu
//! passo: o pedido não é a corrente, a corrente não é a posição, e a posição não é o caudal.

mod amplifier;
mod card;
mod sheet;
mod solenoid;

pub use amplifier::{Amplifier, CoilOutput, Command};
pub use card::{Next, Place, SetpointCard};
pub use sheet::{card_place, stroke, FULL};
pub(super) use sheet::{drives, rest, show, Cards};
pub use solenoid::Solenoids;
