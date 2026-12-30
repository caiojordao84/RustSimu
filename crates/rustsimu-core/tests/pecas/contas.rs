//! As contas à parte dos semicondutores e dos termístores: as fórmulas de cada curva, resolvidas por
//! bissecção ou por Runge-Kutta.

/// kT/q a 300 K (V).
pub const VT: f64 = 0.02585;

/// O ponto em que uma função crescente passa por zero.
pub fn root(mut low: f64, mut high: f64, f: impl Fn(f64) -> f64) -> f64 {
    for _ in 0..200 {
        let middle = (low + high) / 2.0;
        if f(middle) > 0.0 {
            high = middle;
        } else {
            low = middle;
        }
    }
    low
}

/// Uma junção pelo ponto de referência: tensão (V), corrente (A), saturação (A) e resistência (Ω).
#[derive(Debug, Clone, Copy)]
pub struct Diode {
    pub volts: f64,
    pub amps: f64,
    pub saturation: f64,
    pub ohms: f64,
}

impl Diode {
    /// A tensão aos bornes com `amps` a passar em sentido direto.
    pub fn at(&self, amps: f64) -> f64 {
        let left = self.volts - self.amps * self.ohms;
        // Se a resistência já gasta mais do que a tensão de referência, a junção é a ideal.
        let slope = match left > 0.0 {
            true => left / (self.amps / self.saturation).ln_1p(),
            false => VT,
        };
        slope * (amps / self.saturation).ln_1p() + amps * self.ohms
    }

    /// A corrente com `volts` e uma resistência em série.
    pub fn through(&self, volts: f64, ohms: f64) -> f64 {
        root(0.0, volts / ohms, |i| self.at(i) + i * ohms - volts)
    }
}

/// Um transístor bipolar de Ebers e Moll, com a tensão de Early.
#[derive(Debug, Clone, Copy)]
pub struct Bipolar {
    pub gain: f64,
    pub reverse: f64,
    pub saturation: f64,
    pub early: f64,
}

impl Bipolar {
    /// As correntes da base e do coletor com estas tensões entre a base e as pontas.
    fn at(&self, vbe: f64, vbc: f64) -> (f64, f64) {
        let junction = |v: f64| self.saturation * (v / VT).exp_m1();
        let (f, r) = (junction(vbe), junction(vbc));
        let base = f / self.gain + r / self.reverse;
        (base, (f - r) * (1.0 - vbc / self.early) - r / self.reverse)
    }

    /// A corrente do coletor, com `supply` por `rc` no coletor e `drive` por `rb` na base.
    pub fn collector(&self, (supply, rc): (f64, f64), (drive, rb): (f64, f64)) -> f64 {
        let of = |vce: f64| {
            let vbe = root(-1.0, 1.5, |v| self.at(v, v - vce).0 - (drive - v) / rb);
            self.at(vbe, vbe - vce).1
        };
        let vce = root(0.0, supply, |v| of(v) - (supply - v) / rc);
        (supply - vce) / rc
    }
}

/// A corrente do dreno de um canal, `k`·((2·sobra − Vds)·Vds)·(1 + λ·Vds), com `supply` por `rd`.
pub fn drain(k: f64, over: f64, lambda: f64, (supply, rd): (f64, f64)) -> f64 {
    let of = |vds: f64| {
        let open = vds.min(over.max(0.0));
        k * (2.0 * over.max(0.0) - open) * open * (1.0 + lambda * vds)
    };
    let vds = root(0.0, supply, |v| of(v) - (supply - v) / rd);
    (supply - vds) / rd
}

/// A resistência de um termístor por pontos dados (°C, Ω): o logaritmo dela em função do inverso da
/// temperatura absoluta, por cúbicas de Hermite com os declives de Fritsch e Carlson.
pub struct Heated {
    x: Vec<f64>,
    y: Vec<f64>,
    d: Vec<f64>,
}

impl Heated {
    pub fn through(points: &[(f64, f64)]) -> Self {
        let x: Vec<f64> = points.iter().map(|p| -1000.0 / (p.0 + 273.15)).collect();
        let y: Vec<f64> = points.iter().map(|p| p.1.ln()).collect();
        let n = x.len();
        let h = |i: usize| x[i + 1] - x[i];
        let m = |i: usize| (y[i + 1] - y[i]) / h(i);
        let end = |h0: f64, h1: f64, m0: f64, m1: f64| {
            let d = m0 + h0 * (m0 - m1) / (h0 + h1);
            if d * m0 < 0.0 {
                0.0
            } else if m0 * m1 < 0.0 && d.abs() > 3.0 * m0.abs() {
                3.0 * m0
            } else {
                d
            }
        };
        let mut d = vec![0.0; n];
        for (i, d) in d.iter_mut().enumerate().take(n - 1).skip(1) {
            let (before, after) = (m(i - 1), m(i));
            if before * after > 0.0 {
                let share = (h(i - 1) + 2.0 * h(i)) / (3.0 * (h(i - 1) + h(i)));
                *d = before * after / (share * after + (1.0 - share) * before);
            }
        }
        d[0] = end(h(0), h(1), m(0), m(1));
        d[n - 1] = end(h(n - 2), h(n - 3), m(n - 2), m(n - 3));
        Self { x, y, d }
    }

    pub fn ohms(&self, celsius: f64) -> f64 {
        let (x, last) = (-1000.0 / (celsius + 273.15), self.x.len() - 1);
        let straight = |i: usize| self.y[i] + self.d[i] * (x - self.x[i]);
        let log = if x <= self.x[0] {
            straight(0)
        } else if x >= self.x[last] {
            straight(last)
        } else {
            let i = (0..last).find(|&i| x < self.x[i + 1]).unwrap();
            let h = self.x[i + 1] - self.x[i];
            let s = (x - self.x[i]) / h;
            let q = 1.0 - s;
            q * q * ((1.0 + 2.0 * s) * self.y[i] + s * h * self.d[i])
                + s * s * ((3.0 - 2.0 * s) * self.y[i + 1] - q * h * self.d[i + 1])
        };
        log.exp()
    }

    /// A temperatura e a corrente ao fim de `t` segundos, com `volts` por `series` ohms, a partir do
    /// ambiente. `slow` é a constante de tempo (s) e `loss` os watts por grau. Por Runge-Kutta.
    pub fn after(
        &self,
        t: f64,
        (volts, series): (f64, f64),
        (ambient, slow, loss): (f64, f64, f64),
    ) -> (f64, f64) {
        let amps = |c: f64| volts / (series + self.ohms(c));
        let rate = |c: f64| (amps(c).powi(2) * self.ohms(c) / loss - (c - ambient)) / slow;
        let steps = 40_000;
        let dt = t / f64::from(steps);
        let mut c = ambient;
        for _ in 0..steps {
            let k1 = rate(c);
            let k2 = rate(c + dt / 2.0 * k1);
            let k3 = rate(c + dt / 2.0 * k2);
            let k4 = rate(c + dt * k3);
            c += dt * (k1 + 2.0 * k2 + 2.0 * k3 + k4) / 6.0;
        }
        (c, amps(c))
    }
}
