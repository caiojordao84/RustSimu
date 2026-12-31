//! As TAGs do que entra de uma vez na folha, um bloco pronto ou peças coladas: quais são, quais
//! ficam livres no projeto e o que anda atrás delas.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use crate::editing::circuits::{Circuit, Device};
use crate::editing::properties::{self, Change};
use crate::model::{ProjectPage, SchematicItem};
use crate::project::parts::tag_key;
use crate::sim::fluids;
use crate::sim::timers::{format_timer_seconds, timer_preset_ms};
use crate::symbols::classify_item_role;
use crate::symbols::config::CoilPattern;
use crate::symbols::params;
use crate::symbols::pneu::classe::fluidsim_class_of;
use crate::symbols::pneu::regua;
use crate::symbols::ApparatusRole;

/// Se a TAG da peça é o nome de um aparelho. Uma alimentação ou uma referência de fio tem lá o
/// nome da linha, que se repete de propósito.
pub(super) fn has_own(item: &SchematicItem) -> bool {
    let named = |i| crate::symbols::identity::is_part(i) || i.is_cable() || regua::e_regua(i);
    !item.tag.trim().is_empty() && named(item)
}

/// O atuador com a eletroválvula no próprio desenho.
fn has_own_valve(item: &SchematicItem) -> bool {
    matches!(item.tipo, 10500..=10509 | 10550)
}

/// Se é esta peça que dá a TAG ao aparelho, e por isso uma cópia dela é outro aparelho. Um
/// contacto tem a da bobina. Ficam de fora as peças em que a TAG é um endereço ou se repete de
/// propósito (comando lógico, PLC, GRAFCET) e os bornes, que seguem a contagem da régua deles.
fn names_device(item: &SchematicItem) -> bool {
    // A régua tem a TAG do cilindro.
    if !has_own(item) || item.is_cable() || regua::e_regua(item) {
        return false;
    }
    match classify_item_role(item) {
        ApparatusRole::Terminal => false,
        ApparatusRole::Other => has_own_valve(item) || fluidsim_class_of(item).is_some(),
        role => role.is_independent_apparatus(),
    }
}

pub(super) fn is_timer(item: &SchematicItem) -> bool {
    CoilPattern::from_item(item).is_timer()
}

/// O valor da peça; num temporizador, os segundos.
pub(super) fn value_of(item: &SchematicItem) -> String {
    match is_timer(item) {
        true => format_timer_seconds(timer_preset_ms(&item.pins, &item.value) as f64 / 1000.0),
        false => item.value.trim().to_string(),
    }
}

/// Os campos da peça que guardam a TAG de outro aparelho: as bobinas e os fins de curso de uma
/// peça de ar ou de óleo.
fn link_fields(item: &SchematicItem) -> &'static [usize] {
    if has_own_valve(item) {
        return &[4, 5, 6, 7];
    }
    let class = fluidsim_class_of(item);
    match class.and_then(|c| crate::symbols::pneu::vinculos_da_classe(&c)) {
        Some(_) => &[7, 8],
        None => &[],
    }
}

fn change_tags(item: &mut SchematicItem, change: impl Fn(&str) -> Option<String>) {
    let own = has_own(item);
    // O fim de curso intermédio destes está no texto deles.
    let mid = has_own_valve(item);
    let fields = link_fields(item);
    let set = |text: &mut String| {
        if let Some(new) = change(text) {
            *text = new;
        }
    };
    if own {
        set(&mut item.tag);
    }
    for i in fields {
        set(&mut item.pins[*i]);
    }
    if mid {
        set(&mut item.trailing_str);
    }
    if regua::e_regua(item) {
        for name in params::ruler::NAME {
            if let Some(tag) = item.params.get_mut(name) {
                set(tag);
            }
        }
    }
}

/// Todas as TAGs que a peça escreve: a dela e as dos aparelhos a que está ligada.
fn written(item: &SchematicItem) -> Vec<String> {
    let mut all = Vec::new();
    if has_own(item) {
        all.push(item.tag.clone());
    }
    all.extend(link_fields(item).iter().map(|i| item.pins[*i].clone()));
    if has_own_valve(item) {
        all.push(item.trailing_str.clone());
    }
    all.extend(regua::marcas(item).into_iter().map(|m| m.nome));
    all.retain(|t| !tag_key(t).is_empty());
    all
}

// --- Números ---------------------------------------------------------------------------------------

/// Uma TAG partida à volta do número que muda: `-KM` `1` ``, ou `` `1` `A1` num circuito de ar.
struct Numbered<'a> {
    head: &'a str,
    /// Vazio numa TAG sem número.
    number: &'a str,
    tail: &'a str,
    /// O número é o do circuito, que vai à frente: `1A1`, `1V1` e `1S2` são do mesmo.
    circuit: bool,
}

/// Com `by_circuit`, o número que muda é o do circuito, se o houver: `1S2` passa a `2S2`, e não a
/// `1S3`.
fn split(tag: &str, by_circuit: bool) -> Numbered<'_> {
    let digits = |s: &str| s.bytes().take_while(u8::is_ascii_digit).count();
    // Só conta o que vem depois do último `-`: antes estão o local e a função (`=A1+Q1-KM1`).
    let named = |s: &str| s.chars().any(char::is_alphabetic);
    let start = match tag.rfind('-') {
        Some(i) if named(&tag[i..]) => i + 1,
        _ => 0,
    };
    let lead = tag[start..].find(|c: char| c.is_alphanumeric());
    let start = start + lead.unwrap_or(0);
    let rest = &tag[start..];
    let front = digits(rest);
    // O circuito 0 é o da alimentação (`0Z1`): a segunda bomba é `0P2`, e não `1P1`.
    let supply = rest[..front].bytes().all(|b| b == b'0');
    if by_circuit && front > 0 && front < rest.len() && !supply {
        return Numbered {
            head: &tag[..start],
            number: &rest[..front],
            tail: &rest[front..],
            circuit: true,
        };
    }
    let skip = if front < rest.len() { front } else { 0 };
    let first = rest[skip..].find(|c: char| c.is_ascii_digit());
    let at = start + first.map_or(rest.len(), |i| skip + i);
    let end = at + digits(&tag[at..]);
    Numbered {
        head: &tag[..at],
        number: &tag[at..end],
        tail: &tag[end..],
        circuit: false,
    }
}

impl Numbered<'_> {
    /// O circuito desta TAG, se ela o diz.
    fn circuit_key(&self) -> Option<(String, u64)> {
        self.circuit.then(|| (tag_key(self.head), self.value()))
    }

    /// Um atuador (`1A1`, ou `1.0`) é que faz o circuito: uma cópia dele é outro.
    fn is_actuator(&self) -> bool {
        self.circuit && (self.tail.starts_with(['A', 'a']) || self.tail == ".0")
    }

    /// As TAGs da mesma família mudam juntas. Uma sem número (`MOTOR`) é uma família só dela.
    fn family(&self) -> (bool, bool, String) {
        (self.number.is_empty(), self.circuit, tag_key(self.head))
    }

    /// Uma TAG sem número conta como a primeira.
    fn value(&self) -> u64 {
        self.number.parse().unwrap_or(1)
    }

    fn plus(&self, by: u64) -> String {
        let width = self.number.len();
        let number = self.value() + by;
        format!("{}{number:0width$}{}", self.head, self.tail)
    }
}

/// O que já está no projeto.
struct Taken {
    /// As TAGs que um nome novo não pode ter.
    names: HashSet<String>,
    /// As que obrigam a mudar.
    clash: HashSet<String>,
}

/// Dá a cada TAG de `own` uma que ainda ninguém use, se alguma da família dela estiver ocupada.
/// As da mesma família andam o mesmo: um bloco com `S0` e `S1` colocado segunda vez fica com
/// `S2` e `S3`. De `whole` são os circuitos de ar que mudam de número inteiros; `None` são todos.
fn free_tags(
    own: &[String],
    taken: Taken,
    whole: Option<&HashSet<(String, u64)>>,
) -> HashMap<String, String> {
    let Taken { mut names, clash } = taken;
    let circuits: HashSet<(String, u64)> = (names.iter())
        .filter_map(|t| split(t, true).circuit_key())
        .collect();
    let moves = |circuit: &(String, u64)| whole.is_none_or(|w| w.contains(circuit));
    let by_circuit = |tag: &str| split(tag, true).circuit_key().is_some_and(|c| moves(&c));
    let mut families: BTreeMap<(bool, bool, String), Vec<&String>> = BTreeMap::new();
    for tag in own {
        let family = split(tag, by_circuit(tag)).family();
        families.entry(family).or_default().push(tag);
    }
    let mut out: HashMap<String, String> = HashMap::new();
    for ((_, circuit, head), tags) in families {
        let busy = |by: u64| {
            tags.iter().any(|tag| {
                let tag = split(tag, circuit);
                // Um circuito novo não se mistura com um que já exista.
                let mixed = circuit && circuits.contains(&(head.clone(), tag.value() + by));
                mixed || names.contains(&tag_key(&tag.plus(by)))
            })
        };
        let by = match tags.iter().any(|t| clash.contains(&tag_key(t))) {
            true => (1..100_000).find(|by| !busy(*by)).unwrap_or(0),
            false => 0,
        };
        for tag in tags {
            let new = match by {
                0 => tag.clone(),
                by => split(tag, circuit).plus(by),
            };
            names.insert(tag_key(&new));
            out.insert(tag_key(tag), new);
        }
    }
    out
}

/// As TAGs de `tags`, cada uma só uma vez.
fn distinct(tags: impl Iterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    tags.filter(|tag| seen.insert(tag_key(tag))).collect()
}

/// As TAGs e os valores que o bloco vai ter na folha, por aparelho.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Filling {
    /// Pela TAG do bloco, como [`tag_key`] a compara.
    tags: HashMap<String, String>,
    /// Só os que mudaram: o valor que estava e o novo.
    values: HashMap<String, (String, String)>,
}

impl Filling {
    /// TAGs que ainda ninguém usa em `pages`.
    pub fn free(circuit: &Circuit, pages: &[ProjectPage]) -> Self {
        let items = pages.iter().flat_map(|p| &p.doc.items);
        let names: HashSet<String> = items.flat_map(written).map(|t| tag_key(&t)).collect();
        let own = distinct(circuit.doc.items.iter().flat_map(written));
        let clash = names.clone();
        Self {
            tags: free_tags(&own, Taken { names, clash }, None),
            values: HashMap::new(),
        }
    }

    /// As TAGs que mudam ao colar `pieces`: as dos aparelhos que o projeto já tem. O que obedece
    /// a um que não veio com ele (um contacto sem a bobina) não está cá, e fica como estava.
    pub(super) fn for_copies(pieces: &[SchematicItem], pages: &[ProjectPage]) -> Self {
        let items = || pages.iter().flat_map(|p| &p.doc.items);
        let devices = |i: &&SchematicItem| names_device(i);
        // Uma régua que vem com o cilindro traz os sensores dela.
        let marks = |items: &[SchematicItem]| -> Vec<String> {
            let with_cylinder =
                |i: &&SchematicItem| regua::e_regua(i) && regua::cilindro_de(items, i).is_some();
            let rulers = items.iter().filter(with_cylinder);
            rulers.flat_map(regua::marcas).map(|m| m.nome).collect()
        };
        let named = pieces.iter().filter(devices).map(|i| i.tag.clone());
        let own = distinct(named.chain(marks(pieces)));
        let own_keys: HashSet<String> = own.iter().map(|t| tag_key(t)).collect();
        // Uma TAG que as cópias continuam a escrever também não serve a um aparelho novo.
        let kept = (pieces.iter().flat_map(written)).filter(|t| !own_keys.contains(&tag_key(t)));
        let taken = Taken {
            names: (items().flat_map(written).chain(kept))
                .map(|t| tag_key(&t))
                .collect(),
            // Os contactos que ficaram para trás não obrigam a mudar a bobina que se cortou.
            clash: (items().filter(devices).map(|i| i.tag.clone()))
                .chain(pages.iter().flat_map(|p| marks(&p.doc.items)))
                .map(|t| tag_key(&t))
                .collect(),
        };
        // Um fim de curso copiado sozinho é mais um do mesmo circuito.
        let whole: HashSet<(String, u64)> = (own.iter())
            .map(|t| split(t, true))
            .filter(Numbered::is_actuator)
            .filter_map(|t| t.circuit_key())
            .collect();
        let mut tags = free_tags(&own, taken, Some(&whole));
        tags.retain(|old, new| tag_key(new) != *old);
        Self {
            tags,
            values: HashMap::new(),
        }
    }

    /// Muda as TAGs que a peça escreve; `true` se a dela foi uma delas.
    pub(super) fn rename(&self, item: &mut SchematicItem) -> bool {
        let before = tag_key(&item.tag);
        change_tags(item, |tag| {
            let new = self.tags.get(&tag_key(tag))?;
            // `1V1` e `-1V1` são o mesmo aparelho, e cada peça continua a escrevê-lo à maneira dela.
            Some(
                match tag.trim().starts_with('-') && !new.starts_with(['-', '=', '+']) {
                    true => format!("-{new}"),
                    false => new.clone(),
                },
            )
        });
        tag_key(&item.tag) != before
    }

    /// Outra vez o mesmo bloco: os mesmos valores, com TAGs que ainda ninguém usa.
    pub fn again(&self, circuit: &Circuit, pages: &[ProjectPage]) -> Self {
        Self {
            values: self.values.clone(),
            ..Self::free(circuit, pages)
        }
    }

    /// As TAGs do bloco, sem mexer nos valores.
    pub fn with_saved_tags(&self) -> Self {
        Self {
            tags: HashMap::new(),
            values: self.values.clone(),
        }
    }

    /// A TAG nova do aparelho que no bloco é `tag`.
    pub fn tag<'a>(&'a self, tag: &'a str) -> &'a str {
        self.tags.get(&tag_key(tag)).map_or(tag, String::as_str)
    }

    /// Vazia, volta à do bloco.
    pub fn set_tag(&mut self, tag: &str, to: &str) {
        let to = match to.trim() {
            "" => tag.trim(),
            to => to,
        };
        self.tags.insert(tag_key(tag), to.to_string());
    }

    pub fn set_value(&mut self, device: &Device, to: &str) {
        let change = (device.value.clone(), to.trim().to_string());
        self.values.insert(tag_key(&device.tag), change);
    }

    pub fn value<'a>(&'a self, device: &'a Device) -> &'a str {
        let changed = self.values.get(&tag_key(&device.tag));
        changed.map_or(&device.value, |(_, to)| to)
    }

    pub(super) fn dress(&self, mut item: SchematicItem) -> SchematicItem {
        if let Some((from, to)) = self.values.get(&tag_key(&item.tag)) {
            // Uma peça do aparelho com outro valor (o de um contacto) não é a que se mudou.
            if has_own(&item) && value_of(&item) == *from {
                match is_timer(&item) {
                    true => {
                        if let Ok(seconds) = to.replace(',', ".").parse::<f64>() {
                            properties::apply(&mut item, Change::TimerSeconds(seconds));
                        }
                    }
                    false => item.value = to.clone(),
                }
            }
        }
        self.rename(&mut item);
        // O número de um fio é do projeto de onde veio.
        if item.is_conductor() && item.tag.trim().parse::<u32>().is_ok() {
            item.tag.clear();
        }
        item
    }

    pub(super) fn renamed(&self, tags: BTreeSet<String>) -> BTreeSet<String> {
        tags.iter().map(|t| tag_key(self.tag(t))).collect()
    }
}

// --- Ligações que se deduzem das TAGs --------------------------------------------------------------

/// Por peça, as TAGs das bobinas ou dos fins de curso que o programa lhe liga sem estarem
/// escritas nela.
pub(super) type Deduced = BTreeMap<i32, [BTreeSet<String>; 2]>;

pub(super) fn deduced(pages: &[ProjectPage], page: usize) -> Deduced {
    fluids::deduced_links(pages, page)
}

/// Escreve nas propriedades as ligações de `wanted` que já não se deduzem.
pub(super) fn keep(pages: &mut [ProjectPage], page: usize, wanted: &Deduced) {
    let now = deduced(pages, page);
    let Some(target) = pages.get_mut(page) else {
        return;
    };
    for item in &mut target.doc.items {
        let Some(links) = wanted.get(&item.id) else {
            continue;
        };
        let lost = links.iter().any(|l| !l.is_empty()) && now.get(&item.id) != Some(links);
        if lost {
            let first = |side: usize| links[side].first().cloned().unwrap_or_default();
            item.set_fluid_links(&first(0), &first(1));
        }
    }
}

#[cfg(test)]
mod tests;
