//! O código de cores de uma resistência (IEC 60062): quatro, cinco ou seis faixas.
//!
//! O valor, a tolerância e o coeficiente são os da peça; as faixas leem-se deles e escrevem neles.

use crate::model::SchematicItem;
use crate::symbols::params::{self, number, passives as keys};

/// O que cada cor vale em cada sítio. Vazio onde a cor não se usa.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Colour {
    /// O nome, por traduzir.
    pub name: &'static str,
    pub rgb: u32,
    digit: Option<u32>,
    /// A potência de dez.
    power: i32,
    /// A tolerância (%).
    tolerance: Option<f64>,
    /// O coeficiente de temperatura (ppm/K).
    drift: Option<f64>,
}

const fn colour(
    name: &'static str,
    rgb: u32,
    digit: Option<u32>,
    power: i32,
    tolerance: Option<f64>,
    drift: Option<f64>,
) -> Colour {
    Colour {
        name,
        rgb,
        digit,
        power,
        tolerance,
        drift,
    }
}

#[rustfmt::skip]
pub const COLOURS: [Colour; 13] = [
    colour("Preto",    0x1c1c1c, Some(0),  0, None,       Some(250.0)),
    colour("Marrom",   0x7a4a21, Some(1),  1, Some(1.0),  Some(100.0)),
    colour("Vermelho", 0xd62828, Some(2),  2, Some(2.0),  Some(50.0)),
    colour("Laranja",  0xf07c1a, Some(3),  3, Some(0.05), Some(15.0)),
    colour("Amarelo",  0xf4d11f, Some(4),  4, Some(0.02), Some(25.0)),
    colour("Verde",    0x2e9e4f, Some(5),  5, Some(0.5),  Some(20.0)),
    colour("Azul",     0x2463c7, Some(6),  6, Some(0.25), Some(10.0)),
    colour("Violeta",  0x7d3fb0, Some(7),  7, Some(0.1),  Some(5.0)),
    colour("Cinza",    0x8c8f94, Some(8),  8, Some(0.01), Some(1.0)),
    colour("Branco",   0xf7f7f5, Some(9),  9, None,       None),
    colour("Dourado",  0xc9a227, None,    -1, Some(5.0),  None),
    colour("Prateado", 0xc0c4c9, None,    -2, Some(10.0), None),
    colour("Rosa",     0xf29ab8, None,    -3, None,       None),
];

/// O que uma faixa diz.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    /// Um algarismo; o primeiro nunca é zero.
    Digit(usize),
    Multiplier,
    Tolerance,
    Drift,
}

impl Role {
    /// Por traduzir.
    pub fn name(self) -> &'static str {
        match self {
            Self::Digit(0) => "1º algarismo",
            Self::Digit(1) => "2º algarismo",
            Self::Digit(_) => "3º algarismo",
            Self::Multiplier => "Multiplicador",
            Self::Tolerance => "Tolerância",
            Self::Drift => "Coeficiente de temperatura",
        }
    }
}

/// O que diz cada faixa de uma resistência com `count` faixas. Vazio se não há código com essas.
pub fn roles(count: usize) -> &'static [Role] {
    use Role::*;
    match count {
        4 => &[Digit(0), Digit(1), Multiplier, Tolerance],
        5 => &[Digit(0), Digit(1), Digit(2), Multiplier, Tolerance],
        6 => &[Digit(0), Digit(1), Digit(2), Multiplier, Tolerance, Drift],
        _ => &[],
    }
}

/// O que as faixas dizem.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Marked {
    pub ohms: f64,
    /// Em percentagem.
    pub tolerance: f64,
    /// Em ppm/K. Só com seis faixas.
    pub drift: Option<f64>,
}

/// Lê as faixas, cada uma pelo lugar da cor em [`COLOURS`]. Vazio se a combinação não existe.
pub fn read(bands: &[usize]) -> Option<Marked> {
    let roles = roles(bands.len());
    let mut digits = 0;
    let mut marked = Marked {
        ohms: 0.0,
        tolerance: 0.0,
        drift: None,
    };
    for (role, &band) in roles.iter().zip(bands) {
        let colour = COLOURS.get(band)?;
        match role {
            Role::Digit(0) => digits = colour.digit.filter(|&d| d > 0)?,
            Role::Digit(_) => digits = digits * 10 + colour.digit?,
            Role::Multiplier => marked.ohms = scaled(digits, colour.power),
            Role::Tolerance => marked.tolerance = colour.tolerance?,
            Role::Drift => marked.drift = Some(colour.drift?),
        }
    }
    (!roles.is_empty()).then_some(marked)
}

/// Um número inteiro vezes uma potência de dez, sem os restos de multiplicar por 0,1.
fn scaled(digits: u32, power: i32) -> f64 {
    let ten = 10f64.powi(power.abs());
    match power < 0 {
        true => f64::from(digits) / ten,
        false => f64::from(digits) * ten,
    }
}

/// As faixas de um valor. Uma resistência que os algarismos não chegam para escrever fica pela mais
/// próxima; uma tolerância ou um coeficiente sem cor deixa essa faixa vazia.
#[derive(Debug, Clone, PartialEq)]
pub struct Bands {
    pub colours: Vec<Option<usize>>,
    /// Se dizem o valor certo.
    pub exact: bool,
}

/// Escreve um valor em `count` faixas. Vazio se nenhuma combinação lhe chega perto.
pub fn write(marked: Marked, count: usize) -> Option<Bands> {
    let roles = roles(count);
    let places = roles.iter().filter(|r| matches!(r, Role::Digit(_))).count() as i32;
    if places == 0 || !(marked.ohms.is_finite() && marked.ohms > 0.0) {
        return None;
    }
    let mut power = marked.ohms.log10().floor() as i32 - places + 1;
    let mut digits = (marked.ohms / 10f64.powi(power)).round() as u32;
    if digits == 10u32.pow(places as u32) {
        (digits, power) = (digits / 10, power + 1);
    }
    let found = |wanted: f64, of: fn(&Colour) -> Option<f64>| {
        (COLOURS.iter()).position(|c| of(c).is_some_and(|v| (v - wanted).abs() < 1e-9))
    };
    let multiplier = COLOURS.iter().position(|c| c.power == power)?;
    let colours: Vec<_> = (roles.iter())
        .map(|role| match role {
            Role::Digit(i) => {
                let digit = digits / 10u32.pow((places - 1) as u32 - *i as u32) % 10;
                COLOURS.iter().position(|c| c.digit == Some(digit))
            }
            Role::Multiplier => Some(multiplier),
            Role::Tolerance => found(marked.tolerance, |c| c.tolerance),
            Role::Drift => found(marked.drift?, |c| c.drift),
        })
        .collect();
    let off = (scaled(digits, power) / marked.ohms - 1.0).abs();
    Some(Bands {
        exact: off < 1e-9 && colours.iter().all(Option::is_some),
        colours,
    })
}

/// Se a peça se marca com faixas.
pub fn has_bands(item: &SchematicItem) -> bool {
    params::of(item).is_some_and(|p| p.param(keys::BANDS).is_some())
}

fn count(item: &SchematicItem) -> usize {
    (params::choice(item, keys::BANDS))
        .and_then(|count| count.parse().ok())
        .unwrap_or(4)
}

/// As faixas de uma peça da folha.
pub fn of(item: &SchematicItem) -> Option<Bands> {
    let marked = Marked {
        ohms: number(item, "ohms")?,
        tolerance: number(item, keys::TOLERANCE)?,
        drift: number(item, keys::DRIFT),
    };
    write(marked, count(item)).filter(|_| has_bands(item))
}

/// A peça com uma faixa de outra cor. Vazio se a combinação não existe ou não cabe na peça.
pub fn with(item: &SchematicItem, band: usize, colour: usize) -> Option<SchematicItem> {
    let role = *roles(count(item)).get(band)?;
    let new = COLOURS.get(colour)?;
    let mut out = item.clone();
    match role {
        Role::Tolerance => params::set(&mut out, keys::TOLERANCE, &new.tolerance?.to_string()),
        Role::Drift => params::set(&mut out, keys::DRIFT, &new.drift?.to_string()),
        _ => {
            let mut bands = of(item)?.colours;
            bands[band] = Some(colour);
            // A tolerância e o coeficiente podem não ter cor: aqui não contam.
            let whole: Vec<_> = (bands.into_iter().zip(roles(count(item))))
                .map(|(band, role)| match role {
                    Role::Tolerance | Role::Drift => Some(1),
                    _ => band,
                })
                .collect::<Option<_>>()?;
            let ohms = read(&whole)?.ohms;
            params::set(&mut out, "ohms", &ohms.to_string());
            let kept = number(&out, "ohms")?;
            // A faixa da peça cortou-o.
            if (kept / ohms - 1.0).abs() > 1e-9 {
                return None;
            }
        }
    }
    Some(out)
}

/// As cores que uma faixa pode ter nesta peça.
pub fn options(item: &SchematicItem, band: usize) -> Vec<usize> {
    let fits = |&colour: &usize| with(item, band, colour).is_some();
    (0..COLOURS.len()).filter(fits).collect()
}

/// Escolher seis faixas dá uma cor à sexta: 0 ppm/K não tem nenhuma.
pub fn settle(item: &mut SchematicItem) {
    if count(item) == 6 && of(item).is_some_and(|b| b.colours.last() == Some(&None)) {
        params::set(item, keys::DRIFT, "100");
    }
}

#[cfg(test)]
mod tests;
