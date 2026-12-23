//! Fase 4: peças de ar e de óleo ligadas à parte elétrica pela TAG, e projetos de exemplo.

use cade_simu_rs::canvas_view::CanvasMessage;
use cade_simu_rs::dictionary::global_concept_dictionary;
use cade_simu_rs::model::{ProjectPage, SchematicDocument, SchematicItem};
use cade_simu_rs::pneu::{hidraulica as h, qet_hidraulico, svg_v1_classe};
use cade_simu_rs::sim::{is_item_manual, step_simulation_pages};
use cade_simu_rs::{io, CadeSimuApp, Message};
use std::path::{Path, PathBuf};

const TICK_MS: u64 = 100;
const SWITCH: i32 = 8008;
const LIMIT_NO: i32 = 8012;
const CONTACT_NO: i32 = 7000;
const LAMP: i32 = 9008;
const SOLENOID: i32 = 9003;

/// Bancada: uma ou mais folhas montadas por código.
struct Bench {
    pages: Vec<ProjectPage>,
}

impl Bench {
    fn new(sheets: usize) -> Self {
        let pages = (1..=sheets)
            .map(|n| ProjectPage::new(n, format!("Folha {n}"), SchematicDocument::default()))
            .collect();
        Self { pages }
    }

    fn doc(&mut self, sheet: usize) -> &mut SchematicDocument {
        &mut self.pages[sheet].doc
    }

    /// Peça de fluidos, com os vínculos elétricos escritos no painel.
    fn part(&mut self, sheet: usize, class: &str, tag: &str, at: (i32, i32), links: [&str; 2]) {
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

    fn set_value(&mut self, tag: &str, value: &str) {
        for item in self.pages.iter_mut().flat_map(|p| &mut p.doc.items) {
            if item.tag == tag {
                item.value = value.into();
            }
        }
    }

    fn port(&self, sheet: usize, tag: &str, port: &str) -> (i32, i32) {
        let items = &self.pages[sheet].doc.items;
        let item = items.iter().find(|i| i.tag == tag).expect(tag);
        if let Some(Ok(symbol)) = qet_hidraulico::simbolo_do_item(item) {
            let n = symbol.vias.iter().position(|v| *v == port).expect(port);
            return cade_simu_rs::sim::graph::item_pin_points(item)[n];
        }
        let (_, ports) = svg_v1_classe(item.symbol_id_or_slug().unwrap(), false).unwrap();
        let p = ports
            .iter()
            .find(|p| p.nome == port)
            .unwrap_or_else(|| panic!("{tag} sem via {port}: {ports:?}"));
        (item.x1 + p.x, item.y1 + p.y)
    }

    /// Símbolo hidráulico do QElectroTech, tal como a biblioteca o coloca.
    fn qet(&mut self, slug: &str, tag: &str, at: (i32, i32), link: &str) {
        let el = cade_simu_rs::canonical::global_dictionary()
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

    fn tube(&mut self, sheet: usize, from: (&str, &str), to: (&str, &str)) {
        let a = self.port(sheet, from.0, from.1);
        let b = self.port(sheet, to.0, to.1);
        let doc = self.doc(sheet);
        let id = doc.next_id();
        doc.items
            .push(SchematicItem::new_wire(id, 4005, a.0, a.1, b.0, b.1));
    }

    /// Ramo de 24 V com um contacto em série com uma carga, à distância `x`.
    fn branch(&mut self, sheet: usize, x: i32, contact: (i32, &str), load: (i32, &str)) {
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

    fn switch(&mut self, tag: &str, on: bool) {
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
                page.doc.sim.set_latched(id, on);
                found = true;
            }
        }
        assert!(found, "{tag} não é um comando manual");
    }

    fn run(&mut self, ticks: usize) {
        for _ in 0..ticks {
            step_simulation_pages(&mut self.pages, TICK_MS);
        }
    }

    fn id_of(&self, tag: &str) -> (usize, i32) {
        self.pages
            .iter()
            .enumerate()
            .find_map(|(n, p)| {
                let item = p.doc.items.iter().find(|i| i.tag == tag)?;
                Some((n, item.id))
            })
            .expect(tag)
    }

    fn active(&self, tag: &str) -> bool {
        let (sheet, id) = self.id_of(tag);
        self.pages[sheet].doc.sim.is_active(id)
    }

    /// Curso do cilindro, de 0 a 1000.
    fn stroke(&self, tag: &str) -> u64 {
        let (sheet, id) = self.id_of(tag);
        self.pages[sheet].doc.sim.get(id).timer_elapsed_ms
    }

    fn run_until(&mut self, what: &str, limit: usize, done: impl Fn(&Self) -> bool) {
        for _ in 0..limit {
            if done(self) {
                return;
            }
            self.run(1);
        }
        panic!("não aconteceu em {limit} passos: {what}");
    }
}

fn example(name: &str) -> Bench {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("Projetos")
        .join(name);
    Bench {
        pages: io::load_project(&path).unwrap().pages,
    }
}

// --- Projetos de exemplo -------------------------------------------------------------------

#[test]
fn exemplo_eletropneumatico_faz_o_ciclo_completo() {
    let mut b = example("Ciclo Eletropneumático.json");
    b.run(3);
    assert_eq!(b.stroke("-A1"), 0);
    assert!(b.active("-S1"), "o fim de curso de recuado está premido");

    b.switch("-S0", true);
    b.run(1);
    b.switch("-S0", false);
    b.run_until("avançar", 50, |b| b.stroke("-A1") > 970);
    b.run_until("recuar sozinho", 50, |b| b.stroke("-A1") == 0);
    b.run(20);
    assert_eq!(b.stroke("-A1"), 0, "ciclo único: fica parado em casa");

    b.switch("-S3", true);
    for _ in 0..3 {
        b.run_until("avançar em contínuo", 50, |b| b.stroke("-A1") > 970);
        // Cada curso demora cerca de um segundo, para se conseguir seguir com a vista.
        b.run(5);
        assert!(b.stroke("-A1") > 200, "recuou depressa demais");
        b.run_until("recuar em contínuo", 50, |b| b.stroke("-A1") < 30);
        b.run(5);
        assert!(b.stroke("-A1") < 800, "avançou depressa demais");
    }
}

#[test]
fn projeto_de_teste_dos_cilindros_move_e_pinta_as_camaras() {
    use cade_simu_rs::pneu::cilindro::camaras;
    let mut b = example("Teste Cilindros Pneumáticos.toml");
    let zones = |b: &Bench, tag: &str| {
        let doc = &b.pages[0].doc;
        let item = doc.items.iter().find(|i| i.tag == tag).unwrap();
        camaras(item, &doc.sim)
    };
    b.run(5);
    for tag in ["1A1", "2A1", "3A1"] {
        assert_eq!(b.stroke(tag), 0, "{tag} começa recuado");
    }
    let rest = zones(&b, "2A1");
    assert_eq!(rest.len(), 3, "avanço, e retorno dos dois lados da haste");
    assert_ne!(rest[0].cor, rest[1].cor, "uma escapa e a outra tem pressão");

    for valve in ["1S1", "2S1", "3S1"] {
        b.switch(valve, true);
    }
    b.run_until("avançar", 50, |b| b.stroke("2A1") == 1000);
    assert!(b.stroke("3A1") < 500, "o avanço regulado é mais lento");
    b.run_until("avançar devagar", 200, |b| b.stroke("3A1") == 1000);
    assert_eq!(b.stroke("1A1"), 1000);
    let out = zones(&b, "2A1");
    assert_eq!(out[0].cor, rest[1].cor, "a pressão passou para o avanço");
    assert!(out[0].area[2] > rest[0].area[2], "a câmara cresceu");
    assert_eq!(zones(&b, "1A1").len(), 1, "a mola não tem ar");

    for valve in ["1S1", "2S1", "3S1"] {
        b.switch(valve, false);
    }
    for tag in ["1A1", "2A1", "3A1"] {
        b.run_until("recuar", 50, |b| b.stroke(tag) == 0);
    }
}

#[test]
fn exemplo_eletro_hidraulico_faz_o_ciclo_completo() {
    let mut b = example("Prensa Eletro-hidráulica.json");
    b.switch("-Q1", true);
    b.switch("-S2", true);
    b.run(10);
    assert_eq!(b.stroke("-A1"), 0, "sem bomba a prensa não anda");
    b.switch("-S2", false);

    b.switch("-S1", true);
    b.run(2);
    b.switch("-S1", false);
    b.run(2);
    assert!(b.active("-M1"), "o motor auto-alimenta-se");
    assert!(b.active("-P1"), "a bomba roda com o motor da outra folha");
    assert_eq!(b.stroke("-A1"), 0, "ao centro o óleo volta ao tanque");

    b.switch("-S2", true);
    b.run(1);
    b.switch("-S2", false);
    b.run_until("avançar até ao fim", 100, |b| b.stroke("-A1") > 990);
    b.run_until("pressostato inverter", 20, |b| b.active("-Y2"));
    assert!(!b.active("-Y1"));
    b.run_until("recuar até ao fim de curso", 60, |b| b.active("-S3"));
    b.run(10);
    assert!(!b.active("-Y2") && !b.active("-Y1"), "volta ao centro");
    assert!(b.active("-M1"), "a bomba continua a rodar em vazio");
}

#[test]
fn exemplos_sobrevivem_a_gravar_em_todos_os_formatos_nativos() {
    let dir: PathBuf =
        std::env::temp_dir().join(format!("rustsimu_fluidos_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in [
        "Ciclo Eletropneumático.json",
        "Prensa Eletro-hidráulica.json",
    ] {
        let pages = example(name).pages;
        for ext in ["json", "toml", "qet"] {
            let path = dir.join(format!("copia.{ext}"));
            io::save_project(&path, &pages, 0).unwrap();
            let back = io::load_project(&path).unwrap().pages;
            assert_eq!(back.len(), pages.len(), "{name} em {ext}");
            for (old, new) in pages.iter().zip(&back) {
                for item in &old.doc.items {
                    if item.is_wire() || item.is_junction() {
                        continue;
                    }
                    let same = new
                        .doc
                        .items
                        .iter()
                        .find(|i| i.tag == item.tag && (i.x1, i.y1) == (item.x1, item.y1))
                        .unwrap_or_else(|| panic!("{} perdida em {ext}", item.tag));
                    assert_eq!(same.fluid_links(), item.fluid_links(), "{ext}");
                    assert_eq!(same.value, item.value, "{} em {ext}", item.tag);
                    assert_eq!(same.symbol_id, item.symbol_id, "{} em {ext}", item.tag);
                }
            }
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// --- Símbolos e bornes ---------------------------------------------------------------------

#[test]
fn bornes_desenhados_sao_os_bornes_simulados() {
    cade_simu_rs::pneu::palette::ensure_svg_registrados();
    for concept in global_concept_dictionary().concepts() {
        let Some(class) = concept.fluidsim_class.as_deref() else {
            continue;
        };
        let Some((svg, ports)) = svg_v1_classe(class, false) else {
            continue;
        };
        let parsed = cade_simu_rs::svg_symbol::parse_svg_content(&svg).unwrap();
        let mut drawn: Vec<(i32, i32)> = parsed
            .terminals()
            .iter()
            .map(|t| (t.0.round() as i32, t.1.round() as i32))
            .collect();
        let mut declared: Vec<(i32, i32)> = ports.iter().map(|p| (p.x, p.y)).collect();
        drawn.sort_unstable();
        declared.sort_unstable();
        assert_eq!(drawn, declared, "{class}");
    }
}

#[test]
fn vias_das_valvulas_de_ar_tem_os_nomes_da_norma() {
    let names = |class: &str| {
        let mut n: Vec<String> = svg_v1_classe(class, false)
            .unwrap()
            .1
            .into_iter()
            .map(|p| p.nome)
            .collect();
        n.sort();
        n
    };
    assert_eq!(names("PVWP4"), ["1", "12", "14", "2", "4"]);
    assert_eq!(names("PVWP3"), ["1", "14", "2", "4"], "piloto e mola");
    assert_eq!(names("PVWE3"), ["1", "2", "4"], "solenoide não é via de ar");
    assert_eq!(names("PVG2"), ["1", "12", "2"]);
}

// --- Ar ------------------------------------------------------------------------------------

#[test]
fn valvula_pilotada_comuta_pela_pressao_e_guarda_a_posicao() {
    let mut b = Bench::new(1);
    b.part(0, "PPE1", "F1", (0, 300), ["", ""]);
    b.part(0, "PVWM1", "S1", (60, 200), ["", ""]);
    b.part(0, "PVWM1", "S2", (180, 206), ["", ""]);
    b.part(0, "PVWP4", "V1", (120, 102), ["", ""]);
    b.part(0, "PAL2", "A1", (126, 12), ["", ""]);
    for target in ["S1", "S2", "V1"] {
        b.tube(0, ("F1", "1"), (target, "1"));
    }
    b.tube(0, ("S1", "2"), ("V1", "14"));
    b.tube(0, ("S2", "2"), ("V1", "12"));
    let cyl: Vec<String> = svg_v1_classe("PAL2", false)
        .unwrap()
        .1
        .into_iter()
        .map(|p| p.nome)
        .collect();
    b.tube(0, ("V1", "4"), ("A1", &cyl[0]));
    b.tube(0, ("V1", "2"), ("A1", &cyl[1]));

    b.run(10);
    let start = b.stroke("A1");
    let (first, second) = if start == 0 {
        ("S1", "S2")
    } else {
        ("S2", "S1")
    };
    b.switch(first, true);
    b.run(3);
    b.switch(first, false);
    b.run(20);
    assert_eq!(b.stroke("A1"), 1000 - start, "o impulso basta para comutar");
    b.switch(second, true);
    b.run(3);
    b.switch(second, false);
    b.run(20);
    assert_eq!(b.stroke("A1"), start);
}

#[test]
fn valvula_de_piloto_e_mola_volta_sem_pressao() {
    let mut b = Bench::new(1);
    b.part(0, "PPE1", "F1", (0, 300), ["", ""]);
    b.part(0, "PVWM1", "S1", (60, 200), ["", ""]);
    b.part(0, "PVWP1", "V1", (120, 102), ["", ""]);
    b.part(0, "PAL1", "A1", (126, 12), ["", ""]);
    b.tube(0, ("F1", "1"), ("S1", "1"));
    b.tube(0, ("F1", "1"), ("V1", "1"));
    b.tube(0, ("S1", "2"), ("V1", "12"));
    let chamber = svg_v1_classe("PAL1", false).unwrap().1[0].nome.clone();
    b.tube(0, ("V1", "2"), ("A1", &chamber));
    b.run(5);
    assert_eq!(b.stroke("A1"), 0);
    b.switch("S1", true);
    b.run(30);
    assert_eq!(b.stroke("A1"), 1000);
    b.switch("S1", false);
    b.run(30);
    assert_eq!(b.stroke("A1"), 0);
}

#[test]
fn valvula_de_impulso_guarda_a_posicao_sem_tensao() {
    let mut b = example("Ciclo Eletropneumático.json");
    // Sem -S2 no cilindro não há ordem de recuo.
    for item in &mut b.doc(0).items {
        if item.tag == "-A1" {
            item.set_fluid_links("-S1", "");
        }
    }
    b.run(2);
    b.switch("-S0", true);
    b.run(1);
    b.switch("-S0", false);
    b.run(40);
    assert!(!b.active("-Y1"));
    assert_eq!(b.stroke("-A1"), 1000);
}

// --- TAG -----------------------------------------------------------------------------------

fn press(b: &mut Bench, valve: &str, links: [&str; 2], cylinder_links: [&str; 2]) {
    bancada_de_oleo(b, valve, links, h::CILINDRO_DUPLO, cylinder_links);
}

fn bancada_de_oleo(b: &mut Bench, valve: &str, links: [&str; 2], carga: &str, vinculos: [&str; 2]) {
    b.part(0, h::RESERVATORIO, "T1", (0, 200), ["", ""]);
    b.part(0, h::RESERVATORIO, "T2", (90, 203), ["", ""]);
    b.part(0, h::RESERVATORIO, "T3", (150, 209), ["", ""]);
    b.part(0, h::BOMBA, "P1", (0, 150), ["", ""]);
    b.part(0, h::LIMITADORA, "V9", (90, 153), ["", ""]);
    b.part(0, valve, "1V1", (60, 84), links);
    b.part(0, carga, "1A1", (63, 12), vinculos);
    b.tube(0, ("P1", "S"), ("T1", "T"));
    b.tube(0, ("V9", "T"), ("T2", "T"));
    b.tube(0, ("1V1", "T"), ("T3", "T"));
    b.tube(0, ("P1", "P"), ("V9", "P"));
    b.tube(0, ("P1", "P"), ("1V1", "P"));
    b.tube(0, ("1V1", "A"), ("1A1", "A"));
    b.tube(0, ("1V1", "B"), ("1A1", "B"));
}

#[test]
fn par2_roda_nos_dois_lados_e_para_ao_fechar_o_centro() {
    let mut b = Bench::new(1);
    b.part(0, "PPE1", "F1", (60, 120), ["", ""]);
    b.part(0, "PVWE5", "1V1", (60, 84), ["YA", "YB"]);
    b.part(0, "PAR2", "M1", (60, 12), ["", ""]);
    b.tube(0, ("F1", "1"), ("1V1", "1"));
    b.tube(0, ("1V1", "4"), ("M1", "1"));
    b.tube(0, ("1V1", "2"), ("M1", "2"));
    b.branch(0, 300, (SWITCH, "SA"), (SOLENOID, "YA"));
    b.branch(0, 340, (SWITCH, "SB"), (SOLENOID, "YB"));
    for (a, b_ativo) in [
        (false, false),
        (true, false),
        (false, false),
        (false, true),
        (false, false),
    ] {
        b.switch("SA", a);
        b.switch("SB", b_ativo);
        b.run(3);
        assert_eq!(b.active("M1"), a || b_ativo, "YA={a} YB={b_ativo}");
    }
}

#[test]
fn hmoto_inverte_com_a_4_3_e_para_sem_vazao() {
    use cade_simu_rs::pneu::oleo::PecaOleo;
    let mut b = Bench::new(1);
    bancada_de_oleo(
        &mut b,
        h::VALVULA_43_FECHADO,
        ["YA", "YB"],
        h::MOTOR,
        ["", ""],
    );
    b.branch(0, 300, (SWITCH, "SA"), (SOLENOID, "YA"));
    b.branch(0, 340, (SWITCH, "SB"), (SOLENOID, "YB"));
    let (_, id) = b.id_of("1A1");
    for sentido in [0, 1, -1, 0] {
        b.switch("SA", sentido > 0);
        b.switch("SB", sentido < 0);
        b.run(3);
        let sim = &b.pages[0].doc.sim;
        assert_eq!(sim.get(id).motor_dir, sentido);
        assert_eq!(sim.is_active(id), sentido != 0);
        let Some(PecaOleo::Motor { rpm, .. }) = sim.fluids.peca_oleo(id as u32) else {
            panic!("motor de óleo ausente");
        };
        assert_eq!(*rpm, if sentido == 0 { 0 } else { 1000 });
    }
}

#[test]
fn valvula_4_3_segue_os_solenoides_e_para_ao_centro() {
    let mut b = Bench::new(1);
    press(&mut b, h::VALVULA_43_FECHADO, ["YA", "YB"], ["", ""]);
    b.branch(0, 300, (SWITCH, "SA"), (SOLENOID, "YA"));
    b.branch(0, 340, (SWITCH, "SB"), (SOLENOID, "YB"));
    b.run(5);
    assert_eq!(b.stroke("1A1"), 0);
    b.switch("SA", true);
    b.run(8);
    b.switch("SA", false);
    b.run(2);
    let middle = b.stroke("1A1");
    assert!(middle > 0 && middle < 1000, "curso {middle}");
    b.run(20);
    assert_eq!(b.stroke("1A1"), middle, "o centro fechado segura a carga");
    b.switch("SA", true);
    b.switch("SB", true);
    b.run(10);
    assert_eq!(b.stroke("1A1"), middle, "as duas bobinas anulam-se");
    b.switch("SA", false);
    b.run_until("recuar", 80, |b| b.stroke("1A1") == 0);
}

#[test]
fn valvulas_de_oleo_deduzem_a_bobina_pelo_nome() {
    let mut b = Bench::new(1);
    press(&mut b, h::VALVULA_43_CIRCULACAO, ["", ""], ["", ""]);
    b.branch(0, 300, (SWITCH, "SA"), (SOLENOID, "1Y1A"));
    b.switch("SA", true);
    b.run_until("avançar", 80, |b| b.stroke("1A1") == 1000);

    let mut b = Bench::new(1);
    press(&mut b, h::VALVULA_42_SOLENOIDE, ["", ""], ["", ""]);
    b.branch(0, 300, (SWITCH, "SA"), (SOLENOID, "1Y1"));
    b.switch("SA", true);
    b.run_until("avançar", 80, |b| b.stroke("1A1") == 1000);
    b.switch("SA", false);
    b.run_until("a mola inverte", 80, |b| b.stroke("1A1") == 0);
}

#[test]
fn fins_de_curso_deduzidos_e_explicitos_noutra_folha() {
    for (links, switches) in [(["", ""], ["1S1", "1S2"]), (["XYZ", "ABC"], ["XYZ", "ABC"])] {
        let mut b = Bench::new(2);
        press(&mut b, h::VALVULA_42_ALAVANCA, ["", ""], links);
        b.branch(1, 300, (LIMIT_NO, switches[0]), (LAMP, "H1"));
        b.branch(1, 340, (LIMIT_NO, switches[1]), (LAMP, "H2"));
        b.run(3);
        assert!(b.active("H1") && !b.active("H2"), "recuado {switches:?}");
        b.switch("1V1", true);
        b.run(10);
        assert!(!b.active("H1") && !b.active("H2"), "a meio {switches:?}");
        b.run_until("avançar", 80, |b| b.stroke("1A1") == 1000);
        b.run(2);
        assert!(!b.active("H1") && b.active("H2"), "avançado {switches:?}");
    }
}

#[test]
fn pressostato_fecha_o_contacto_da_mesma_tag_noutra_folha() {
    let mut b = Bench::new(2);
    press(&mut b, h::VALVULA_42_ALAVANCA, ["", ""], ["", ""]);
    b.part(0, h::PRESSOSTATO, "B1", (-60, 60), ["", ""]);
    b.tube(0, ("1V1", "A"), ("B1", "1"));
    b.branch(1, 300, (CONTACT_NO, "B1"), (LAMP, "H1"));
    b.set_value("B1", "40 bar");
    b.switch("1V1", true);
    b.run(10);
    assert!(!b.active("H1"), "a andar a pressão é a da carga");
    b.run_until("encostar", 80, |b| b.stroke("1A1") == 1000);
    b.run(3);
    assert!(b.active("H1"), "encostado sobe à limitadora");
    b.switch("1V1", false);
    b.run(5);
    assert!(!b.active("H1"));
}

#[test]
fn pressostato_de_ar_tambem_fecha_o_seu_contacto() {
    let mut b = Bench::new(1);
    b.part(0, "PPE1", "F1", (0, 120), ["", ""]);
    b.part(0, "PVWM1", "S1", (60, 60), ["", ""]);
    b.part(0, "PSW1", "B1", (120, 12), ["", ""]);
    let inlet = svg_v1_classe("PSW1", false).unwrap().1[0].nome.clone();
    b.tube(0, ("F1", "1"), ("S1", "1"));
    b.tube(0, ("S1", "2"), ("B1", &inlet));
    b.branch(0, 300, (CONTACT_NO, "B1"), (LAMP, "H1"));
    b.run(5);
    assert!(!b.active("H1"));
    b.switch("S1", true);
    b.run(5);
    assert!(b.active("H1"));
}

/// O contacto 13–14 desenhado no pressostato de ar também se liga por cabos, sem TAG.
#[test]
fn pressostato_de_ar_fecha_o_contacto_dos_seus_bornes() {
    let mut b = Bench::new(1);
    b.part(0, "PPE1", "F1", (0, 120), ["", ""]);
    b.part(0, "PVWM1", "S1", (60, 60), ["", ""]);
    b.part(0, "PSW1", "B1", (120, 300), ["", ""]);
    b.tube(0, ("F1", "1"), ("S1", "1"));
    b.tube(0, ("S1", "2"), ("B1", "1"));
    let (c13, c14) = (b.port(0, "B1", "13"), b.port(0, "B1", "14"));
    assert_eq!((c13, c14), ((117, 291), (123, 291)));
    let doc = b.doc(0);
    for (tipo, tag, at) in [
        (3008, "", (117, 270)),
        (LAMP, "H1", (150, 291)),
        (3009, "", (150, 320)),
    ] {
        let mut item = SchematicItem::new_wire(doc.next_id(), tipo, at.0, at.1, 0, 0);
        item.tag = tag.into();
        doc.items.push(item);
    }
    for (a, z) in [
        ((117, 270), c13),
        (c14, (150, 291)),
        ((150, 303), (150, 320)),
    ] {
        let id = doc.next_id();
        doc.items
            .push(SchematicItem::new_wire(id, 4000, a.0, a.1, z.0, z.1));
    }
    b.run(5);
    assert!(!b.active("H1"), "sem ar o contacto está aberto");
    b.switch("S1", true);
    b.run(5);
    assert!(b.active("H1"), "com ar fecha 13–14");
}

#[test]
fn ar_e_oleo_no_mesmo_tubo_sao_assinalados() {
    let mut b = Bench::new(1);
    press(&mut b, h::VALVULA_42_ALAVANCA, ["", ""], ["", ""]);
    b.part(0, "PPE1", "F1", (-90, 100), ["", ""]);
    b.tube(0, ("F1", "1"), ("P1", "P"));
    b.run(10);
    assert!(!b.pages[0].doc.sim.mixed_fluid_wires.is_empty());
    assert_eq!(b.stroke("1A1"), 0);
}

#[test]
fn acumulador_segura_a_pressao_entre_arranques_da_bomba() {
    // Circuito clássico: pressostato e acumulador depois da retenção, centro fechado.
    let mut b = Bench::new(1);
    b.part(0, h::RESERVATORIO, "T1", (0, 200), ["", ""]);
    b.part(0, h::RESERVATORIO, "T2", (90, 203), ["", ""]);
    b.part(0, h::BOMBA, "P1", (0, 150), ["M1", ""]);
    b.part(0, h::LIMITADORA, "V9", (90, 153), ["", ""]);
    b.part(0, h::RETENCAO, "V2", (0, 120), ["", ""]);
    b.part(0, h::ACUMULADOR, "Z1", (60, 100), ["", ""]);
    b.part(0, h::PRESSOSTATO, "B1", (120, 90), ["", ""]);
    b.tube(0, ("P1", "S"), ("T1", "T"));
    b.tube(0, ("V9", "T"), ("T2", "T"));
    b.tube(0, ("P1", "P"), ("V9", "P"));
    b.tube(0, ("P1", "P"), ("V2", "1"));
    b.tube(0, ("V2", "2"), ("Z1", "1"));
    b.tube(0, ("V2", "2"), ("B1", "1"));
    let motor = SchematicItem::new_wire(b.doc(0).next_id(), 1000, 900, 900, 0, 0);
    let motor_id = motor.id;
    b.doc(0).items.push(motor);
    b.doc(0).items.last_mut().unwrap().tag = "M1".into();
    b.run(30);
    assert!(!b.active("B1"), "motor parado, sem pressão");

    for item in &mut b.doc(0).items {
        if item.tag == "P1" {
            item.set_fluid_links("", "");
        }
    }
    b.run_until("o pressostato fechar a 40 bar", 60, |b| b.active("B1"));
    for item in &mut b.doc(0).items {
        if item.tag == "P1" {
            item.set_fluid_links("M1", "");
        }
    }
    assert!(!b.pages[0].doc.sim.is_active(motor_id));
    b.run(100);
    assert!(b.active("B1"), "o acumulador mantém a pressão");
    assert!(b.stroke("Z1") > 200, "enchimento {}", b.stroke("Z1"));
}

// --- Símbolos hidráulicos do QElectroTech --------------------------------------------------

/// Bomba, limitadora e reservatórios; a válvula e o atuador ficam a cargo de cada teste.
fn qet_supply(b: &mut Bench) {
    b.qet("pipings_under_level", "T1", (0, 300), "");
    b.qet("pipings_under_level", "T2", (200, 303), "");
    b.qet("hydraulic_pump_1", "P1", (0, 250), "");
    b.part(0, h::LIMITADORA, "V9", (90, 250), ["", ""]);
    b.tube(0, ("P1", "S"), ("T1", "T"));
    b.tube(0, ("V9", "T"), ("T2", "T"));
    b.tube(0, ("P1", "P"), ("V9", "P"));
}

#[test]
fn circuito_so_com_simbolos_do_qelectrotech_avanca_e_recua() {
    for (valve, cylinder, rest) in [
        ("control_valve_4-2", "double_acting_cylinders_right", 0),
        ("control_valve_4-2", "double_acting_cylinders_left", 0),
        ("control_valve_4-2", "hydraulic_cylinder_1", 0),
        ("control_valve_4-2", "hydraulic_cylinder_2", 0),
        // Sem recuo: em repouso uma fecha as vias e a outra deixa a bomba em circulação.
        (
            "control_valve_center_open_4-2",
            "hydraulic_cylinder_2",
            1000,
        ),
    ] {
        let mut b = Bench::new(1);
        qet_supply(&mut b);
        b.qet(valve, "1V1", (60, 120), "");
        b.qet(cylinder, "1A1", (60, 20), "");
        b.qet("filter", "Z1", (130, 203), "");
        b.tube(0, ("P1", "P"), ("1V1", "P"));
        b.tube(0, ("1V1", "T"), ("Z1", "1"));
        b.tube(0, ("Z1", "2"), ("T2", "T"));
        b.tube(0, ("1V1", "A"), ("1A1", "A"));
        b.tube(0, ("1V1", "B"), ("1A1", "B"));
        b.branch(0, 400, (SWITCH, "SA"), (SOLENOID, "1Y1"));
        b.run(10);
        assert_eq!(b.stroke("1A1"), 0, "{valve} {cylinder}");
        b.switch("SA", true);
        b.run_until("avançar", 80, |b| b.stroke("1A1") == 1000);
        b.switch("SA", false);
        b.run(60);
        assert_eq!(b.stroke("1A1"), rest, "{valve} {cylinder}");
    }
}

#[test]
fn valvulas_de_tres_vias_do_qelectrotech_movem_um_simples_efeito() {
    for (valve, normally_open) in [
        ("control_valve_3-2", true),
        ("control_valve_3-2_2", false),
        ("three-way_valve_-_manual", false),
        ("three-way_valve-control_electromagnetic", false),
    ] {
        let mut b = Bench::new(1);
        qet_supply(&mut b);
        b.qet(valve, "1V1", (60, 120), "YA");
        b.qet(
            "single_acting_cylinder_-_returned_by_spring",
            "1A1",
            (60, 20),
            "",
        );
        b.tube(0, ("P1", "P"), ("1V1", "P"));
        b.tube(0, ("1V1", "T"), ("T2", "T"));
        b.tube(0, ("1V1", "A"), ("1A1", "A"));
        b.branch(0, 400, (SWITCH, "SA"), (SOLENOID, "YA"));
        let command = if valve.contains("manual") {
            "1V1"
        } else {
            "SA"
        };
        let (off, on) = if normally_open { (1000, 0) } else { (0, 1000) };
        b.run(40);
        assert_eq!(b.stroke("1A1"), off, "{valve} em repouso");
        b.switch(command, true);
        b.run(40);
        assert_eq!(b.stroke("1A1"), on, "{valve} acionada");
    }
}

#[test]
fn valvulas_de_duas_vias_do_qelectrotech_cortam_a_linha() {
    // Nas 2/2 de caixa dupla, tanto faz usar os bornes de uma caixa como os da outra.
    for (valve, ports, open_at_rest) in [
        ("control_valve_normally_closed_2-2", ("P", "A"), false),
        ("control_valve_normally_closed_2-2", ("P'", "A'"), false),
        ("control_valve_normally_open_2-2", ("P", "A"), true),
        ("valve_-_electromagnetic_control", ("P", "A"), false),
        ("valve_-_manual", ("P", "A"), false),
    ] {
        let mut b = Bench::new(1);
        qet_supply(&mut b);
        b.qet(valve, "1V1", (60, 120), "YA");
        b.qet("hydraulic_motor_2", "MH1", (200, 60), "");
        b.tube(0, ("P1", "P"), ("1V1", ports.0));
        b.tube(0, ("1V1", ports.1), ("MH1", "A"));
        b.tube(0, ("MH1", "B"), ("T2", "T"));
        b.branch(0, 400, (SWITCH, "SA"), (SOLENOID, "YA"));
        let command = if valve.contains("manual") {
            "1V1"
        } else {
            "SA"
        };
        b.run(10);
        assert_eq!(b.active("MH1"), open_at_rest, "{valve} em repouso");
        b.switch(command, true);
        b.run(10);
        assert_eq!(b.active("MH1"), !open_at_rest, "{valve} acionada");
    }
}

// --- Aplicação -----------------------------------------------------------------------------

#[test]
fn paleta_coloca_pecas_que_simulam() {
    let (mut app, _) = CadeSimuApp::new();
    let _ = app.update(Message::NewDocument);
    let mut place = |class: &str| {
        let _ = app.update(Message::Canvas(CanvasMessage::PlaceCanonicalComponent {
            symbol_id: class.into(),
            x: 60,
            y: 60,
        }));
        app.doc.items.last().unwrap().clone()
    };
    assert_eq!(place("E_Y001").tipo, SOLENOID, "solenoide nativo");
    let pump = place(h::BOMBA);
    assert_eq!(pump.tipo, 20000);
    assert_eq!(
        pump.value,
        h::peca_da_classe(h::BOMBA).unwrap().valor_inicial
    );
}

#[test]
fn simbolo_do_qelectrotech_entra_com_valor_e_tag_uteis() {
    let (mut app, _) = CadeSimuApp::new();
    let _ = app.update(Message::NewDocument);
    let dic = cade_simu_rs::canonical::global_dictionary().unwrap();
    for (slug, tag, value) in [
        ("hydraulic_pump_2", "-P1", "10 l/min"),
        ("hydraulic_accumulator", "-Z1", "1 l 30 bar"),
        ("control_valve_4-2", "-V1", ""),
    ] {
        let _ = app.update(Message::Canvas(CanvasMessage::PlaceCanonicalComponent {
            symbol_id: dic.get(slug).unwrap().id.clone(),
            x: 60,
            y: 60,
        }));
        let item = app.doc.items.last().unwrap();
        assert_eq!((item.tag.as_str(), item.value.as_str()), (tag, value));
    }
}

#[test]
fn mudar_de_folha_nao_para_a_simulacao() {
    let (mut app, _) = CadeSimuApp::new();
    app.pages = example("Prensa Eletro-hidráulica.json").pages;
    app.active_page_index = 0;
    app.doc = app.pages[0].doc.clone();
    let mut b = example("Prensa Eletro-hidráulica.json");
    b.switch("-Q1", true);
    for (n, page) in b.pages.iter().enumerate() {
        app.pages[n].doc = page.doc.clone();
    }
    app.doc = app.pages[0].doc.clone();
    let _ = app.update(Message::ToggleSimulation);
    assert!(app.sim_running);
    let before = app.status_msg.clone();
    for message in [
        Message::SelectPage(1),
        Message::PrevFolio,
        Message::NextFolio,
        Message::SelectFolio(0),
    ] {
        let was = app.active_page_index;
        let _ = app.update(message);
        assert_ne!(app.active_page_index, was);
        assert!(app.sim_running);
        let _ = app.update(Message::SimTick);
        assert!(app.sim_running, "{before}");
    }
}

#[test]
fn exportar_para_cad_avisa_das_pecas_de_oleo() {
    let b = example("Prensa Eletro-hidráulica.json");
    let report = cade_simu_rs::conversion::for_cad_export(&b.pages[0].doc, 2, false);
    for tag in ["-A1", "-V1", "-P1", "-T1"] {
        assert!(
            report
                .dropped
                .iter()
                .any(|l| l.starts_with(&format!("{tag}:"))),
            "{tag} em {:?}",
            report.dropped
        );
    }
    assert_eq!(report.notes.len(), 1, "{report:?}");
}
