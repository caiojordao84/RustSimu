//! As réguas de distâncias nos cilindros: encaixam no mais perto, recebem a TAG, o curso e os
//! sensores dele, e ficam sempre por cima do caminho do êmbolo ou da haste.

use std::collections::{BTreeSet, HashSet};

use crate::model::{transform_offset, ProjectPage, SchematicItem};
use crate::symbols::params::{self, air, ruler};
use crate::symbols::pneu::regua::{self, Marca, LUGARES};

/// A que distância do lugar dela, em unidades da folha, uma régua largada ainda encaixa.
const REACH: i32 = 12;

/// Um lugar para a régua: o cilindro, o nome do lugar e onde fica a âncora.
#[derive(Clone, Copy)]
struct Seat {
    cylinder: usize,
    place: &'static str,
    at: (i32, i32),
}

fn seats(items: &[SchematicItem]) -> Vec<Seat> {
    let mut out = Vec::new();
    for (cylinder, item) in items.iter().enumerate() {
        if item.tag.trim().is_empty() {
            continue;
        }
        out.extend(LUGARES.iter().filter_map(|place| {
            let at = regua::ancora(item, place)?;
            Some(Seat {
                cylinder,
                place,
                at,
            })
        }));
    }
    out
}

/// O meio da escala, que é por onde se vê se está perto.
fn middle(at: (i32, i32), orientation: i32) -> (i32, i32) {
    let (dx, dy) = transform_offset(8, 1, orientation);
    (at.0 + dx, at.1 + dy)
}

/// O lugar que fica para a régua, entre os que ainda não têm outra.
fn seat_of(
    items: &[SchematicItem],
    ruler: &SchematicItem,
    [all, free]: [&[Seat]; 2],
) -> Option<Seat> {
    let place = params::choice(ruler, ruler::PLACE).unwrap_or(ruler::BODY);
    // No cilindro certo, no lugar que as propriedades dizem ou, se ele não o tem livre, no outro.
    let on = |cylinder: usize| {
        let here = || free.iter().filter(move |s| s.cylinder == cylinder);
        let asked = here().find(|s| s.place == place);
        asked.or_else(|| here().next()).copied()
    };
    let turn = |item: &SchematicItem| item.orientation.rem_euclid(8);
    let sits = |s: &&Seat| s.at == (ruler.x1, ruler.y1) && turn(&items[s.cylinder]) == turn(ruler);
    if let Some(seat) = all.iter().find(sits) {
        return on(seat.cylinder);
    }
    // O cilindro rodou: a régua vai com ele.
    let owner = regua::cilindro_de(items, ruler);
    if let Some(owner) = owner.filter(|c| turn(c) != turn(ruler)) {
        return on(items.iter().position(|i| i.id == owner.id)?);
    }
    let (x, y) = middle((ruler.x1, ruler.y1), ruler.orientation);
    let far = |s: &Seat| {
        let (sx, sy) = middle(s.at, items[s.cylinder].orientation);
        (sx - x).abs().max((sy - y).abs())
    };
    let near = free.iter().filter(|s| far(s) <= REACH);
    near.min_by_key(|s| far(s)).copied()
}

/// Duas TAGs livres para os sensores de um cilindro: `1S1` e `1S2` para o `1A1`, ou `1B1` e `1B2`.
fn new_sensors(pages: &[ProjectPage], tag: &str) -> Option<[String; 2]> {
    let tag = tag.trim().trim_start_matches('-');
    let circuit: String = tag.chars().take_while(char::is_ascii_digit).collect();
    if circuit.is_empty() {
        return None;
    }
    let items = || pages.iter().flat_map(|p| &p.doc.items);
    let plain = |t: &str| t.trim().trim_start_matches('-').to_uppercase();
    let mut taken: HashSet<String> = items().map(|i| plain(&i.tag)).collect();
    let marks = items()
        .filter(|i| regua::e_regua(i))
        .flat_map(regua::marcas);
    taken.extend(marks.map(|m| plain(&m.nome)));
    let pair = |letter: &str| ["1", "2"].map(|n| format!("{circuit}{letter}{n}"));
    ["S", "B"]
        .map(pair)
        .into_iter()
        .find(|pair| pair.iter().all(|t| !taken.contains(t)))
}

/// Os sensores com que uma régua começa: os que o cilindro já aciona, ou dois novos nas pontas.
fn first_marks(pages: &[ProjectPage], page: usize, cylinder: &SchematicItem) -> Vec<Marca> {
    let links = cylinder.fluid_links().map(str::trim);
    let mut ends: [BTreeSet<String>; 2] =
        links.map(|t| (!t.is_empty()).then(|| t.to_string()).into_iter().collect());
    if ends.iter().all(BTreeSet::is_empty) {
        if let Some(deduced) = crate::sim::fluids::deduced_links(pages, page).remove(&cylinder.id) {
            ends = deduced;
        }
    }
    if ends.iter().all(BTreeSet::is_empty) {
        if let Some(new) = new_sensors(pages, &cylinder.tag) {
            ends = new.map(|t| BTreeSet::from([t]));
        }
    }
    let stroke = params::number(cylinder, air::STROKE).unwrap_or(200.0);
    (ends.iter().zip([0.0, stroke]))
        .flat_map(|(tags, mm)| tags.iter().map(move |t| Marca::em(t, mm)))
        .take(ruler::NAME.len())
        .collect()
}

/// Põe cada régua no cilindro dela, com o curso e a TAG que ele tem agora. Uma que fique longe de
/// todos deixa de ter TAG. Diz se alguma coisa mudou.
pub fn refresh(pages: &mut [ProjectPage]) -> bool {
    let mut changed = false;
    for page in 0..pages.len() {
        let rulers: Vec<usize> = (pages[page].doc.items.iter().enumerate())
            .filter(|(_, i)| regua::e_regua(i))
            .map(|(k, _)| k)
            .collect();
        if rulers.is_empty() {
            continue;
        }
        let all = seats(&pages[page].doc.items);
        let mut free = all.clone();
        for k in rulers {
            let before = pages[page].doc.items[k].clone();
            let seat = seat_of(&pages[page].doc.items, &before, [&all, &free]);
            let mut now = before.clone();
            match seat {
                Some(seat) => {
                    let taken = |s: &Seat| (s.cylinder, s.place) == (seat.cylinder, seat.place);
                    free.retain(|s| !taken(s));
                    let cylinder = pages[page].doc.items[seat.cylinder].clone();
                    let new = regua::cilindro_de(&pages[page].doc.items, &before).is_none();
                    if new && regua::marcas(&now).is_empty() {
                        let marks = first_marks(pages, page, &cylinder);
                        regua::poe_marcas(&mut now, &marks);
                        // Os sensores passam a ser da régua, e não dos dois.
                        pages[page].doc.items[seat.cylinder].set_fluid_links("", "");
                    }
                    sit(&mut now, &cylinder, seat);
                }
                None => now.tag.clear(),
            }
            if now != before {
                pages[page].doc.items[k] = now;
                pages[page].doc.sim.invalidate_cache();
                changed = true;
            }
        }
    }
    changed
}

/// Encaixa a régua `ruler` no cilindro `cylinder` da mesma folha, em `place` ou, se já lá houver
/// outra, no lugar que sobra. `false` se não couber.
pub fn seat(items: &mut [SchematicItem], ruler: i32, cylinder: i32, place: &str) -> bool {
    let taken = |s: &Seat| {
        let here = |i: &&SchematicItem| i.id != ruler && regua::e_regua(i);
        (items.iter().filter(here)).any(|i| (i.x1, i.y1) == s.at && !i.tag.is_empty())
    };
    let free: Vec<Seat> = (seats(items).into_iter())
        .filter(|s| items[s.cylinder].id == cylinder && !taken(s))
        .collect();
    let asked = free.iter().find(|s| s.place == place);
    let Some(seat) = asked.or(free.first()).copied() else {
        return false;
    };
    let owner = items[seat.cylinder].clone();
    let Some(ruler) = items.iter_mut().find(|i| i.id == ruler) else {
        return false;
    };
    sit(ruler, &owner, seat);
    true
}

fn sit(ruler: &mut SchematicItem, cylinder: &SchematicItem, seat: Seat) {
    ruler.tag.clone_from(&cylinder.tag);
    // A TAG já se lê no cilindro.
    ruler.show_tag = 0;
    ruler.pins = Default::default();
    ruler.orientation = cylinder.orientation;
    (ruler.x1, ruler.y1) = seat.at;
    (ruler.x2, ruler.y2) = seat.at;
    params::set(ruler, ruler::PLACE, seat.place);
    if let Some(stroke) = params::number(cylinder, air::STROKE) {
        params::set(ruler, air::STROKE, &stroke.to_string());
    }
}

/// As réguas dos cilindros de `ids`: andam com eles.
pub fn of_cylinders(items: &[SchematicItem], ids: &HashSet<i32>) -> Vec<i32> {
    let owned = |r: &&SchematicItem| {
        regua::e_regua(r) && regua::cilindro_de(items, r).is_some_and(|c| ids.contains(&c.id))
    };
    items.iter().filter(owned).map(|r| r.id).collect()
}

/// Antes de apagar `ids`: os sensores das pontas de uma régua que desaparece voltam ao cilindro.
pub fn give_back(items: &mut [SchematicItem], ids: &HashSet<i32>) {
    let mut back: Vec<(i32, [String; 2])> = Vec::new();
    for ruler in items
        .iter()
        .filter(|i| ids.contains(&i.id) && regua::e_regua(i))
    {
        let Some(cylinder) = regua::cilindro_de(items, ruler) else {
            continue;
        };
        let stroke = regua::curso_mm(ruler);
        let marks = regua::marcas(ruler);
        let at = |end: fn(&Marca, f64) -> bool| {
            let mark = marks.iter().find(|m| end(m, stroke));
            mark.map(|m| m.nome.clone()).unwrap_or_default()
        };
        let ends = [
            at(|m, _| m.de_mm <= 0.0),
            at(|m, stroke| m.ate_mm >= stroke),
        ];
        if cylinder.fluid_links() == ["", ""] {
            back.push((cylinder.id, ends));
        }
    }
    for (id, [retracted, extended]) in back {
        if let Some(cylinder) = items.iter_mut().find(|i| i.id == id) {
            cylinder.set_fluid_links(&retracted, &extended);
        }
    }
}

#[cfg(test)]
mod tests;
