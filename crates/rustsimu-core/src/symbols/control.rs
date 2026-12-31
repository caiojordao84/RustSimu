//! As peças de controlo (1135 a 1155): que bornes tem cada uma, e a marca que corre pela régua do
//! desenho.
//!
//! Cada peça tem um só ficheiro, em repouso. As outras posições da marca fazem-se a partir dele.

/// Os blocos em circuito, com a alimentação entre `A1` e `A2`. Os mesmos em diagrama vêm a seguir,
/// pela mesma ordem.
const CIRCUIT: std::ops::Range<i32> = 1135..1144;
pub const DIAGRAM: std::ops::Range<i32> = 1144..1153;
/// As três placas, entre 24 V e 0 V.
pub const COMPARATOR: i32 = 1153;
pub const PID: i32 = 1154;
pub const STATE: i32 = 1155;

pub fn is_one(tipo: i32) -> bool {
    (CIRCUIT.start..=STATE).contains(&tipo)
}

/// O que um bloco faz, em circuito ou em diagrama.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Element {
    Sum,
    Derivative,
    Gain,
    Hysteresis,
    Integral,
    Lag,
    SecondOrder,
    Difference,
    Limiter,
}

pub fn element(tipo: i32) -> Option<Element> {
    use Element::*;
    let all = [
        Sum,
        Derivative,
        Gain,
        Hysteresis,
        Integral,
        Lag,
        SecondOrder,
        Difference,
        Limiter,
    ];
    let first = match tipo {
        t if DIAGRAM.contains(&t) => DIAGRAM.start,
        _ => CIRCUIT.start,
    };
    all.get(usize::try_from(tipo - first).ok()?).copied()
}

/// De onde a peça é alimentada.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Supply {
    /// Entre os bornes 0 e 1, positivo e negativo em relação ao zero da folha.
    Rails,
    /// Entre os bornes 0 e 1, com o zero no 1.
    Card,
    None,
}

/// Os lugares dos bornes de uma peça.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pins {
    pub supply: Supply,
    /// O primeiro borne de entrada, e quantos são.
    pub first: usize,
    pub inputs: usize,
}

impl Pins {
    pub fn of(tipo: i32) -> Option<Self> {
        let (supply, first) = match tipo {
            t if DIAGRAM.contains(&t) => (Supply::None, 0),
            t if CIRCUIT.contains(&t) => (Supply::Rails, 2),
            COMPARATOR..=STATE => (Supply::Card, 2),
            _ => return None,
        };
        let inputs = match element(tipo) {
            _ if tipo == COMPARATOR => 1,
            Some(Element::Sum) => 3,
            Some(Element::Difference) | None => 2,
            Some(_) => 1,
        };
        Some(Self {
            supply,
            first,
            inputs,
        })
    }

    /// O borne da saída, que é o último.
    pub fn out(self) -> usize {
        self.first + self.inputs
    }
}

/// Em quantas partes se divide a régua, de um extremo ao outro.
const STEPS: f64 = 40.0;
/// A régua: a altura do meio, e quanto vai dele a cada extremo (px).
const MIDDLE: f64 = 98.0;
const HALF: f64 = 13.0;
const GROUP: &str = "<g id=\"Ruler\">";

/// A posição da marca, de −1 a 1, num só número. Zero é a do ficheiro.
pub fn pack(level: f64) -> u64 {
    1 + ((level.clamp(-1.0, 1.0) + 1.0) / 2.0 * STEPS).round() as u64
}

/// O texto do desenho em repouso, com a marca na posição `look`.
pub fn composed(rest: &str, look: u64) -> String {
    if look == 0 {
        return rest.to_string();
    }
    let level = (look - 1) as f64 / STEPS * 2.0 - 1.0;
    let mut inside = false;
    let line = |line: &str| {
        let mark = std::mem::replace(&mut inside, line.trim() == GROUP);
        let at = line.find(" cy=\"").filter(|_| mark);
        match at {
            Some(at) => {
                let start = at + " cy=\"".len();
                let end = start + line[start..].find('"').unwrap_or(0);
                let y = MIDDLE - HALF * level;
                format!("{}{:.2}{}", &line[..start], y, &line[end..])
            }
            None => line.to_string(),
        }
    };
    rest.lines().map(line).collect::<Vec<_>>().join("\n")
}
