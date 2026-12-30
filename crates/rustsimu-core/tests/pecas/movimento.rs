//! A conta à parte de um êmbolo: as forças em cima de um corpo, em passos de 5 µs, com a pressão
//! toda de um lado e, do outro, a atmosfera ou o ar que o amortecimento prende.

/// A agulha que fica aberta perto do fim do curso.
#[derive(Clone, Copy)]
pub struct Needle {
    /// A velocidade a que o ar preso sai por ela (m/s).
    pub speed: f64,
    /// Onde começa, a contar do fim (m).
    pub length: f64,
}

pub struct Slide<'a> {
    /// O que empurra, tirado já o atrito seco (N), com a parte do curso já feita.
    pub push: &'a dyn Fn(f64) -> f64,
    /// A área do lado que se despeja (m²).
    pub back: f64,
    /// O que trava com a velocidade (N·s/m) e com o quadrado dela (N·s²/m²).
    pub brake: [f64; 2],
    pub mass: f64,
    /// O curso (m).
    pub stroke: f64,
    pub needle: Option<Needle>,
}

/// A parte do caudal máximo que passa de uma pressão absoluta para outra (ISO 6358, com 0,3 de
/// razão crítica).
pub fn through(from: f64, to: f64) -> f64 {
    let ratio = to / from;
    if ratio >= 1.0 {
        return 0.0;
    }
    (1.0 - (f64::max(ratio - 0.3, 0.0) / 0.7).powi(2)).sqrt()
}

/// O que passa por várias passagens seguidas, em l/min, entre duas pressões absolutas (bar). Cada
/// uma dá-se pelo que passa por ela por bar à entrada, com a saída livre.
pub fn in_a_row(passages: &[f64], from: f64, to: f64) -> f64 {
    // A pressão a seguir a uma passagem com este caudal; zero, se ela não o deixa passar.
    let after = |from: f64, passage: f64, flow: f64| {
        let part = flow / (passage * from);
        if part > 1.0 {
            return 0.0;
        }
        from * (0.3 + 0.7 * (1.0 - part * part).sqrt())
    };
    let (mut low, mut high) = (
        0.0,
        passages.iter().fold(f64::INFINITY, |a, b| a.min(*b)) * from,
    );
    for _ in 0..60 {
        let flow = (low + high) / 2.0;
        let last = passages
            .iter()
            .fold(from, |p, c| after(p.max(1e-9), *c, flow));
        if last > to {
            low = flow;
        } else {
            high = flow;
        }
    }
    low
}

impl Slide<'_> {
    /// Os segundos entre duas partes do curso, a partir do repouso no princípio dele.
    pub fn seconds(&self, [from, to]: [f64; 2]) -> f64 {
        const DT: f64 = 5e-6;
        // O que fica numa câmara vazia: 0,2 ml.
        const DEAD: f64 = 2e-7;
        let [from, to] = [from, to].map(|x| x * self.stroke);
        let (mut x, mut v, mut t, mut began) = (0.0, 0.0, 0.0, 0.0);
        let mut trapped = 1e5;
        while x < to {
            let volume = |x: f64| self.back * (self.stroke - x) + DEAD;
            let held = self.needle.filter(|n| self.stroke - x < n.length);
            let force = (self.push)(x / self.stroke) - (trapped - 1e5) * self.back;
            let slope = self.brake[0] + 2.0 * self.brake[1] * v;
            let brake = self.brake[0] * v + self.brake[1] * v * v;
            // Implícito no que trava, para as massas pequenas não oscilarem.
            v = f64::max(v + (force - brake) * DT / (self.mass + slope * DT), 0.0);
            let next = x + v * DT;
            if let Some(needle) = held {
                let out = needle.speed * self.back * trapped * through(trapped, 1e5) * DT;
                trapped = (trapped * volume(x) - out) / volume(next.min(self.stroke));
            }
            x = next;
            t += DT;
            if x < from {
                began = t;
            }
            if t > 100.0 {
                return f64::INFINITY;
            }
        }
        t - began
    }
}
