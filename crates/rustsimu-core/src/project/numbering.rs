//! Números dos fios, por potencial, e a secção e o comprimento de cada fio.
//!
//! O número é do potencial: vale para todos os troços que se tocam, passa pelos bornes de
//! régua e segue para outra folha por uma referência ou pela mesma linha da alimentação. A
//! secção e o comprimento são do fio, que vai de um borne (ou de uma derivação) a outro e
//! pode estar desenhado em vários troços ([`runs`]).

mod labels;
mod names;
mod nets;
mod wire;

pub use labels::{labels, section_text, Label, LABEL_TEXT};
pub use names::{clear, is_automatic, line_name, number, rename, set_automatic, settle, Options};
pub use nets::Nets;
pub(crate) use wire::share_length;
pub use wire::{
    change, decimal, info, length_text, parse_length, run_of, runs, section, WireChange, WireInfo,
};

/// Secções comerciais, em mm².
pub const SECTIONS: [&str; 12] = [
    "0,5", "0,75", "1", "1,5", "2,5", "4", "6", "10", "16", "25", "35", "50",
];

#[cfg(test)]
mod tests;
