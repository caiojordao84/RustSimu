//! A bancada de ensaio dos circuitos de ar e de óleo.

use std::path::Path;

use rustsimu_core::files::io;
use rustsimu_core::model::{ProjectPage, SchematicDocument, SchematicItem, TUBO};
use rustsimu_core::sim::{is_item_manual, step_simulation_pages};
use rustsimu_core::symbols::dictionary::global_concept_dictionary;
use rustsimu_core::symbols::find_symbol_ref;
use rustsimu_core::symbols::pneu::valvula::ConfigValvula;
use rustsimu_core::symbols::pneu::{hidraulica as h, qet_hidraulico, svg_v1_classe};

pub const TICK_MS: u64 = 100;

pub const CONTACT_NO: i32 = 7000;

pub const LAMP: i32 = 9008;

pub const SWITCH: i32 = 8008;

pub const SOLENOID: i32 = 9003;

/// Bancada de ensaio: folhas que se montam por nome de peça e se simulam passo a passo. As
/// funções com `_on` recebem a folha; as outras trabalham na primeira.
pub struct Bench {
    pub pages: Vec<ProjectPage>,
}

impl Bench {
    pub fn new(sheets: usize) -> Self {
        let pages = (1..=sheets)
            .map(|n| ProjectPage::new(n, format!("Folha {n}"), SchematicDocument::default()))
            .collect();
        Self { pages }
    }

    pub fn doc(&mut self, sheet: usize) -> &mut SchematicDocument {
        &mut self.pages[sheet].doc
    }

    /// Peça de fluidos, com os vínculos elétricos escritos no painel.
    pub fn part_on(
        &mut self,
        sheet: usize,
        class: &str,
        tag: &str,
        at: (i32, i32),
        links: [&str; 2],
    ) {
        let concept = global_concept_dictionary()
            .get_by_fluidsim_class(class)
            .unwrap_or_else(|| panic!("classe {class} sem conceito"));
        let doc = self.doc(sheet);
        let mut item = SchematicItem::new_wire(doc.next_id(), 20000, at.0, at.1, at.0, at.1);
        item.tag = tag.into();
        item.value = h::peca_da_classe(class)
            .map_or("", |p| p.valor_inicial)
            .into();
        item.qet_type = Some(class.into());
        item.symbol_id = Some(class.into());
        item.concept_id = Some(concept.concept_id.clone());
        item.set_fluid_links(links[0], links[1]);
        doc.items.push(item);
    }

    pub fn part(&mut self, class: &str, tag: &str, at: (i32, i32)) {
        self.part_on(0, class, tag, at, ["", ""]);
    }

    pub fn native(&mut self, tipo: i32, tag: &str, at: (i32, i32)) -> i32 {
        let doc = self.doc(0);
        let id = doc.next_id();
        let mut item = find_symbol_ref(tipo)
            .unwrap()
            .instantiate(id, at.0, at.1, 0);
        item.tag = tag.into();
        doc.items.push(item);
        id
    }

    /// Válvula configurável, como a biblioteca a coloca.
    pub fn valve(&mut self, cfg: &ConfigValvula, tag: &str, at: (i32, i32), links: [&str; 2]) {
        let doc = self.doc(0);
        let mut item = SchematicItem::new_symbol(doc.next_id(), 20000, at.0, at.1, tag);
        item.qet_type = Some(cfg.codigo());
        item.symbol_id = Some(cfg.codigo());
        item.set_fluid_links(links[0], links[1]);
        doc.items.push(item);
    }

    pub fn set_value(&mut self, tag: &str, value: &str) {
        for item in self.pages.iter_mut().flat_map(|p| &mut p.doc.items) {
            if item.tag == tag {
                item.value = value.into();
            }
        }
    }

    pub fn port_on(&self, sheet: usize, tag: &str, port: &str) -> (i32, i32) {
        let items = &self.pages[sheet].doc.items;
        let item = items.iter().find(|i| i.tag == tag).expect(tag);
        if let Some(sym) = find_symbol_ref(item.tipo) {
            let mut pins = sym.world_pins(item).into_iter();
            return pins.find(|p| p.1 == port).expect(port).2;
        }
        if let Some(Ok(symbol)) = qet_hidraulico::simbolo_do_item(item) {
            let n = symbol.vias.iter().position(|v| *v == port).expect(port);
            return rustsimu_core::sim::graph::item_pin_points(item)[n];
        }
        let (_, ports) = svg_v1_classe(item.symbol_id_or_slug().unwrap(), false).unwrap();
        let p = ports
            .iter()
            .find(|p| p.nome == port)
            .unwrap_or_else(|| panic!("{tag} sem via {port}: {ports:?}"));
        (item.x1 + p.x, item.y1 + p.y)
    }

    pub fn port(&self, tag: &str, port: &str) -> (i32, i32) {
        self.port_on(0, tag, port)
    }

    /// Símbolo hidráulico do QElectroTech, tal como a biblioteca o coloca.
    pub fn qet(&mut self, slug: &str, tag: &str, at: (i32, i32), link: &str) {
        let el = rustsimu_core::symbols::canonical::global_dictionary()
            .unwrap()
            .get(slug)
            .expect(slug);
        let doc = self.doc(0);
        let mut item = SchematicItem::new_wire(doc.next_id(), 0, at.0, at.1, 0, 0);
        item.tag = tag.into();
        item.qet_type = Some(el.slug.clone());
        item.symbol_id = Some(el.id.clone());
        item.set_fluid_links(link, "");
        doc.items.push(item);
    }

    pub fn tube_on(&mut self, sheet: usize, from: (&str, &str), to: (&str, &str)) {
        let a = self.port_on(sheet, from.0, from.1);
        let b = self.port_on(sheet, to.0, to.1);
        let doc = self.doc(sheet);
        let id = doc.next_id();
        doc.items
            .push(SchematicItem::new_wire(id, TUBO, a.0, a.1, b.0, b.1));
    }

    /// Tubo na primeira folha, de óleo ou de ar. Devolve o seu número.
    pub fn tube(&mut self, from: (&str, &str), to: (&str, &str), oil: bool) -> i32 {
        self.tube_on(0, from, to);
        let tube = self.doc(0).items.last_mut().unwrap();
        tube.subvariant = i32::from(oil);
        tube.id
    }

    /// Ramo de 24 V com um contacto em série com uma carga, à distância `x`.
    pub fn branch_on(&mut self, sheet: usize, x: i32, contact: (i32, &str), load: (i32, &str)) {
        let doc = self.doc(sheet);
        for (tipo, tag, y) in [
            (3008, "", 600),
            (contact.0, contact.1, 606),
            (load.0, load.1, 624),
            (3009, "", 642),
        ] {
            let mut item = SchematicItem::new_wire(doc.next_id(), tipo, x, y, 0, 0);
            item.tag = tag.into();
            doc.items.push(item);
        }
        for (a, b) in [(600, 606), (618, 624), (636, 642)] {
            let id = doc.next_id();
            doc.items
                .push(SchematicItem::new_wire(id, 4000, x, a, x, b));
        }
    }

    pub fn branch(&mut self, x: i32, contact: (i32, &str), load: (i32, &str)) {
        self.branch_on(0, x, contact, load);
    }

    pub fn switch(&mut self, tag: &str, on: bool) {
        let mut found = false;
        for page in &mut self.pages {
            let ids: Vec<i32> = page
                .doc
                .items
                .iter()
                .filter(|i| i.tag == tag && is_item_manual(i))
                .map(|i| i.id)
                .collect();
            for id in ids {
                page.doc.sim.get_mut(id).manual_latched = on;
                found = true;
            }
        }
        assert!(found, "{tag} não é um comando manual");
    }

    pub fn run(&mut self, ticks: usize) {
        for _ in 0..ticks {
            step_simulation_pages(&mut self.pages, TICK_MS);
        }
    }

    pub fn id_of(&self, tag: &str) -> (usize, i32) {
        self.pages
            .iter()
            .enumerate()
            .find_map(|(n, p)| {
                let item = p.doc.items.iter().find(|i| i.tag == tag)?;
                Some((n, item.id))
            })
            .expect(tag)
    }

    pub fn active(&self, tag: &str) -> bool {
        let (sheet, id) = self.id_of(tag);
        self.pages[sheet].doc.sim.is_active(id)
    }

    /// Curso do cilindro, de 0 a 1000.
    pub fn stroke(&self, tag: &str) -> u64 {
        let (sheet, id) = self.id_of(tag);
        self.pages[sheet].doc.sim.get(id).timer_elapsed_ms
    }

    pub fn run_until(&mut self, what: &str, limit: usize, done: impl Fn(&Self) -> bool) {
        for _ in 0..limit {
            if done(self) {
                return;
            }
            self.run(1);
        }
        panic!("não aconteceu em {limit} passos: {what}");
    }
}

/// `name` a partir da pasta do núcleo.
pub fn example(name: &str) -> Bench {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join(name);
    Bench {
        pages: io::load_project(&path).unwrap().pages,
    }
}

pub fn press(b: &mut Bench, valve: &str, links: [&str; 2], cylinder_links: [&str; 2]) {
    bancada_de_oleo(b, valve, links, h::CILINDRO_DUPLO, cylinder_links);
}

pub fn bancada_de_oleo(
    b: &mut Bench,
    valve: &str,
    links: [&str; 2],
    carga: &str,
    vinculos: [&str; 2],
) {
    b.part_on(0, h::RESERVATORIO, "T1", (0, 200), ["", ""]);
    b.part_on(0, h::RESERVATORIO, "T2", (90, 203), ["", ""]);
    b.part_on(0, h::RESERVATORIO, "T3", (150, 209), ["", ""]);
    b.part_on(0, h::BOMBA, "P1", (0, 150), ["", ""]);
    b.part_on(0, h::LIMITADORA, "V9", (90, 153), ["", ""]);
    b.part_on(0, valve, "1V1", (60, 84), links);
    b.part_on(0, carga, "1A1", (63, 12), vinculos);
    b.tube_on(0, ("P1", "S"), ("T1", "T"));
    b.tube_on(0, ("V9", "T"), ("T2", "T"));
    b.tube_on(0, ("1V1", "T"), ("T3", "T"));
    b.tube_on(0, ("P1", "P"), ("V9", "P"));
    b.tube_on(0, ("P1", "P"), ("1V1", "P"));
    b.tube_on(0, ("1V1", "A"), ("1A1", "A"));
    b.tube_on(0, ("1V1", "B"), ("1A1", "B"));
}
