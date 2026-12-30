//! Blocos prontos: circuitos guardados, como uma partida direta, que se colocam na folha de uma
//! vez, já ligados e com TAGs que o projeto ainda não tem.
//!
//! Um bloco é um projeto de uma folha com um cartão (`[block]`: nome, grupo e descrição), e por
//! isso o ficheiro dele também se abre como projeto. Os do utilizador ficam numa pasta do
//! programa ([`Shelf`]); os do programa fazem-se em [`gallery`].

mod gallery;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::path::Path;
use std::sync::Arc;

use serde::{Deserialize, Serialize};

use crate::base::shelf::Kept;
use crate::editing::align::{self, Link};
use crate::editing::tags;
use crate::library::LibraryPart;
use crate::model::parts_list::PartsList;
use crate::model::{ProjectDocument, ProjectPage, SchematicDocument, SchematicItem};
use crate::project::parts::{self, tag_key};
use crate::sim::graph::{item_pin_points, point_on_segment};
use crate::symbols::identity::item_bounds;
use crate::text::failure::Failure;
use crate::text::i18n::AppLanguage;

pub use crate::editing::tags::Filling;
pub use gallery::gallery;

pub type Shelf = crate::base::shelf::Shelf<Circuit>;

type Point = (i32, i32);

/// Passo da grelha.
const STEP: i32 = 3;
/// Onde começa o desenho no ficheiro do bloco, para se ler bem quando se abre como projeto.
const HOME: i32 = 24;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Card {
    #[serde(default)]
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub group: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Circuit {
    pub card: Card,
    pub doc: SchematicDocument,
    /// Os dados da lista de peças que os aparelhos do bloco já tinham.
    pub parts: PartsList,
}

/// Um aparelho do bloco, como se mostra na lista.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Device {
    pub tag: String,
    pub name: String,
    /// O que se pode mudar ao colocar; de um temporizador, o tempo.
    pub value: String,
    /// O valor são segundos.
    pub seconds: bool,
}

/// O que ficou na folha.
#[derive(Debug, Default)]
pub struct Placed {
    pub ids: Vec<i32>,
    /// Os fios que o ligaram ao que já lá estava.
    pub links: Vec<Link>,
}

/// Os pontos onde uma peça ou um fio se liga.
fn ends(item: &SchematicItem) -> Vec<Point> {
    match item.is_wire() {
        true => vec![(item.x1, item.y1), (item.x2, item.y2)],
        false => item_pin_points(item),
    }
}

fn union(items: &[SchematicItem]) -> Option<(i32, i32, i32, i32)> {
    let boxes = items.iter().map(|item| match item.is_wire() {
        // A folga que um fio tem para se lhe tocar não conta para o tamanho do bloco.
        true => (
            item.x1.min(item.x2),
            item.y1.min(item.y2),
            item.x1.max(item.x2),
            item.y1.max(item.y2),
        ),
        false => item_bounds(item),
    });
    boxes.reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))
}

fn shift(items: &mut [SchematicItem], dx: i32, dy: i32) {
    let all = items.iter().map(|i| i.id).collect();
    crate::editing::drag::DragAttachments::only(all).translate(items, dx, dy);
}

/// Se o nó une mesmo alguma coisa: três pontas, ou uma ponta a meio de um fio.
fn joins(items: &[&SchematicItem], at: Point) -> bool {
    let branches = items.iter().map(|i| {
        if i.is_wire() {
            match ends(i).contains(&at) {
                true => 1,
                false if point_on_segment(at.0, at.1, i.x1, i.y1, i.x2, i.y2) => 2,
                false => 0,
            }
        } else if i.is_junction() || i.is_graphic() {
            0
        } else {
            ends(i).iter().filter(|p| **p == at).count()
        }
    });
    branches.sum::<usize>() > 2
}

impl Circuit {
    /// Faz um bloco das peças escolhidas da folha `page`. `None` se não há nada para guardar.
    pub fn from_selection(
        card: Card,
        pages: &[ProjectPage],
        page: usize,
        chosen: &HashSet<i32>,
        list: &PartsList,
    ) -> Option<Self> {
        let from = &pages.get(page)?.doc;
        // Uma tabela de peças é do projeto; o que as folhas calculam não vai no bloco.
        let picked = |i: &&SchematicItem| chosen.contains(&i.id) && !i.is_parts_table();
        let picked: Vec<&SchematicItem> = from.items.iter().filter(picked).collect();
        // Os nós vão com os fios que unem, tenham sido escolhidos ou não.
        let dot = |i: &SchematicItem| i.is_junction() && i.tipo == 4001;
        let mut items: Vec<SchematicItem> = (from.items.iter())
            .filter(|i| match dot(i) {
                true => joins(&picked, (i.x1, i.y1)),
                false => picked.iter().any(|p| p.id == i.id),
            })
            .cloned()
            .collect();
        if items.iter().all(dot) {
            return None;
        }
        for (id, item) in (1..).zip(&mut items) {
            item.id = id;
            item.qet_uuid = None;
        }
        let (x, y, _, _) = union(&items)?;
        let to_home = |v: i32| (HOME - v).div_euclid(2 * STEP) * 2 * STEP;
        shift(&mut items, to_home(x), to_home(y));
        let mut parts = PartsList {
            currency: list.currency.clone(),
            ..Default::default()
        };
        for item in &items {
            let key = parts::device_key(item, items.iter());
            if let Some((key, data)) = key.and_then(|k| Some((k.clone(), list.entries.get(&k)?))) {
                parts.entries.insert(key, data.clone());
            }
        }
        Some(Self::made(card, from, items, parts))
    }

    fn made(
        card: Card,
        from: &SchematicDocument,
        items: Vec<SchematicItem>,
        parts: PartsList,
    ) -> Self {
        let mut doc = SchematicDocument {
            items,
            settings: from.settings.clone(),
            ..Default::default()
        };
        doc.title_block.title = card.name.clone();
        Self { card, doc, parts }
    }

    fn pages(&self) -> Vec<ProjectPage> {
        vec![ProjectPage::new(1, &self.card.name, self.doc.clone())]
    }

    /// O separador da biblioteca onde se procura: 2 com óleo, 1 com ar, 0 só elétrico.
    pub fn domain(&self) -> u8 {
        let parts: Vec<LibraryPart> = (self.doc.items.iter())
            .filter_map(LibraryPart::of)
            .collect();
        let has = |domain: &u8| parts.iter().any(|p| p.in_domain(*domain));
        [2, 1].into_iter().find(has).unwrap_or(0)
    }

    /// Com o nome, o grupo e a descrição na língua do utilizador; só para os do programa.
    pub fn localized(&self, lang: AppLanguage) -> Self {
        let mut own = self.clone();
        own.set_name(lang.tr(&self.card.name).to_string());
        own.card.group = lang.tr(&self.card.group).to_string();
        own.card.description = lang.tr(&self.card.description).to_string();
        own
    }

    /// O desenho com as TAGs e os valores de `filling`, para o mostrar antes de o colocar.
    pub fn dressed(&self, filling: &Filling) -> SchematicDocument {
        let mut doc = self.doc.clone();
        for item in &mut doc.items {
            *item = filling.dress(item.clone());
        }
        doc
    }

    /// Caixa do desenho, em unidades da folha.
    pub fn bounds(&self) -> (i32, i32, i32, i32) {
        union(&self.doc.items).unwrap_or_default()
    }

    /// O ponto que fica debaixo do rato: a primeira ligação a contar de cima e da esquerda.
    fn anchor(&self) -> Point {
        let points = self.doc.items.iter().flat_map(ends);
        let first = points.min_by_key(|p| (p.1, p.0));
        let (x, y, _, _) = self.bounds();
        first.unwrap_or((x, y))
    }

    /// Onde pôr o bloco para ficar com a âncora em `at` sem sair da moldura da folha, se nela
    /// couber.
    pub fn settle(&self, sheet: (f32, f32), at: Point) -> Point {
        let (anchor, area) = (self.anchor(), self.bounds());
        let within = |at: i32, anchor: i32, low: i32, high: i32, size: f32| {
            let frame = crate::sheet::title_block::FRAME as i32;
            let first = frame - (low - anchor).div_euclid(STEP) * STEP;
            let after = -(anchor - high).div_euclid(STEP) * STEP;
            let last = (size as i32 - frame - after).div_euclid(STEP) * STEP;
            match first <= last {
                true => at.clamp(first, last),
                false => at,
            }
        };
        (
            within(at.0, anchor.0, area.0, area.2, sheet.0),
            within(at.1, anchor.1, area.1, area.3, sheet.1),
        )
    }

    /// A caixa que o bloco ocupa com a âncora em `at`.
    pub fn area_at(&self, at: Point) -> (i32, i32, i32, i32) {
        let (anchor, area) = (self.anchor(), self.bounds());
        let (dx, dy) = (at.0 - anchor.0, at.1 - anchor.1);
        (area.0 + dx, area.1 + dy, area.2 + dx, area.3 + dy)
    }

    /// Os aparelhos do bloco, por ordem de TAG, cada um com o nome da peça principal.
    pub fn devices(&self, lang: AppLanguage) -> Vec<Device> {
        let mut seen: HashMap<String, (u8, Device)> = HashMap::new();
        for item in self.doc.items.iter().filter(|i| tags::has_own(i)) {
            let rank = parts::priority(item);
            let device = Device {
                tag: item.tag.trim().to_string(),
                name: match item.is_cable() {
                    true => lang.tr("Cabo").to_string(),
                    false => lang.part_name(item),
                },
                value: tags::value_of(item),
                seconds: tags::is_timer(item),
            };
            match seen.get_mut(&tag_key(&item.tag)) {
                Some(known) if known.0 <= rank => {}
                Some(known) => *known = (rank, device),
                None => {
                    seen.insert(tag_key(&item.tag), (rank, device));
                }
            }
        }
        let mut all: Vec<Device> = seen.into_values().map(|(_, d)| d).collect();
        all.sort_by(|a, b| crate::base::order::natural_cmp(&tag_key(&a.tag), &tag_key(&b.tag)));
        all
    }

    /// Põe o desenho na folha com a âncora em `at` e liga-o ao que lá está. Com `connect`
    /// desligado não traça fios para as peças em linha.
    fn drop_on(
        &self,
        doc: &mut SchematicDocument,
        mut items: Vec<SchematicItem>,
        at: Point,
        connect: bool,
    ) -> Placed {
        let anchor = self.anchor();
        shift(&mut items, at.0 - anchor.0, at.1 - anchor.1);
        let mut groups: HashMap<u32, u32> = HashMap::new();
        let known = doc.items.iter().filter_map(|i| i.group_id).max();
        let first = known.unwrap_or(0) + 1;
        let mut ids = Vec::new();
        for (id, item) in (doc.next_id()..).zip(&mut items) {
            item.id = id;
            item.group_id = item.group_id.map(|old| {
                let next = first + groups.len() as u32;
                *groups.entry(old).or_insert(next)
            });
            ids.push(id);
        }
        let own: HashSet<Point> = items.iter().flat_map(ends).collect();
        // Uma ponta a meio de um fio do outro lado fica ligada: falta o nó que o mostra.
        let mut dots: BTreeSet<Point> = BTreeSet::new();
        let on = |items: &[SchematicItem], p: &Point| {
            crate::project::wires::needs_junction(items, p.0, p.1)
        };
        dots.extend(own.iter().filter(|p| on(&doc.items, p)));
        let theirs = doc.items.iter().filter(|i| !i.is_graphic()).flat_map(ends);
        dots.extend(theirs.filter(|p| on(&items, p)));
        doc.items.extend(items);
        for (x, y) in dots {
            if crate::project::wires::needs_junction(&doc.items, x, y) {
                ids.push(crate::editing::place_junction(doc, (x, y)));
            }
        }
        let mut links = Vec::new();
        for id in ids.iter().copied().filter(|_| connect) {
            // Dentro do bloco fica como se guardou: só se liga ao que está de fora.
            let outward = |l: &Link| own.contains(&l.from) != own.contains(&l.to);
            for link in align::links(&doc.items, id).into_iter().filter(outward) {
                crate::editing::draw_wire(doc, link.tipo, link.from, link.to, true);
                links.push(link);
            }
        }
        doc.sim.invalidate_cache();
        Placed { ids, links }
    }

    /// Os fios que [`Circuit::place`] ia traçar em `doc`, uma cópia da folha.
    pub fn preview(&self, mut doc: SchematicDocument, at: Point, connect: bool) -> Vec<Link> {
        if !connect {
            return Vec::new();
        }
        self.drop_on(&mut doc, self.doc.items.clone(), at, connect)
            .links
    }

    /// Coloca o bloco na folha `page` com a âncora em `at`, com as TAGs e os valores de `filling`.
    pub fn place(
        &self,
        pages: &mut [ProjectPage],
        page: usize,
        filling: &Filling,
        at: Point,
        connect: bool,
    ) -> Placed {
        // As ligações que se deduzem das TAGs (`1V1` com `1Y1`) têm de continuar as mesmas.
        let inside = tags::deduced(&self.pages(), 0);
        let before = tags::deduced(pages, page);
        let items: Vec<SchematicItem> = (self.doc.items.iter().cloned())
            .map(|item| filling.dress(item))
            .collect();
        let Some(target) = pages.get_mut(page) else {
            return Placed::default();
        };
        let placed = self.drop_on(&mut target.doc, items, at, connect);
        let mut wanted = before;
        for (old, new) in self.doc.items.iter().zip(&placed.ids) {
            if let Some(links) = inside.get(&old.id) {
                wanted.insert(*new, links.clone().map(|tags| filling.renamed(tags)));
            }
        }
        tags::keep(pages, page, &wanted);
        placed
    }

    /// Junta ao projeto os dados das peças que o bloco trouxe e ele ainda não tem.
    pub fn share_parts(&self, list: &mut PartsList, filling: &Filling) {
        let known = &self.parts.entries;
        let items: Vec<SchematicItem> = (self.doc.items.iter().cloned())
            .map(|item| filling.dress(item))
            .collect();
        for (old, new) in self.doc.items.iter().zip(&items) {
            let key = |item: &SchematicItem, all: &[SchematicItem]| {
                parts::device_key(item, all.iter()).filter(|k| !k.is_empty())
            };
            let (Some(old), Some(new)) = (key(old, &self.doc.items), key(new, &items)) else {
                continue;
            };
            // Com outro valor já é outra peça.
            if let Some(data) = known.get(&old).filter(|_| old == new) {
                list.entries.entry(new).or_insert_with(|| data.clone());
            }
        }
    }
}

// --- O ficheiro ------------------------------------------------------------------------------------

/// O cartão, como está no ficheiro.
#[derive(Default, Serialize, Deserialize)]
struct Labelled {
    #[serde(default)]
    block: Card,
}

impl Kept for Circuit {
    const STEM: &'static str = "bloco";

    fn name(&self) -> &str {
        &self.card.name
    }

    fn set_name(&mut self, name: String) {
        self.doc.title_block.title = name.clone();
        self.card.name = name;
    }

    /// Lê um bloco; qualquer projeto serve, e dele fica a primeira folha com peças.
    fn read(path: &Path) -> Result<Self, Failure> {
        let project = crate::files::io::load_project(path)?;
        let text = crate::base::disk::read(path)?;
        let card = (std::str::from_utf8(&text).ok())
            .and_then(|text| toml::from_str::<Labelled>(text).ok())
            .unwrap_or_default()
            .block;
        let parts = project.parts;
        let page = (project.pages.into_iter()).find(|p| !p.doc.items.is_empty());
        let page = page.ok_or_else(|| crate::failure!("O bloco não tem peças."))?;
        let items = page.doc.items.clone();
        Ok(Self::made(card, &page.doc, items, parts))
    }

    fn write(&self, path: &Path) -> Result<(), Failure> {
        let mut project = ProjectDocument::new(self.pages(), 0);
        project.parts = self.parts.clone();
        let text = |e| crate::failure!("Falha ao gerar o conteúdo TOML: {}"; e);
        let card = Labelled {
            block: self.card.clone(),
        };
        let content = format!(
            "{}\n{}",
            toml::to_string_pretty(&project).map_err(text)?,
            toml::to_string_pretty(&card).map_err(text)?
        );
        crate::base::paths::atomic_write(path, content)
    }
}

/// Os grupos dos blocos de `shelf`, para sugerir ao guardar outro.
pub fn groups(shelf: &Shelf) -> Vec<String> {
    let named = shelf.iter().map(|c| c.card.group.trim().to_string());
    let all: BTreeSet<String> = named.filter(|g| !g.is_empty()).collect();
    all.into_iter().collect()
}

/// Um bloco partilhado entre a biblioteca e a ferramenta.
pub type Ready = Arc<Circuit>;

#[cfg(test)]
mod tests;
