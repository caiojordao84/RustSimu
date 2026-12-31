//! Onde está cada cilindro, e os contactos que ele, o ar e os motores fecham.

use crate::base::tables::{HashMap, HashSet};

use fluidos::contrato::CURSO_LIMIAR_PM;
use fluidos::motor::{Haste, PASSAGEM_PM};

use super::actuators::pulse_closed;
use super::blocks::{closed_detectors, detectors};
use super::links::{
    deduced_switch, has_tag, normalized_tag, parse_tag, switch_side, tag_upper, Switch,
};
use super::native;
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::sim::solver::ExternalSimContext;
use crate::symbols::pneu::atuadores_oleo::curso_do_estado;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::valvula::{LadoId, Mecanico};
use crate::symbols::pneu::valvulas_fixas::corpos;
use crate::symbols::pneu::{bloqueio, cilindro, hidraulica, regua};

/// Cilindro visto pela parte elétrica: posição e fins de curso que aciona.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CylinderState {
    pub tag: String,
    pub retracted_switch: String,
    pub extended_switch: String,
    /// `0` recuado, `1000` avançado.
    pub pos_permille: u64,
    /// Onde estava antes do último passo.
    pub before: u64,
    /// Para onde vai: `1` avança, `-1` recua, `0` está parado.
    pub direction: i32,
    /// As marcas das réguas dele. Com alguma, os fins de curso não se deduzem das TAGs.
    pub marks: Vec<Mark>,
}

/// Uma marca da régua: o sensor que atua, e o troço do curso, em milésimos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    pub tag: String,
    pub zone: [u16; 2],
}

/// Em que parte do curso está o que um cilindro aciona.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Spot {
    /// `0` recuado, `1` avançado.
    End(usize),
    Along([u16; 2]),
}

impl Spot {
    /// O que empurra uma válvula com o rolete neste sítio. Um escamoteável só tem sentido próprio
    /// nas pontas: a meio do curso atua no troço dele, para os dois lados.
    pub(super) fn rod(self, cylinder: u32, passes_over: bool, force: f64) -> Haste {
        match (self, self.near_end().filter(|_| passes_over)) {
            (Self::End(side), _) | (_, Some(side)) => {
                Haste::na_ponta(cylinder, side == 1, passes_over, force)
            }
            (Self::Along(zone), None) => Haste {
                cilindro: cylinder,
                zona_pm: zone,
                so_para: None,
                forca_n: force,
            },
        }
    }

    fn near_end(self) -> Option<usize> {
        match self {
            Self::End(side) => Some(side),
            Self::Along([from, _]) if from <= CURSO_LIMIAR_PM => Some(0),
            Self::Along([_, to]) if to >= 1000 - CURSO_LIMIAR_PM => Some(1),
            Self::Along(_) => None,
        }
    }
}

impl CylinderState {
    /// O que falta para a ponta `side` do curso.
    fn left_to(&self, side: usize) -> u64 {
        let pos = self.pos_permille.min(1000);
        if side == 0 {
            pos
        } else {
            1000 - pos
        }
    }

    /// Aciona agora o que está em `spot`. Uma marca por onde passou de um passo para o outro conta
    /// uma vez, para um contacto não se perder com o cilindro depressa.
    pub(super) fn at(&self, spot: Spot) -> bool {
        match spot {
            Spot::End(side) => self.left_to(side) <= u64::from(CURSO_LIMIAR_PM),
            Spot::Along(zone) => {
                let [from, to] = zone.map(u64::from);
                let (before, now) = (self.before, self.pos_permille.min(1000));
                (from..=to).contains(&now)
                    || (before < from && now > to)
                    || (before > to && now < from)
            }
        }
    }

    /// Parado aqui, segura a peça que está em `spot`. Um rolete escamoteável só atua de passagem.
    pub(super) fn holds(&self, spot: Spot, item: &SchematicItem) -> bool {
        let one_way = |by| by == Mecanico::RoleteEscamoteavel;
        let class = fluidsim_class_of(item);
        let passes_over = class.is_some_and(|class| {
            let sides = [LadoId::Esquerdo, LadoId::Direito];
            (corpos(&class).iter()).any(|b| {
                sides
                    .iter()
                    .any(|&s| b.cfg.lado(s).mecanico.is_some_and(one_way))
            })
        });
        self.at(spot) && !(passes_over && spot.near_end().is_some())
    }

    /// Vai a passar por um rolete escamoteável em `spot`.
    pub(super) fn passing(&self, spot: Spot) -> bool {
        let Some(side) = spot.near_end() else {
            return self.at(spot);
        };
        let towards = if side == 0 { -1 } else { 1 };
        self.left_to(side) <= u64::from(PASSAGEM_PM) && self.direction == towards
    }
}

/// O fim de curso de ar que a biblioteca sempre teve.
const AIR_LIMIT_SWITCH: &str = "PSG1";

pub fn is_cylinder_class(classe: &str) -> bool {
    cilindro::tem_curso(classe)
}

/// Pressostato, vacuostato ou conversor de ar com o contacto elétrico no próprio desenho.
pub fn has_drawn_pressure_contact(item: &SchematicItem) -> bool {
    fluidsim_class_of(item).is_some_and(|c| bloqueio::e_pressostato(&c))
}

pub(super) fn is_pressure_switch_class(classe: &str) -> bool {
    bloqueio::e_pressostato(classe) || classe == hidraulica::PRESSOSTATO
}

/// Posição da haste, em milésimos do curso, se a peça for um cilindro do motor de fluidos
/// (que a guarda em `timer_elapsed_ms`).
pub fn cylinder_position(item: &SchematicItem, state: &ItemSimState) -> Option<u64> {
    fluidsim_class_of(item)
        .is_some_and(|c| is_cylinder_class(&c))
        .then_some(curso_do_estado(state.timer_elapsed_ms))
}

/// As marcas de todas as réguas de um cilindro.
fn marks_of(items: &[SchematicItem], cylinder: &SchematicItem) -> Vec<Mark> {
    regua::reguas_de(items, cylinder)
        .flat_map(|ruler| {
            let stroke = regua::curso_mm(ruler);
            regua::marcas(ruler).into_iter().map(move |m| Mark {
                tag: normalized_tag(&m.nome),
                zone: m.zona_pm(stroke),
            })
        })
        .collect()
}

/// Mostra em cada régua da folha onde está o cilindro dela e as marcas ligadas.
pub(super) fn show_rulers(items: &[SchematicItem], sim: &mut SimState) {
    for ruler in items.iter().filter(|i| regua::e_regua(i)) {
        let cylinder = regua::cilindro_de(items, ruler);
        let state = cylinder.and_then(|c| {
            let only = std::slice::from_ref(c);
            cylinder_states(only, sim).into_iter().next()
        });
        let shown = state.map_or(0, |c| {
            let stroke = regua::curso_mm(ruler);
            let on = (regua::marcas(ruler).iter().enumerate())
                .filter(|(_, m)| c.at(Spot::Along(m.zona_pm(stroke))))
                .fold(0, |on, (k, _)| on | 1 << k);
            regua::junta(on, c.pos_permille)
        });
        sim.get_mut(ruler.id).timer_elapsed_ms = shown;
    }
}

/// Cilindros da folha, com a posição do último passo.
pub fn cylinder_states(items: &[SchematicItem], sim: &SimState) -> Vec<CylinderState> {
    items
        .iter()
        .filter_map(|it| {
            if !fluidsim_class_of(it).is_some_and(|c| is_cylinder_class(&c)) {
                return native::cylinder_state(it, sim);
            }
            let [retracted, extended] = it.fluid_links();
            let pos = curso_do_estado(sim.get(it.id).timer_elapsed_ms);
            Some(CylinderState {
                tag: tag_upper(it),
                retracted_switch: normalized_tag(retracted),
                extended_switch: normalized_tag(extended),
                pos_permille: pos,
                before: sim.rods_before.get(&it.id).copied().unwrap_or(pos),
                direction: (sim.fluids.pistao(it.id as u32)).map_or(0, |p| p.vel_pm_s.signum()),
                marks: marks_of(items, it),
            })
        })
        .collect()
}

/// TAGs dos pressostatos fechados na folha, dos detectores de posição das gavetas atuadas, dos
/// motores de ar com o contacto de impulsos fechado e dos contactos dos atuadores com eletroválvula.
pub fn closed_pressure_switches(
    items: &[SchematicItem],
    sim: &SimState,
) -> impl Iterator<Item = String> {
    items
        .iter()
        .filter(|it| sim.is_active(it.id) && !it.tag.trim().is_empty())
        .filter(|it| fluidsim_class_of(it).is_some_and(|c| is_pressure_switch_class(&c)))
        .map(tag_upper)
        .chain(items.iter().flat_map(|it| closed_detectors(it, sim)))
        .chain(items.iter().filter_map(|it| native::closed_switch(it, sim)))
        .chain(
            items
                .iter()
                .filter(|it| pulse_closed(it, sim))
                .map(tag_upper),
        )
        .collect::<Vec<_>>()
        .into_iter()
}

/// Uma peça desta folha em que um cilindro toca, e em que parte do curso.
pub(super) struct Touch {
    /// A posição da peça na lista da folha.
    pub item: usize,
    pub cylinder: usize,
    pub spot: Spot,
}

/// As peças em que cada cilindro toca. `taken` são as TAGs que já têm outro dono.
///
/// Os vínculos explícitos do cilindro e as marcas das réguas dele valem para qualquer peça com essa
/// TAG. Os deduzidos só para fins de curso e para válvulas de rolete, de apalpador ou de íman com a TAG de um sensor (`1S1`):
/// com dois ou mais no mesmo cilindro, o de número mais baixo é o recuado e o mais alto o avançado;
/// sozinho, é o avançado, salvo se a TAG acabar em `0` ou `R`.
pub(super) fn touches(
    items: &[SchematicItem],
    cylinders: &[CylinderState],
    taken: &HashSet<String>,
) -> Vec<Touch> {
    let mut out = Vec::new();
    if cylinders.is_empty() {
        return out;
    }
    let named: Vec<(i32, String)> = (0..)
        .zip(cylinders)
        .filter(|(_, c)| {
            c.retracted_switch.is_empty() && c.extended_switch.is_empty() && c.marks.is_empty()
        })
        .map(|(i, c)| (i, c.tag.clone()))
        .collect();
    let mut deduced: HashMap<u32, Vec<(usize, Switch)>> = HashMap::default();
    for (idx, item) in items.iter().enumerate() {
        if item.is_wire() || item.is_graphic() {
            continue;
        }
        let plain = normalized_tag(&item.tag);
        if plain.is_empty() {
            continue;
        }
        let written = out.len();
        for (cylinder, c) in cylinders.iter().enumerate() {
            let ends = [&c.retracted_switch, &c.extended_switch];
            let ends = ends.into_iter().zip([0, 1].map(Spot::End));
            let marks = c.marks.iter().map(|m| (&m.tag, Spot::Along(m.zone)));
            out.extend(
                ends.chain(marks)
                    .filter(|(tag, _)| **tag == plain)
                    .map(|(_, spot)| Touch {
                        item: idx,
                        cylinder,
                        spot,
                    }),
            );
        }
        if out.len() > written || taken.contains(&plain) {
            continue;
        }
        if fluidsim_class_of(item).as_deref() == Some(AIR_LIMIT_SWITCH) {
            // Este é sempre de um cilindro, mesmo que a TAG não diga de qual.
            let first = || named.first().map(|(i, _)| *i as u32);
            if let Some(c) = match_cylinder(&named, &plain).or_else(first) {
                out.push(Touch {
                    item: idx,
                    cylinder: c as usize,
                    spot: Spot::End(1),
                });
            }
        } else if let Some((c, switch)) = deduced_switch(item, &named) {
            deduced.entry(c).or_default().push((idx, switch));
        }
    }
    for (c, switches) in deduced {
        let all: Vec<Switch> = switches.iter().map(|(_, s)| s.clone()).collect();
        out.extend(switches.iter().filter_map(|(item, switch)| {
            Some(Touch {
                item: *item,
                cylinder: c as usize,
                spot: Spot::End(switch_side(switch, &all)?),
            })
        }));
    }
    out
}

/// Os cilindros que se veem de uma folha: primeiro os dela, depois os das outras.
pub(super) fn all_cylinders(
    items: &[SchematicItem],
    sim: &SimState,
    ext: Option<&ExternalSimContext>,
) -> Vec<CylinderState> {
    let mut all = cylinder_states(items, sim);
    all.extend(ext.into_iter().flat_map(|e| e.cylinders.iter().cloned()));
    all
}

/// TAGs dos contactos desta folha acionados por cilindros e pressostatos, seus ou de outra folha.
/// Ver [`touches`].
pub fn collect_triggers(
    items: &[SchematicItem],
    sim: &SimState,
    ext: Option<&ExternalSimContext>,
) -> HashSet<String> {
    let cylinders = all_cylinders(items, sim, ext);
    let mut pressure: HashSet<String> = closed_pressure_switches(items, sim)
        .map(|t| normalized_tag(&t))
        .collect();
    if let Some(ext) = ext {
        pressure.extend(ext.pressure_switches.iter().map(|t| normalized_tag(t)));
    }
    if cylinders.is_empty() && pressure.is_empty() {
        return HashSet::default();
    }
    // Um detector de posição nunca é o fim de curso de um cilindro, mesmo aberto.
    let detectors = items.iter().flat_map(detectors).flatten();
    let taken = detectors
        .map(|t| normalized_tag(&t))
        .chain(pressure.clone());
    let touches = touches(items, &cylinders, &taken.collect());
    let touched: HashSet<usize> = touches.iter().map(|t| t.item).collect();
    let by_pressure = (items.iter().enumerate())
        .filter(|(i, item)| !touched.contains(i) && !item.is_wire() && !item.is_graphic())
        .filter(|(_, item)| pressure.contains(&normalized_tag(&item.tag)))
        .map(|(_, item)| tag_upper(item));
    let by_cylinder = (touches.iter())
        .filter(|t| cylinders[t.cylinder].at(t.spot))
        .map(|t| tag_upper(&items[t.item]));
    by_cylinder.chain(by_pressure).collect()
}

pub(super) fn match_cylinder(cilindros: &[(i32, String)], sensor_tag: &str) -> Option<u32> {
    let st_clean = sensor_tag.trim().trim_start_matches('-').to_uppercase();
    let st = parse_tag(&st_clean)?;

    // 1. Vínculo por grupo numérico (ex: 1S1 ↔ 1A1, 2S1 ↔ 2A1)
    if !st.prefix.is_empty() {
        for (id, ctag) in cilindros {
            let ct_clean = ctag.trim().trim_start_matches('-').to_uppercase();
            if let Some(ct) = parse_tag(&ct_clean) {
                if ct.prefix == st.prefix {
                    return Some(*id as u32);
                }
            }
        }
    }

    // 2. Vínculo por letra do atuador (ex: cilindro A, sensor A0 ou A1)
    for (id, ctag) in cilindros {
        let ct_clean = ctag.trim().trim_start_matches('-').to_uppercase();
        if let Some(ct) = parse_tag(&ct_clean) {
            if ct.letter == st.letter {
                return Some(*id as u32);
            }
        }
    }

    // 3. Vínculo por índice quando prefixos forem vazios (ex: -A1 ↔ -S1, A1 ↔ S1)
    if st.prefix.is_empty() && !st.index.is_empty() {
        for (id, ctag) in cilindros {
            let ct_clean = ctag.trim().trim_start_matches('-').to_uppercase();
            if let Some(ct) = parse_tag(&ct_clean) {
                if ct.prefix.is_empty() && (ct.index == st.index || ct.index.starts_with(st.index))
                {
                    return Some(*id as u32);
                }
            }
        }
    }

    // 4. Se só existe um cilindro na folha, associa diretamente
    if cilindros.len() == 1 {
        return Some(cilindros[0].0 as u32);
    }

    None
}

/// Há um motor elétrico a rodar com esta TAG, nesta folha ou noutra.
pub(super) fn electric_motor_running(
    tag: &str,
    items: &[SchematicItem],
    sim: &SimState,
    ext: Option<&ExternalSimContext>,
) -> bool {
    let wanted = normalized_tag(tag);
    running_electric_motors(items, sim).any(|t| normalized_tag(&t) == wanted)
        || ext.is_some_and(|e| has_tag(e.running_motors.iter(), tag))
}

/// TAGs dos motores elétricos a rodar na folha.
pub fn running_electric_motors<'a>(
    items: &'a [SchematicItem],
    sim: &'a SimState,
) -> impl Iterator<Item = String> + 'a {
    items
        .iter()
        .filter(|it| (1000..=1016).contains(&it.tipo) && sim.is_active(it.id))
        .map(tag_upper)
        .filter(|t| !t.is_empty())
}
