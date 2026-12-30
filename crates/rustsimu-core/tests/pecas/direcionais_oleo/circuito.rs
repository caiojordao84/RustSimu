//! Uma direcional de óleo com bombas de um lado e mangueiras do outro, quem a comanda, e a conta à
//! parte das pressões em cada via.

use super::Joined;
use crate::circuito_oleo::{attach, balance, end_of, pumped, root, through, End};
use crate::comum::bancada::{near, Bench, SOLENOID, SWITCH};
use crate::ensaio::{fluid, PART};

/// Quem atua um dos lados.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum By {
    /// Carregar com o rato: larga-se e a mola trá-la de volta.
    Hand,
    /// Uma alavanca que fica atuada até se lhe tocar outra vez.
    Lever,
    /// Uma alavanca com um entalhe por posição: cada toque passa à seguinte.
    Notch,
    Coil,
}

pub struct Valve {
    pub class: &'static str,
    /// As vias por onde o óleo entra ou volta, e as que vão ao cilindro.
    pub inlets: &'static [&'static str],
    pub outlets: &'static [&'static str],
    /// As que se juntam em cada posição, da esquerda para a direita.
    pub positions: &'static [Joined],
    pub by: [Option<By>; 2],
    pub springs: [bool; 2],
}

/// Todas as vias de quatro vias unidas pelas quatro arestas do carretel.
pub const ALL_JOINED: Joined = &[("P", "A"), ("P", "B"), ("A", "T"), ("B", "T")];
/// A pressão a que as bombas deixam de dar óleo (bar).
pub const MAX_BAR: f64 = 200.0;
/// A resistência de uma passagem, na ficha.
pub const START: f64 = 0.164;

/// O que está ligado a cada via.
pub type Ends = Vec<(&'static str, End)>;

impl Valve {
    /// O que se liga às vias: `back` alimenta as saídas em vez das entradas, para o óleo passar por
    /// onde volta.
    pub fn ends(&self, back: bool) -> Ends {
        let ports = self.inlets.iter().chain(self.outlets);
        ports
            .enumerate()
            .map(|(k, &port)| {
                let returns = matches!(port, "T") || self.class.contains("V=5") && port != "1";
                let fed = if back {
                    self.outlets.contains(&port)
                } else {
                    self.inlets.contains(&port) && !returns
                };
                let end = if fed {
                    End::Pump(10.0 / (k + 1) as f64, MAX_BAR)
                } else {
                    End::Hose(0.5 * (k + 1) as f64)
                };
                (port, end)
            })
            .collect()
    }

    pub fn rig(&self, back: bool) -> Bench {
        rig(self.class, &self.ends(back), self.coils())
    }

    pub fn coils(&self) -> usize {
        self.by.iter().filter(|b| **b == Some(By::Coil)).count()
    }

    pub fn rest(&self) -> usize {
        match self.springs {
            [false, true] => self.positions.len() - 1,
            _ => 1,
        }
    }

    /// Para onde a leva o lado `side`.
    pub fn target(&self, side: usize) -> usize {
        [0, self.positions.len() - 1][side]
    }

    pub fn sides(&self) -> Vec<usize> {
        (0..2).filter(|&s| self.by[s].is_some()).collect()
    }

    /// Atua um lado, ou deixa de o atuar.
    pub fn drive(&self, b: &mut Bench, side: usize, on: bool) {
        match self.by[side].expect("lado sem comando") {
            By::Hand if on => b.press(PART),
            By::Hand => b.release(PART),
            By::Lever => b.switch(PART, on),
            By::Coil => b.switch(["0S1", "0S2"][side], on),
            // Do centro vai à esquerda, volta, vai à direita e volta.
            By::Notch => {
                let to = if on { self.target(side) } else { self.rest() };
                for _ in 0..4 {
                    if notch(b) != to {
                        touch(b);
                    }
                }
                assert_eq!(notch(b), to);
            }
        }
    }

    /// A conta à parte desta posição, com esta resistência.
    pub fn expected(&self, ends: &Ends, position: usize, resistance: f64) -> Vec<(f64, f64)> {
        solved(ends, self.positions[position], resistance)
    }
}

pub fn rig(class: &str, ends: &Ends, coils: usize) -> Bench {
    let mut b = Bench::new(1);
    fluid(&mut b, class, PART, (300, 300));
    for (k, &(port, end)) in (0..).zip(ends) {
        attach(&mut b, port, &end_of(port), end, k);
    }
    let mut to = [""; 2];
    for k in 0..coils {
        let (switch, coil) = (["0S1", "0S2"][k], ["1Y1", "1Y2"][k]);
        b.branch(1500 + 60 * k as i32, (SWITCH, switch), (SOLENOID, coil));
        to[k] = coil;
    }
    links(&mut b, PART, to);
    b
}

pub fn links(b: &mut Bench, tag: &str, to: [&str; 2]) {
    let items = &mut b.doc(0).items;
    let item = items.iter_mut().find(|i| i.tag == tag).expect(tag);
    item.set_fluid_links(to[0], to[1]);
}

/// Um toque na alavanca.
pub fn touch(b: &mut Bench) {
    let (sheet, id) = b.id_of(PART);
    let now = b.pages[sheet].doc.sim.is_latched(id);
    b.switch(PART, !now);
    b.run(1);
}

/// O entalhe em que a alavanca está, pelos toques que já levou.
fn notch(b: &Bench) -> usize {
    let (sheet, id) = b.id_of(PART);
    [1, 0, 1, 2][usize::from(b.pages[sheet].doc.sim.get(id).switch_pos)]
}

/// A posição do carretel.
pub fn spool(b: &Bench) -> usize {
    use fluidos::oleo::PecaOleo;
    let (sheet, id) = b.id_of(PART);
    match b.pages[sheet].doc.sim.fluids.peca_oleo(id as u32) {
        Some(PecaOleo::Direcional {
            valvula,
            carretel: Some(spool),
            ..
        }) => valvula.estado.posicao(spool.posicoes),
        other => panic!("não é uma direcional de óleo: {other:?}"),
    }
}

/// A pressão em cada via (bar) e o óleo que lá sai da válvula (l/min).
pub fn solved(ends: &Ends, joined: Joined, resistance: f64) -> Vec<(f64, f64)> {
    let at = |port: &str| ends.iter().position(|e| e.0 == port).unwrap();
    let pairs: Vec<(usize, usize)> = joined.iter().map(|p| (at(p.0), at(p.1))).collect();
    let from_outside = |k: usize, bar: f64| match ends.get(k) {
        Some((_, End::Pump(lpm, max))) => pumped(*lpm, bar, *max),
        Some((_, End::Hose(own))) => through(0.0, bar, *own),
        _ => -bar,
    };
    if resistance < 1e-3 {
        // Quase sem perda: as vias unidas têm todas a mesma pressão.
        let mut group: Vec<usize> = (0..ends.len()).collect();
        for &(a, b) in pairs.iter().chain(&pairs) {
            let first = group[a].min(group[b]);
            (group[a], group[b]) = (first, first);
        }
        let shared = |k: usize| {
            let members = || (0..ends.len()).filter(|&m| group[m] == group[k]);
            root([-1.0, 2000.0], |bar| {
                members().map(|m| from_outside(m, bar)).sum()
            })
        };
        return (0..ends.len())
            .map(|k| (shared(k), -from_outside(k, shared(k))))
            .collect();
    }
    let from_valve = |bar: &[f64; 8], k: usize| -> f64 {
        let ways = pairs.iter().filter_map(|&(a, b)| match k {
            _ if k == a => Some(b),
            _ if k == b => Some(a),
            _ => None,
        });
        ways.map(|other| through(bar[other], bar[k], resistance))
            .sum()
    };
    let bar = balance::<8>(|bar, k| from_outside(k, bar[k]) + from_valve(bar, k));
    (0..ends.len())
        .map(|k| (bar[k], -from_outside(k, bar[k])))
        .collect()
}

/// Um por cento, e o que se perde nas ligações curtas.
#[track_caller]
pub fn matches(what: &str, b: &Bench, ends: &Ends, expected: &[(f64, f64)]) {
    for ((port, _), (bar, out)) in ends.iter().zip(expected) {
        let read = b.oil_bar(PART, port);
        near(
            &format!("{what}: bar em {port}"),
            read,
            *bar,
            bar.abs() * 0.01 + 0.1,
        );
        let read = -b.lpm_at(PART, port);
        near(
            &format!("{what}: l/min em {port}"),
            read,
            *out,
            out.abs() * 0.01 + 0.03,
        );
    }
}
