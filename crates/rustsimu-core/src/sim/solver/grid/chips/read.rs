//! Que curva é cada semicondutor da folha, pelos ajustes e pelas avarias dele.

use super::*;
use crate::model::SimState;
use crate::sim::solver::grid::parts::passives::{self, light_ohms};
use crate::sim::solver::grid::parts::{lamps, meters};
use crate::sim::solver::grid::Ramp;
use crate::sim::solver::sensors::{AMPS, LOOP, TRANSMITTER};

/// As peças com uma lâmpada dentro.
const LIT: [i32; 2] = [1102, 1109];

/// A corrente a que se mede a rutura de um díodo (A).
const BREAKING: f64 = 1e-3;
/// O fototransístor: o ganho e a corrente de saturação (A). A resistência é a do LED (Ω).
const PHOTO: (f64, f64, f64) = (20.0, 1e-14, 5.0);
/// Quanto a tensão da porta passa o limiar, pelo menos, para a folha de características ter sentido.
const LEAST_OVER: f64 = 0.5;
/// Uma junção de tirístor (A), e a da porta ou de um emissor.
const MAIN: f64 = 1e-9;
const GATE: f64 = 1e-12;
/// A que parte da tensão de disparo pode ir, no máximo, a queda de quem já disparou.
const MOST_DROP: f64 = 0.95;
/// Uma lâmpada fundida (Ω).
const BLOWN_OHMS: f64 = 1e12;
/// A iluminância a que se escreve a corrente de um fotodíodo (lx): a da lâmpada dele à potência
/// nominal.
const FULL_LUX: f64 = 100.0;
/// Uma saída presa no máximo: um desvio maior do que qualquer entrada (V).
const STUCK_OFFSET: f64 = 1e4;

impl Diode {
    /// O do canal `channel`, pelos ajustes.
    fn of(item: &SchematicItem, channel: usize) -> Option<Self> {
        let amps = number(item, keys::REF_AMPS[channel])? / 1e3;
        let volts = number(item, keys::REF_VOLTS[channel])?;
        let saturation = number(item, keys::SATURATION[channel])?;
        let ohms = number(item, keys::SERIES).unwrap_or(0.0);
        // Uma resistência que já gasta mais do que a tensão de referência: conta uma junção ideal.
        let junction = Junction::through(saturation, volts, amps, ohms).unwrap_or(Junction {
            saturation,
            slope: THERMAL,
            breakdown: None,
        });
        Some(Self {
            junction,
            ohms,
            amps,
        })
    }

    fn breaking_at(self, volts: f64, amps: f64) -> Self {
        Self {
            junction: self.junction.breaking_at(volts, amps),
            ..self
        }
    }
}

impl Kind {
    /// `None` se a peça não é um semicondutor, ou se está interrompida ou em curto-circuito.
    pub fn of(item: &SchematicItem, sim: &SimState) -> Option<Self> {
        if let Some(kind) = lamps::kind(item).or_else(|| meters::probe(item, sim)) {
            return Some(kind);
        }
        if let Some(control) = Control::of(item, sim) {
            return Some(Self::Control(control));
        }
        if item.tipo == TRANSMITTER {
            let sensor = sim.sensors.get(&item.id).filter(|s| s.powered)?;
            let amps = sensor.amps.filter(|amps| *amps != 0.0)?;
            // Uma corrente negativa entra pela saída e volta ao zero da alimentação.
            let ends = if amps > 0.0 { (0, LOOP) } else { (LOOP, 1) };
            let from = (sim.energy.start.get(&(item.id, AMPS))).map_or(amps, |a| *a);
            // Do outro sinal, vem do zero.
            let ramp = Ramp {
                from: (from * amps.signum()).max(0.0),
                to: amps.abs(),
            };
            return Some(Self::Loop(ramp, ends));
        }
        if item.tipo == 3013 {
            let diode = Diode::of(item, 0)?;
            let diode = diode.breaking_at(number(item, "break_volts")?, BREAKING);
            return Some(Self::Bridge(diode, bridge_fault(item)));
        }
        let state = &sim.get(item.id);
        if !is_chip(item.tipo) || has_fault(item, keys::OPEN) && !LIT.contains(&item.tipo) {
            return None;
        }
        // Com a saída avariada, um optoacoplador ainda tem o LED, e a lâmpada de outra peça
        // acende.
        if LIT.contains(&item.tipo) {
            return lit(item);
        }
        if has_fault(item, keys::SHORTED) && item.tipo != 1086 {
            return None;
        }
        let read = |key| number(item, key);
        Some(match item.tipo {
            3016 => {
                let diode = Diode::of(item, 0)?.breaking_at(read("break_volts")?, BREAKING);
                match choice(item, keys::DIODE_KIND)? {
                    keys::TVS_BOTH => Self::BothWays(diode),
                    _ => Self::Diode(diode),
                }
            }
            1083 => {
                if !is_on(item, "enabled") {
                    return None;
                }
                let wrong = has_fault(item, "wrong_current");
                let amps = read(if wrong { "fault_amps" } else { "amps" })?;
                Self::Current(amps / 1e3, read("limit")?)
            }
            1085 => {
                let (threshold, volts) = (read("threshold")?, read("on_volts")?);
                Self::Igbt(Igbt {
                    threshold,
                    volts,
                    amps: read("on_amps")?,
                    gate: read("gate_volts")?.max(threshold + volts + LEAST_OVER),
                    diode: is_on(item, "diode").then_some(BODY),
                })
            }
            1086 => {
                let (gain, saturation, led_ohms) = PHOTO;
                let (volts, amps) = (read(keys::REF_VOLTS[0])?, read(keys::REF_AMPS[0])? / 1e3);
                let led_ohms = led_ohms.min(volts / amps / 4.0);
                let led = Junction::through(1e-12, volts, amps, led_ohms)?;
                if has_fault(item, keys::SHORTED) {
                    return Some(Self::Led(Diode {
                        junction: led,
                        ohms: led_ohms,
                        amps,
                    }));
                }
                Self::Optocoupler(Optocoupler {
                    led,
                    led_ohms,
                    transfer: read("transfer")? / 100.0,
                    gain,
                    saturation,
                })
            }
            1087 => Self::Led(Diode::of(item, 0)?),
            1088 => Self::TwoLeds([Diode::of(item, 0)?, Diode::of(item, 1)?]),
            1089 => Self::CommonCathode([Diode::of(item, 0)?, Diode::of(item, 1)?]),
            1090 => {
                let zener = (read("zener_volts")?, read("zener_amps")? / 1e3);
                Self::Diode(Diode::of(item, 0)?.breaking_at(zener.0, zener.1))
            }
            1105..=1107 => return passives::kind(item, state),
            1097..=1104 => return newer(item),
            1091 | 1092 => Self::Bipolar(Curve::Bipolar {
                saturation: read(keys::SATURATION[0])?,
                gain: read("gain")?,
                reverse_gain: read("reverse_gain")?,
                early: Some(read("early")?),
                pnp: item.tipo == 1092,
            }),
            1093 | 1094 => {
                let p_channel = item.tipo == 1094;
                let sign = if p_channel { -1.0 } else { 1.0 };
                let channel = Curve::Fet {
                    threshold: sign * read("threshold")?,
                    // Na ficha, a corrente é beta·(Vgs − Vth)², sem a metade.
                    beta: 2.0 * read("beta")?,
                    lambda: read("lambda")?,
                    p_channel,
                };
                Self::Jfet(channel, p_channel)
            }
            _ => {
                let threshold = read("threshold")?;
                Self::Mosfet(Mosfet {
                    threshold,
                    ohms: read("on_ohms")?,
                    gate: read("gate_volts")?.max(threshold + LEAST_OVER),
                    p_channel: item.tipo == 1096,
                    body: BODY,
                })
            }
        })
    }
}

/// Os tirístores, os fotodíodos e os operacionais.
fn newer(item: &SchematicItem) -> Option<Kind> {
    let read = |key| number(item, key);
    Some(match item.tipo {
        1097 => {
            let (bar, part) = (read("bases")? * 1e3, read("standoff")?);
            let lower = bar * part;
            Kind::Unijunction(
                bar - lower,
                Unijunction {
                    emitter: Junction {
                        saturation: GATE,
                        slope: THERMAL,
                        breakdown: None,
                    },
                    ohms: [lower, read("on_ohms")?.min(lower)],
                    peak: read("peak_amps")? / 1e6,
                    valley: read("valley_amps")? / 1e3,
                },
            )
        }
        1098..=1100 => {
            let breakover = read("breakover")?;
            let volts = read("on_volts")?.min(MOST_DROP * breakover);
            let gate = match item.tipo {
                1099 => None,
                _ => {
                    let amps = read("gate_amps")? / 1e3;
                    let junction = Junction::through(GATE, read("gate_volts")?, amps, 0.0)?;
                    Some((junction, amps))
                }
            };
            let holding = read("holding")? / 1e3;
            // Um DIAC dispara já engatado.
            let latching = read("latching").map_or(holding, |amps| holding.max(amps / 1e3));
            Kind::Latch(Latch {
                on: Junction::through(MAIN, volts, read("on_amps")?, 0.0)?,
                gate,
                latching,
                holding,
                breakover,
                both: item.tipo != 1098,
            })
        }
        1101 => {
            let light = read("short_amps")? / 1e6 * read(keys::LUX)? / FULL_LUX;
            Kind::Photodiode(dark(item)?, light)
        }
        _ => Kind::Amplifier(amplifier(item)?),
    })
}

/// A junção de um fotodíodo às escuras.
fn dark(item: &SchematicItem) -> Option<Junction> {
    Some(Junction {
        saturation: number(item, "dark")? / 1e6,
        slope: THERMAL,
        breakdown: None,
    })
}

/// Uma lâmpada e a peça que ela ilumina: um fotodíodo ou um LDR.
fn lit(item: &SchematicItem) -> Option<Kind> {
    let read = |key| number(item, key);
    let broken = has_fault(item, keys::OPEN) || has_fault(item, keys::SHORTED);
    let watts = read("rated_watts")?;
    let share = 1.0 - read("cover")?;
    let is_ldr = item.tipo == 1109;
    let lit = match () {
        () if broken => Lit::Amps(0.0),
        () if is_ldr => Lit::Ohms(light_ohms(item)?, share),
        () => Lit::Amps(read("short_amps")? / 1e6 * share),
    };
    let lamp = Filament {
        ohms: match has_fault(item, keys::BLOWN) {
            true => BLOWN_OHMS,
            false => read("rated_volts")?.powi(2) / watts,
        },
        cold: read("cold")?,
        watts,
        lit,
    };
    let junction = if broken || is_ldr {
        None
    } else {
        Some(dark(item)?)
    };
    Some(Kind::Lit(lamp, junction))
}

fn amplifier(item: &SchematicItem) -> Option<Amplifier> {
    let read = |key| number(item, key);
    let stuck = has_fault(item, keys::STUCK);
    let limited = stuck || choice(item, keys::AMPLIFIER_MODEL)? != keys::LINEAR;
    let limits = [read("upper")? / 100.0, read("lower")? / 100.0];
    Some(Amplifier {
        gain: read("gain")?,
        input_ohms: read("input_ohms")? * 1e6,
        output_ohms: read("output_ohms")?,
        offset: if stuck { STUCK_OFFSET } else { read("offset")? },
        rails: match item.tipo {
            1104 => Rails::Pins,
            _ => {
                let most = read("most")?;
                Rails::Inside(most, read("least")?.min(most))
            }
        },
        limits: limited.then_some(limits),
        slew: read("slew")? * 1e6,
    })
}
