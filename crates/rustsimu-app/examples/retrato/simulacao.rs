//! A simulação passo a passo: dos projetos, com todos os comandos premidos um a um, e de cada peça
//! da biblioteca sozinha entre uma alimentação e uma carga.

use std::collections::BTreeMap;
use std::path::Path;

use rustsimu_core::editing::place_part_wired;
use rustsimu_core::export::{export_to_svg, ExportOptions};
use rustsimu_core::files::io::load_project;
use rustsimu_core::library::{fluid_entries, LibraryPart};
use rustsimu_core::model::symbol::SymbolDef;
use rustsimu_core::model::{ItemSimState, ProjectPage, SchematicDocument, SchematicItem, TUBO};
use rustsimu_core::sim::graph::item_pin_points;
use rustsimu_core::sim::{self, commands};
use rustsimu_core::symbols::symbol_catalog;
use rustsimu_core::text::i18n::AppLanguage;

use crate::album::{soma, Album, Folha};
use crate::projetos::{cena, ficheiros, nome};
use crate::Tarefa;

const PASSO: u64 = 100;
/// Comandos que se experimentam em cada projeto.
const COMANDOS: usize = 60;

const FASE: i32 = 3000;
const NEUTRO: i32 = 3001;
const MAIS: i32 = 3008;
const MENOS: i32 = 3009;
const LAMPADA: i32 = 9008;
const FIO: i32 = 4000;
/// Bobinas que mandam nos contactos com a mesma TAG: comum e com atraso.
const BOBINAS: [i32; 3] = [9000, 9004, 9005];

pub fn tarefas<'a>(entrada: &Path, tarefas: &mut Vec<Tarefa<'a>>) {
    for ficheiro in ficheiros(entrada) {
        let Ok(projeto) = load_project(&ficheiro) else {
            continue;
        };
        let nome = nome(&ficheiro);
        let titulo = nome.clone();
        let faz = move |album: &Album| {
            let mut diario = Diario::novo(format!("simulacao/projetos/{titulo}.txt"));
            corre(&mut diario, projeto.pages.clone());
            album.guarda(diario.folha);
        };
        tarefas.push((format!("simular {nome}"), Box::new(faz)));
    }
    for (parte, pecas) in symbol_catalog().chunks(12).enumerate() {
        let faz = move |album: &Album| {
            for peca in pecas {
                album.guarda(eletrica(peca));
            }
        };
        tarefas.push((format!("simular peças {parte}"), Box::new(faz)));
    }
    for dominio in [1, 2] {
        for entrada in fluid_entries(dominio) {
            let classe = entrada.classe.to_string();
            let faz = move |album: &Album| album.guarda(fluido(dominio, &classe));
            tarefas.push((format!("simular {}", entrada.classe), Box::new(faz)));
        }
    }
}

/// O que mudou em cada passo, só com os campos que não estão no valor de partida.
pub struct Diario {
    pub folha: Folha,
    passo: usize,
    antes: BTreeMap<(usize, i32), ItemSimState>,
    fluidos: BTreeMap<usize, u64>,
}

fn campos(estado: &ItemSimState) -> String {
    let (este, base) = (
        format!("{estado:?}"),
        format!("{:?}", ItemSimState::default()),
    );
    let limpa = |t: &str| {
        let t = t
            .trim_start_matches("ItemSimState { ")
            .trim_end_matches(" }");
        t.split(", ").map(str::to_string).collect::<Vec<_>>()
    };
    let (este, base) = (limpa(&este), limpa(&base));
    let outros: Vec<_> = este
        .into_iter()
        .zip(base)
        .filter(|(a, b)| a != b)
        .map(|(a, _)| a)
        .collect();
    outros.join(", ")
}

/// Os tubos e os nós do ar e do óleo de uma folha, por ordem.
fn fluidos(doc: &SchematicDocument) -> String {
    let sim = &doc.sim;
    let mut tubos: Vec<String> = Vec::new();
    for item in doc.items.iter().filter(|i| i.is_wire()) {
        let id = item.id;
        let estado = sim.fluid_by_wire.get(&id);
        if estado.is_none() && !sim.oil_wires.contains(&id) {
            continue;
        }
        tubos.push(format!(
            "{id} {estado:?} {:?} {} {} {} {:?}",
            sim.fluid_kpa_by_wire.get(&id),
            sim.oil_wires.contains(&id),
            sim.mixed_fluid_wires.contains(&id),
            sim.vacuum_wires.contains(&id),
            sim.tube_reading(id),
        ));
    }
    format!("{:?}\n{}", sim.fluids, tubos.join("\n"))
}

impl Diario {
    pub fn novo(nome: String) -> Self {
        Self {
            folha: Folha::nova(nome),
            passo: 0,
            antes: BTreeMap::new(),
            fluidos: BTreeMap::new(),
        }
    }

    pub fn anda(&mut self, pages: &mut [ProjectPage], passos: usize, dt: u64) {
        for _ in 0..passos {
            sim::step_simulation_pages(pages, dt);
            self.passo += 1;
            self.regista(pages);
        }
    }

    fn regista(&mut self, pages: &[ProjectPage]) {
        for (n, page) in pages.iter().enumerate() {
            for item in &page.doc.items {
                let estado = page.doc.sim.get(item.id);
                let velho = self.antes.insert((n, item.id), estado);
                if velho.unwrap_or_default() != estado {
                    self.folha.linha(format!(
                        "{:>4} f{} {} {} {}",
                        self.passo,
                        n + 1,
                        item.id,
                        item.tag,
                        campos(&estado)
                    ));
                }
            }
            let agora = soma(fluidos(&page.doc).as_bytes());
            if self.fluidos.insert(n, agora) != Some(agora) {
                self.folha
                    .linha(format!("{:>4} f{} fluidos {agora:016x}", self.passo, n + 1));
            }
        }
    }
}

fn corre(diario: &mut Diario, mut pages: Vec<ProjectPage>) {
    diario.anda(&mut pages, 10, PASSO);
    let mut comandos = Vec::new();
    let mut protecoes = Vec::new();
    for (n, page) in pages.iter().enumerate() {
        let (c, p) = commands::sheet_commands(&page.doc);
        comandos.extend(c.iter().map(|i| (n, i.id, sim::is_item_momentary(i))));
        protecoes.extend(p.iter().map(|i| (n, i.id)));
    }
    for (volta, passos) in [("depressa", 4), ("devagar", 12)] {
        diario.folha.linha(format!("== comandos, {volta}"));
        for &(n, id, momentaneo) in comandos.iter().take(COMANDOS) {
            diario.folha.linha(format!("-- f{} {id}", n + 1));
            sim::press_component_on_sim(&mut pages[n].doc, id);
            diario.anda(&mut pages, passos, PASSO);
            if momentaneo {
                sim::release_component_on_sim(&mut pages[n].doc, id);
                diario.anda(&mut pages, passos, PASSO);
            }
        }
        diario.anda(&mut pages, 20, 500);
        retrata(diario, &pages);
    }
    for &(n, id) in protecoes.iter().take(COMANDOS) {
        diario.folha.linha(format!("-- proteção f{} {id}", n + 1));
        for _ in 0..2 {
            let doc = &mut pages[n].doc;
            sim::toggle_component_on_click_state(&doc.items, &mut doc.sim, id);
            diario.anda(&mut pages, 3, PASSO);
        }
    }
    for n in 0..pages.len() {
        let testes: Vec<_> = (pages[n].doc.items.iter())
            .filter_map(|i| Some((i.id, commands::SimTest::of(i)?)))
            .collect();
        for (id, teste) in testes {
            let feito = teste.run(&mut pages[n].doc, id);
            diario
                .folha
                .linha(format!("-- {teste:?} f{} {id} {feito}", n + 1));
            diario.anda(&mut pages, 3, PASSO);
        }
        let variadores: Vec<i32> = commands::sheet_drives(&pages[n].doc)
            .iter()
            .map(|i| i.id)
            .collect();
        for id in variadores {
            for (decimos, sentido) in [(300, 1), (150, 2), (0, 0)] {
                sim::set_drive_setpoint(&mut pages[n].doc, id, decimos);
                sim::set_drive_direction(&mut pages[n].doc, id, sentido);
                diario.anda(&mut pages, 6, PASSO);
            }
        }
    }
    retrata(diario, &pages);
}

/// Como a folha se vê e o que o painel da simulação diz dela.
fn retrata(diario: &mut Diario, pages: &[ProjectPage]) {
    let simulation = ExportOptions {
        simulation: true,
        ..Default::default()
    };
    for page in pages {
        let doc = &page.doc;
        diario
            .folha
            .soma("desenho", export_to_svg(doc, None, simulation));
        diario.folha.soma("ecrã", cena(doc, true, 1.0, true, &[]));
        for lang in [AppLanguage::PtPt, AppLanguage::En] {
            diario
                .folha
                .valor("leituras", &commands::readings(lang, doc, 99));
        }
        for item in &doc.items {
            if let Some(texto) = sim::fluids::live_reading_in(AppLanguage::Pt, item, &doc.sim) {
                diario.folha.linha(format!("{}: {texto}", item.id));
            }
        }
    }
}

struct Banca {
    doc: SchematicDocument,
    /// Onde fica a próxima peça auxiliar, longe da peça que se ensaia.
    x: i32,
}

impl Banca {
    fn nova() -> Self {
        Self {
            doc: SchematicDocument::default(),
            x: 30,
        }
    }

    fn poe(&mut self, peca: &LibraryPart, em: (i32, i32)) -> Option<i32> {
        place_part_wired(&mut self.doc, peca, em, 0, true)
    }

    fn bornes(&self, id: i32) -> Vec<(i32, i32)> {
        let item = self.doc.items.iter().find(|i| i.id == id);
        item.map(item_pin_points).unwrap_or_default()
    }

    /// Uma peça auxiliar com o borne `borne` ligado a `em` por um fio do tipo `fio`.
    fn liga(&mut self, peca: &LibraryPart, borne: usize, em: (i32, i32), fio: i32) -> Option<i32> {
        self.x += 45;
        let id = self.poe(peca, (self.x, 600))?;
        let ponta = *self.bornes(id).get(borne)?;
        let fio = SchematicItem::new_wire(self.doc.next_id(), fio, em.0, em.1, ponta.0, ponta.1);
        self.doc.items.push(fio);
        Some(id)
    }

    fn nativa(&mut self, tipo: i32, em: (i32, i32)) -> Option<i32> {
        self.liga(&LibraryPart::Native(tipo), 0, em, FIO)
    }

    /// Uma carga entre `em` e o negativo.
    fn carga(&mut self, em: (i32, i32)) {
        let Some(id) = self.nativa(LAMPADA, em) else {
            return;
        };
        if let Some(&saida) = self.bornes(id).get(1) {
            self.nativa(MENOS, saida);
        }
    }

    /// Uma bobina ligada, com esta TAG.
    fn bobina(&mut self, tipo: i32, tag: &str) {
        self.x += 45;
        let Some(id) = self.poe(&LibraryPart::Native(tipo), (self.x, 700)) else {
            return;
        };
        if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
            item.tag = tag.to_string();
        }
        if let [a, b, ..] = self.bornes(id)[..] {
            self.nativa(MAIS, a);
            self.nativa(MENOS, b);
        }
    }

    /// Liga, carrega na peça, larga e volta a carregar, e regista tudo.
    fn ensaia(self, folha: Folha, titulo: &str, id: i32) -> Folha {
        let mut diario = Diario::novo(String::new());
        diario.folha = folha;
        diario.folha.linha(format!("== {titulo}"));
        let mut pages = vec![ProjectPage::new(1, "Folha 1", self.doc)];
        diario.anda(&mut pages, 6, PASSO);
        diario.folha.linha("-- carregar");
        sim::press_component_on_sim(&mut pages[0].doc, id);
        diario.anda(&mut pages, 6, PASSO);
        diario.folha.linha("-- largar");
        sim::release_component_on_sim(&mut pages[0].doc, id);
        diario.anda(&mut pages, 4, PASSO);
        diario.folha.linha("-- clicar");
        let doc = &mut pages[0].doc;
        sim::toggle_component_on_click_state(&doc.items, &mut doc.sim, id);
        diario.anda(&mut pages, 6, 1000);
        retrata(&mut diario, &pages);
        diario.folha
    }
}

fn eletrica(peca: &SymbolDef) -> Folha {
    let mut folha = Folha::nova(format!("simulacao/pecas/{}.txt", peca.tipo));
    folha.linha(peca.name);
    let parte = LibraryPart::Native(peca.tipo);
    let comeca = || {
        let mut banca = Banca::nova();
        let id = banca.poe(&parte, (150, 120))?;
        let bornes = banca.bornes(id);
        Some((banca, id, bornes))
    };
    // As fontes que chegam a cada borne, pela ordem deles.
    let fontes: [(&str, [i32; 5]); 3] = [
        ("fase e neutro", [FASE, NEUTRO, NEUTRO, NEUTRO, NEUTRO]),
        ("mais e menos", [MAIS, MENOS, MENOS, MENOS, MENOS]),
        ("trifásica", [3004, 0, 0, NEUTRO, 3002]),
    ];
    for (titulo, fontes) in fontes {
        let Some((mut banca, id, bornes)) = comeca() else {
            folha.linha("não se põe na folha");
            return folha;
        };
        if fontes[0] == 3004 {
            if bornes.len() < 3 {
                continue;
            }
            banca.x += 45;
            let rede = banca.poe(&LibraryPart::Native(3004), (banca.x, 600));
            let fases = rede.map(|r| banca.bornes(r)).unwrap_or_default();
            for (de, para) in fases.into_iter().zip(&bornes) {
                let id = banca.doc.next_id();
                let fio = SchematicItem::new_wire(id, FIO, de.0, de.1, para.0, para.1);
                banca.doc.items.push(fio);
            }
        }
        for (n, borne) in bornes.iter().enumerate() {
            match fontes[n.min(4)] {
                0 | 3004 => {}
                fonte => {
                    banca.nativa(fonte, *borne);
                }
            }
        }
        folha = banca.ensaia(folha, titulo, id);
    }
    let bobinas = std::iter::once(None).chain(BOBINAS.into_iter().map(Some));
    for bobina in bobinas {
        let Some((mut banca, id, bornes)) = comeca() else {
            break;
        };
        for (n, borne) in bornes.iter().enumerate() {
            match n % 2 {
                0 => {
                    banca.nativa(MAIS, *borne);
                }
                _ => banca.carga(*borne),
            }
        }
        let tag = banca.doc.items[0].tag.clone();
        if let Some(tipo) = bobina {
            if tag.trim().is_empty() {
                continue;
            }
            banca.bobina(tipo, &tag);
        }
        folha = banca.ensaia(folha, &format!("com cargas, bobina {bobina:?}"), id);
    }
    folha
}

fn fluido(dominio: u8, classe: &str) -> Folha {
    let mut folha = Folha::nova(format!("simulacao/fluidos/{dominio}-{}.txt", limpo(classe)));
    folha.linha(classe);
    let parte = LibraryPart::Fluid(classe.to_string());
    let (fonte, saida) = match dominio {
        1 => ("PPE1", "PSG1"),
        _ => (
            rustsimu_core::symbols::pneu::hidraulica::BOMBA,
            rustsimu_core::symbols::pneu::hidraulica::RESERVATORIO,
        ),
    };
    let tubo = if dominio == 1 { TUBO } else { 4025 };
    let mut vias = 1;
    let mut via = 0;
    while via < vias {
        for solenoide in [None, Some(0), Some(1)] {
            let mut banca = Banca::nova();
            let Some(id) = banca.poe(&parte, (150, 120)) else {
                folha.linha("não se põe na folha");
                return folha;
            };
            let bornes = banca.bornes(id);
            vias = bornes.len();
            for (n, borne) in bornes.iter().enumerate() {
                let outra = if n == via { fonte } else { saida };
                // As outras vias ora têm saída, ora ficam soltas.
                if n == via || (n + via) % 2 == 0 {
                    banca.liga(&LibraryPart::Fluid(outra.to_string()), 0, *borne, tubo);
                }
            }
            if let Some(lado) = solenoide {
                let item = banca.doc.items[0].clone();
                let tag = sim::fluids::expected_coil(&item, classe, lado);
                if tag.is_empty() || sim::fluids::solenoid_count(classe) <= lado {
                    continue;
                }
                banca.bobina(9003, &tag);
            }
            let titulo = format!("fonte na via {via}, solenoide {solenoide:?}");
            folha = banca.ensaia(folha, &titulo, id);
        }
        via += 1;
    }
    folha
}

/// O código de uma peça, para servir de nome de ficheiro.
pub fn limpo(codigo: &str) -> String {
    let serve = |c: char| c.is_alphanumeric() || "-_.".contains(c);
    codigo
        .chars()
        .map(|c| if serve(c) { c } else { '_' })
        .collect()
}
