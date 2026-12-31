//! Curtos-circuitos e peças a que não chega alimentação.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use super::sheet::{supplied, Joined, Part, Sheet};
use super::{Kind, Report};
use crate::model::SchematicItem;
use crate::project::wires::{self, Conductor};
use crate::symbols::config::DetectorWiringMode;
use crate::symbols::ApparatusRole;

/// Fases ou o positivo ligados por fios a outra linha. O neutro e o negativo podem estar à terra.
pub(super) fn shorts(sheets: &[Sheet], joined: &mut Joined, out: &mut Report) {
    type Arrivals = Vec<(Conductor, usize, usize)>;
    let mut nets: BTreeMap<usize, Arrivals> = BTreeMap::new();
    for (s, sheet) in sheets.iter().enumerate() {
        for index in 0..sheet.items.len() {
            for (node, line) in supplied(sheet, index) {
                let root = joined.root(sheets, (s, node));
                nets.entry(root).or_default().push((line, s, index));
            }
        }
    }
    use Conductor::{DcPos, L1, L2, L3};
    for arrivals in nets.values() {
        let mut lines: Vec<Conductor> = Vec::new();
        let mut last = arrivals[0];
        for arrival in arrivals {
            if !lines.contains(&arrival.0) {
                lines.push(arrival.0);
                last = *arrival;
            }
        }
        let live = lines.iter().any(|l| matches!(l, L1 | L2 | L3 | DcPos));
        if live && lines.len() > 1 {
            let names: Vec<&str> = lines.iter().map(|l| l.short()).collect();
            let detail = out.lang.format("No mesmo fio: {}", &[&names.join(", ")]);
            out.add(Kind::Short, last.1, &sheets[last.1].items[last.2], detail);
        }
    }
}

/// O que chega a uma rede com todos os contactos fechados.
#[derive(Default, Clone)]
struct Feed {
    lines: BTreeSet<&'static str>,
    /// Há uma peça que pode dar tensão, ou de que não se sabe.
    pub(super) unknown: bool,
    /// Há aqui um borne por ligar ou um fio solto, que já têm o seu aviso.
    pub(super) open: bool,
}

impl Feed {
    pub(super) fn add(&mut self, other: &Self) {
        self.lines.extend(&other.lines);
        self.unknown |= other.unknown;
        self.open |= other.open;
    }

    fn is_dead(&self) -> bool {
        self.lines.is_empty() && !self.unknown
    }
}

/// Uma bobina, lâmpada ou motor e os bornes por onde se alimenta.
struct Load<'s, 'a> {
    sheet: usize,
    part: &'s Part,
    pins: Vec<usize>,
    item: &'a SchematicItem,
}

impl Load<'_, '_> {
    fn is_wired(&self) -> bool {
        self.part.linked.contains(&true)
    }
}

/// O projeto com todos os contactos fechados.
struct Supply<'s, 'a> {
    sheets: &'s [Sheet<'a>],
    nets: Joined,
    loads: Vec<Load<'s, 'a>>,
    /// O que chega a cada rede.
    feeds: HashMap<usize, Feed>,
}

/// Bobinas, lâmpadas e motores a que não chegam duas linhas diferentes. Sai um aviso por circuito:
/// uma barra cortada deixa muitas cargas sem alimentação, e o erro é só um.
pub(super) fn unfed(sheets: &[Sheet], nets: Joined, loose: &[(usize, usize)], out: &mut Report) {
    let mut supply = Supply {
        sheets,
        nets,
        loads: Vec::new(),
        feeds: HashMap::new(),
    };
    let unknown = supply.close_contacts();
    supply.feed(&unknown, loose);
    let told = supply.report_circuits(out);
    supply.report_phases(&told, out);
}

impl<'s, 'a> Supply<'s, 'a> {
    fn root(&mut self, sheet: usize, node: usize) -> usize {
        self.nets.root(self.sheets, (sheet, node))
    }

    fn feed_at(&mut self, (sheet, node): (usize, usize)) -> &mut Feed {
        let root = self.root(sheet, node);
        self.feeds.entry(root).or_default()
    }

    /// Junta as redes que um contacto liga e aponta as cargas. Devolve os nós das peças que
    /// podem dar tensão, ou de que não se sabe.
    fn close_contacts(&mut self) -> Vec<(usize, usize)> {
        use ApparatusRole as Role;
        let mut unknown = Vec::new();
        let sheets = self.sheets;
        let parts = sheets.iter().enumerate();
        let parts = parts.flat_map(|(s, sheet)| sheet.parts.iter().map(move |part| (s, part)));
        for (s, part) in parts {
            let item = &sheets[s].items[part.index];
            let mut load = |pins: Vec<usize>| {
                self.loads.push(Load {
                    sheet: s,
                    part,
                    pins,
                    item,
                });
            };
            let fluid = crate::symbols::pneu::classe::fluidsim_class_of(item).is_some();
            let is_load = matches!(
                part.role,
                Role::Coil | Role::Timer | Role::Signaling | Role::Motor
            );
            let detector = matches!(item.tipo, 7500..=7588) && part.names.len() == 3;
            let mut closed: Vec<(usize, usize)> = Vec::new();
            if let Some(solenoids) = crate::symbols::pneu::atuadores::bornes_eletricos(item.tipo) {
                // Cada solenoide de um atuador com eletroválvula é uma bobina.
                let wired = (0..solenoids).step_by(2).filter(|&i| part.linked[i]);
                wired.for_each(|i| load(vec![i, i + 1]));
            } else if crate::sim::fluids::has_drawn_pressure_contact(item) {
                // O contacto de um pressostato que o tem no próprio desenho.
                closed.extend(&part.layout.pairs);
            } else if is_load && !fluid {
                let is_wired = |i: &usize| {
                    let name = part.names[*i].trim();
                    name != "PE" && !name.starts_with("1TB")
                };
                load((0..part.nodes.len()).filter(is_wired).collect());
                // O termóstato de um motor é um contacto fechado.
                closed.extend((item.tipo == 1014).then_some((5, 6)));
            } else if detector {
                // Como um contacto: do + à saída, da saída ao −, ou no lugar dos dois polos.
                closed.push(match DetectorWiringMode::from_item(item) {
                    DetectorWiringMode::Pnp => (0, 2),
                    DetectorWiringMode::Npn => (1, 2),
                    DetectorWiringMode::TwoWire => (0, 1),
                });
            } else if part.role != Role::Terminal && !wires::is_supply(item.tipo) {
                if part.role != Role::Other && !fluid {
                    closed.extend(&part.layout.pairs);
                    let throws = part.layout.changeovers.iter();
                    closed.extend(throws.flat_map(|(c, t)| [(*c, t[0]), (*c, t[1])]));
                }
                if closed.is_empty() {
                    unknown.extend(part.nodes.iter().map(|&n| (s, n)));
                }
            }
            for (a, b) in closed {
                (self.nets).join(sheets, (s, part.nodes[a]), (s, part.nodes[b]));
            }
        }
        unknown
    }

    /// Aponta o que chega a cada rede. `loose`: os nós de fios soltos.
    fn feed(&mut self, unknown: &[(usize, usize)], loose: &[(usize, usize)]) {
        for &at in unknown {
            self.feed_at(at).unknown = true;
        }
        for &at in loose {
            self.feed_at(at).open = true;
        }
        let sheets = self.sheets;
        for (s, sheet) in sheets.iter().enumerate() {
            for index in 0..sheet.items.len() {
                for (node, line) in supplied(sheet, index) {
                    self.feed_at((s, node)).lines.insert(line.short());
                }
            }
            // Uma peça sem nada ligado não faz parte de nenhum circuito.
            for part in sheet.parts.iter().filter(|p| p.linked.contains(&true)) {
                for pin in part.layout.open(&part.linked) {
                    self.feed_at((s, part.nodes[pin])).open = true;
                }
            }
        }
    }

    /// Cada circuito: o que lhe chega e as cargas que têm um ponto sem linha em comum, ou uma só
    /// entre duas linhas.
    fn circuits(&mut self) -> Vec<(Feed, BTreeSet<usize>)> {
        // As cargas em série ou em estrela têm pontos sem linha nenhuma: contam as que lá chegam
        // pelas outras.
        let mut groups: Vec<usize> = (0..self.nets.parent.len()).collect();
        let mut arrivals: Vec<(usize, usize)> = Vec::new();
        let mut dead_at: HashMap<usize, usize> = HashMap::new();
        for k in 0..self.loads.len() {
            let Load { sheet, part, .. } = self.loads[k];
            if !self.loads[k].is_wired() {
                continue;
            }
            for pin in self.loads[k].pins.clone() {
                let root = self.root(sheet, part.nodes[pin]);
                arrivals.push((k, root));
                if self.feeds.get(&root).is_none_or(Feed::is_dead) {
                    let first = *dead_at.entry(k).or_insert(root);
                    wires::union(&mut groups, first, root);
                }
            }
        }
        let mut found: BTreeMap<(usize, usize), (Feed, BTreeSet<usize>)> = BTreeMap::new();
        for (k, root) in arrivals {
            let key = match dead_at.get(&k) {
                Some(&dead) => (1, wires::find(&mut groups, dead)),
                None => (0, k),
            };
            let circuit = found.entry(key).or_default();
            if let Some(feed) = self.feeds.get(&root) {
                circuit.0.add(feed);
            }
            circuit.1.insert(k);
        }
        found.into_values().collect()
    }

    /// Os circuitos a que falta uma linha. Devolve as cargas deles.
    fn report_circuits(&mut self, out: &mut Report) -> BTreeSet<usize> {
        let mut told = BTreeSet::new();
        for (feed, members) in self.circuits() {
            if feed.unknown || feed.open || feed.lines.len() > 1 {
                continue;
            }
            told.extend(&members);
            let loads = members.iter().map(|&k| &self.loads[k]);
            let first = loads.min_by_key(|l| (l.sheet, l.item.y1, l.item.x1, l.item.id));
            let Some(first) = first else {
                continue;
            };
            let detail = match feed.lines.first() {
                Some(line) => out.lang.format("Só chega: {}", &[line]),
                None => out.lang.tr("Não chega nenhuma linha").to_string(),
            };
            let detail = with_count(out, detail, members.len());
            out.add(Kind::Unfed, first.sheet, first.item, detail);
        }
        told
    }

    /// A um motor falta uma fase, ou a terra. Um ponto com vários bornes dele é o da estrela.
    fn report_phases(&mut self, told: &BTreeSet<usize>, out: &mut Report) {
        let mut missing: BTreeMap<usize, Vec<(usize, usize)>> = BTreeMap::new();
        for k in 0..self.loads.len() {
            let Load { sheet, part, .. } = self.loads[k];
            if part.role != ApparatusRole::Motor || told.contains(&k) || !self.loads[k].is_wired() {
                continue;
            }
            let roots: Vec<usize> = (part.nodes.iter()).map(|&n| self.root(sheet, n)).collect();
            for (pin, root) in roots.iter().enumerate() {
                let star = roots.iter().filter(|r| *r == root).count() > 1;
                let feed = self.feeds.get(root).cloned().unwrap_or_default();
                if part.linked[pin] && !star && !feed.open && feed.is_dead() {
                    missing.entry(*root).or_default().push((k, pin));
                }
            }
        }
        for motors in missing.into_values() {
            let (k, pin) = motors[0];
            let load = &self.loads[k];
            let name = load.part.names[pin].trim();
            let detail = out.lang.format("Nenhuma linha chega ao borne {}", &[&name]);
            let detail = with_count(out, detail, motors.len());
            out.add(Kind::Unfed, load.sheet, load.item, detail);
        }
    }
}

/// Junta ao aviso em quantas peças é, se não for só uma.
fn with_count(out: &Report, detail: String, parts: usize) -> String {
    if parts < 2 {
        return detail;
    }
    let count = out.lang.format("{} peças", &[&parts]);
    format!("{detail} · {count}")
}
