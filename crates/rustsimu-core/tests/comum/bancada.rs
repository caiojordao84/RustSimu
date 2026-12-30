//! A bancada de ensaio: monta um circuito pequeno, dá-lhe o estímulo, deixa passar o tempo e mede.
//!
//! O valor esperado escreve-se no teste, com a sua margem, e vem de uma conta feita à parte.

use std::path::Path;

use rustsimu_core::editing::place_part_wired;
use rustsimu_core::editing::properties::{self, Change};
use rustsimu_core::files::io;
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{Potential, ProjectPage, SchematicDocument, SchematicItem, TUBO};
use rustsimu_core::sim::{
    is_item_manual, press_component_on_sim, release_component_on_sim, step_simulation_pages,
};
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
    /// Quanto dura cada passo da simulação.
    pub tick_ms: u64,
}

impl Bench {
    pub fn new(sheets: usize) -> Self {
        let pages = (1..=sheets)
            .map(|n| ProjectPage::new(n, format!("Folha {n}"), SchematicDocument::default()))
            .collect();
        Self::of(pages)
    }

    pub fn of(pages: Vec<ProjectPage>) -> Self {
        Self {
            pages,
            tick_ms: TICK_MS,
        }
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
        // Como se desenhavam as peças de antes de terem ajustes.
        item.value = match class {
            h::BOMBA => "10 l/min",
            h::ACUMULADOR => "1 l 30 bar",
            h::LIMITADORA => "50 bar",
            h::PRESSOSTATO => "40 bar",
            h::REGULADORA | h::REGULADORA_RETENCAO => "5 l/min",
            h::CILINDRO_DUPLO | h::CILINDRO_SIMPLES => "40/25x200 30 bar",
            h::MOTOR => "10 cm3 30 bar",
            _ => "",
        }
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
        // Os ajustes de uma peça podem mudar-lhe o desenho, e com ele as vias.
        let class = item.symbol_id_or_slug().unwrap();
        let drawing = rustsimu_core::symbols::pneu::valvulas_fixas::desenho_da_peca(item, class);
        let (_, ports) = svg_v1_classe(&drawing, false).unwrap();
        let n = ports
            .iter()
            .position(|p| p.nome == port)
            .unwrap_or_else(|| panic!("{tag} sem via {port}: {ports:?}"));
        rustsimu_core::sim::graph::item_pin_points(item)[n]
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
            step_simulation_pages(&mut self.pages, self.tick_ms);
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

    /// Peça da biblioteca, pelo código dela, como se coloca no programa.
    pub fn put(&mut self, part: &LibraryPart, tag: &str, at: (i32, i32), orientation: i32) {
        let doc = self.doc(0);
        let id = place_part_wired(doc, part, at, orientation, false);
        let id = id.unwrap_or_else(|| panic!("{part:?} não se coloca"));
        let item = doc.items.iter_mut().find(|i| i.id == id).unwrap();
        item.tag = tag.into();
    }

    /// Fio elétrico entre dois bornes, pela TAG da peça e pelo nome do borne.
    pub fn wire(&mut self, from: (&str, &str), to: (&str, &str)) {
        let (a, b) = (self.port(from.0, from.1), self.port(to.0, to.1));
        let doc = self.doc(0);
        let id = doc.next_id();
        let wire = SchematicItem::new_wire(id, 4000, a.0, a.1, b.0, b.1);
        doc.items.push(wire);
    }

    /// Muda uma peça como o painel de propriedades a muda.
    pub fn change(&mut self, tag: &str, change: Change) {
        let (sheet, id) = self.id_of(tag);
        let items = &mut self.pages[sheet].doc.items;
        properties::apply(items.iter_mut().find(|i| i.id == id).unwrap(), change);
    }

    /// Carrega numa peça com o rato, sem largar.
    pub fn press(&mut self, tag: &str) {
        let (sheet, id) = self.id_of(tag);
        press_component_on_sim(&mut self.pages[sheet].doc, id);
    }

    pub fn release(&mut self, tag: &str) {
        let (sheet, id) = self.id_of(tag);
        release_component_on_sim(&mut self.pages[sheet].doc, id);
    }

    pub fn run_ms(&mut self, ms: u64) {
        self.run(ms.div_ceil(self.tick_ms) as usize);
    }

    /// Os fios e os tubos que tocam num borne.
    fn lines_at(&self, tag: &str, port: &str) -> Vec<i32> {
        let at = self.port(tag, port);
        let lines = self.pages[0].doc.items.iter().filter(|i| i.is_wire());
        let ids: Vec<i32> = lines
            .filter(|i| (i.x1, i.y1) == at || (i.x2, i.y2) == at)
            .map(|i| i.id)
            .collect();
        assert!(!ids.is_empty(), "{tag}:{port} não está ligado");
        ids
    }

    /// Que alimentação chega ao fio ligado a um borne. Os volts vêm com a rede elétrica com
    /// valores (parte 6 do plano).
    pub fn supply_at(&self, tag: &str, pin: &str) -> Potential {
        let wire = self.lines_at(tag, pin)[0];
        self.pages[0].doc.sim.get(wire).potential
    }

    /// Pressão no tubo ligado a uma via, em kPa.
    pub fn kpa_at(&self, tag: &str, port: &str) -> f64 {
        let tube = self.lines_at(tag, port)[0];
        let reading = self.pages[0].doc.sim.tube_reading(tube);
        reading.map_or(0.0, |r| f64::from(r.kpa))
    }

    /// A pressão dentro de um reservatório, em kPa.
    pub fn kpa_in(&self, tag: &str) -> f64 {
        use fluidos::motor::Dispositivo;
        let (sheet, id) = self.id_of(tag);
        let fluids = &self.pages[sheet].doc.sim.fluids;
        let inside = fluids.dispositivos.iter().find_map(|d| match d {
            Dispositivo::Deposito {
                id: i, interior, ..
            } if *i == id as u32 => Some(*interior),
            _ => None,
        });
        let kpa = inside.map_or(0.0, |node| fluids.manometrica_kpa(node));
        // O que a folha mostra é isto, arredondado, também em vácuo; de 0 a 5 kPa mostra zero.
        let shown = self.stroke(tag).cast_signed() as f64;
        let nothing = (0.0..5.0).contains(&kpa) && shown == 0.0;
        assert!((kpa - shown).abs() <= 0.51 || nothing, "{kpa} e {shown}");
        kpa
    }

    /// A pressão numa via, abaixo de zero se estiver em vácuo (kPa).
    pub fn gauge_at(&self, tag: &str, port: &str) -> f64 {
        let node = self.node_at(tag, port);
        self.pages[0].doc.sim.fluids.manometrica_kpa(node)
    }

    /// A pressão do óleo numa via (bar).
    pub fn oil_bar(&self, tag: &str, port: &str) -> f64 {
        let node = self.node_at(tag, port);
        self.pages[0].doc.sim.fluids.oleo_kpa(node) / 100.0
    }

    /// A temperatura do óleo numa via (°C). Só se calcula com um permutador no circuito.
    pub fn oil_celsius(&self, tag: &str, port: &str) -> f64 {
        let node = self.node_at(tag, port);
        self.pages[0].doc.sim.fluids.temperaturas_oleo[&node]
    }

    /// O óleo que está num acumulador, em cm³.
    pub fn oil_in(&self, tag: &str) -> f64 {
        use fluidos::oleo::PecaOleo;
        let mut parts = self.pages[0]
            .doc
            .sim
            .fluids
            .pecas_oleo(self.id_of(tag).1 as u32);
        let oil = parts.find_map(|part| match part {
            PecaOleo::Acumulador { oleo_mm3, .. } => Some(*oleo_mm3 / 1000.0),
            _ => None,
        });
        oil.unwrap_or_else(|| panic!("{tag} não é um acumulador"))
    }

    /// A água no copo de uma peça, em ml.
    pub fn water_in(&self, tag: &str) -> f64 {
        let id = self.id_of(tag).1 as u32;
        let bowls = &self.pages[0].doc.sim.fluids.condensado;
        bowls.get(&id).copied().unwrap_or(0.0)
    }

    /// O que o ar leva consigo numa via.
    pub fn air_at(&self, tag: &str, port: &str) -> fluidos::motor::Ar {
        let node = self.node_at(tag, port);
        self.pages[0].doc.sim.fluids.ar[&node]
    }

    /// O nó da simulação em que está uma via.
    fn node_at(&self, tag: &str, port: &str) -> u32 {
        let at = self.port(tag, port);
        let graph = rustsimu_core::sim::graph::build_network_graph(&self.pages[0].doc.items, 0);
        let node = (graph.all_points.iter()).position(|&p| p == at);
        node.unwrap_or_else(|| panic!("{tag}:{port} não está ligado")) as u32
    }

    /// O ar que entra na peça por uma via, em l/min de ar livre. Negativo se sair.
    pub fn lpm_at(&self, tag: &str, port: &str) -> f64 {
        let fluids = &self.pages[0].doc.sim.fluids;
        fluids.caudal_lpm(self.id_of(tag).1 as u32, self.node_at(tag, port))
    }

    /// Posição da haste, de 0 (recolhida) a 1 (avançada).
    pub fn position(&self, tag: &str) -> f64 {
        self.stroke(tag) as f64 / 1000.0
    }

    /// O mesmo circuito, parado, depois de guardado e reaberto num formato.
    pub fn reopened(&self, extension: &str) -> Self {
        let dir = super::Pasta::nova();
        let path = dir.join(format!("ensaio.{extension}"));
        io::save_project(&path, &self.pages, 0).expect(extension);
        let pages = io::load_project(&path).expect(extension).pages;
        Self {
            pages,
            tick_ms: self.tick_ms,
        }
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
    Bench::of(io::load_project(&path).unwrap().pages)
}

/// O valor medido tem de estar a menos de `margin` do esperado.
#[track_caller]
pub fn near(what: &str, measured: f64, expected: f64, margin: f64) {
    assert!(
        (measured - expected).abs() <= margin,
        "{what}: mediu {measured}, esperava {expected} ± {margin}"
    );
}
