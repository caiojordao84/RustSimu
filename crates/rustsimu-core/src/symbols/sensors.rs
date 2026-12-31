//! O que um sensor de medida mostra no desenho: a marca que corre pela rampa, o ponteiro, a seta da
//! haste, as saídas ligadas e as barras do nível.
//!
//! Cada peça tem um só ficheiro, em repouso. As partes que se mexem estão em grupos com nome, e os
//! outros estados fazem-se a partir dele.

/// Em quantas partes se divide o curso das marcas: cada posição é um desenho guardado.
const STEPS: f64 = 20.0;
/// Quanto anda cada marca do desenho de um extremo ao outro (px).
const RAMP: (f64, f64) = (22.0, -13.0);
const JUMP: (f64, f64) = (12.0, -12.0);
const ROD: f64 = 32.0;
/// O lugar das marcas em repouso, que diz se são de uma saída contínua ou de uma que comuta.
const ON_RAMP: f64 = 50.0;
/// O centro do mostrador e quanto o ponteiro roda até ao fim da escala (graus).
const DIAL: (f64, f64) = (0.0, -36.0);
const SWEEP: f64 = 90.0;
const BARS: f64 = 4.0;

/// O estado de um sensor, como se vê na folha.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Shown {
    /// Onde vai a saída contínua, ou a haste, de 0 a 1.
    pub level: f64,
    pub on: [bool; 2],
    /// O que o visor escreve, na unidade dele.
    pub reads: [f64; 2],
}

/// Os números do visor guardam-se aos centésimos.
const CENTS: f64 = 100.0;
const READ_BITS: u32 = 24;

impl Shown {
    /// Num só número, que é o que o estado de uma peça guarda.
    pub fn pack(self) -> u64 {
        let most = f64::from((1 << (READ_BITS - 1)) - 1);
        let read = |value: f64| {
            let cents = (value * CENTS).round().clamp(-most, most) as i64;
            cents.cast_unsigned() & ((1 << READ_BITS) - 1)
        };
        self.look() | read(self.reads[0]) << 8 | read(self.reads[1]) << (8 + READ_BITS)
    }

    /// Só o que muda o desenho, sem os números.
    pub fn look(self) -> u64 {
        let level = (self.level.clamp(0.0, 1.0) * STEPS).round() as u64;
        level | u64::from(self.on[0]) << 6 | u64::from(self.on[1]) << 7
    }

    pub fn unpack(n: u64) -> Self {
        let read = |at: u32| {
            let up = 64 - READ_BITS;
            ((n >> at << up).cast_signed() >> up) as f64 / CENTS
        };
        Self {
            level: (n & 0x3f) as f64 / STEPS,
            on: [n >> 6 & 1 == 1, n >> 7 & 1 == 1],
            reads: [read(8), read(8 + READ_BITS)],
        }
    }
}

/// O texto de um desenho em repouso, com as partes que se mexem onde `shown` as põe.
pub fn composed(rest: &str, shown: Shown) -> String {
    let (mut group, mut nth) = (String::new(), 0);
    let (mut switched, mut out) = (0, Vec::new());
    for line in rest.lines() {
        let text = line.trim();
        if let Some(name) = text.strip_prefix("<g id=\"") {
            group = name.trim_end_matches("\">").to_string();
            nth = 0;
            out.push(line.to_string());
            continue;
        }
        if text == "</g>" {
            group.clear();
        }
        out.push(match group.as_str() {
            "Marks" => {
                let ramp = value(line, "cx") == Some(ON_RAMP);
                let (dx, dy) = if ramp {
                    (RAMP.0 * shown.level, RAMP.1 * shown.level)
                } else {
                    let up = shown.on.get(switched).copied().unwrap_or(false);
                    switched += 1;
                    if up {
                        JUMP
                    } else {
                        (0.0, 0.0)
                    }
                };
                shift(&shift(line, "cx", dx), "cy", dy)
            }
            "Lamps" => fill(line, shown.on.get(nth).copied().unwrap_or(false)),
            "Level" => fill(line, (shown.level * BARS).round() > nth as f64),
            "Rod" => moved(line, |(x, y)| (x + ROD * shown.level, y)),
            "Pointer" => {
                let (sin, cos) = (SWEEP * shown.level).to_radians().sin_cos();
                moved(line, |(x, y)| {
                    let (dx, dy) = (x - DIAL.0, y - DIAL.1);
                    (DIAL.0 + dx * cos - dy * sin, DIAL.1 + dx * sin + dy * cos)
                })
            }
            _ => line.to_string(),
        });
        nth += usize::from(!group.is_empty());
    }
    out.join("\n")
}

/// O sítio do valor de um atributo na linha.
fn span(line: &str, name: &str) -> Option<std::ops::Range<usize>> {
    let start = line.find(&format!(" {name}=\""))? + name.len() + 3;
    Some(start..start + line[start..].find('"')?)
}

fn value(line: &str, name: &str) -> Option<f64> {
    line[span(line, name)?].parse().ok()
}

fn number(value: f64) -> String {
    ((value * 100.0).round() / 100.0 + 0.0).to_string()
}

fn put(line: &str, name: &str, text: &str) -> String {
    let mut line = line.to_string();
    if let Some(at) = span(&line, name) {
        line.replace_range(at, text);
    }
    line
}

fn shift(line: &str, name: &str, by: f64) -> String {
    match value(line, name) {
        Some(from) => put(line, name, &number(from + by)),
        None => line.to_string(),
    }
}

fn fill(line: &str, on: bool) -> String {
    match on {
        true => line.replace("/>", " fill=\"#000\"/>"),
        false => line.to_string(),
    }
}

/// Uma linha ou um polígono com cada ponto levado para outro sítio.
fn moved(line: &str, to: impl Fn((f64, f64)) -> (f64, f64)) -> String {
    if let Some(at) = span(line, "points") {
        let point = |pair: &str| {
            let (x, y) = pair.split_once(',')?;
            let (x, y) = to((x.parse().ok()?, y.parse().ok()?));
            Some(format!("{},{}", number(x), number(y)))
        };
        let points: Vec<_> = line[at].split(' ').filter_map(point).collect();
        return put(line, "points", &points.join(" "));
    }
    let mut line = line.to_string();
    for [x, y] in [["x1", "y1"], ["x2", "y2"]] {
        if let Some(at) = value(&line, x).zip(value(&line, y)) {
            let (u, v) = to(at);
            line = put(&put(&line, x, &number(u)), y, &number(v));
        }
    }
    line
}

#[cfg(test)]
mod tests;
