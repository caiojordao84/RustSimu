//! Os proporcionais da folha, no cálculo e de volta: válvulas, reguladoras e bomba, à medida do que o
//! amplificador com a TAG delas pede, e as duas de alavanca.

mod commands;
mod show;

use fluidos::motor::{Alivio, Dispositivo, MotorFluidos};
use fluidos::oleo::{PassagemOleo, PecaOleo};
use fluidos::rede::{
    condutancia, condutancia_oleo, Aresta, CarretelContinuo, Perfil, Ranhura, Regra,
};

use super::air::{valve_ports, AirPart};
use super::oil_flow::{closes, nozzle, PILOT_NOZZLE_MM, UNSAID};
use super::oil_supply::{command, opened_by, way, OilPart, LOAD_BLEED};
use crate::symbols::params::actuators::LEAKAGE;
use crate::symbols::params::air::NOMINAL_FLOW;
use crate::symbols::params::flow::PRESSURE_BAND;
use crate::symbols::params::oil_flow::{CHECK_RESISTANCE, TRANSITION, VALVE_LEAKAGE};
use crate::symbols::params::oil_supply::{MAX_PRESSURE, RESISTANCE};
use crate::symbols::params::proportional as p;
use crate::symbols::params::{self};
use crate::symbols::pneu::proporcionais as c;
pub(super) use commands::{apply_commands, part_asked};
pub use commands::{lever_of, levers_of};
pub use show::reading;
pub(super) use show::show;

/// O tempo em que o carretel faz quase dois terços do caminho (s): a de ar, a de resposta rápida
/// (menos de 12 ms de um lado ao outro) e as outras.
const AIR_LAG_S: f64 = 0.005;
const FAST_LAG_S: f64 = 0.004;
const LAG_S: f64 = 0.02;
/// A queda que o compensador de uma secção mantém na abertura dela, e em quanto a mantém (kPa).
const COMPENSATED_KPA: f64 = 700.0;
const COMPENSATOR_BAND_KPA: f64 = 50.0;

/// A posição pedida e a do carretel são sempre a mesma peça de um passo para o outro.
fn carried_on(
    mut spool: CarretelContinuo,
    id: u32,
    previous: &MotorFluidos,
    stuck: bool,
) -> CarretelContinuo {
    if let Some(before) = previous.carreteis_continuos(id).next() {
        spool.poe(before.posicao());
    }
    spool.preso = stuck;
    spool
}

impl AirPart<'_> {
    pub(super) fn add_proportional(&self, m: &mut MotorFluidos) -> bool {
        let id = self.id();
        let n = |key| params::number(self.item, key).unwrap_or(0.0);
        let device = match self.class {
            c::VALVULA_5_3 => {
                valve_ports(m, id, self.ports, &["1", "2", "3", "4", "5"]);
                let edge = Aresta {
                    de: 0,
                    para: 0,
                    positiva: true,
                    perfil: Perfil::default(),
                    cheia: condutancia(n(NOMINAL_FLOW)),
                    fuga: 0.0,
                    regra: Regra::Livre,
                };
                let spool = CarretelContinuo::cinco_tres(AIR_LAG_S, edge);
                let stuck = params::has_fault(self.item, p::STUCK);
                Dispositivo::Proporcional {
                    id,
                    vias: ["1", "2", "3", "4", "5"]
                        .map(|via| self.port_or_own(via))
                        .into(),
                    carretel: Box::new(carried_on(spool, id, self.previous, stuck)),
                }
            }
            c::REGULADORA_DE_AR => {
                let out = self.port_or_own("3");
                m.dispositivos.push(Dispositivo::Escape { id, no: out });
                Dispositivo::Regulador {
                    id,
                    entrada: self.port_or_own("1"),
                    saida: self.port_or_own("2"),
                    ajuste_kpa: 0,
                    faixa_kpa: n(PRESSURE_BAND) * 100.0,
                    nominal_lpm: n(NOMINAL_FLOW),
                    alivio: Alivio::Via(out),
                }
            }
            _ => return false,
        };
        for node in device.nos() {
            m.garante_no(node);
        }
        m.dispositivos.push(device);
        true
    }
}

/// O que a pressão pedida move numa válvula de óleo: a parte do ajuste que o comando soma a cada
/// passagem, 1 se a abre e −1 se a fecha.
pub(super) fn follows(class: &str) -> &'static [f64] {
    match class {
        c::LIMITADORA => &[1.0],
        c::LIMITADORA_PILOTADA => &[1.0, 1.0],
        c::REDUTORA_3_VIAS | c::REDUTORA_PILOTADA => &[-1.0, 1.0],
        _ => &[],
    }
}

/// As unidades em que a ficha de uma válvula de pressão está: quantos kPa tem cada uma.
pub(super) fn unit_kpa(class: &str) -> f64 {
    match class {
        c::REDUTORA_3_VIAS | c::REGULADORA_DE_AR => 100.0,
        _ => 1000.0,
    }
}

/// As peças de uma proporcional de óleo, com o comando a zero.
pub(super) fn parts(part: &OilPart<'_>) -> Vec<PecaOleo> {
    let id = part.id();
    let no = |name: &str| part.no(name);
    let resistance = part.n(RESISTANCE);
    let band = part.n(PRESSURE_BAND) * unit_kpa(part.class);
    let ways = |passagens| PecaOleo::Passagens { id, passagens };
    let pilot = nozzle(PILOT_NOZZLE_MM);
    match part.class {
        c::BOMBA => vec![
            PecaOleo::Bomba {
                id,
                succao: no("S"),
                pressao: no("P"),
                lpm: 0.0,
                maxima_kpa: part.kpa(MAX_PRESSURE).max(1.0),
                ligada: true,
                sobrepressao: false,
                regulacao: None,
            },
            part.leak("P", "S", LEAKAGE),
        ],
        c::RAPIDA_4_3 | c::FECHADA_4_3 | c::FLUTUANTE_4_3 | c::ESTRANGULADORA => vec![spool(part)],
        c::LIMITADORA => {
            let opens = command(&[(no("P"), 1.0), (no("T"), -1.0)], 0.0, band);
            vec![ways(vec![opened_by(
                way(no("P"), no("T"), resistance),
                opens,
            )])]
        }
        c::LIMITADORA_PILOTADA => {
            let opens = || command(&[(no("P"), 1.0), (no("Y"), -1.0)], 0.0, band);
            vec![ways(vec![
                opened_by(way(no("P"), no("T"), resistance), opens()),
                opened_by(way(no("P"), no("Y"), pilot), opens()),
            ])]
        }
        c::REDUTORA_3_VIAS => {
            let drains = band + part.n(TRANSITION) * unit_kpa(part.class);
            let weights = [(no("A"), 1.0), (no("T"), -1.0)];
            vec![ways(vec![
                opened_by(
                    way(no("P"), no("A"), resistance),
                    closes(&weights, band, band),
                ),
                opened_by(
                    way(no("A"), no("T"), resistance),
                    command(&weights, drains, band),
                ),
            ])]
        }
        c::REDUTORA_PILOTADA => {
            let weights = [(no("A"), 1.0), (no("Y"), -1.0)];
            vec![ways(vec![
                opened_by(
                    way(no("P"), no("A"), resistance),
                    closes(&weights, band, band),
                ),
                opened_by(way(no("A"), no("Y"), pilot), command(&weights, band, band)),
            ])]
        }
        c::DE_ALAVANCA => {
            let inside = part.inside("P2");
            let [idle, feeds, drains] = p::WAYS.map(|key| part.n(key));
            let mut all = vec![ways(vec![
                way(no("P1"), no("T1"), idle),
                PassagemOleo {
                    regra: Regra::Retencao { abre_kpa: 0.0 },
                    ..way(no("P2"), inside, part.n(CHECK_RESISTANCE))
                },
                way(inside, no("A"), feeds),
                way(no("B"), no("T2"), drains),
                way(inside, no("B"), feeds),
                way(no("A"), no("T2"), drains),
            ])];
            let gaps = [("P2", "A"), ("P2", "B"), ("A", "T2"), ("B", "T2")];
            all.extend(gaps.map(|(from, to)| part.leak(from, to, VALVE_LEAKAGE)));
            all
        }
        c::BLOCO => vec![
            ways([1, 2].iter().flat_map(|k| section(part, *k)).collect()),
            PecaOleo::Fuga {
                id,
                de: no("LS"),
                para: no("T"),
                lpm_bar: LOAD_BLEED,
            },
        ],
        _ => Vec::new(),
    }
}

/// O carretel de uma 4/3 ou de uma estranguladora.
fn spool(part: &OilPart<'_>) -> PecaOleo {
    let groove = match params::choice(part.item, p::GROOVE) {
        Some(p::TRIANGULAR) => Ranhura::Triangular,
        _ => Ranhura::Retangular,
    };
    let edge = |overlap: &str| Aresta {
        de: 0,
        para: 1,
        positiva: true,
        perfil: Perfil {
            sobreposicao: part.n(overlap) / 100.0,
            ranhura: groove,
        },
        cheia: condutancia_oleo(part.n(RESISTANCE)),
        fuga: part.n(VALVE_LEAKAGE) / 100.0,
        regra: Regra::Livre,
    };
    let lag = match part.class {
        c::RAPIDA_4_3 => FAST_LAG_S,
        _ => LAG_S,
    };
    let (ways, spool): (&[&str], _) = match part.class {
        c::ESTRANGULADORA => (
            &["A", "B"],
            CarretelContinuo::novo(lag, vec![edge(p::OVERLAP[0])]),
        ),
        _ => {
            let mut spool = CarretelContinuo::quatro_tres(lag, edge(p::OVERLAP[0]));
            if part.class == c::FLUTUANTE_4_3 {
                for to_tank in spool.arestas.iter_mut().filter(|edge| edge.para == 1) {
                    to_tank.perfil = edge(p::OVERLAP[1]).perfil;
                }
            }
            (&["P", "T", "A", "B"], spool)
        }
    };
    let stuck = params::has_fault(part.item, p::STUCK);
    PecaOleo::Proporcional {
        id: part.id(),
        vias: ways.iter().map(|name| part.no(name)).collect(),
        carretel: Box::new(carried_on(spool, part.id(), part.previous, stuck)),
    }
}

/// Quantas passagens tem uma secção de um bloco.
const SECTION: usize = 7;

/// Uma secção de um bloco: o compensador, a abertura para A e para B com o retorno da outra, e o
/// sinal de carga de cada uma.
fn section(part: &OilPart<'_>, k: usize) -> [PassagemOleo; SECTION] {
    let name = |way: &str| part.no(&format!("{way}{k}"));
    let (a, b, load) = (name("A"), name("B"), part.no("LS"));
    let inside = part.inside(&format!("P{k}"));
    let tank = part.no("T");
    // Com a alavanca no fim, a queda que o compensador mantém dá o caudal da secção.
    let metering = COMPENSATED_KPA / 100.0 / part.n(p::SECTION_FLOW).powi(2);
    let keeps = |at: u32| {
        let weights = [(inside, 1.0), (at, -1.0)];
        closes(&weights, COMPENSATED_KPA, COMPENSATOR_BAND_KPA)
    };
    let signal = |at: u32| PassagemOleo {
        regra: Regra::Retencao { abre_kpa: 0.0 },
        ..way(at, load, UNSAID)
    };
    [
        opened_by(way(part.no("P"), inside, UNSAID), keeps(a)),
        way(inside, a, metering),
        way(b, tank, UNSAID),
        signal(a),
        way(inside, b, metering),
        way(a, tank, UNSAID),
        signal(b),
    ]
}
