//! Uma direcional montada com a sua alimentação, um reservatório em cada saída e quem a comanda.

use crate::comum::bancada::{Bench, SOLENOID, SWITCH};
pub use crate::ensaio::{fluid, pipe, set};
use rustsimu_core::symbols::params::air::{NOMINAL_FLOW, VOLUME};
use rustsimu_core::symbols::params::supply::{MAX_FLOW, PRESSURE};
use rustsimu_core::symbols::params::valves::{RETURN_TIME, SWITCH_TIME};

/// A TAG da válvula ensaiada e a da fonte dela.
pub const V: &str = "1V1";
pub const SOURCE: &str = "0Z1";

/// Quem atua um dos lados.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum By {
    /// A mão ou, num rolete, carregar nele com o rato.
    Hand,
    /// Um comando que fica onde o deixam.
    Lever,
    Coil,
    /// A pressão nesta via.
    Pilot(&'static str),
}

pub struct Valve {
    pub class: &'static str,
    /// Em cada posição, da esquerda para a direita: as saídas com ar e as que descarregam.
    pub positions: &'static [(&'static [&'static str], &'static [&'static str])],
    pub by: [Option<By>; 2],
    /// Os lados com mola.
    pub springs: [bool; 2],
    /// A via de onde vem o ar que empurra o carretel, nas servopilotadas.
    pub servo: Option<&'static str>,
    /// Por que escape descarrega cada saída.
    pub exhausts: &'static [(&'static str, &'static str)],
}

pub fn links(b: &mut Bench, tag: &str, to: [&str; 2]) {
    let items = &mut b.doc(0).items;
    let item = items.iter_mut().find(|i| i.tag == tag).expect(tag);
    item.set_fluid_links(to[0], to[1]);
}

/// A TAG do reservatório de uma saída.
pub fn tank(outlet: &str) -> String {
    format!("0Z{outlet}0")
}

impl Valve {
    pub fn outlets(&self) -> Vec<&'static str> {
        let (fed, vented) = self.positions[0];
        [fed, vented].concat()
    }

    /// A posição em que fica sem ninguém lhe tocar.
    pub fn rest(&self) -> usize {
        match self.springs {
            [true, false] => 0,
            [true, true] => 1,
            _ => self.positions.len() - 1,
        }
    }

    /// Para onde a leva o lado `side`.
    pub fn target(&self, side: usize) -> usize {
        [0, self.positions.len() - 1][side]
    }

    /// Os lados comandados, a começar pelo que a tira do repouso.
    pub fn sides(&self) -> Vec<usize> {
        let mut sides: Vec<usize> = (0..2).filter(|&s| self.by[s].is_some()).collect();
        sides.sort_by_key(|&s| self.target(s) == self.rest());
        sides
    }

    /// A mola que um lado tem de vencer.
    pub fn against_spring(&self, side: usize) -> bool {
        self.springs[1 - side]
    }

    /// Só a válvula, com quem a comanda. As outras vias ficam livres.
    pub fn bare(&self) -> Bench {
        let mut b = Bench::new(1);
        fluid(&mut b, self.class, V, (300, 300));
        if let Some(port) = self.servo.filter(|p| *p != "1") {
            fluid(&mut b, "PPE1", "0Z9", (60, 480));
            pipe(&mut b, ("0Z9", "1"), (V, port), 450);
        }
        let mut coils = [""; 2];
        for (side, by) in self.by.iter().enumerate() {
            let (switch, coil) = (["0S1", "0S2"][side], ["1Y1", "1Y2"][side]);
            match by {
                Some(By::Coil) => {
                    b.branch(900 + 60 * side as i32, (SWITCH, switch), (SOLENOID, coil));
                    let first = coils.iter().position(|c| c.is_empty()).unwrap();
                    coils[first] = coil;
                }
                Some(By::Pilot(port)) => {
                    let x = [90, 600][side];
                    let source = pilot_source(side);
                    fluid(&mut b, "PPE1", source, (x, 390));
                    fluid(&mut b, "PVWM1", switch, (x, 210));
                    pipe(&mut b, (source, "1"), (switch, "1"), 300);
                    pipe(&mut b, (switch, "2"), (V, port), 198);
                    // O botão não pode atrasar o que se mede.
                    set(&mut b, switch, NOMINAL_FLOW, 5000.0);
                    set(&mut b, switch, SWITCH_TIME, 1e-4);
                    set(&mut b, switch, RETURN_TIME, 1e-4);
                }
                _ => {}
            }
        }
        links(&mut b, V, coils);
        b
    }

    /// Com 6 bar na via 1 e 0,1 l em cada saída.
    pub fn rig(&self) -> Bench {
        let mut b = self.bare();
        fluid(&mut b, "PPE1", SOURCE, (270, 480));
        pipe(&mut b, (SOURCE, "1"), (V, "1"), 420);
        set(&mut b, SOURCE, MAX_FLOW, 5000.0);
        for (n, outlet) in (0..).zip(self.outlets()) {
            fluid(&mut b, "ADEP1", &tank(outlet), (150 + 90 * n, 60));
            pipe(&mut b, (V, outlet), (&tank(outlet), "1"), 174 + 6 * n);
            set(&mut b, &tank(outlet), VOLUME, 0.1);
        }
        b
    }

    /// Atua um lado, ou deixa de o atuar.
    pub fn drive(&self, b: &mut Bench, side: usize, on: bool) {
        let switch = ["0S1", "0S2"][side];
        match self.by[side].expect("lado sem comando") {
            By::Hand if on => b.press(V),
            By::Hand => b.release(V),
            // A mesma alavanca leva-a a um lado e ao outro.
            By::Lever => b.switch(V, on == (side == 0)),
            By::Coil => b.switch(switch, on),
            By::Pilot(_) if on => b.press(switch),
            By::Pilot(_) => b.release(switch),
        }
    }
}

pub fn pilot_source(side: usize) -> &'static str {
    ["0Z7", "0Z8"][side]
}

pub fn supply(b: &mut Bench, tag: &str, kpa: f64) {
    set(b, tag, PRESSURE, kpa / 1000.0);
}

/// As posições dos carretéis de uma peça.
pub fn spools(b: &Bench, tag: &str) -> Vec<usize> {
    use fluidos::motor::Dispositivo;
    let (sheet, id) = b.id_of(tag);
    let parts = b.pages[sheet].doc.sim.fluids.dispositivos.iter();
    parts
        .filter_map(|d| match d {
            Dispositivo::Direcional {
                id: i,
                valvula,
                carretel: Some(spool),
                ..
            } if *i == id as u32 => Some(valvula.estado.posicao(spool.posicoes)),
            _ => None,
        })
        .collect()
}

pub fn spool(b: &Bench) -> usize {
    spools(b, V)[0]
}
