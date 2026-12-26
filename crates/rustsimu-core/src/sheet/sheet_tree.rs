//! A árvore das folhas: por local ("Quadro", "Máquina") e, dentro dele, por função ("Potência",
//! "Comando"), como na IEC 81346. As folhas de um grupo ficam seguidas no projeto, para os
//! números da árvore, do índice e das páginas impressas irem pela mesma ordem.

use std::collections::HashSet;

use crate::model::ProjectPage;
use crate::sheet::pages;

/// O local e a função de uma folha; vazios se não os tem.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Default)]
pub struct Group {
    pub location: String,
    pub function: String,
}

impl Group {
    pub fn new(location: &str, function: &str) -> Self {
        Self {
            location: location.trim().to_string(),
            function: function.trim().to_string(),
        }
    }

    pub fn of(page: &ProjectPage) -> Self {
        let block = &page.doc.title_block;
        Self::new(&block.location, &block.function)
    }

    pub fn is_empty(&self) -> bool {
        self.location.is_empty() && self.function.is_empty()
    }

    /// "Quadro · Comando", ou só o que houver.
    pub fn label(&self) -> String {
        let parts = [self.location.as_str(), self.function.as_str()];
        let parts: Vec<&str> = parts.into_iter().filter(|p| !p.is_empty()).collect();
        parts.join(" · ")
    }

    fn write(&self, page: &mut ProjectPage) {
        let block = &mut page.doc.title_block;
        block.location.clone_from(&self.location);
        block.function.clone_from(&self.function);
    }
}

/// Um título da árvore: um local (sem função) ou uma função dentro de um local.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum Heading {
    Location(String),
    Function(Group),
}

impl Heading {
    pub fn name(&self) -> &str {
        match self {
            Self::Location(name) => name,
            Self::Function(group) => &group.function,
        }
    }

    pub fn holds(&self, group: &Group) -> bool {
        match self {
            Self::Location(name) => *name == group.location,
            Self::Function(of) => of == group,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Row {
    Heading {
        heading: Heading,
        depth: usize,
        /// Folhas que tem dentro.
        count: usize,
        open: bool,
    },
    Sheet {
        page: usize,
        depth: usize,
    },
}

/// Os locais e as funções de cada um, por ordem. O nome vazio é o das folhas que o não têm.
type Order = Vec<(String, Vec<String>)>;

fn order<'a>(pages: impl Iterator<Item = &'a ProjectPage>) -> Order {
    let mut out = Order::new();
    for page in pages {
        let group = Group::of(page);
        let at = out.iter().position(|(l, _)| *l == group.location);
        let at = at.unwrap_or_else(|| {
            out.push((group.location, Vec::new()));
            out.len() - 1
        });
        if !out[at].1.contains(&group.function) {
            out[at].1.push(group.function);
        }
    }
    out
}

/// As linhas da árvore, na ordem em que os grupos aparecem no projeto. `closed` são os títulos
/// fechados.
pub fn rows(pages: &[ProjectPage], closed: &HashSet<Heading>) -> Vec<Row> {
    let groups: Vec<Group> = pages.iter().map(Group::of).collect();
    let mut rows = Vec::new();
    // Escreve o título, se o grupo tiver nome, e diz se está aberto.
    let title = |rows: &mut Vec<Row>, heading: Heading, depth: usize| {
        let open = heading.name().is_empty() || !closed.contains(&heading);
        if !heading.name().is_empty() {
            let count = groups.iter().filter(|g| heading.holds(g)).count();
            rows.push(Row::Heading {
                heading,
                depth,
                count,
                open,
            });
        }
        open
    };
    for (location, functions) in order(pages.iter()) {
        let inside = usize::from(!location.is_empty());
        if !title(&mut rows, Heading::Location(location.clone()), 0) {
            continue;
        }
        for function in functions {
            let group = Group::new(&location, &function);
            if !title(&mut rows, Heading::Function(group.clone()), inside) {
                continue;
            }
            let depth = inside + usize::from(!function.is_empty());
            let sheets = (0..pages.len()).filter(|&page| groups[page] == group);
            rows.extend(sheets.map(|page| Row::Sheet { page, depth }));
        }
    }
    rows
}

/// Os títulos que tapam a folha `page`, para os abrir quando ela passa a ser a que está à vista.
pub fn above(page: &ProjectPage) -> [Heading; 2] {
    let group = Group::of(page);
    [
        Heading::Location(group.location.clone()),
        Heading::Function(group),
    ]
}

/// Põe as folhas por esta ordem de grupos; dentro de cada um ficam como estavam. Devolve onde
/// fica a folha que estava à vista.
fn arrange(pages: &mut Vec<ProjectPage>, active: usize, order: &Order) -> usize {
    let place = |page: &ProjectPage| {
        let group = Group::of(page);
        let at = order.iter().position(|(l, _)| *l == group.location);
        let function = at.and_then(|at| order[at].1.iter().position(|f| *f == group.function));
        (at.unwrap_or(usize::MAX), function.unwrap_or(usize::MAX))
    };
    let mut tagged: Vec<(usize, ProjectPage)> = pages.drain(..).enumerate().collect();
    tagged.sort_by_key(|(_, page)| place(page));
    let active = tagged.iter().position(|(i, _)| *i == active);
    pages.extend(tagged.into_iter().map(|(_, page)| page));
    pages::renumber(pages);
    active.unwrap_or(0)
}

/// Muda o grupo das folhas `which` e leva-as para junto das do mesmo grupo. Um grupo novo fica
/// a seguir aos das folhas que estavam antes. Devolve onde fica a folha que estava à vista, ou
/// `None` se nada mudou.
pub fn regroup(
    pages: &mut Vec<ProjectPage>,
    active: usize,
    which: &[usize],
    change: impl Fn(Group) -> Group,
) -> Option<usize> {
    let known = suggestions(pages);
    let mut changed = false;
    for &i in which {
        let Some(page) = pages.get_mut(i) else {
            continue;
        };
        let old = Group::of(page);
        let new = change(old.clone());
        // "quadro" é o "Quadro" que já existe.
        let new = Group {
            location: spelled(new.location.trim(), &known.0, &old.location),
            function: spelled(new.function.trim(), &known.1, &old.function),
        };
        changed |= new != old;
        new.write(page);
    }
    if !changed {
        return None;
    }
    let still = |i: &usize| !which.contains(i);
    let mut order = order((0..pages.len()).filter(still).map(|i| &pages[i]));
    let groups: Vec<Group> = pages.iter().map(Group::of).collect();
    for (i, group) in groups.iter().enumerate() {
        // Um nome novo fica depois de todos os das folhas anteriores.
        let before = &groups[..i];
        let at = order.iter().position(|(l, _)| *l == group.location);
        let at = at.unwrap_or_else(|| {
            let past = |(l, _): &(String, _)| before.iter().any(|b| b.location == *l);
            let at = order.iter().rposition(past).map_or(0, |at| at + 1);
            order.insert(at, (group.location.clone(), Vec::new()));
            at
        });
        let functions = &mut order[at].1;
        if !functions.contains(&group.function) {
            let past = |f: &String| before.contains(&Group::new(&group.location, f));
            let at = functions.iter().rposition(past).map_or(0, |at| at + 1);
            functions.insert(at, group.function.clone());
        }
    }
    Some(arrange(pages, active, &order))
}

/// O nome como já está escrito noutras folhas, se só mudarem as maiúsculas. Quem muda as
/// maiúsculas do nome que a folha já tinha quer mesmo mudá-las.
fn spelled(name: &str, known: &[String], old: &str) -> String {
    let same = |other: &str| other.to_lowercase() == name.to_lowercase();
    let known = known.iter().find(|k| same(k) && !same(old));
    known.map_or(name, |k| k.as_str()).to_string()
}

/// A folha `index` e as que se lhe seguem no mesmo grupo.
pub fn following(pages: &[ProjectPage], index: usize) -> Vec<usize> {
    let Some(group) = pages.get(index).map(Group::of) else {
        return Vec::new();
    };
    (index..pages.len())
        .take_while(|&i| Group::of(&pages[i]) == group)
        .collect()
}

/// As folhas de um título.
pub fn sheets_of(pages: &[ProjectPage], heading: &Heading) -> Vec<usize> {
    (0..pages.len())
        .filter(|&i| heading.holds(&Group::of(&pages[i])))
        .collect()
}

/// Os locais e as funções que o projeto já tem.
pub fn suggestions(pages: &[ProjectPage]) -> (Vec<String>, Vec<String>) {
    let of = |part: fn(Group) -> String| {
        let mut names: Vec<String> = Vec::new();
        for name in pages.iter().map(|p| part(Group::of(p))) {
            if !name.is_empty() && !names.contains(&name) {
                names.push(name);
            }
        }
        names
    };
    (of(|g| g.location), of(|g| g.function))
}

/// Quantas vezes um local ou um grupo volta a aparecer depois de outro.
fn splits(pages: &[ProjectPage]) -> usize {
    let groups: Vec<Group> = pages.iter().map(Group::of).collect();
    let locations: Vec<&str> = groups.iter().map(|g| g.location.as_str()).collect();
    fn again<T: PartialEq>(all: &[T]) -> usize {
        (1..all.len())
            .filter(|&i| all[i] != all[i - 1] && all[..i].contains(&all[i]))
            .count()
    }
    again(&groups) + again(&locations)
}

/// Leva a folha `from` para a posição `to`. Se ela ficar no meio ou ao lado de outro grupo,
/// longe do seu, passa a ser desse grupo.
pub fn move_to(
    pages: &mut Vec<ProjectPage>,
    active: usize,
    from: usize,
    to: usize,
) -> Option<usize> {
    let before = splits(pages);
    let active = pages::move_to(pages, active, from, to)?;
    if splits(pages) > before {
        let beside = if to > 0 { to - 1 } else { 1 };
        Group::of(&pages[beside]).write(&mut pages[to]);
    }
    Some(active)
}

/// Larga a folha `from` na árvore, por cima da linha `at` (depois da última, no fim). Fica no
/// grupo da linha de cima: a seguir a uma folha, ou no princípio de um título.
pub fn drop_at(
    pages: &mut Vec<ProjectPage>,
    active: usize,
    from: usize,
    rows: &[Row],
    at: usize,
) -> Option<usize> {
    let above = at.min(rows.len()).checked_sub(1).map(|i| &rows[i]);
    let (group, position) = match above {
        None => (Group::default(), 0),
        Some(Row::Sheet { page, .. }) => (Group::of(&pages[*page]), page + 1),
        Some(Row::Heading { heading, open, .. }) => {
            let group = match heading {
                Heading::Location(name) => Group::new(name, ""),
                Heading::Function(group) => group.clone(),
            };
            let sheets = sheets_of(pages, heading);
            let (first, last) = (sheets.first()?, sheets.last()?);
            // Num título fechado não se vê onde fica: vai para o fim.
            (group, if *open { *first } else { last + 1 })
        }
    };
    let to = position - usize::from(position > from);
    let moved = to != from;
    if !moved && Group::of(pages.get(from)?) == group {
        return None;
    }
    group.write(&mut pages[from]);
    if moved {
        return pages::move_to(pages, active, from, to);
    }
    Some(active)
}

/// Troca um título com o que está antes (`up`) ou depois, no mesmo nível. `None` se já é o
/// primeiro ou o último.
pub fn shift(
    pages: &mut Vec<ProjectPage>,
    active: usize,
    heading: &Heading,
    up: bool,
) -> Option<usize> {
    fn swap<T>(list: &mut [T], at: usize, up: bool) -> Option<()> {
        let other = if up { at.checked_sub(1)? } else { at + 1 };
        (other < list.len()).then(|| list.swap(at, other))
    }
    let mut order = order(pages.iter());
    let place = |location: &str| order.iter().position(|(l, _)| l == location);
    match heading {
        Heading::Location(name) => {
            let at = place(name)?;
            swap(&mut order, at, up)?;
        }
        Heading::Function(group) => {
            let at = place(&group.location)?;
            let functions = &mut order[at].1;
            let at = functions.iter().position(|f| *f == group.function)?;
            swap(functions, at, up)?;
        }
    }
    Some(arrange(pages, active, &order))
}

#[cfg(test)]
mod tests;
