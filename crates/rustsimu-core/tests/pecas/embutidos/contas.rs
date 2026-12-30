//! A conta à parte do que há dentro de um destes atuadores: uma válvula, dois reguladores e um
//! êmbolo, em passos de 5 µs, com o ar à temperatura da sala.

use crate::movimento::through;

/// O que fica nos canais de cada lado de um regulador, e no fundo de uma câmara (m³).
const CHANNEL: f64 = 5e-7;
const DEAD: f64 = 2e-7;
/// O que se diz passar de 6 para 5 bar passa, com a saída livre, `1 / 4,24` por bar à entrada.
pub const PER_BAR: f64 = 1.0 / 4.24;
/// Um l/min de ar à atmosfera, em Pa·m³/s.
const LPM: f64 = 1e5 / 60_000.0;

/// Um lado do êmbolo: a área (m², ou m³ por radiano) e as passagens (l/min nominais) da válvula e
/// do regulador, a encher e a esvaziar.
#[derive(Clone, Copy)]
pub struct Side {
    pub area: f64,
    pub valve: f64,
    pub fills: f64,
    pub empties: f64,
}

pub struct Drive<'a> {
    /// O lado que recebe ar e o que se despeja; sem um deles, está à atmosfera.
    pub fed: Option<Side>,
    pub vented: Option<Side>,
    /// A pressão absoluta com que cada lado começa (bar).
    pub begins: [f64; 2],
    /// A pressão absoluta da rede (bar).
    pub supply: f64,
    /// O que empurra além do ar, tirado o atrito seco (N, ou N·m), com o caminho já feito.
    pub push: &'a dyn Fn(f64) -> f64,
    /// O que trava com a velocidade e com o quadrado dela.
    pub brake: [f64; 2],
    pub mass: f64,
    /// O caminho todo (m, ou radianos).
    pub stroke: f64,
}

/// O que passa de uma pressão para outra, em Pa·m³/s, para um lado ou para o outro.
fn flow(from: f64, to: f64, forth: f64, back: f64) -> f64 {
    let per_pascal = LPM * PER_BAR / 1e5;
    if from >= to {
        per_pascal * forth * from * through(from, to)
    } else {
        -per_pascal * back * to * through(to, from)
    }
}

/// O canal e a câmara de um lado, em Pa.
struct Air {
    side: Side,
    behind: f64,
    channel: f64,
    chamber: f64,
}

impl Air {
    fn new(side: Side, behind: f64, begins: f64) -> Self {
        Self {
            side,
            behind: behind * 1e5,
            channel: begins * 1e5,
            chamber: begins * 1e5,
        }
    }

    /// Avança `dt`, com o volume varrido a passar de `before` para `after`.
    fn step(&mut self, dt: f64, before: f64, after: f64) {
        let s = self.side;
        let from_valve = flow(self.behind, self.channel, s.valve, s.valve);
        let to_chamber = flow(self.channel, self.chamber, s.fills, s.empties);
        self.channel += (from_valve - to_chamber) * dt / CHANNEL;
        let own = CHANNEL + DEAD;
        self.chamber = (self.chamber * (own + before) + to_chamber * dt) / (own + after);
    }

    fn force(&self) -> f64 {
        (self.chamber - 1e5) * self.side.area
    }
}

impl Drive<'_> {
    /// Os segundos entre duas partes do caminho, a partir do repouso no princípio dele.
    pub fn seconds(&self, [from, to]: [f64; 2]) -> f64 {
        const DT: f64 = 5e-6;
        let [from, to] = [from, to].map(|x| x * self.stroke);
        let mut fed = self.fed.map(|s| Air::new(s, self.supply, self.begins[0]));
        let mut vented = self.vented.map(|s| Air::new(s, 1.0, self.begins[1]));
        let (mut x, mut v, mut t, mut began) = (0.0, 0.0, 0.0, 0.0);
        while x < to {
            let ahead = fed.as_ref().map_or(0.0, Air::force);
            let against = vented.as_ref().map_or(0.0, Air::force);
            let force = (self.push)(x / self.stroke) + ahead - against;
            let slope = self.brake[0] + 2.0 * self.brake[1] * v;
            let brake = self.brake[0] * v + self.brake[1] * v * v;
            v = f64::max(v + (force - brake) * DT / (self.mass + slope * DT), 0.0);
            let next = (x + v * DT).min(self.stroke);
            if let Some(air) = &mut fed {
                air.step(DT, air.side.area * x, air.side.area * next);
            }
            if let Some(air) = &mut vented {
                let left = |x: f64| air.side.area * (self.stroke - x);
                let (before, after) = (left(x), left(next));
                air.step(DT, before, after);
            }
            x = next;
            t += DT;
            if x < from {
                began = t;
            }
            if t > 60.0 {
                return f64::INFINITY;
            }
        }
        t - began
    }
}
