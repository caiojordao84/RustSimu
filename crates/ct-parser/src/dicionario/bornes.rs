//! Os nomes dos bornes de cada tipo de peça, pela ISO 1219 e pela IEC.

// Bornes ISO 1219 / IEC: 3/2 → 1,2,3; 5/2 → 1..5; bobina → A1,A2.
pub(super) static B3: &[&str] = &["1", "2", "3"];
pub(super) static B5: &[&str] = &["1", "2", "3", "4", "5"];
pub(super) static B1: &[&str] = &["1"];
pub(super) static B2: &[&str] = &["1", "2"];
// Reguladora de pressão: a porta 1 do ficheiro é a saída regulada.
pub(super) static BPVP: &[&str] = &["2", "1"];
// Contador de ar: o impulso, o rearme, a saída e a alimentação, pela ordem do ficheiro.
pub(super) static BCNT: &[&str] = &["12", "10", "2", "1"];
// Válvula de sequência e a de vácuo: a saída, o piloto e a alimentação, pela ordem do ficheiro.
pub(super) static BPVG: &[&str] = &["2", "12", "1"];
// Temporizadores com reservatório, pela mesma ordem.
pub(super) static BPVT: &[&str] = &["2", "1", "12"];
// Módulos de passo.
pub(super) static BPASSO: &[&str] = &["A", "Yn", "Yn+1", "P", "P'", "Zn", "Zn+1", "L", "L'", "X"];
// Sequenciador: as saídas, as confirmações e os comandos.
pub(super) static BSEQ: &[&str] = &[
    "A1", "A2", "A3", "A4", "A5", "A6", "A7", "A8", "A9", "A10", "A11", "A12", "X1", "X2", "X3",
    "X4", "X5", "X6", "X7", "X8", "X9", "X10", "X11", "X12", "P", "MAN", "AUTO", "L",
];
pub(super) static BA: &[&str] = &["A1", "A2"];
// Pressostato / conversor: ar + contato elétrico.
pub(super) static BPS: &[&str] = &["1", "13", "14"];
pub(super) static BPEW: &[&str] = &["1", "A1", "A2", "2"];
pub(super) static BSW: &[&str] = &["13", "14"];
pub(super) static BSWC: &[&str] = &["11", "12", "14"];
// Detetor de três fios: alimentação, 0 V e saída.
pub(super) static BD3: &[&str] = &["+", "-", "Q"];
pub(super) static BNONE: &[&str] = &[];
