//! A parte elétrica dos proporcionais (1156 a 1160): o que cada peça mostra, e o desenho dela nesse
//! estado.
//!
//! Cada peça tem um só ficheiro, em repouso. A marca na régua, o valor escolhido e a borboleta
//! fazem-se a partir dele.

/// O cartão de valores pedidos.
pub const CARD: i32 = 1156;
/// O solenoide que só mostra o curso.
pub const VIEWER: i32 = 1157;
/// O solenoide com o amplificador e a medida da posição do carretel.
pub const POSITIONED: i32 = 1158;
/// Os amplificadores de corrente, de um e de dois canais.
pub const ONE_CHANNEL: i32 = 1159;
pub const TWO_CHANNELS: i32 = 1160;

pub fn is_one(tipo: i32) -> bool {
    (CARD..=TWO_CHANNELS).contains(&tipo)
}

/// As que comandam uma válvula com a TAG delas.
pub fn is_amplifier(tipo: i32) -> bool {
    (POSITIONED..=TWO_CHANNELS).contains(&tipo)
}

/// O que se vê numa destas peças.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Shown {
    /// Onde está a marca da régua, de −1 a 1.
    pub level: f64,
    /// Que valor do cartão está escolhido, a contar do zero.
    pub chosen: u8,
}

/// Em quantas partes se divide meia régua.
const PARTS: f64 = 20.0;

impl Shown {
    /// Num só número. Zero é o desenho em repouso.
    pub fn pack(self) -> u64 {
        let level = (self.level.clamp(-1.0, 1.0) * PARTS).round() + PARTS;
        1 + level as u64 + (u64::from(self.chosen & 7) << 8)
    }

    pub fn unpack(look: u64) -> Self {
        Self {
            level: ((look & 0xff) as f64 - 1.0) / PARTS - 1.0,
            chosen: (look >> 8 & 7) as u8,
        }
    }
}

/// A régua: a altura do meio e quanto vai dele a cada extremo (px).
const MIDDLE: f64 = 72.0;
fn half(tipo: i32) -> f64 {
    if tipo == TWO_CHANNELS {
        16.0
    } else {
        17.0
    }
}

/// A borboleta: o centro, meio comprimento e meia espessura (px), e os ângulos de fechada e aberta.
const AXLE: [f64; 2] = [76.0, 48.0];
const DISC: [f64; 2] = [19.0, 1.6];
const TURNS: [f64; 2] = [20.0, 90.0];

/// Os cantos da borboleta com esta parte do curso, de 0 a 1.
fn disc(part: f64) -> String {
    let degrees = TURNS[0] + (TURNS[1] - TURNS[0]) * part;
    let (sin, cos) = degrees.to_radians().sin_cos();
    let [long, thick] = DISC;
    let corner = |(along, across): (f64, f64)| {
        let x = AXLE[0] + along * cos + across * sin;
        let y = AXLE[1] - along * sin + across * cos;
        format!("{x:.2},{y:.2}")
    };
    let corners = [
        (-long, thick),
        (long, thick),
        (long, -thick),
        (-long, -thick),
    ];
    corners.map(corner).join(" ")
}

/// Troca o valor de um atributo de uma linha.
fn with(line: &str, attribute: &str, value: &str) -> String {
    let mark = format!(" {attribute}=\"");
    let Some(start) = line.find(&mark).map(|at| at + mark.len()) else {
        return line.to_string();
    };
    let end = start + line[start..].find('"').unwrap_or(0);
    format!("{}{value}{}", &line[..start], &line[end..])
}

/// O texto do desenho em repouso, neste estado.
pub fn composed(rest: &str, tipo: i32, look: u64) -> String {
    if look == 0 {
        return rest.to_string();
    }
    let shown = Shown::unpack(look);
    let mut group = String::new();
    let mut value = 0;
    let line = |line: &str| {
        let text = line.trim();
        if let Some(id) = text.strip_prefix("<g id=\"") {
            group = id.trim_end_matches("\">").to_string();
            return line.to_string();
        }
        if text == "</g>" {
            group.clear();
        }
        match group.as_str() {
            "Ruler" => {
                let y = MIDDLE - half(tipo) * shown.level;
                with(line, "cy", &format!("{y:.2}"))
            }
            "Disc" => with(line, "points", &disc((shown.level + 1.0) / 2.0)),
            "Chosen" => {
                value += 1;
                let empty = line.replace(" fill=\"#000\"", "");
                match value == shown.chosen + 1 {
                    true => empty.replace("/>", " fill=\"#000\"/>"),
                    false => empty,
                }
            }
            _ => line.to_string(),
        }
    };
    rest.lines().map(line).collect::<Vec<_>>().join("\n")
}

#[cfg(test)]
mod tests;
