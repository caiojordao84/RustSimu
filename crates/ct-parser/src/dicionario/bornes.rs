//! Os nomes dos bornes de cada tipo de peça, pela ISO 1219 e pela IEC.

// Bornes ISO 1219 / IEC: 3/2 → 1,2,3; 5/2 → 1..5; bobina → A1,A2.
pub(super) static B3: &[&str] = &["1", "2", "3"];
pub(super) static B5: &[&str] = &["1", "2", "3", "4", "5"];
pub(super) static B1: &[&str] = &["1"];
pub(super) static B2: &[&str] = &["1", "2"];
pub(super) static BA: &[&str] = &["A1", "A2"];
// Pressostato / conversor: ar + contato elétrico.
pub(super) static BPS: &[&str] = &["1", "13", "14"];
pub(super) static BPEW: &[&str] = &["1", "A1", "A2"];
pub(super) static BSW: &[&str] = &["13", "14"];
pub(super) static BSWC: &[&str] = &["11", "12", "14"];
pub(super) static BNONE: &[&str] = &[];
