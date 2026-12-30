//! Religa os cabos de projetos gravados antes de uma mudança de posição dos bornes.
//!
//! - Versão 1: os símbolos da biblioteca (QElectroTech) passaram a ter os bornes na grade.
//! - Versão 2: os disjuntores 6000, 6003 e 6004 voltaram à altura dos contactos do CADe_SIMU
//!   (bornes de baixo a 12 unidades, como o 6002, os botões e os contactores).
//! - Versão 3: o cilindro de ar de duplo efeito foi redesenhado, com o borne 2 a 15 unidades do 1.
//! - Versão 4: as válvulas direcionais passaram a metade do tamanho (vias a 3 unidades umas das
//!   outras, 9 unidades entre os bornes de cima e os de baixo).
//! - Versão 5: os atuadores com eletroválvula embutida (10500–10509) passaram a ter as vias de ar
//!   por baixo e os bornes dos solenoides por cima do corpo. Os `.cad` do CADe_SIMU têm os bornes
//!   antigos destes atuadores e também passam por aqui.
//! - Versão 6: a bomba, a limitadora, a retenção e as reguladoras de óleo passaram a ter 9 unidades
//!   entre as vias; o conversor de pressão (PEW) tem os bornes elétricos por cima; os vacuostatos
//!   7576/7588 têm `+`, `-` e `Q` por cima e a tomada de vácuo por baixo.
//! - Versão 7: o gerador de sinal, o voltímetro e os controladores de malha foram redesenhados, e
//!   os controladores passaram a ter cinco bornes.
//! - Versão 8: a unidade de conservação simplificada tem a via 2 a 12 unidades da 1; as válvulas de
//!   sequência e os módulos de passo, que só vinham de um `.ct`, têm desenho e nomes de bornes nossos.
//! - Versão 9: os cilindros de ar passaram a ter medidas. Os que já estavam na folha ficam com as que
//!   o programa usava para todos, e andam como andavam. Nenhum borne mudou.
//! - Versão 10: as direcionais de óleo passaram a ter resistência e forças no carretel. As que já
//!   estavam na folha ficam com o que valiam. Nenhum borne mudou de sítio.
//!
//! Só corre uma vez por folha: `SchematicDocument::pin_grid_version` fica gravado no ficheiro.

use std::collections::{HashMap, HashSet};

use crate::model::{
    SchematicDocument, SchematicItem, CURRENT_PIN_GRID_VERSION, SUB_GRID_UNITS, TUBO,
};
use crate::sim::graph::{item_pin_points, point_on_segment, terminal_world_point};
use crate::symbols::pneu::{blocos, cilindro};

type Point = (i32, i32);

/// Bornes das peças nativas que mudaram de sítio na versão 2: `(tipo, [(índice, posição antiga)])`.
const NATIVE_MOVES_V2: &[(i32, &[(usize, Point)])] = &[
    (6000, &[(1, (0, 15))]),
    (6003, &[(3, (0, 21)), (4, (6, 21)), (5, (12, 21))]),
    (
        6004,
        &[(4, (0, 21)), (5, (6, 21)), (6, (12, 21)), (7, (18, 21))],
    ),
];

/// Vias das peças de fluidos que mudaram de sítio na versão 6, pelo nome, com a posição antiga.
fn fluid_v5_pins(classe: &str) -> &'static [(&'static str, i32, i32)] {
    use crate::symbols::pneu::hidraulica as h;
    match classe {
        h::BOMBA => &[("S", 0, 24)],
        h::LIMITADORA => &[("T", 0, 24)],
        h::RETENCAO | h::REGULADORA => &[("1", 0, 12)],
        h::REGULADORA_RETENCAO => &[("1", 0, 18)],
        "PEW" => &[("A1", -36, -6)],
        _ => &[],
    }
}

/// Bornes que mudaram na versão 6, ligados pelo nome (peças de fluidos) ou pela ordem
/// (vacuostatos nativos).
fn v6_moves(item: &SchematicItem) -> Vec<(Point, Point)> {
    if matches!(item.tipo, 7576 | 7588) {
        let old = crate::symbols::pneu::svg_editaveis::VACUOSTATO_V5;
        return old
            .iter()
            .zip(item_pin_points(item))
            .map(|(&(x, y), n)| (terminal_world_point(item, x as f32, y as f32), n))
            .collect();
    }
    if crate::symbols::pneu::classe::drawn_from_library(item) {
        return Vec::new();
    }
    let Some(classe) = crate::symbols::pneu::classe::fluidsim_class_of(item) else {
        return Vec::new();
    };
    moves_by_name(item, &classe, fluid_v5_pins(&classe))
}

/// Os bornes que estavam em `old`, em unidades de folha, ligados pelo nome aos de agora.
fn moves_by_name(
    item: &SchematicItem,
    classe: &str,
    old: &[(&'static str, i32, i32)],
) -> Vec<(Point, Point)> {
    let Some((_, new)) =
        crate::symbols::pneu::svg_v1_classe(classe, false).filter(|_| !old.is_empty())
    else {
        return Vec::new();
    };
    old.iter()
        .filter_map(|&(nome, x, y)| {
            let n = new.iter().find(|t| t.nome == nome)?;
            Some((
                terminal_world_point(item, x as f32, y as f32),
                terminal_world_point(item, n.x as f32, n.y as f32),
            ))
        })
        .collect()
}

/// Bornes dos atuadores com eletroválvula embutida até à versão 4, por ordem: `Y1±`, `Y2±` a
/// 12 unidades da âncora e, na ventosa, a via 1 por cima.
fn native_actuator_v4_pins(tipo: i32) -> &'static [Point] {
    match tipo {
        10507 => &[(0, 12), (6, 12), (12, 0)],
        10500 | 10501 | 10506 => &[(0, 12), (6, 12)],
        10502..=10505 | 10508 | 10509 => &[(0, 12), (6, 12), (12, 12), (18, 12)],
        _ => &[],
    }
}

/// Distância entre os bornes do cilindro de ar de duplo efeito até à versão 2.
const OLD_AIR_CYLINDER_SPAN: i32 = 30;

/// Distância entre as vias da unidade de conservação simplificada até à versão 7.
const OLD_SERVICE_UNIT_SPAN: i32 = 30;

fn is_simple_service_unit(item: &SchematicItem) -> bool {
    item.symbol_id_or_slug() == Some(crate::symbols::pneu::tratamento::UNIDADE_SIMPLES)
}

/// A segunda via de uma peça que estava a `span` unidades da primeira.
fn second_pin_moved(item: &SchematicItem, span: i32) -> Vec<(Point, Point)> {
    let old = terminal_world_point(item, span as f32, 0.0);
    let new = item_pin_points(item);
    new.get(1).map(|&n| (old, n)).into_iter().collect()
}

fn is_air_cylinder(item: &SchematicItem) -> bool {
    item.symbol_id_or_slug() == Some(cilindro::DUPLO)
}

/// Meio de uma válvula direcional (`0` ar, `1` óleo), para o tubo que liga um borne que mudou.
fn valve_medium(item: &SchematicItem) -> Option<i32> {
    if crate::symbols::pneu::classe::drawn_from_library(item) {
        return None;
    }
    let classe = crate::symbols::pneu::classe::fluidsim_class_of(item)?;
    crate::symbols::pneu::bornes_v3::bornes(&classe)?;
    let oleo = match crate::symbols::pneu::valvula::ConfigValvula::de_codigo(&classe) {
        Some(c) => c.meio == crate::symbols::pneu::valvula::Meio::Oleo,
        None => classe.starts_with('H'),
    };
    Some(i32::from(oleo))
}

/// Bornes de uma válvula direcional que mudaram com a versão 4, ligados pelo nome. As válvulas
/// desenhadas com um símbolo da biblioteca (QElectroTech) não mudaram.
fn valve_moves(item: &SchematicItem) -> Option<Vec<(Point, Point)>> {
    if crate::symbols::pneu::classe::drawn_from_library(item) {
        return None;
    }
    let classe = crate::symbols::pneu::classe::fluidsim_class_of(item)?;
    let old = crate::symbols::pneu::bornes_v3::bornes(&classe)?;
    let (_, new) = crate::symbols::pneu::svg_v1_classe(&classe, false)?;
    Some(
        old.iter()
            .filter_map(|(nome, x, y)| {
                let n = new.iter().find(|t| &t.nome == nome)?;
                Some((
                    terminal_world_point(item, *x as f32, *y as f32),
                    terminal_world_point(item, n.x as f32, n.y as f32),
                ))
            })
            .collect(),
    )
}

/// `(posição antiga, posição nova)` de cada borne que mudou de sítio desde a versão `from`.
fn moved_pins(item: &SchematicItem, from: u32) -> Vec<(Point, Point)> {
    if from < 8 && is_simple_service_unit(item) {
        return second_pin_moved(item, OLD_SERVICE_UNIT_SPAN);
    }
    if from < 8 {
        let classe = item.symbol_id_or_slug().unwrap_or_default();
        let old = blocos::bornes_v7(classe);
        if !old.is_empty() {
            return moves_by_name(item, classe, old);
        }
    }
    if from < 7 {
        let old = (item.symbol_id_or_slug())
            .map_or(&[][..], crate::symbols::pneu::instrumentos::bornes_v6);
        if !old.is_empty() {
            return old
                .iter()
                .zip(item_pin_points(item))
                .map(|(&(x, y), n)| (terminal_world_point(item, x as f32, y as f32), n))
                .collect();
        }
    }
    if from < 6 {
        let moves = v6_moves(item);
        if !moves.is_empty() {
            return moves;
        }
    }
    if from < 5 {
        let old = native_actuator_v4_pins(item.tipo);
        if !old.is_empty() {
            let new = item_pin_points(item);
            return old
                .iter()
                .zip(new)
                .map(|(&(x, y), n)| (terminal_world_point(item, x as f32, y as f32), n))
                .collect();
        }
    }
    if from < 4 {
        if let Some(moves) = valve_moves(item) {
            return moves;
        }
    }
    if from < 3 && is_air_cylinder(item) {
        return second_pin_moved(item, OLD_AIR_CYLINDER_SPAN);
    }
    if from < 2 {
        if let Some((_, pins)) = NATIVE_MOVES_V2.iter().find(|(t, _)| *t == item.tipo) {
            let new = item_pin_points(item);
            return pins
                .iter()
                .filter_map(|&(idx, (x, y))| {
                    let old = terminal_world_point(item, x as f32, y as f32);
                    new.get(idx).map(|&n| (old, n))
                })
                .collect();
        }
    }
    if from >= 1 || item.tipo != 20000 {
        return Vec::new();
    }
    let new = item_pin_points(item);
    if new.is_empty() {
        return Vec::new();
    }
    let Some(symbol) = item
        .symbol_id_or_slug()
        .and_then(crate::symbols::svg_symbol::get_parsed_svg)
    else {
        return Vec::new();
    };
    symbol
        .pre_grid_terminals
        .iter()
        .map(|&(x, y)| terminal_world_point(item, x, y))
        .zip(new)
        .collect()
}

/// Entre bornes de ar ou de óleo o cabo de ligação é um tubo; o valor é o meio.
fn fluid_pins(doc: &SchematicDocument) -> HashMap<Point, i32> {
    let of = |i: &SchematicItem| {
        let block = !blocos::bornes_v7(i.symbol_id_or_slug().unwrap_or_default()).is_empty();
        let meio = if is_air_cylinder(i) || is_simple_service_unit(i) || block {
            0
        } else {
            valve_medium(i)?
        };
        Some(item_pin_points(i).into_iter().map(move |p| (p, meio)))
    };
    doc.items.iter().filter_map(of).flatten().collect()
}

fn on_wire(p: Point, w: &SchematicItem) -> bool {
    point_on_segment(p.0, p.1, w.x1, w.y1, w.x2, w.y2)
}

/// Onde um cabo religado faz o canto, quando não toca em nada em sítio nenhum.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Bend {
    /// Ao nível do borne novo, a que o cabo chega de lado.
    AtNewPin,
    /// Ao nível do borne antigo: o cabo entra a direito no novo, se ele estiver mais à frente.
    AtOldPin,
}

/// Uma peça e os seus bornes que mudaram: `(posição antiga, posição nova)`.
pub(crate) type Moves = Vec<(i32, Vec<(Point, Point)>)>;

/// O que um cabo religado não deve tocar, para não juntar circuitos diferentes.
struct Obstacles<'a> {
    pins: HashSet<Point>,
    wires: &'a [SchematicItem],
    /// Os troços já traçados, e o ponto de onde saiu a ligação de cada um.
    laid: Vec<(Point, SchematicItem)>,
}

impl<'a> Obstacles<'a> {
    fn new(items: &[SchematicItem], wires: &'a [SchematicItem]) -> Self {
        let has_pins = |i: &&SchematicItem| !(i.is_graphic() || i.is_wire() || i.is_junction());
        let pins = items.iter().filter(has_pins).flat_map(item_pin_points);
        Self {
            pins: pins.collect(),
            wires,
            laid: Vec::new(),
        }
    }

    fn lay(&mut self, path: &[Point], from: Point) {
        for s in path.windows(2).filter(|s| s[0] != s[1]) {
            let wire = SchematicItem::new_wire(0, TUBO, s[0].0, s[0].1, s[1].0, s[1].1);
            self.laid.push((from, wire));
        }
    }

    /// Quantos bornes e cabos alheios ficam em contacto com um caminho que acaba num borne. `from`
    /// é o ponto de onde a ligação saiu: os cabos que lá passam são dela.
    fn hits(&self, path: &[Point], from: Point) -> usize {
        let on_path = |p: Point| {
            path.windows(2)
                .any(|s| point_on_segment(p.0, p.1, s[0].0, s[0].1, s[1].0, s[1].1))
        };
        let touches = |w: &SchematicItem| {
            on_path((w.x1, w.y1))
                || on_path((w.x2, w.y2))
                || path[1..].iter().any(|p| on_wire(*p, w))
        };
        let pin = path.last();
        let pins = self.pins.iter().filter(|p| pin != Some(p) && on_path(**p));
        let wires = self.wires.iter().filter(|w| !on_wire(from, w));
        let laid = self.laid.iter().filter(|(origin, _)| *origin != from);
        let wires = wires.chain(laid.map(|(_, wire)| wire));
        pins.count() + wires.filter(|w| touches(w)).count()
    }

    /// Como o cabo `end`–`other` chega ao borne `new` sem diagonais: estica ou encolhe no seu eixo
    /// até ao primeiro ponto devolvido, e daí segue pelos outros. O melhor é o que não toca em
    /// nada; entre iguais, manda `bend`. Um cabo que já estava torto vai direito ao borne.
    fn approach(&self, end: Point, other: Point, new: Point, bend: Bend) -> Vec<Point> {
        let vertical = end.0 == other.0 && end.1 != other.1;
        if !vertical && end.1 != other.1 {
            return vec![new];
        }
        let (near, far) = if vertical {
            (new.1, end.1)
        } else {
            (new.0, end.0)
        };
        let step = SUB_GRID_UNITS as i32;
        let steps = (far - near).abs() / step;
        let mut levels: Vec<i32> = (0..=steps)
            .map(|k| near + (far - near).signum() * k * step)
            .collect();
        // O borne ficou para o lado e mais à frente no sentido do cabo, e não para trás.
        let start = if vertical { other.1 } else { other.0 };
        let aside = if vertical {
            new.0 != end.0
        } else {
            new.1 != end.1
        };
        let ahead = (far - start).signum() == (near - far).signum();
        if bend == Bend::AtOldPin && aside && ahead {
            levels.reverse();
        }
        let hits = |path: &Vec<Point>| self.hits(&[&[other], path.as_slice()].concat(), end);
        let with_corner = levels.into_iter().map(|at| match vertical {
            true => vec![(end.0, at), (new.0, at), new],
            false => vec![(at, end.1), (at, new.1), new],
        });
        let best = with_corner.min_by_key(hits).unwrap_or(vec![new]);
        if hits(&best) == 0 {
            return best;
        }
        // Por todos os lados toca em alguma coisa: sai antes da ponta e vai por fora.
        let back = (start - far).signum() * step;
        let on_wire = |at: &i32| (start - at).signum() == back.signum();
        let feet = [1, 2].map(|k| far + k * back);
        // Vários bornes juntos que andaram para o mesmo lado: cada cabo faz o canto mais atrás. Não
        // passa do meio, que a outra ponta também pode ter andado.
        let near_half = |at: &i32| (at - far).abs() * 2 < (start - far).abs();
        let earlier = (1..=12)
            .map(|k| far + k * back)
            .filter(near_half)
            .map(|at| match vertical {
                true => vec![(end.0, at), (new.0, at), new],
                false => vec![(at, end.1), (at, new.1), new],
            });
        let around = (feet.into_iter().filter(on_wire))
            .flat_map(|at| [1, -1, 2, -2, 3, -3].map(|k| (at, k * step)))
            .map(|(at, out)| match vertical {
                true => vec![(end.0, at), (end.0 + out, at), (end.0 + out, new.1), new],
                false => vec![(at, end.1), (at, end.1 + out), (new.0, end.1 + out), new],
            });
        std::iter::once(best)
            .chain(around)
            .chain(earlier)
            .min_by_key(hits)
            .expect("há sempre um caminho")
    }
}

/// A primeira derivação no bocado que o cabo perde ao encolher de `end` até `foot`: tem de ficar
/// presa ao cabo.
fn first_branch(contacts: &HashSet<Point>, end: Point, foot: Point, other: Point) -> Option<Point> {
    contacts
        .iter()
        .copied()
        .filter(|c| ![end, foot, other].contains(c))
        .filter(|c| point_on_segment(c.0, c.1, end.0, end.1, other.0, other.1))
        .filter(|c| point_on_segment(c.0, c.1, end.0, end.1, foot.0, foot.1))
        .min_by_key(|c| ((c.0 - end.0).abs() + (c.1 - end.1).abs(), *c))
}

/// Se em `p` só há cabos que se cruzam, sem ponta nenhuma: só estão ligados pelo borne que lá
/// está, e se ele sai alguma coisa tem de os continuar a juntar.
fn only_crossed(wires: &[SchematicItem], p: Point) -> bool {
    let ends_here = |w: &SchematicItem| (w.x1, w.y1) == p || (w.x2, w.y2) == p;
    !wires.iter().any(ends_here) && wires.iter().filter(|w| on_wire(p, w)).count() > 1
}

fn same_wire(items: &[SchematicItem], p: Point, q: Point) -> bool {
    items
        .iter()
        .any(|w| w.is_wire() && on_wire(p, w) && on_wire(q, w))
}

/// Até à versão 8 todos os cilindros de ar tinham o êmbolo de 32 mm e a haste de 12, sem massa nem
/// amortecimento.
fn keep_cylinder_size(item: &mut SchematicItem) {
    use crate::symbols::params::{actuators as p, set};
    let class = item.symbol_id_or_slug().unwrap_or_default().to_string();
    if !matches!(class.as_str(), cilindro::SIMPLES | cilindro::DUPLO) {
        return;
    }
    // O amortecimento todo aberto não trava; o de simples ação não o tem.
    for (key, value) in [
        (p::BORE, "32"),
        (p::ROD_DIAMETER, "12"),
        (p::MASS, "0.01"),
        (p::CUSHION_OPENING, "100"),
    ] {
        if !item.params.contains_key(key) {
            set(item, key, value);
        }
    }
}

/// Atualiza a folha para a posição atual dos bornes. Devolve quantas peças tinham cabos a religar.
pub fn reconnect_moved_pins(doc: &mut SchematicDocument) -> usize {
    if doc.pin_grid_version >= CURRENT_PIN_GRID_VERSION {
        return 0;
    }
    let from = doc.pin_grid_version;
    doc.pin_grid_version = CURRENT_PIN_GRID_VERSION;

    let moves = (doc.items.iter())
        .map(|i| (i.id, moved_pins(i, from)))
        .collect();
    for item in doc.items.iter_mut().filter(|_| from < 8) {
        let classe = item.symbol_id_or_slug().unwrap_or_default();
        if blocos::bornes_v7(classe).is_empty() {
            continue;
        }
        // Tinham os números das portas do ficheiro.
        if let Some((_, bornes)) = crate::symbols::pneu::svg_v1_classe(classe, false) {
            for (kept, now) in item.pins.iter_mut().zip(bornes) {
                *kept = now.nome;
            }
        }
    }
    if from < 9 {
        doc.items.iter_mut().for_each(keep_cylinder_size);
        (doc.items.iter_mut()).for_each(crate::symbols::params::oil_values::keep_old_start);
    }
    if from < 10 {
        (doc.items.iter_mut()).for_each(crate::symbols::params::oil_valves::keep_old_valve);
    }
    if from < 11 {
        for item in &mut doc.items {
            crate::symbols::params::oil_values::keep_old_pressure(item);
            crate::symbols::params::oil_flow::keep_old_check(item);
        }
    }
    if from < 12 {
        (doc.items.iter_mut()).for_each(crate::symbols::params::oil_values::keep_old_actuator);
    }
    let fluid_pins = fluid_pins(doc);
    let wire_at = |pin: Point| fluid_pins.get(&pin).map_or((4000, 0), |&meio| (TUBO, meio));
    reconnect(doc, moves, wire_at, Bend::AtNewPin)
}

/// Leva os cabos dos bornes que mudaram para a posição nova. `wire_at` diz o tipo e o meio do cabo
/// que chega a um borne sem cabo por onde copiar. Devolve quantas peças tinham cabos a religar.
pub(crate) fn reconnect(
    doc: &mut SchematicDocument,
    mut moves: Moves,
    wire_at: impl Fn(Point) -> (i32, i32),
    bend: Bend,
) -> usize {
    moves.retain(|(_, pins)| pins.iter().any(|(old, new)| old != new));
    if moves.is_empty() {
        return 0;
    }
    let moved_ids: HashSet<i32> = moves.iter().map(|m| m.0).collect();

    // Tudo o que estava ligado em cada ponto, nas posições antigas.
    let mut fixed: HashSet<Point> = HashSet::new();
    let mut targets: HashMap<Point, Vec<Point>> = HashMap::new();
    for (_, pins) in &moves {
        for &(old, new) in pins {
            let at = targets.entry(old).or_default();
            if !at.contains(&new) {
                at.push(new);
            }
        }
    }
    let mut contacts: HashSet<Point> = targets.keys().copied().collect();
    for item in &doc.items {
        if item.is_graphic() || moved_ids.contains(&item.id) {
            continue;
        }
        if item.is_wire() {
            contacts.extend([(item.x1, item.y1), (item.x2, item.y2)]);
        } else if item.is_junction() {
            contacts.insert((item.x1, item.y1));
        } else {
            fixed.extend(item_pin_points(item));
        }
    }
    contacts.extend(&fixed);

    let wires: Vec<SchematicItem> = doc.items.iter().filter(|i| i.is_wire()).cloned().collect();
    let mut obstacles = Obstacles::new(&doc.items, &wires);
    let mut next_id = doc.next_id();
    let mut added: Vec<SchematicItem> = Vec::new();
    let mut reached: HashSet<(Point, Point)> = HashSet::new();
    let mut link = |like: Result<&SchematicItem, Point>, from: Point, to: Point| {
        let mut wire = like.cloned().unwrap_or_else(|pin| {
            let (tipo, meio) = wire_at(pin);
            let mut novo = SchematicItem::new_wire(next_id, tipo, from.0, from.1, to.0, to.1);
            novo.subvariant = meio;
            novo
        });
        wire.id = next_id;
        wire.qet_uuid = None;
        (wire.x1, wire.y1) = from;
        (wire.x2, wire.y2) = to;
        next_id += 1;
        added.push(wire);
    };

    // Um ponto só se desfaz se nada fixo (outro borne, ou cabo que passa a direito) lá ficar.
    let stays = |p: Point| {
        fixed.contains(&p)
            || wires.iter().any(|w| {
                (w.x1, w.y1) != p
                    && (w.x2, w.y2) != p
                    && point_on_segment(p.0, p.1, w.x1, w.y1, w.x2, w.y2)
            })
    };

    let mut extended: HashSet<(Point, Point)> = HashSet::new();
    for item in doc.items.iter_mut() {
        let single = |p: Point| {
            targets
                .get(&p)
                .filter(|t| !stays(p) && t[0] != p)
                .map(|t| t[0])
        };
        if item.is_junction() {
            if let Some(new) = single((item.x1, item.y1)) {
                (item.x1, item.y1) = new;
                (item.x2, item.y2) = new;
            }
        } else if item.is_wire() {
            let ends = [(item.x1, item.y1), (item.x2, item.y2)];
            for (k, &end) in ends.iter().enumerate() {
                let Some(new) = single(end) else { continue };
                reached.insert((end, new));
                let other = ends[1 - k];
                let path = obstacles.approach(end, other, new, bend);
                obstacles.lay(&[&[other], path.as_slice()].concat(), end);
                let foot = path[0];
                let branch = first_branch(&contacts, end, foot, other);
                let end_now = branch.unwrap_or(foot);
                if !point_on_segment(foot.0, foot.1, end_now.0, end_now.1, other.0, other.1) {
                    link(Ok(item), other, foot);
                }
                for (a, b) in path.windows(2).map(|s| (s[0], s[1])) {
                    if a != b && extended.insert((a, b)) {
                        link(Ok(item), a, b);
                    }
                }
                if k == 0 {
                    (item.x1, item.y1) = end_now;
                } else {
                    (item.x2, item.y2) = end_now;
                }
            }
        }
    }

    // Bornes que tocavam noutro borne ou num cabo que passa a direito ganham um cabo curto.
    let mut relinked: HashSet<i32> = HashSet::new();
    let mut points: Vec<(&Point, &Vec<Point>)> = targets.iter().collect();
    points.sort();
    for (&old, new) in points {
        let anchor = if stays(old) { old } else { new[0] };
        for &pin in new.iter().filter(|p| **p != anchor) {
            // Se o borne saiu para o lado de um cabo que passa a direito, o troço sai desse cabo em
            // frente do borne. Se não, faz um canto.
            let keeps_joining = !fixed.contains(&anchor) && only_crossed(&wires, anchor);
            let on_same_wire = |c: Point| !keeps_joining && same_wire(&doc.items, anchor, c);
            let (corner, from_wire) = [(pin.0, anchor.1), (anchor.0, pin.1)]
                .map(|c| (c, on_same_wire(c)))
                .into_iter()
                .min_by_key(|&(c, on)| (obstacles.hits(&[anchor, c, pin], old), !on))
                .expect("dois cantos");
            obstacles.lay(&[anchor, corner, pin], old);
            if !from_wire && corner != anchor {
                link(Err(pin), anchor, corner);
            }
            if corner != pin {
                link(Err(pin), corner, pin);
            }
            reached.insert((old, pin));
        }
    }
    for (id, pins) in &moves {
        if pins.iter().any(|p| p.0 != p.1 && reached.contains(p)) {
            relinked.insert(*id);
        }
    }
    doc.items.extend(added);
    relinked.len()
}
