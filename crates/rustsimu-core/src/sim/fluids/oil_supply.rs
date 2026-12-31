//! O que dá, guarda e trata o óleo da folha: bombas, unidades, centrais, direções, acumuladores,
//! filtros, permutadores, multiplicador e distribuidores.
//!
//! Uma destas peças é várias no cálculo, todas com o número dela: a bomba, as fugas, a limitadora.
//! A primeira é a principal.

mod commands;
mod show;

use crate::base::tables::HashMap;

use fluidos::motor::{Comando, Dispositivo, MotorFluidos};
use fluidos::oleo::{DadosBombaDeAr, PassagemOleo, PecaOleo, PistaoOleo, Regulacao};
use fluidos::rede::Regra;

use super::motor::internal_node;
use super::{oil_actuators as o, oil_meters as e, oil_regulators as r, proportional};
use crate::model::SchematicItem;

use crate::symbols::params::actuators::{
    DISPLACEMENT, EXTERNAL_TORQUE, FRICTION, INERTIA, LEAKAGE,
};
use crate::symbols::params::air::{STROKE, VOLUME};
use crate::symbols::params::flow::{CRACKING_PRESSURE, PRESSURE_BAND};
use crate::symbols::params::supply::{CLOGGED, PRECHARGE};
use crate::symbols::params::{self, oil_supply as p, oil_values};
use crate::symbols::pneu::alimentacao_oleo as a;
use crate::symbols::pneu::hidraulica as h;
use crate::symbols::pneu::proporcionais as v;
pub(super) use commands::{apply_commands, move_levers};
pub(super) use show::{reading, show};

/// Quanto uma bomba com limitadora própria pode passar da pressão dela.
const BEYOND: f64 = 1.5;
/// O que se perde nas ligações largas de dentro de uma peça (bar·min²/l²).
const INSIDE: f64 = 0.001;
/// A pressão que a mola de uma retenção pede (kPa).
const CHECK_KPA: f64 = 20.0;
/// O orifício por onde entra o sinal de carga, e o que o esvazia sem ele (l/(min·bar)).
const LOAD_ORIFICE: f64 = 100.0;
pub(super) const LOAD_BLEED: f64 = 0.0005;
/// Numa central sem esses ajustes: a faixa da bomba (kPa) e o tempo que ela demora (s).
const PACK_BAND_KPA: f64 = 100.0;
const PACK_LAG_S: f64 = 0.02;
/// Quanto as pequenas limitadoras de dentro passam do ajuste até abrir tudo (kPa).
const RELIEF_BAND_KPA: f64 = 100.0;
/// O que trava o doseador de uma direção (N·m·s/rad), e a inércia dele com o volante (kg·m²).
const STEERING_FRICTION: f64 = 0.2;
const STEERING_INERTIA: f64 = 0.01;
/// Um multiplicador: a cilindrada do lado da saída (cm³), o atrito e a inércia.
const STAGE_CM3: f64 = 1.0;
const STAGE_FRICTION: f64 = 1e-4;
const STAGE_INERTIA: f64 = 1e-6;

/// Uma peça destas na folha, com os nós das vias dela.
pub(super) struct OilPart<'a> {
    pub item: &'a SchematicItem,
    pub class: &'a str,
    pub ports: &'a HashMap<String, u32>,
    pub previous: &'a MotorFluidos,
}

/// O que uma bomba da folha dá, com esta parte da cilindrada (de 0 a 1), em l/min.
fn delivery(item: &SchematicItem, part: f64) -> f64 {
    if let Some(lpm) =
        params::number(item, p::PUMP_FLOW).or_else(|| oil_values::flow_in_value(item))
    {
        return lpm;
    }
    let n = |key| params::number(item, key).unwrap_or(0.0);
    // A de uma bomba-motor está em litros.
    let litres = match params::choice(item, p::MODE) {
        Some(_) => n(DISPLACEMENT),
        None => n(DISPLACEMENT) / 1000.0,
    };
    (n(p::ROTATION) * litres * part).abs()
}

/// A parte da cilindrada escrita na peça, de 0 a 1.
fn written_part(item: &SchematicItem) -> f64 {
    params::number(item, p::FLOW_RATIO).unwrap_or(100.0) / 100.0
}

pub(super) fn command(weights: &[(u32, f64)], threshold_kpa: f64, band_kpa: f64) -> Comando<u32> {
    Comando {
        pesos: weights.to_vec(),
        limiar_kpa: threshold_kpa,
        faixa_kpa: band_kpa.max(1.0),
    }
}

pub(super) fn way(from: u32, to: u32, resistance: f64) -> PassagemOleo {
    PassagemOleo {
        de: from,
        para: to,
        resistencia: resistance,
        regra: Regra::Livre,
        comando: None,
    }
}

pub(super) fn check(from: u32, to: u32) -> PassagemOleo {
    PassagemOleo {
        regra: Regra::Retencao {
            abre_kpa: CHECK_KPA,
        },
        ..way(from, to, INSIDE)
    }
}

pub(super) fn opened_by(way: PassagemOleo, by: Comando<u32>) -> PassagemOleo {
    PassagemOleo {
        comando: Some(by),
        ..way
    }
}

/// Uma limitadora de `from` para `to`.
pub(super) fn relief(
    from: u32,
    to: u32,
    opens_kpa: f64,
    band_kpa: f64,
    resistance: f64,
) -> PassagemOleo {
    opened_by(
        way(from, to, resistance),
        command(&[(from, 1.0)], opens_kpa, band_kpa),
    )
}

impl OilPart<'_> {
    pub(super) fn id(&self) -> u32 {
        self.item.id as u32
    }

    /// O nó de uma via ou, sem tubo, um só dela.
    pub(super) fn no(&self, name: &str) -> u32 {
        let node = self.ports.get(name).copied();
        node.unwrap_or_else(|| self.inside(name))
    }

    /// Um nó dentro da peça.
    pub(super) fn inside(&self, name: &str) -> u32 {
        internal_node(self.id(), name)
    }

    pub(super) fn n(&self, key: &str) -> f64 {
        params::number(self.item, key).unwrap_or(0.0)
    }

    /// Um ajuste em MPa, em kPa.
    pub(super) fn kpa(&self, key: &str) -> f64 {
        self.n(key) * 1000.0
    }

    /// As peças do cálculo; `false` se não for uma destas.
    pub(super) fn add(&self, m: &mut MotorFluidos) -> bool {
        let parts = match self.class {
            h::BOMBA | a::BOMBA_VARIAVEL => vec![
                self.pump(["S", "P"], self.kpa(p::MAX_PRESSURE), None),
                self.leak("P", "S", LEAKAGE),
            ],
            a::UNIDADE => self.unit(),
            a::UNIDADE_SIMPLES => vec![
                self.pump(["tank", "P"], self.kpa(p::MAX_PRESSURE), None),
                self.leak("P", "tank", LEAKAGE),
                self.tank("tank"),
            ],
            a::BOMBA_MOTOR => self.pump_motor(),
            a::BOMBA_DE_PALHETAS => self.vane_pump(),
            a::BOMBA_A_AR => vec![self.air_pump(m)],
            c if a::e_central(c) => self.power_pack(),
            c if a::e_direcao(c) => self.steering(),
            a::MANGUEIRA | a::FILTRO => {
                let clogged = params::has_fault(self.item, CLOGGED);
                let key = if clogged {
                    p::CLOGGED_RESISTANCE
                } else {
                    p::RESISTANCE
                };
                vec![self.ways(vec![way(self.no("1"), self.no("2"), self.n(key))])]
            }
            h::ACUMULADOR | a::ACUMULADOR_GERAL => {
                vec![self.accumulator("1", self.n(p::POLYTROPIC))]
            }
            a::ACUMULADOR_COM_BLOCO => self.accumulator_block(),
            a::RESFRIADOR | a::AQUECEDOR => vec![PecaOleo::Permutador {
                id: self.id(),
                entrada: self.no("1"),
                saida: self.no("2"),
                resistencia: self.n(p::RESISTANCE),
                temperatura: self.n(p::OUTLET_TEMPERATURE),
                aquece: self.class == a::AQUECEDOR,
            }],
            a::MULTIPLICADOR => self.intensifier(),
            a::EM_T => self.distributor(&["1", "2", "3"]),
            a::DISTRIBUIDOR | a::DISTRIBUIDOR_COM_MANOMETRO => {
                self.distributor(&["1", "2", "3", "4", "5"])
            }
            c if o::is_one(c) => o::parts(self),
            c if r::is_one(c) => r::parts(self),
            c if v::e_de_oleo(c) => proportional::parts(self),
            c if e::only_reads(c) => Vec::new(),
            c if e::is_one(c) => e::parts(self, m),
            _ => match self.flow_parts() {
                Some(parts) => parts,
                None => return false,
            },
        };
        m.oleo.extend(parts);
        true
    }

    fn pump(&self, ways: [&str; 2], max_kpa: f64, control: Option<Regulacao>) -> PecaOleo {
        PecaOleo::Bomba {
            id: self.id(),
            succao: self.no(ways[0]),
            pressao: self.no(ways[1]),
            lpm: delivery(self.item, written_part(self.item)),
            maxima_kpa: max_kpa.max(1.0),
            ligada: true,
            sobrepressao: false,
            regulacao: control,
        }
    }

    /// Uma bomba que se regula sozinha, com a cilindrada onde estava.
    fn control(&self, commands: Vec<Comando<u32>>, lag_s: f64) -> Regulacao {
        let before = self
            .previous
            .pecas_oleo(self.id())
            .find_map(|part| match part {
                PecaOleo::Bomba {
                    regulacao: Some(r), ..
                } => Some(r.parte),
                _ => None,
            });
        Regulacao {
            comandos: commands,
            atraso_s: lag_s,
            // Sem pressão, a mola tem-na toda aberta.
            parte: before.unwrap_or(1.0),
        }
    }

    pub(super) fn leak(&self, from: &str, to: &str, key: &str) -> PecaOleo {
        PecaOleo::Fuga {
            id: self.id(),
            de: self.no(from),
            para: self.no(to),
            lpm_bar: self.n(key),
        }
    }

    fn tank(&self, name: &str) -> PecaOleo {
        PecaOleo::Reservatorio {
            id: self.id(),
            no: self.no(name),
        }
    }

    pub(super) fn ways(&self, ways: Vec<PassagemOleo>) -> PecaOleo {
        PecaOleo::Passagens {
            id: self.id(),
            passagens: ways,
        }
    }

    fn unit(&self) -> Vec<PecaOleo> {
        let (opens, band) = (self.kpa(CRACKING_PRESSURE), self.kpa(PRESSURE_BAND));
        let limiter = relief(
            self.no("P"),
            self.no("T"),
            opens,
            band,
            self.n(p::RESISTANCE),
        );
        // Quem segura a pressão é a limitadora; a bomba leva-a até onde for preciso.
        let max = 100_000.0;
        vec![
            self.pump(["T", "P"], max, None),
            self.leak("P", "T", LEAKAGE),
            self.ways(vec![limiter]),
            self.tank("T"),
        ]
    }

    /// Com velocidade positiva, o óleo vai de B para A.
    fn pump_motor(&self) -> Vec<PecaOleo> {
        let leaks = [self.leak("A", "L", LEAKAGE), self.leak("B", "L", LEAKAGE)];
        let main = if params::choice(self.item, p::MODE) == Some(p::AS_MOTOR) {
            PecaOleo::Rotativa {
                id: self.id(),
                lados: [self.no("B"), self.no("A")],
                cilindrada_cm3: self.n(DISPLACEMENT) * 1000.0 * written_part(self.item),
                atrito: self.n(FRICTION),
                inercia: self.n(INERTIA),
                externo: self.n(EXTERNAL_TORQUE),
                freio: 0.0,
                acoplada: None,
                velocidade: self.speed_before(),
            }
        } else {
            let ways = match self.n(p::ROTATION) >= 0.0 {
                true => ["B", "A"],
                false => ["A", "B"],
            };
            // Esta pressão está em bar.
            self.pump(ways, self.n(p::MAX_PRESSURE) * 100.0, None)
        };
        std::iter::once(main).chain(leaks).collect()
    }

    pub(super) fn speed_before(&self) -> f64 {
        speed(self.previous, self.id())
    }

    fn vane_pump(&self) -> Vec<PecaOleo> {
        let (set, band) = (self.kpa(p::SET_PRESSURE), self.kpa(PRESSURE_BAND));
        let holds = command(&[(self.no("P"), -1.0)], -set, band);
        let control = self.control(vec![holds], self.n(p::TIME));
        vec![
            self.pump(["S", "P"], set * BEYOND, Some(control)),
            self.leak("P", "L", LEAKAGE),
        ]
    }

    /// O lado do ar é um depósito que o pistão enche e esvazia, com o respiro da mola aberto.
    fn air_pump(&self, m: &mut MotorFluidos) -> PecaOleo {
        let id = self.id();
        let part = self.n(p::STROKE_PART) / 100.0;
        let data = DadosBombaDeAr {
            cilindrada_cm3: self.n(DISPLACEMENT) * part,
            curso_cm: self.n(STROKE) / 10.0 * part,
            relacao: self.n(p::RATIO),
            rutura_kpa: self.n(p::BURST_PRESSURE) * 100.0,
        };
        let (piston, chamber_kpa, burst) = match self.previous.peca_oleo(id) {
            Some(PecaOleo::BombaDeAr {
                pistao,
                camara_kpa,
                rompida,
                ..
            }) => (*pistao, *camara_kpa, *rompida),
            _ => (PistaoOleo::default(), fluidos::rede::ATMOSFERA_KPA, false),
        };
        let (chamber, vent) = (self.inside("air"), self.no("3"));
        m.litros
            .insert(chamber, data.camara_do_ar_l(piston.posicao));
        m.dispositivos.push(Dispositivo::Deposito {
            id,
            vias: vec![self.no("1")],
            interior: chamber,
        });
        m.dispositivos.push(Dispositivo::Escape { id, no: vent });
        PecaOleo::BombaDeAr {
            id,
            succao: self.no("S"),
            pressao: self.no("P"),
            dados: data,
            ar: [chamber, vent],
            ar_kpa: 0.0,
            pistao: piston,
            camara_kpa: chamber_kpa,
            rompida: burst,
        }
    }

    /// Em P1 a bomba que segue o sinal de carga, em P2 a de cilindrada fixa com a limitadora dela.
    fn power_pack(&self) -> Vec<PecaOleo> {
        let [tank, p1, p2, load] = [
            self.inside("tank"),
            self.no("P1"),
            self.no("P2"),
            self.inside("load"),
        ];
        let spring = self.kpa(p::SPRING);
        let cutoff = self.class == a::CENTRAL_COM_CORTE;
        let (band, lag, max) = match cutoff {
            true => (
                self.kpa(PRESSURE_BAND),
                self.n(p::TIME),
                self.kpa(p::MAX_PRESSURE),
            ),
            false => (PACK_BAND_KPA, PACK_LAG_S, self.kpa(p::LOAD_LIMIT) + spring),
        };
        let mut commands = vec![command(&[(load, 1.0), (p1, -1.0)], -spring, band)];
        if cutoff {
            commands.push(command(&[(p1, -1.0)], -max, band));
        }
        let mut ways = vec![
            relief(
                p2,
                tank,
                self.kpa(CRACKING_PRESSURE),
                RELIEF_BAND_KPA,
                INSIDE,
            ),
            way(self.no("LS"), load, LOAD_ORIFICE),
        ];
        if !cutoff {
            let limit = self.kpa(p::LOAD_LIMIT);
            ways.push(relief(load, tank, limit, RELIEF_BAND_KPA, INSIDE));
        }
        let returns = ["T1", "T2", "L1", "L2", "LA1", "LA2"];
        ways.extend(returns.map(|name| way(self.no(name), tank, INSIDE)));
        let fixed = PecaOleo::Bomba {
            id: self.id(),
            succao: tank,
            pressao: p2,
            lpm: self.n(p::ROTATION) * self.n(p::SECOND_DISPLACEMENT) / 1000.0,
            maxima_kpa: (self.kpa(CRACKING_PRESSURE) * BEYOND).max(1000.0),
            ligada: true,
            sobrepressao: false,
            regulacao: None,
        };
        let control = self.control(commands, lag);
        vec![
            self.pump(["tank", "P1"], max * BEYOND, Some(control)),
            self.leak("P1", "tank", LEAKAGE),
            fixed,
            self.leak("P2", "tank", p::SECOND_LEAKAGE),
            PecaOleo::Fuga {
                id: self.id(),
                de: load,
                para: tank,
                lpm_bar: LOAD_BLEED,
            },
            self.ways(ways),
            PecaOleo::Reservatorio {
                id: self.id(),
                no: tank,
            },
        ]
    }

    /// O doseador entre a entrada e a saída da válvula rotativa. As passagens são as dos dois
    /// lados: as que não valem saem em [`apply_commands`], com o binário no volante.
    fn steering(&self) -> Vec<PecaOleo> {
        let [enters, leaves] = ["in", "out"].map(|name| self.inside(name));
        let [left, right, supply, load, tank] =
            ["L", "R", "P", "LS", "T"].map(|name| self.no(name));
        let ways = [
            [supply, enters],
            [leaves, right],
            [left, tank],
            [leaves, left],
            [right, tank],
            [enters, load],
            [load, tank],
        ];
        let resistance = self.n(p::RESISTANCE);
        let mut ways: Vec<PassagemOleo> = ways.map(|[a, b]| way(a, b, resistance)).into();
        // Sem óleo em P, é a força do volante que o vai buscar ao retorno.
        ways.push(check(tank, enters));
        vec![
            PecaOleo::Rotativa {
                id: self.id(),
                lados: [enters, leaves],
                cilindrada_cm3: self.n(DISPLACEMENT),
                atrito: STEERING_FRICTION,
                inercia: STEERING_INERTIA,
                externo: 0.0,
                freio: 0.0,
                acoplada: None,
                velocidade: self.speed_before(),
            },
            self.ways(ways),
        ]
    }

    fn accumulator(&self, port: &str, exponent: f64) -> PecaOleo {
        PecaOleo::Acumulador {
            id: self.id(),
            no: self.no(port),
            volume_cm3: (self.n(VOLUME) * 1000.0).round() as u32,
            precarga_kpa: self.kpa(PRECHARGE).round() as u32,
            expoente: exponent,
            oleo_mm3: match self.previous.peca_oleo(self.id()) {
                Some(PecaOleo::Acumulador { oleo_mm3, .. }) => *oleo_mm3,
                _ => 0.0,
            },
        }
    }

    /// As passagens são as da alavanca aberta e a descarregar: fica uma, ou nenhuma, em
    /// [`apply_commands`]. A limitadora está sempre ligada.
    fn accumulator_block(&self) -> Vec<PecaOleo> {
        /// O de um gás que não tem tempo de trocar calor.
        const ADIABATIC: f64 = 1.4;
        let [circuit, tank, inside] = [self.no("P"), self.no("T"), self.inside("gas")];
        let opens = self.kpa(CRACKING_PRESSURE);
        vec![
            self.accumulator("gas", ADIABATIC),
            self.ways(vec![
                way(circuit, inside, 0.01),
                way(inside, tank, 0.01),
                relief(inside, tank, opens, RELIEF_BAND_KPA, INSIDE),
            ]),
        ]
    }

    /// Dois andares no mesmo veio: o da entrada para o retorno faz rodar o da entrada para a saída.
    fn intensifier(&self) -> Vec<PecaOleo> {
        let [enters, high, back] = ["IN", "H", "R"].map(|name| self.no(name));
        let [fed, out] = ["fed", "out"].map(|name| self.inside(name));
        let start = self.kpa(p::START_PRESSURE);
        vec![
            PecaOleo::Rotativa {
                id: self.id(),
                lados: [fed, back],
                cilindrada_cm3: (self.n(p::RATIO) - 1.0) * STAGE_CM3,
                atrito: STAGE_FRICTION,
                inercia: STAGE_INERTIA,
                externo: 0.0,
                freio: 0.0,
                acoplada: Some(([fed, out], STAGE_CM3)),
                velocidade: self.speed_before(),
            },
            self.ways(vec![
                opened_by(
                    way(enters, fed, INSIDE),
                    command(&[(enters, 1.0), (back, -1.0)], start, RELIEF_BAND_KPA),
                ),
                check(enters, high),
                check(out, high),
                // Com pressão no retorno, a saída volta para trás.
                opened_by(
                    way(high, enters, INSIDE),
                    command(&[(back, 1.0), (enters, -1.0)], 200.0, RELIEF_BAND_KPA),
                ),
            ]),
            self.leak("H", "R", LEAKAGE),
        ]
    }

    /// Cada via perde metade: o óleo passa sempre por duas.
    fn distributor(&self, ways: &[&str]) -> Vec<PecaOleo> {
        let hub = self.inside("hub");
        let half = self.n(p::RESISTANCE) / 2.0;
        let ways = ways.iter().map(|name| way(self.no(name), hub, half));
        vec![self.ways(ways.collect())]
    }
}

pub(super) fn speed(m: &MotorFluidos, id: u32) -> f64 {
    m.pecas_oleo(id)
        .find_map(|part| match part {
            PecaOleo::Rotativa { velocidade, .. } => Some(*velocidade),
            _ => None,
        })
        .unwrap_or(0.0)
}
