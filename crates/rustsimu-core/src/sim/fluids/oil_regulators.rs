//! O caudal do óleo da folha: bocais, orifícios, reguladoras, divisores e a válvula de lavagem.
//!
//! Uma compensada é uma medida, com a pressão que a mola pede, e uma passagem que essa diferença
//! abre ou fecha. Um divisor são duas medidas e um carretel que compara uma com a outra.

use fluidos::motor::MotorFluidos;
use fluidos::oleo::{PassagemOleo, PecaOleo};

use super::oil_flow::{closes, one_way};
use super::oil_supply::{command, opened_by, relief, way, OilPart};
use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::symbols::params::air::{NOMINAL_FLOW, OPENING};
use crate::symbols::params::flow::{CRACKING_PRESSURE, PRESSURE_BAND, STUCK_CLOSED, STUCK_OPEN};
use crate::symbols::params::oil_flow::{CHECK_RESISTANCE, SECOND_RESISTANCE};
use crate::symbols::params::oil_supply::{RESISTANCE, SPRING};
use crate::symbols::params::{self, oil_regulators as p};
use crate::symbols::pneu::caudal_oleo as v;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::hidraulica as h;
use crate::text::i18n::AppLanguage;

/// O compensador de um divisor sem faixa própria: a diferença que o fecha de um lado ao outro (kPa).
const DIVIDER_BAND_KPA: f64 = 100.0;
/// O carretel de uma válvula de lavagem, e a limitadora dela, até abrirem todos (kPa).
const FLUSH_BAND_KPA: f64 = 100.0;
/// Menos do que isto é o óleo a comprimir-se, e não a passar (l/min).
const FLOWS_LPM: f64 = 0.001;

/// Se é uma destas.
pub(super) fn is_one(class: &str) -> bool {
    v::CLASSES.contains(&class) || v::e_reguladora_simples(class)
}

/// Se uma reguladora simples deixa passar um caudal certo, em vez de abrir uma parte.
fn by_flow(item: &SchematicItem) -> bool {
    params::choice(item, p::REGULATES) == Some(p::BY_FLOW)
}

/// O ajuste que o cursor regula, e a unidade em que se escreve.
pub fn setting(item: &SchematicItem, class: &str) -> (&'static str, &'static str) {
    match () {
        () if v::e_compensada(class) => (NOMINAL_FLOW, "l/min"),
        () if by_flow(item) => (p::SET_FLOW, "l/min"),
        () => (OPENING, "%"),
    }
}

/// O que o cursor pede, ou o que está escrito na peça.
fn asked(item: &SchematicItem, class: &str, state: Option<&ItemSimState>) -> f64 {
    let kept = || params::number(item, setting(item, class).0).unwrap_or(0.0);
    let moved = state.filter(|s| s.drive_setpoint_custom);
    moved.map_or_else(kept, |s| {
        f64::from(s.drive_setpoint_tenths) / f64::from(v::PASSOS_DO_CURSOR)
    })
}

/// As peças do cálculo. A passagem que o cursor regula é a primeira.
pub(super) fn parts(part: &OilPart) -> Vec<PecaOleo> {
    let r = part.n(RESISTANCE);
    let no = |name: &str| part.no(name);
    let set = asked(part.item, part.class, None);
    if v::e_reguladora_simples(part.class) && by_flow(part.item) {
        let mut out = vec![PecaOleo::Reguladora {
            id: part.id(),
            a: no("1"),
            b: no("2"),
            caudal: hundredths(set),
            retorno_livre: false,
        }];
        if part.class == h::REGULADORA_RETENCAO {
            out.push(part.ways(beside(part, ["2", "1"]).into_iter().collect()));
        }
        return out;
    }
    let ways = match part.class {
        v::BOCAL | v::ORIFICIO => vec![way(no("1"), no("2"), r)],
        v::ORIFICIO_VARIAVEL | h::REGULADORA => vec![throttle([no("1"), no("2")], r, set)],
        h::REGULADORA_RETENCAO => std::iter::once(throttle([no("1"), no("2")], r, set))
            .chain(beside(part, ["2", "1"]))
            .collect(),
        v::DE_2_VIAS => compensated(part, ["P", "A"], set),
        v::DE_2_VIAS_RETENCAO => {
            let mut ways = compensated(part, ["A", "B"], set);
            ways.extend(beside(part, ["B", "A"]));
            ways
        }
        v::DE_3_VIAS => {
            let [from, to, spare] = ["A", "B", "T"].map(no);
            let sends = command(
                &[(from, 1.0), (to, -1.0)],
                part.kpa(SPRING),
                part.kpa(PRESSURE_BAND),
            );
            vec![
                measure([from, to], part.kpa(SPRING), set),
                opened_by(way(from, spare, r), sends),
            ]
        }
        v::DIVISOR => divider(part),
        v::DIVISOR_SOMADOR | v::DIVISOR_COM_SINCRONISMO => return combiner(part),
        v::LAVAGEM => flushing(part),
        _ => Vec::new(),
    };
    vec![part.ways(ways)]
}

fn hundredths(lpm: f64) -> u32 {
    (lpm * 100.0).round().max(0.0) as u32
}

/// Uma passagem aberta esta parte (%).
fn throttle([from, to]: [u32; 2], whole: f64, percent: f64) -> PassagemOleo {
    way(from, to, shut_at_zero(whole, percent / 100.0))
}

/// Uma resistência que cresce com o inverso do quadrado de `by`. A zero não tem fim: não passa nada.
fn shut_at_zero(whole: f64, by: f64) -> f64 {
    match by > 0.0 {
        true => whole / (by * by),
        false => f64::INFINITY,
    }
}

/// A medida por onde passa o caudal pedido quando nela se perde a pressão da mola.
fn measure([from, to]: [u32; 2], spring_kpa: f64, lpm: f64) -> PassagemOleo {
    way(from, to, shut_at_zero(spring_kpa / 100.0, lpm))
}

/// A retenção ao lado, com as falhas dela.
fn beside(part: &OilPart, [from, to]: [&str; 2]) -> Option<PassagemOleo> {
    if params::has_fault(part.item, STUCK_CLOSED) {
        return None;
    }
    let check = way(part.no(from), part.no(to), part.n(CHECK_RESISTANCE));
    Some(match params::has_fault(part.item, STUCK_OPEN) {
        true => check,
        false => one_way(check),
    })
}

/// A medida e, antes dela, o compensador, que fecha quando nela se perde mais do que a mola pede.
fn compensated(part: &OilPart, [from, to]: [&str; 2], lpm: f64) -> Vec<PassagemOleo> {
    let [from, middle, to] = [part.no(from), part.inside("M"), part.no(to)];
    let feeds = way(from, middle, part.n(RESISTANCE));
    let by = closes(
        &[(middle, 1.0), (to, -1.0)],
        part.kpa(SPRING),
        part.kpa(PRESSURE_BAND),
    );
    let feeds = match params::has_fault(part.item, p::NO_COMPENSATION) {
        true => feeds,
        false => opened_by(feeds, by),
    };
    vec![measure([middle, to], part.kpa(SPRING), lpm), feeds]
}

/// Duas medidas iguais, e cada saída a fechar quando do lado dela se perde mais do que do outro.
fn divider(part: &OilPart) -> Vec<PassagemOleo> {
    let [m, n] = ["M", "N"].map(|name| part.inside(name));
    let [first, second] = [(m, n), (n, m)].map(|(own, other)| {
        let more = [(own, 1.0), (other, -1.0)];
        command(&more, -DIVIDER_BAND_KPA / 2.0, DIVIDER_BAND_KPA)
    });
    let (r, compensator) = (part.n(RESISTANCE), part.n(SECOND_RESISTANCE));
    vec![
        way(part.no("P"), m, r),
        way(part.no("P"), n, r),
        opened_by(one_way(way(m, part.no("A"), compensator)), first),
        opened_by(one_way(way(n, part.no("B"), compensator)), second),
    ]
}

/// O que divide na ida e junta na volta: na volta, o lado que leva a mais é o que tem mais pressão
/// no meio, e é também esse que fecha.
fn combiner(part: &OilPart) -> Vec<PecaOleo> {
    let [m, n] = ["M", "N"].map(|name| part.inside(name));
    let [a, b] = ["A", "B"].map(|name| part.no(name));
    let band = part.kpa(PRESSURE_BAND);
    let ratio = part.n(p::FLOW_RATIO_A_B);
    let mut ways = Vec::new();
    let sides = [(a, m, n, 1.0), (b, n, m, ratio * ratio)];
    for (port, own, other, times) in sides {
        let r = part.n(RESISTANCE) * times;
        let by = |sign: f64| command(&[(own, sign), (other, -sign)], -band / 2.0, band);
        ways.push(way(part.no("P"), own, r));
        ways.push(opened_by(one_way(way(own, port, r)), by(1.0)));
        ways.push(opened_by(one_way(way(port, own, r)), by(-1.0)));
    }
    if part.class == v::DIVISOR_COM_SINCRONISMO {
        ways.push(way(a, b, part.n(p::SYNC_RESISTANCE)));
    }
    vec![part.ways(ways), part.leak("A", "B", p::BETWEEN)]
}

/// O ramal com mais pressão empurra o carretel e liga o outro à limitadora.
fn flushing(part: &OilPart) -> Vec<PassagemOleo> {
    let [a, b, tank] = ["A", "B", "T"].map(|name| part.no(name));
    let chamber = part.inside("C");
    let r = part.n(RESISTANCE);
    let drains = |low: u32, high: u32| {
        let by = command(
            &[(high, 1.0), (low, -1.0)],
            part.kpa(SPRING),
            FLUSH_BAND_KPA,
        );
        // Escrita da câmara para o ramal: ao arrancar, sem pressão em lado nenhum, os dois comandos
        // olham para a pressão de agora, e não para a do ramal antes de ele encher.
        opened_by(way(chamber, low, r), by)
    };
    vec![
        drains(b, a),
        drains(a, b),
        relief(
            chamber,
            tank,
            part.kpa(CRACKING_PRESSURE),
            FLUSH_BAND_KPA,
            part.n(SECOND_RESISTANCE),
        ),
    ]
}

/// O que o cursor mudou na passagem que ele regula.
pub(super) fn apply_commands(item: &SchematicItem, sim: &SimState, m: &mut MotorFluidos) {
    let Some(class) = fluidsim_class_of(item).filter(|c| is_one(c)) else {
        return;
    };
    let state = sim.get(item.id);
    let set = asked(item, &class, Some(&state));
    let own = m.oleo.iter_mut().filter(|part| part.id() == item.id as u32);
    let regulated = v::e_regulavel(&class);
    for part in own {
        match part {
            PecaOleo::Reguladora { caudal, .. } => *caudal = hundredths(set),
            PecaOleo::Passagens { passagens, .. } if regulated && !by_flow(item) => {
                let Some(first) = passagens.first_mut() else {
                    continue;
                };
                let ends = [first.de, first.para];
                *first = match v::e_compensada(&class) {
                    true => {
                        let spring = params::number(item, SPRING).unwrap_or(0.0) * 1000.0;
                        measure(ends, spring, set)
                    }
                    false => {
                        let whole = params::number(item, RESISTANCE).unwrap_or(0.0);
                        throttle(ends, whole, set)
                    }
                };
            }
            _ => {}
        }
    }
}

/// Se passa óleo de uma via para a outra, seja por que passagem for.
fn flows(m: &MotorFluidos, id: u32, from: u32, to: u32) -> bool {
    m.caudais
        .iter()
        .any(|c| c.id == id && (c.de, c.para) == (Some(from), Some(to)) && c.lpm > FLOWS_LPM)
}

/// O que a peça mostra na folha; `false` se não for uma destas.
pub(super) fn show(
    item: &SchematicItem,
    class: &str,
    ports: &dyn Fn() -> crate::base::tables::HashMap<String, u32>,
    m: &MotorFluidos,
    s: &mut ItemSimState,
) -> bool {
    if !is_one(class) {
        return false;
    }
    let id = item.id as u32;
    let ports = ports();
    let node = |name: &str| ports.get(name).copied().unwrap_or(0);
    let state = match class {
        v::LAVAGEM => {
            let more = m.oleo_kpa(node("A")) - m.oleo_kpa(node("B"));
            let spring = params::number(item, SPRING).unwrap_or(0.0) * 1000.0;
            match () {
                () if more > spring => 1,
                () if -more > spring => 2,
                () => 0,
            }
        }
        v::DE_2_VIAS_RETENCAO => u64::from(flows(m, id, node("B"), node("A"))),
        h::REGULADORA_RETENCAO => u64::from(flows(m, id, node("2"), node("1"))),
        _ => 0,
    };
    s.active = state != 0;
    s.timer_elapsed_ms = match class {
        // Os desenhos desta são só o repouso e o ativo.
        h::REGULADORA_RETENCAO => state * 1000,
        _ => state,
    };
    if v::e_regulavel(class) {
        let out = v::saida(class);
        s.drive_level_tenths = (m.caudal_lpm(id, node(out)).abs() * 10.0).round() as i32;
    }
    true
}

/// As saídas de uma peça, e o nó de cada uma, pela ordem das passagens em [`parts`].
fn outlets(class: &str, m: &MotorFluidos, id: u32) -> Vec<(&'static str, u32)> {
    let which: &[(&'static str, usize)] = match class {
        v::DE_3_VIAS => &[("B", 0), ("T", 1)],
        v::DIVISOR => &[("A", 2), ("B", 3)],
        v::DIVISOR_SOMADOR | v::DIVISOR_COM_SINCRONISMO => &[("A", 1), ("B", 4)],
        v::LAVAGEM => &[("T", 2)],
        _ => &[("", 0)],
    };
    let first = m.pecas_oleo(id).next();
    let node = |&(name, k): &(&'static str, usize)| match first {
        Some(PecaOleo::Reguladora { b, .. }) => Some((name, *b)),
        Some(PecaOleo::Passagens { passagens, .. }) => Some((name, passagens.get(k)?.para)),
        _ => None,
    };
    which.iter().filter_map(node).collect()
}

/// O que se lê ao passar o rato por uma destas peças: o que passa em cada saída.
pub(super) fn reading(lang: AppLanguage, item: &SchematicItem, sim: &SimState) -> Option<String> {
    let class = fluidsim_class_of(item).filter(|c| is_one(c))?;
    let id = item.id as u32;
    let free = sim.get(item.id).timer_elapsed_ms != 0;
    let word = match class.as_str() {
        v::DE_2_VIAS_RETENCAO | h::REGULADORA_RETENCAO if free => Some("Livre pela retenção"),
        v::LAVAGEM if !free => Some("Fechada"),
        _ => None,
    };
    let ways = outlets(&class, &sim.fluids, id);
    let flows = ways.iter().map(|&(name, node)| {
        let lpm = sim.fluids.caudal_lpm(id, node).abs();
        match ways.len() {
            1 => format!("{lpm:.1} l/min"),
            _ => format!("{name}: {lpm:.1} l/min"),
        }
    });
    let word = word.map(|word| lang.tr(word).to_string());
    Some(
        word.into_iter()
            .chain(flows)
            .collect::<Vec<_>>()
            .join(" · "),
    )
}
