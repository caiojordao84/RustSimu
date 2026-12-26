//! Dar números aos fios, à mão ou de seguida, e mantê-los quando se desenha.

use std::collections::{BTreeSet, HashSet};

use super::nets::{slices, tags, Items, Net, Nets, LONG};
use super::wire::runs;
use crate::base::order::natural_cmp;
use crate::model::{ProjectPage, SchematicItem};
use crate::project::wires::Conductor;

fn is_number(tag: &str) -> bool {
    tag.parse::<u32>().is_ok()
}

/// Havendo vários, fica um nome antes de um número, e o mais baixo.
pub(super) fn pick(tags: &[String]) -> Option<String> {
    let order =
        |a: &&String, b: &&String| (is_number(a).cmp(&is_number(b))).then(natural_cmp(a, b));
    tags.iter().min_by(order).cloned()
}

/// Nome de uma linha da alimentação, escrito num fio.
pub fn line_name(line: Conductor) -> &'static str {
    match line {
        Conductor::DcPos => "L+",
        Conductor::DcNeg => "L-",
        other => other.short(),
    }
}

/// Números por usar, a partir de um.
struct Free {
    used: HashSet<u32>,
    next: u32,
}

impl Free {
    fn take(&mut self) -> String {
        while !self.used.insert(self.next) {
            self.next += 1;
        }
        self.next.to_string()
    }
}

/// O que se numera.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Options {
    /// Só os potenciais que passam nesta folha.
    pub page: Option<usize>,
    /// Todos de novo; senão, só os que não têm número ou têm um repetido.
    pub all: bool,
    pub first: u32,
    /// As linhas da alimentação ficam com o nome (`L1`, `N`, `L+`) em vez de um número.
    pub named: bool,
}

/// Numera os fios. Devolve quantos potenciais receberam um número.
pub fn number(pages: &mut [ProjectPage], options: Options) -> usize {
    let nets = Nets::of(pages);
    let view = slices(pages);
    let inside = |net: &Net| {
        options
            .page
            .is_none_or(|page| net.wires.iter().any(|w| w.0 == page))
    };
    let mut free = Free {
        used: HashSet::new(),
        next: options.first,
    };
    let mut plan: Vec<Option<String>> = vec![None; nets.len()];
    // Primeiro os que ficam como estão; os de fora mandam sobre os de dentro.
    for scope in [false, true] {
        for (k, net) in nets.nets.iter().enumerate() {
            if inside(net) != scope || (scope && options.all) {
                continue;
            }
            let Some(tag) = pick(&tags(&view, net)) else {
                continue;
            };
            let taken = tag.parse().is_ok_and(|n: u32| !free.used.insert(n));
            if !(scope && taken) {
                plan[k] = Some(tag);
            }
        }
    }
    let mut given = Vec::new();
    for (k, net) in nets.nets.iter().enumerate() {
        if plan[k].is_none() && inside(net) {
            let name = net.line.filter(|_| options.named).map(line_name);
            plan[k] = Some(name.map_or_else(|| free.take(), str::to_string));
            given.push(k);
        }
    }
    drop(view);

    let runs: Vec<_> = pages.iter().map(|p| runs(&p.doc.items)).collect();
    for (k, net) in nets.nets.iter().enumerate() {
        let (true, Some(tag)) = (inside(net), &plan[k]) else {
            continue;
        };
        for &(p, w) in &net.wires {
            set_tag(&mut pages[p].doc.items[w], tag);
        }
        if given.contains(&k) {
            for p in net.wires.iter().map(|w| w.0).collect::<BTreeSet<_>>() {
                show(&mut pages[p].doc.items, &runs[p], &net.on(p));
            }
        }
    }
    given.len()
}

fn set_tag(wire: &mut SchematicItem, tag: &str) {
    if wire.tag != tag {
        wire.tag = tag.to_string();
    }
    // O número que vinha de um .qet já não é este.
    wire.trailing_str.clear();
}

/// Tira os números aos fios da folha `page`, ou a todos. Devolve quantos potenciais tinham.
pub fn clear(pages: &mut [ProjectPage], page: Option<usize>) -> usize {
    let nets = Nets::of(pages);
    let mut count = 0;
    for net in &nets.nets {
        if page.is_some_and(|page| !net.wires.iter().any(|w| w.0 == page))
            || tags(&slices(pages), net).is_empty()
        {
            continue;
        }
        count += 1;
        for &(p, k) in &net.wires {
            let wire = &mut pages[p].doc.items[k];
            set_tag(wire, "");
            wire.show_tag = 0;
        }
    }
    count
}

/// Dá o número `text` a todo o potencial do fio `id` da folha `page`. O primeiro que se dá
/// fica logo à vista.
pub fn rename(pages: &mut [ProjectPage], page: usize, id: i32, text: &str) {
    let nets = Nets::of(pages);
    let Some(&net) = nets.of.get(&(page, id)) else {
        // Um tubo, ou um fio sem comprimento: só ele.
        if let Some(item) = pages[page].doc.items.iter_mut().find(|i| i.id == id) {
            if item.tag.trim().is_empty() && !text.trim().is_empty() {
                item.show_tag = 1;
            }
            item.tag = text.to_string();
        }
        return;
    };
    let net = &nets.nets[net];
    let first = tags(&slices(pages), net).is_empty() && !text.trim().is_empty();
    for &(p, k) in &net.wires {
        set_tag(&mut pages[p].doc.items[k], text);
    }
    if first {
        for p in net.wires.iter().map(|w| w.0).collect::<BTreeSet<_>>() {
            let items = &mut pages[p].doc.items;
            let runs = runs(items);
            show(items, &runs, &net.on(p));
        }
    }
}

/// Escreve o número no maior troço de cada fio comprido; sem nenhum, no maior de todos.
pub(super) fn show(items: &mut [SchematicItem], runs: &[Vec<usize>], wires: &HashSet<usize>) {
    let mut longest: Vec<usize> = (runs.iter())
        .filter(|run| run.iter().any(|k| wires.contains(k)))
        .filter_map(|run| longest(items, run))
        .collect();
    let top = longest.iter().map(|&k| drawn(&items[k])).max().unwrap_or(0);
    longest.retain(|&k| drawn(&items[k]) >= LONG.min(top));
    if top < LONG {
        longest.truncate(1);
    }
    thin_out(items, &mut longest);
    for &k in wires {
        items[k].show_tag = i32::from(longest.contains(&k));
    }
}

/// Num barramento com muitas derivações, o número escreve-se de longe em longe.
fn thin_out(items: &[SchematicItem], shown: &mut Vec<usize>) {
    const APART: i32 = 90;
    // A linha em que o troço está e o meio dele.
    let at = |k: usize| {
        let w = &items[k];
        match w.x1 == w.x2 {
            true => ((true, w.x1), (w.y1 + w.y2) / 2),
            false => ((false, w.y1), (w.x1 + w.x2) / 2),
        }
    };
    shown.sort_by_key(|&k| at(k));
    let mut last = None;
    shown.retain(|&k| {
        let (line, middle) = at(k);
        let keep = last.is_none_or(|(l, m)| l != line || middle - m >= APART);
        if keep {
            last = Some((line, middle));
        }
        keep
    });
}

/// O maior troço de um fio; com vários iguais, o primeiro.
pub(super) fn longest(items: &[SchematicItem], run: &[usize]) -> Option<usize> {
    let size = |k: &usize| (drawn(&items[*k]), std::cmp::Reverse(*k));
    run.iter().copied().max_by_key(size)
}

/// Os fios novos recebem número ao desenhar? O valor é o mesmo em todas as folhas.
pub fn is_automatic(pages: &[ProjectPage]) -> bool {
    pages.iter().any(|p| p.doc.settings.auto_number != 0)
}

/// Liga ou desliga a numeração ao desenhar. `named`: as linhas da alimentação com o nome.
pub fn set_automatic(pages: &mut [ProjectPage], on: bool, named: bool) -> bool {
    let value = match (on, named) {
        (false, _) => 0,
        (true, true) => AUTO_NAMED,
        (true, false) => AUTO_PLAIN,
    };
    let mut changed = false;
    for page in pages {
        changed |= page.doc.settings.auto_number != value;
        page.doc.settings.auto_number = value;
    }
    changed
}

/// `auto_number`: as linhas da alimentação com o nome, ou também com um número.
const AUTO_NAMED: i32 = 1;
const AUTO_PLAIN: i32 = 2;

/// Depois de uma alteração, com a numeração automática: um fio novo fica com o número do
/// potencial a que se liga, ou com um novo; dois potenciais que se juntam ficam com um só; e um
/// que se parte (uma peça intercalada, um troço apagado) dá outro número ao lado de baixo.
/// Devolve as folhas que mudou.
pub fn settle(before: &[ProjectPage], pages: &mut [ProjectPage]) -> BTreeSet<usize> {
    let Some(mode) = (pages.iter().map(|p| p.doc.settings.auto_number)).find(|m| *m != 0) else {
        return BTreeSet::new();
    };
    let mut now: Vec<&mut Vec<SchematicItem>> =
        pages.iter_mut().map(|p| &mut p.doc.items).collect();
    settle_items(&slices(before), &mut now, mode != AUTO_PLAIN)
}

fn settle_items(
    before: &[Items],
    now: &mut [&mut Vec<SchematicItem>],
    named: bool,
) -> BTreeSet<usize> {
    let view: Vec<Items> = now.iter().map(|items| &items[..]).collect();
    let (old, new) = (Nets::find(before), Nets::find(&view));
    let used: HashSet<u32> = (view.iter().flat_map(|items| items.iter()))
        .filter(|i| i.is_conductor())
        .filter_map(|i| i.tag.trim().parse().ok())
        .collect();
    let mut free = Free {
        next: used.iter().copied().min().unwrap_or(1),
        used,
    };

    // Quem fica com o número, se um potencial se partiu: o lado da alimentação ou o de cima.
    let mut order: Vec<usize> = (0..new.len()).collect();
    order.sort_by_key(|&k| new.nets[k].line.is_none());
    let mut owned: HashSet<(usize, String)> = HashSet::new();
    // O número de cada potencial que muda, e se é novo.
    let mut plan: Vec<(usize, String, bool)> = Vec::new();
    for k in order {
        let net = &new.nets[k];
        let was = |&(p, w): &(usize, usize)| old.of.get(&(p, view[p][w].id)).copied();
        let origins: BTreeSet<usize> = net.wires.iter().filter_map(was).collect();
        let grown = net.wires.iter().any(|w| was(w).is_none());
        let written = tags(&view, net);
        if written.iter().filter(|t| !is_number(t)).count() > 1 {
            // Dois nomes juntos são, quase sempre, um engano: apagar um deles perdia-o.
            owned.extend(
                origins
                    .iter()
                    .flat_map(|&o| written.iter().map(move |t| (o, t.to_uppercase()))),
            );
            continue;
        }
        let name = net.line.filter(|_| named).map(line_name);
        let reached_line = || origins.iter().all(|&o| old.nets[o].line.is_none());
        let (tag, fresh) = match pick(&written) {
            Some(tag) => {
                let mut split = false;
                for &o in &origins {
                    split |= !owned.insert((o, tag.to_uppercase()));
                }
                match name {
                    _ if split => (free.take(), true),
                    Some(name) if is_number(&tag) && reached_line() => (name.to_string(), true),
                    _ => (tag, false),
                }
            }
            None if grown => (name.map_or_else(|| free.take(), str::to_string), true),
            None => continue,
        };
        plan.push((k, tag, fresh));
    }
    drop(view);

    let mut touched = BTreeSet::new();
    for (k, tag, fresh) in plan {
        let net = &new.nets[k];
        for p in net.wires.iter().map(|w| w.0).collect::<BTreeSet<_>>() {
            let on = net.on(p);
            let items = &mut *now[p];
            let same = on.iter().all(|&w| items[w].tag == tag);
            if same && !fresh {
                // Só cresceu: o número acompanha o troço maior.
                touched.extend(regroup(items, &on).then_some(p));
                continue;
            }
            for &w in &on {
                set_tag(&mut items[w], &tag);
            }
            if fresh || !on.iter().any(|&w| items[w].show_tag == 1) {
                let runs = runs(items);
                show(items, &runs, &on);
            } else {
                regroup(items, &on);
            }
            touched.insert(p);
        }
    }
    touched
}

/// Cada fio com o número à vista mostra-o uma só vez, no maior troço.
fn regroup(items: &mut [SchematicItem], wires: &HashSet<usize>) -> bool {
    if wires.iter().filter(|&&k| items[k].show_tag == 1).count() == 0 {
        return false;
    }
    let mut changed = false;
    for run in runs(items) {
        if wires.contains(&run[0]) && run.iter().any(|&k| items[k].show_tag == 1) {
            changed |= show_in_run(items, &run, true);
        }
    }
    changed
}

pub(super) fn show_in_run(items: &mut [SchematicItem], run: &[usize], on: bool) -> bool {
    let at = longest(items, run).filter(|_| on);
    let mut changed = false;
    for &k in run {
        let show = i32::from(Some(k) == at);
        changed |= items[k].show_tag != show;
        items[k].show_tag = show;
    }
    changed
}

/// Tamanho de um troço no desenho.
pub(super) fn drawn(wire: &SchematicItem) -> i32 {
    let (dx, dy) = (wire.x2 - wire.x1, wire.y2 - wire.y1);
    f64::from(dx).hypot(f64::from(dy)).round() as i32
}
