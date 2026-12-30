//! Os veios dentro da rede: o ângulo, o arranque em andamento, as cargas e os redutores.
//!
//! O que é um veio está em [`shaft.rs`](super::super::shaft).

use super::super::shaft::Load;
use super::super::{Curve, Element, Error, Source};
use super::{positive, Circuit, Transformer, WEIGHTS};

impl Circuit {
    /// Um veio livre, parado. Pede uma inércia: `Element::Capacitor`, em kg·m², até à carcaça.
    pub fn shaft(&mut self) -> usize {
        let shaft = self.node(None);
        self.angles.push((shaft, 0.0));
        shaft
    }

    /// Um veio que alguém obriga a rodar a esta velocidade (rad/s), ou que está preso, a zero.
    pub fn driven_shaft(&mut self, speed: f64) -> usize {
        let shaft = self.node(Some(Source::Dc(speed)));
        self.angles.push((shaft, 0.0));
        shaft
    }

    /// O ângulo que um veio já deu (rad).
    pub fn angle(&self, shaft: usize) -> Option<f64> {
        (self.angles.iter()).find_map(|&(n, angle)| (n == shaft).then_some(angle))
    }

    /// Começa com um veio já a rodar (rad/s). Os que lhe estão ligados por um redutor pedem o mesmo.
    pub fn spin(&mut self, shaft: usize, speed: f64) -> Result<(), Error> {
        if !speed.is_finite() {
            return Err(Error::InvalidValue);
        }
        if shaft >= self.sources.len() {
            return Err(Error::MissingPin);
        }
        for b in &mut self.branches {
            if b.a == shaft && matches!(b.element, Element::Capacitor(_)) {
                b.last.volts = speed;
            }
        }
        self.volts.resize(self.sources.len(), 0.0);
        self.volts[shaft] = speed;
        Ok(())
    }

    /// Muda a carga de um veio a meio do ensaio.
    pub fn load(&mut self, device: usize, load: Load) -> Result<(), Error> {
        let d = self.devices.get_mut(device).ok_or(Error::MissingPin)?;
        if !matches!(d.curve, Curve::Load(_)) || !load.is_valid() {
            return Err(Error::InvalidValue);
        }
        (d.curve, d.state) = (Curve::Load(load), Default::default());
        Ok(())
    }

    /// Muda a corrente presa a um rotor.
    pub(in super::super) fn excite(&mut self, device: usize, amps: f64) {
        if let Curve::Magnet(magnet) = &mut self.devices[device].curve {
            *magnet = magnet.with(amps);
        }
    }

    /// Um redutor entre dois veios. A entrada dá `ratio` voltas por cada uma da saída, e um valor
    /// negativo troca o sentido. `efficiency` é a parte da potência que passa, nos dois sentidos.
    /// Lê-se com [`Circuit::windings`]: a velocidade e o binário que entram de cada lado.
    pub fn gear(
        &mut self,
        [input, output, frame]: [usize; 3],
        ratio: f64,
        efficiency: f64,
    ) -> Result<usize, Error> {
        if !positive(ratio.abs()) || !positive(efficiency) || efficiency > 1.0 {
            return Err(Error::InvalidValue);
        }
        let gear = self.transformer((input, frame), (output, frame), ratio.abs())?;
        let new = &mut self.transformers[gear];
        (new.ratio, new.efficiency) = (ratio, efficiency);
        Ok(gear)
    }

    /// Diz a cada carga com atrito, na primeira conta, se o veio já vinha a rodar.
    pub(super) fn start_loads(&mut self) {
        for d in &mut self.devices {
            if let Curve::Load(load) = d.curve {
                let at = |pin: usize| self.volts.get(d.pins[pin]).copied().unwrap_or_default();
                d.state.mode = load.start(at(0) - at(1), d.state);
            }
        }
    }

    /// Soma aos ângulos o que os veios deram num passo, com o peso de cada conta.
    pub(super) fn turn_shafts(&mut self, first: usize, dt: f64, volts: &[Vec<f64>; 2]) {
        for (shaft, angle) in &mut self.angles {
            let [early, end] = [0, 1].map(|stage| volts[stage][*shaft]);
            *angle += dt
                * match first {
                    0 => WEIGHTS[1][0] * early + WEIGHTS[1][1] * end,
                    _ => end,
                };
        }
    }

    /// Vê para que lado passa a potência em cada redutor com perdas. Diz se algum mudou.
    pub(super) fn turn_gears(
        &self,
        first: usize,
        x: &[f64],
        volts: &[Vec<f64>; 2],
        on: &mut [[bool; 2]],
    ) -> bool {
        let mut changed = false;
        let size = x.len() / (2 - first);
        for (i, t) in self.transformers.iter().enumerate() {
            for stage in first..2 {
                // As correntes dos transformadores são as últimas incógnitas de cada conta.
                let k = x[(stage - first + 1) * size - self.transformers.len() + i];
                let watts = k * (volts[stage][t.primary.0] - volts[stage][t.primary.1]);
                let on = &mut on[self.branches.len() + i][stage];
                if t.efficiency < 1.0 && *on != (watts >= 0.0) {
                    (*on, changed) = (!*on, true);
                }
            }
        }
        changed
    }
}

impl Transformer {
    /// Quanto do binário ideal chega ao segundo veio, com a potência a sair do primeiro ou a entrar.
    pub(super) fn passes(&self, forward: bool) -> f64 {
        if forward {
            self.efficiency
        } else {
            1.0 / self.efficiency
        }
    }

    pub(super) fn was_forward(&self) -> bool {
        self.last[0].volts * self.last[0].amps >= 0.0
    }
}
