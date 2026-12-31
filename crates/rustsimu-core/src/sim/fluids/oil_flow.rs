//! O bloqueio e a pressão do óleo da folha: retenções, limitadoras, contrabalanço, sequência,
//! prioridade, redutoras, compensadores, cartuchos e o pressostato.
//!
//! Cada uma é um conjunto de passagens, e o que abre cada passagem é uma soma de pressões.

mod commands;
mod show;

use fluidos::motor::Comando;
use fluidos::oleo::{PassagemOleo, PecaOleo};
use fluidos::rede::Regra;

use super::oil_supply::{command, opened_by, way, OilPart};
use crate::model::SchematicItem;
use crate::symbols::params::flow::{
    AREA_RATIO, CRACKING_PRESSURE, HYSTERESIS, NOMINAL_PRESSURE, PRESSURE_BAND, STUCK_CLOSED,
    STUCK_OPEN, SWITCH_PRESSURE,
};
use crate::symbols::params::meters::{OFF_SCALE, SLOPE, ZERO_OFFSET};
use crate::symbols::params::oil_supply::{RESISTANCE, SPRING};
use crate::symbols::params::{self, oil_flow as p};
use crate::symbols::pneu::bloqueio_oleo as b;
use crate::symbols::pneu::hidraulica as h;
pub(super) use commands::apply_commands;
pub use commands::{pair_kept, set_key};
pub(super) use show::{reading, show};

/// Quanto a pressão tem de crescer para uma esfera sem mola se levantar toda (kPa).
const NO_SPRING_KPA: f64 = 2.0;
/// O que uma mola leva a abrir quando a peça não o diz (kPa).
const SPRING_BAND_KPA: f64 = 100.0;
/// O que se perde numa peça que não diz a resistência (bar·min²/l²).
pub(super) const UNSAID: f64 = 0.1;
/// Um ramal que só atravessa a peça.
const STRAIGHT: f64 = 1e-4;
/// O bocal por onde sai o óleo do comando de uma limitadora que não o diz (mm).
pub(super) const PILOT_NOZZLE_MM: f64 = 0.5;

/// Quanto se perde num bocal com este diâmetro (mm): sai seis décimos do que sairia sem o jato se
/// apertar, com óleo de 870 kg/m³.
pub(super) fn nozzle(mm: f64) -> f64 {
    const CONTRACTION: f64 = 0.6;
    const DENSITY: f64 = 870.0;
    let square_metres = std::f64::consts::FRAC_PI_4 * (mm / 1000.0).powi(2);
    let speed_at_one_bar = (2.0 * 1e5 / DENSITY).sqrt();
    let lpm = CONTRACTION * square_metres * speed_at_one_bar * 60_000.0;
    lpm.powi(-2)
}

/// A pressão de abertura com que a peça trabalha, em MPa, quando se lhe pede esta: a escala pode
/// estar desviada.
fn true_setting(item: &SchematicItem, asked: f64) -> f64 {
    if !params::has_fault(item, OFF_SCALE) {
        return asked;
    }
    let of = |key| params::number(item, key).unwrap_or(0.0);
    of(ZERO_OFFSET) + of(SLOPE) * asked
}

/// O que fecha uma passagem à medida que estas pressões crescem: de todo no ajuste, e nada a
/// `band_kpa` dele.
pub(super) fn closes(weights: &[(u32, f64)], set_kpa: f64, band_kpa: f64) -> Comando<u32> {
    let against: Vec<(u32, f64)> = weights.iter().map(|&(n, w)| (n, -w)).collect();
    command(&against, -set_kpa, band_kpa)
}

/// A mesma passagem, só para a frente.
pub(super) fn one_way(way: PassagemOleo) -> PassagemOleo {
    PassagemOleo {
        regra: Regra::Retencao { abre_kpa: 0.0 },
        ..way
    }
}

/// O que se escreve numa válvula: as passagens, e as fugas (de, para, ajuste).
type Valve = (
    Vec<PassagemOleo>,
    Vec<(&'static str, &'static str, &'static str)>,
);

impl OilPart<'_> {
    /// As peças do cálculo; `None` se não for uma destas. A primeira são as passagens.
    pub(super) fn flow_parts(&self) -> Option<Vec<PecaOleo>> {
        if self.class == h::PRESSOSTATO {
            return Some(vec![self.switch()]);
        }
        let (ways, leaks) = self.valve()?;
        let leaks = (leaks.into_iter()).map(|(from, to, key)| self.leak(from, to, key));
        Some(std::iter::once(self.ways(ways)).chain(leaks).collect())
    }

    fn switch(&self) -> PecaOleo {
        let before = self.previous.peca_oleo(self.id());
        PecaOleo::Pressostato {
            id: self.id(),
            no: self.no("1"),
            ajuste_kpa: self.kpa(SWITCH_PRESSURE),
            histerese_kpa: self.kpa(HYSTERESIS),
            fechado: matches!(before, Some(PecaOleo::Pressostato { fechado: true, .. })),
        }
    }

    fn valve(&self) -> Option<Valve> {
        let r = || self.n(RESISTANCE);
        let no = |name: &str| self.no(name);
        let plain = |ways| Some((ways, Vec::new()));
        match self.class {
            // A alavanca abre-a ou fecha-a em [`apply_commands`].
            b::CORTE => plain(vec![way(no("A"), no("B"), r())]),
            h::RETENCAO => plain(vec![one_way(way(no("1"), no("2"), r()))]),
            b::RETENCAO_COM_MOLA => plain(vec![one_way(self.ball(["1", "2"], &[]))]),
            b::PILOTADA_ABRE | b::PILOTADA_ABRE_MOLA => {
                plain(vec![self.ball(["A", "B"], &[("X", self.n(AREA_RATIO))])])
            }
            b::PILOTADA_FECHA | b::PILOTADA_FECHA_MOLA => {
                let presses = one_way(self.ball(["A", "B"], &[("X", -self.n(AREA_RATIO))]));
                plain(vec![presses])
            }
            b::PILOTADA_COM_DRENO => plain(self.vented_check()),
            b::DUPLA | b::DUPLA_MOLA => {
                let ratio = self.n(AREA_RATIO);
                plain(vec![
                    self.ball(["A1", "A2"], &[("B1", ratio)]),
                    self.ball(["B1", "B2"], &[("A1", ratio)]),
                ])
            }
            // A esfera fecha a entrada com menos pressão, e a barra a que tem mais.
            b::ALTERNANCIA => plain(self.two_inputs(1.0)),
            b::DUAS_PRESSOES => plain(self.two_inputs(-1.0)),
            b::ANTICHOQUE => plain(self.shock_valve()),
            h::LIMITADORA
            | b::LIMITADORA_COM_RETENCAO
            | b::LIMITADORA_BALANCEADA
            | b::LIMITADORA_DUPLA
            | b::LIMITADORA_PILOTADA
            | b::LIMITADORA_COM_DRENO
            | b::LIMITADORA_REMOTA => Some(self.relief_valve()),
            b::CONTRABALANCO | b::CONTRABALANCO_SEM_T => {
                let mut weights = vec![(no("P"), 1.0), (no("X"), self.n(AREA_RATIO))];
                if self.class == b::CONTRABALANCO {
                    weights.push((no("T"), -1.0));
                }
                plain(vec![
                    self.opens(["P", "T"], &weights),
                    self.beside(["T", "P"]),
                ])
            }
            b::SEQUENCIA => plain(vec![self.opens(["P", "A"], &[(no("X"), 1.0)])]),
            b::SEQUENCIA_COM_DRENO => {
                let weights = [(no("X"), 1.0), (no("A"), -1.0)];
                plain(vec![PassagemOleo {
                    resistencia: UNSAID,
                    ..self.opens(["P", "A"], &weights)
                }])
            }
            b::PRIORIDADE => plain(self.priority()),
            b::REDUTORA_FIXA | b::REDUTORA | b::REDUTORA_3_VIAS => plain(self.reducer()),
            b::REDUTORA_PILOTADA => Some(self.piloted_reducer()),
            b::COMANDO_MANUAL => plain(self.joystick()),
            _ => {
                let one = self.compensator().map(|way| vec![way]);
                let ways = one.or_else(|| self.cartridge())?;
                plain(ways)
            }
        }
    }

    /// O ajuste de uma pressão, com a falha da escala (kPa).
    fn set_kpa(&self, key: &str) -> f64 {
        true_setting(self.item, self.n(key)) * 1000.0
    }

    /// Uma passagem que começa a abrir na pressão de abertura.
    fn opens(&self, [from, to]: [&str; 2], weights: &[(u32, f64)]) -> PassagemOleo {
        let by = command(
            weights,
            self.set_kpa(CRACKING_PRESSURE),
            self.kpa(PRESSURE_BAND),
        );
        opened_by(way(self.no(from), self.no(to), self.n(RESISTANCE)), by)
    }

    /// A retenção ao lado da passagem que regula, com a resistência dela e as falhas.
    fn beside(&self, [from, to]: [&str; 2]) -> PassagemOleo {
        let check = way(self.no(from), self.no(to), self.n(p::CHECK_RESISTANCE));
        match params::has_fault(self.item, STUCK_OPEN) {
            true => check,
            false => one_way(check),
        }
    }

    /// Uma esfera entre a entrada e a saída, com os pilotos que a empurram e a mola se a tiver.
    fn ball(&self, [from, to]: [&str; 2], pilots: &[(&str, f64)]) -> PassagemOleo {
        let has = |key| params::number(self.item, key).is_some();
        let band = match (has(PRESSURE_BAND), has(CRACKING_PRESSURE)) {
            (true, _) => self.kpa(PRESSURE_BAND),
            (false, true) => SPRING_BAND_KPA,
            (false, false) => NO_SPRING_KPA,
        };
        let mut weights = vec![(self.no(from), 1.0), (self.no(to), -1.0)];
        weights.extend(pilots.iter().map(|&(name, ratio)| (self.no(name), ratio)));
        opened_by(
            way(self.no(from), self.no(to), self.n(RESISTANCE)),
            command(&weights, self.kpa(CRACKING_PRESSURE), band),
        )
    }

    /// Para a frente só contam A e B; para trás, o piloto vence B, e A não atrapalha.
    fn vented_check(&self) -> Vec<PassagemOleo> {
        let [a, b, x, y] = ["A", "B", "X", "Y"].map(|name| self.no(name));
        // Estes ajustes estão em bar.
        let [opens, band] = [CRACKING_PRESSURE, PRESSURE_BAND].map(|key| self.n(key) * 100.0);
        // Uma faixa nula abre de uma vez, como uma esfera sem mola.
        let band = band.max(NO_SPRING_KPA);
        let (ratio, resistance) = (self.n(AREA_RATIO), self.n(RESISTANCE));
        let forward = command(&[(a, 1.0), (b, -1.0)], opens, band);
        let back = command(&[(x, ratio), (y, -ratio), (b, -1.0)], opens, band);
        vec![
            one_way(opened_by(way(a, b, resistance), forward)),
            one_way(opened_by(way(b, a, resistance), back)),
        ]
    }

    /// Cada entrada passa quando tem mais (1) ou menos (-1) pressão do que a outra. Empatadas,
    /// passam as duas a meio.
    fn two_inputs(&self, more: f64) -> Vec<PassagemOleo> {
        let [one, two, out] = ["A1", "A2", "B"].map(|name| self.no(name));
        let passes = |from: u32, other: u32| {
            let weights = [(from, more), (other, -more)];
            let by = command(&weights, -NO_SPRING_KPA / 2.0, NO_SPRING_KPA);
            opened_by(way(from, out, self.n(RESISTANCE)), by)
        };
        vec![passes(one, two), passes(two, one)]
    }

    /// As limitadoras de cada ramal, as retenções que lhes repõem o óleo, e os ramais.
    fn shock_valve(&self) -> Vec<PassagemOleo> {
        let [a, b, tank] = ["A1", "B1", "T"].map(|name| self.no(name));
        let [first, second] = [
            (a, [CRACKING_PRESSURE, PRESSURE_BAND, RESISTANCE]),
            (b, [p::SECOND_OPENS, p::SECOND_BAND, p::SECOND_RESISTANCE]),
        ]
        .map(|(line, [opens, band, resistance])| {
            let resistance = self.n(resistance);
            let weights = [(line, 1.0), (tank, -1.0)];
            let by = command(&weights, self.kpa(opens), self.kpa(band));
            let relief = opened_by(way(line, tank, resistance), by);
            (relief, one_way(way(tank, line, resistance)))
        });
        vec![
            first.0,
            second.0,
            first.1,
            second.1,
            way(a, self.no("A2"), STRAIGHT),
            way(b, self.no("B2"), STRAIGHT),
        ]
    }

    fn relief_valve(&self) -> Valve {
        let no = |name: &str| self.no(name);
        if self.class == b::LIMITADORA_DUPLA {
            let (a, b) = (no("A"), no("B"));
            let ways = vec![
                self.opens(["A", "B"], &[(a, 1.0), (b, -1.0)]),
                self.opens(["B", "A"], &[(b, 1.0), (a, -1.0)]),
            ];
            return (ways, vec![("A", "B", p::VALVE_LEAKAGE)]);
        }
        let (high, tank) = (no("P"), no("T"));
        match self.class {
            b::LIMITADORA_COM_RETENCAO => {
                let mut ways = vec![self.opens(["P", "T"], &[(high, 1.0), (tank, -1.0)])];
                if !params::has_fault(self.item, STUCK_CLOSED) {
                    ways.push(self.beside(["T", "P"]));
                }
                (ways, Vec::new())
            }
            b::LIMITADORA_BALANCEADA => {
                let ways = vec![
                    self.opens(["P", "T"], &[(high, 1.0)]),
                    self.beside(["T", "P"]),
                ];
                (ways, Vec::new())
            }
            b::LIMITADORA_COM_DRENO => {
                let drain = no("Y");
                let main = self.opens(["P", "T"], &[(high, 1.0), (drain, -1.0)]);
                let pilot = PassagemOleo {
                    para: drain,
                    resistencia: nozzle(PILOT_NOZZLE_MM),
                    ..main.clone()
                };
                (vec![main, pilot], Vec::new())
            }
            b::LIMITADORA_REMOTA => {
                let (control, drain) = (no("X"), no("Y"));
                let pilot = command(
                    &[(control, 1.0), (drain, -1.0)],
                    self.kpa(p::PILOT_OPENS),
                    self.kpa(p::PILOT_BAND),
                );
                let ways = vec![
                    self.opens(["P", "T"], &[(high, 1.0), (control, -1.0)]),
                    way(high, control, nozzle(self.n(p::NOZZLE))),
                    opened_by(way(control, drain, self.n(p::PILOT_RESISTANCE)), pilot),
                ];
                let leaks = vec![("P", "T", p::VALVE_LEAKAGE), ("X", "Y", p::PILOT_LEAKAGE)];
                (ways, leaks)
            }
            _ => {
                let ways = vec![self.opens(["P", "T"], &[(high, 1.0), (tank, -1.0)])];
                (ways, Vec::new())
            }
        }
    }

    /// O carretel segue a diferença entre CF e LS: em repouso dá tudo a CF.
    fn priority(&self) -> Vec<PassagemOleo> {
        let [supply, first, rest, load] = ["P", "CF", "EF", "LS"].map(|name| self.no(name));
        let chamber = self.inside("pilot");
        let (spring, band) = (self.kpa(SPRING), self.kpa(PRESSURE_BAND));
        let weights = [(chamber, 1.0), (load, -1.0)];
        vec![
            opened_by(
                way(supply, first, self.n(RESISTANCE)),
                closes(&weights, spring + band, band),
            ),
            opened_by(
                way(supply, rest, self.n(p::TO_EXCESS)),
                command(&weights, spring, band),
            ),
            way(first, chamber, self.n(p::PILOT_ORIFICE)),
            way(first, load, self.n(p::LOAD_ORIFICE)),
        ]
    }

    fn reducer(&self) -> Vec<PassagemOleo> {
        let (supply, out) = (self.no("P"), self.no("A"));
        let (set, band) = (self.kpa(NOMINAL_PRESSURE), self.kpa(PRESSURE_BAND));
        let resistance = self.n(RESISTANCE);
        let mut ways = vec![opened_by(
            way(supply, out, resistance),
            closes(&[(out, 1.0)], set, band),
        )];
        if self.class == b::REDUTORA_3_VIAS {
            let drains = command(&[(out, 1.0)], set, band);
            ways.push(opened_by(way(out, self.no("T"), resistance), drains));
        }
        ways
    }

    /// O óleo do comando vem da saída por um bocal, e a pressão que o comando segura é a mola da
    /// saída.
    fn piloted_reducer(&self) -> Valve {
        let [supply, out, tank] = ["P", "A", "T"].map(|name| self.no(name));
        let control = self.inside("pilot");
        let (over, band) = (self.kpa(NOMINAL_PRESSURE), self.kpa(PRESSURE_BAND));
        let weights = [(out, 1.0), (control, -1.0)];
        let resistance = self.n(RESISTANCE);
        let drains = over + band + self.kpa(p::TRANSITION);
        let pilot = command(
            &[(control, 1.0), (tank, -1.0)],
            self.kpa(p::PILOT_OPENS),
            self.kpa(p::PILOT_BAND),
        );
        let ways = vec![
            // Aqui a mola é o que falta à saída para começar a fechar.
            opened_by(
                way(supply, out, resistance),
                closes(&weights, over + band, band),
            ),
            opened_by(way(out, tank, resistance), command(&weights, drains, band)),
            way(out, control, nozzle(self.n(p::NOZZLE))),
            opened_by(way(control, tank, self.n(p::PILOT_RESISTANCE)), pilot),
        ];
        let leaks = vec![
            ("P", "A", p::VALVE_LEAKAGE),
            ("pilot", "T", p::PILOT_LEAKAGE),
        ];
        (ways, leaks)
    }

    /// Quatro redutoras pequenas, com a mola que cada alavanca lhes aperta.
    fn joystick(&self) -> Vec<PassagemOleo> {
        let (supply, tank) = (self.no("P"), self.no("T"));
        let springs = commands::springs(self.item, self.class, None);
        let outputs = b::SAIDAS_DO_COMANDO.iter().zip(springs);
        let ways = outputs.flat_map(|(name, set)| {
            let out = self.no(name);
            let feeds = closes(&[(out, 1.0)], set, SPRING_BAND_KPA);
            let drains = command(&[(out, 1.0)], set, SPRING_BAND_KPA);
            [
                opened_by(way(supply, out, UNSAID), feeds),
                opened_by(way(out, tank, UNSAID), drains),
            ]
        });
        ways.collect()
    }

    fn compensator(&self) -> Option<PassagemOleo> {
        let (set, band) = (self.kpa(NOMINAL_PRESSURE), self.kpa(PRESSURE_BAND));
        // O que passa, a pressão contra a mola, a que a ajuda, e se abre com a diferença.
        let ([from, to], against, helps, opens) = match self.class {
            b::MONTANTE | b::MONTANTE_DETALHADO => (["P", "A"], "A", "X", false),
            b::JUSANTE | b::JUSANTE_DETALHADO => (["P", "A"], "P", "X", true),
            b::CENTRO_ABERTO | b::CENTRO_ABERTO_DETALHADO => (["P", "T"], "P", "X", true),
            b::FECHAMENTO | b::FECHAMENTO_FIXO => (["P", "A"], "X", "Y", false),
            b::ABERTURA | b::ABERTURA_FIXO => (["P", "A"], "X", "Y", true),
            _ => return None,
        };
        let weights = [(self.no(against), 1.0), (self.no(helps), -1.0)];
        let by = match opens {
            true => command(&weights, set, band),
            false => closes(&weights, set, band),
        };
        let through = way(self.no(from), self.no(to), self.n(RESISTANCE));
        Some(opened_by(through, by))
    }

    /// A mola conta-se na área A: `p0 · A` é a força dela.
    fn cartridge(&self) -> Option<Vec<PassagemOleo>> {
        let [a, b, x] = ["A", "B", "X"].map(|name| self.no(name));
        let (opens, band) = (self.kpa(CRACKING_PRESSURE), self.kpa(PRESSURE_BAND));
        let resistance = self.n(RESISTANCE);
        let stroke = match p::has_limiter(self.item) {
            true => self.n(p::STROKE_LIMIT) / 100.0,
            false => 1.0,
        };
        // Uma passagem com esta parte da secção.
        let part = |section: f64| way(a, b, resistance / (section * section));
        match self.class {
            b::CARTUCHO_ABRE => {
                let side = self.n(p::AREA_B) / self.n(p::AREA_A).max(0.1);
                let weights = [(a, 1.0), (b, side), (x, -1.0 - side)];
                let by = command(&weights, opens, band * stroke);
                Some(match stroke > 0.0 {
                    true => vec![opened_by(part(stroke), by)],
                    false => Vec::new(),
                })
            }
            // O limitador deixa sempre aberta a parte que falta ao curso.
            b::CARTUCHO_FECHA => {
                let mut ways = Vec::new();
                if stroke > 0.0 {
                    let weights = [(a, 1.0), (x, -1.0)];
                    let shut = opens - (1.0 - stroke) * band;
                    let by = closes(&weights, shut, band * stroke);
                    ways.push(opened_by(part(stroke), by));
                }
                if stroke < 1.0 {
                    ways.push(part(1.0 - stroke));
                }
                Some(ways)
            }
            _ => None,
        }
    }
}
