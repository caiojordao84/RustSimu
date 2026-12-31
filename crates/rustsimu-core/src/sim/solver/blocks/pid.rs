//! O PID: por amostras, com a derivada na medida, limites, integral bloqueada no limite, modo
//! manual e o que faz quando perde a medida.

use crate::sim::solver::signals::{Quality, Sample};

/// Os ajustes. Ganhos em paralelo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rules {
    pub kp: f64,
    /// Por segundo.
    pub ki: f64,
    /// Segundos.
    pub kd: f64,
    /// Constante de tempo do filtro da derivada (s).
    pub filter: f64,
    pub limits: [f64; 2],
    /// Soma-se ao comando.
    pub offset: f64,
    /// Ação inversa: uma medida acima do pedido sobe o comando.
    pub reversed: bool,
    /// No limite, a integral não cresce para fora dele.
    pub holds_at_limit: bool,
    /// O comando sem medida.
    pub neutral: f64,
}

impl Default for Rules {
    fn default() -> Self {
        Self {
            kp: 1.0,
            ki: 0.0,
            kd: 0.0,
            filter: 0.0,
            limits: [-10.0, 10.0],
            offset: 0.0,
            reversed: false,
            holds_at_limit: true,
            neutral: 0.0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Mode {
    #[default]
    Automatic,
    /// O comando é este.
    Manual(f64),
    /// A primeira amostra automática, que ainda dá este comando.
    Taking(f64),
    /// Perdeu a medida, e espera que alguém confirme que voltou.
    Failed,
}

/// Uma amostra: cada parte, a soma e o que sai.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Terms {
    pub error: f64,
    pub p: f64,
    pub i: f64,
    pub d: f64,
    pub raw: f64,
    pub out: f64,
    pub cut: bool,
    pub quality: Quality,
}

#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Pid {
    rules: Rules,
    integral: f64,
    /// A derivada filtrada da medida.
    slope: f64,
    last: Option<f64>,
    mode: Mode,
}

impl Pid {
    pub fn new(rules: Rules) -> Self {
        Self {
            rules,
            ..Self::default()
        }
    }

    pub(super) fn is_valid(&self) -> bool {
        let r = &self.rules;
        let numbers = [
            r.kp,
            r.ki,
            r.kd,
            r.offset,
            r.neutral,
            r.limits[0],
            r.limits[1],
        ];
        let real = numbers.iter().all(|x| x.is_finite());
        real && r.limits[0] < r.limits[1] && r.filter.is_finite() && r.filter >= 0.0
    }

    pub(super) fn state(&self) -> super::State {
        let known = f64::from(self.last.is_some());
        [self.integral, self.slope, self.last.unwrap_or(0.0), known]
    }

    pub(super) fn restore(&mut self, [integral, slope, last, known]: super::State) {
        (self.integral, self.slope) = (integral, slope);
        self.last = (known != 0.0).then_some(last);
    }

    pub(super) fn stretch(&mut self, x: f64, times: f64) {
        self.last = self.last.map(|last| x - (x - last) * times);
    }

    pub fn mode(&self) -> Mode {
        self.mode
    }

    pub fn integral(&self) -> f64 {
        self.integral
    }

    /// Passa a manual. A medida continua a seguir-se, para a volta não dar um salto.
    pub fn manual(&mut self, out: f64) {
        self.mode = Mode::Manual(out);
    }

    /// Volta a automático com o comando em que estava.
    pub fn automatic(&mut self) {
        if let Mode::Manual(out) = self.mode {
            self.mode = Mode::Taking(out);
        }
    }

    /// Alguém viu que a medida voltou. Se ainda falhar, volta a parar na amostra seguinte.
    pub fn confirm(&mut self) {
        if self.mode == Mode::Failed {
            self.mode = Mode::Automatic;
        }
    }

    /// A derivada da medida, já com esta amostra. Sem amostra anterior é zero.
    fn slope_at(&self, x: f64, period: f64) -> f64 {
        let last = self.last.unwrap_or(x);
        let filter = self.rules.filter;
        (filter * self.slope + x - last) / (filter + period)
    }

    /// O que esta amostra dá, sem mudar nada.
    pub fn look(&self, request: f64, read: Sample, asked: bool, period: f64) -> Terms {
        let r = &self.rules;
        let [low, high] = r.limits;
        if let Mode::Manual(out) = self.mode {
            return Terms {
                raw: out,
                out: out.clamp(low, high),
                cut: out < low || out > high,
                ..Terms::default()
            };
        }
        if self.mode == Mode::Failed || !read.is_good() || !asked {
            let quality = match read.quality {
                Quality::Good => Quality::Expired,
                lost => lost,
            };
            return Terms {
                raw: r.neutral,
                out: r.neutral.clamp(low, high),
                quality,
                ..Terms::default()
            };
        }
        let sign = if r.reversed { -1.0 } else { 1.0 };
        let error = sign * (request - read.value);
        let p = r.kp * error;
        let d = -sign * r.kd * self.slope_at(read.value, period);
        let i = match self.mode {
            // Sem ação integral não há onde guardar a diferença.
            Mode::Taking(out) if r.ki != 0.0 => out - p - d - r.offset,
            _ => self.integral,
        };
        let raw = p + i + d + r.offset;
        let out = raw.clamp(low, high);
        Terms {
            error,
            p,
            i,
            d,
            raw,
            out,
            cut: raw != out,
            quality: Quality::Good,
        }
    }

    /// Uma amostra: dá a saída e só depois soma o erro à integral.
    pub fn sample(&mut self, request: f64, read: Sample, asked: bool, period: f64) -> Terms {
        let terms = self.look(request, read, asked, period);
        let manual = matches!(self.mode, Mode::Manual(_));
        let lost = !read.is_good() || !asked;
        if lost || self.mode == Mode::Failed {
            // A derivada recomeça da medida que voltar.
            (self.last, self.slope) = (None, 0.0);
            if !manual {
                self.mode = Mode::Failed;
            }
            return terms;
        }
        self.slope = self.slope_at(read.value, period);
        self.last = Some(read.value);
        if manual {
            return terms;
        }
        self.mode = Mode::Automatic;
        self.integral = terms.i;
        let outwards = (terms.raw - terms.out) * terms.error > 0.0;
        if !(self.rules.holds_at_limit && outwards) {
            self.integral += self.rules.ki * period * terms.error;
        }
        terms
    }
}
