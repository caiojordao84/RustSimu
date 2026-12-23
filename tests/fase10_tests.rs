//! Fase 10: tubos de ar e de óleo, cor pela pressão e válvula configurável.

use cade_simu_rs::dictionary::global_concept_dictionary;
use cade_simu_rs::io;
use cade_simu_rs::model::{ProjectPage, SchematicDocument, SchematicItem, TUBO};
use cade_simu_rs::pneu::contrato::{EstadoCarretel, ParVias, Valvula};
use cade_simu_rs::pneu::hidraulica as h;
use cade_simu_rs::pneu::motor::{valvula_3_2_nc, valvula_5_2, valvula_5_3, Centro53};
use cade_simu_rs::pneu::oleo::{valvula_4_2, valvula_4_3, Centro43};
use cade_simu_rs::pneu::pressao::{pintura, texto, Pintura};
use cade_simu_rs::pneu::valvula::{ConfigValvula, Eletro, Lado, Manual};
use cade_simu_rs::pneu::{svg_v1_classe, NoFluido};
use cade_simu_rs::sim::{is_item_manual, step_simulation_pages};
use cade_simu_rs::symbols::find_symbol_ref;

const TICK_MS: u64 = 100;
const SWITCH: i32 = 8008;
const SOLENOID: i32 = 9003;

struct Bench {
    pages: Vec<ProjectPage>,
}

impl Bench {
    fn new() -> Self {
        Self {
            pages: vec![ProjectPage::new(
                1,
                "Folha 1".to_string(),
                SchematicDocument::default(),
            )],
        }
    }

    fn doc(&mut self) -> &mut SchematicDocument {
        &mut self.pages[0].doc
    }

    fn part(&mut self, class: &str, tag: &str, at: (i32, i32)) {
        let concept = global_concept_dictionary()
            .get_by_fluidsim_class(class)
            .unwrap_or_else(|| panic!("classe {class} sem conceito"));
        let doc = self.doc();
        let mut item = SchematicItem::new_wire(doc.next_id(), 20000, at.0, at.1, at.0, at.1);
        item.tag = tag.into();
        item.value = h::peca_da_classe(class)
            .map_or("", |p| p.valor_inicial)
            .into();
        item.qet_type = Some(class.into());
        item.symbol_id = Some(class.into());
        item.concept_id = Some(concept.concept_id.clone());
        doc.items.push(item);
    }

    fn native(&mut self, tipo: i32, tag: &str, at: (i32, i32)) -> i32 {
        let doc = self.doc();
        let id = doc.next_id();
        let mut item = find_symbol_ref(tipo)
            .unwrap()
            .instantiate(id, at.0, at.1, 0);
        item.tag = tag.into();
        doc.items.push(item);
        id
    }

    /// Válvula configurável, como a biblioteca a coloca.
    fn valve(&mut self, cfg: &ConfigValvula, tag: &str, at: (i32, i32), links: [&str; 2]) {
        let doc = self.doc();
        let mut item = SchematicItem::new_symbol(doc.next_id(), 20000, at.0, at.1, tag);
        item.qet_type = Some(cfg.codigo());
        item.symbol_id = Some(cfg.codigo());
        item.set_fluid_links(links[0], links[1]);
        doc.items.push(item);
    }

    fn port(&self, tag: &str, port: &str) -> (i32, i32) {
        let item = self.pages[0]
            .doc
            .items
            .iter()
            .find(|i| i.tag == tag)
            .expect(tag);
        if let Some(sym) = find_symbol_ref(item.tipo) {
            return sym
                .world_pins(item)
                .into_iter()
                .find(|p| p.1 == port)
                .expect(port)
                .2;
        }
        let (_, ports) = svg_v1_classe(item.symbol_id_or_slug().unwrap(), false).unwrap();
        let p = ports
            .iter()
            .find(|p| p.nome == port)
            .unwrap_or_else(|| panic!("{tag} sem via {port}: {ports:?}"));
        (item.x1 + p.x, item.y1 + p.y)
    }

    fn tube(&mut self, from: (&str, &str), to: (&str, &str), oil: bool) -> i32 {
        let a = self.port(from.0, from.1);
        let b = self.port(to.0, to.1);
        let doc = self.doc();
        let id = doc.next_id();
        let mut tube = SchematicItem::new_wire(id, TUBO, a.0, a.1, b.0, b.1);
        tube.subvariant = i32::from(oil);
        doc.items.push(tube);
        id
    }

    /// Ramo de 24 V com um contacto em série com uma carga.
    fn branch(&mut self, x: i32, contact: (i32, &str), load: (i32, &str)) {
        let doc = self.doc();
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
        let ids: Vec<i32> = self.pages[0]
            .doc
            .items
            .iter()
            .filter(|i| i.tag == tag && is_item_manual(i))
            .map(|i| i.id)
            .collect();
        assert!(!ids.is_empty(), "{tag} não é um comando manual");
        for id in ids {
            self.pages[0].doc.sim.set_latched(id, on);
        }
    }

    fn run(&mut self, ticks: usize) {
        for _ in 0..ticks {
            step_simulation_pages(&mut self.pages, TICK_MS);
        }
    }

    fn id_of(&self, tag: &str) -> i32 {
        self.pages[0]
            .doc
            .items
            .iter()
            .find(|i| i.tag == tag)
            .expect(tag)
            .id
    }

    fn stroke(&self, tag: &str) -> u64 {
        self.pages[0].doc.sim.get(self.id_of(tag)).timer_elapsed_ms
    }

    fn active(&self, tag: &str) -> bool {
        self.pages[0].doc.sim.is_active(self.id_of(tag))
    }
}

fn cylinder_ports(class: &str) -> Vec<String> {
    svg_v1_classe(class, false)
        .unwrap()
        .1
        .into_iter()
        .map(|p| p.nome)
        .collect()
}

// --- Tubos e pressão ------------------------------------------------------------------------

#[test]
fn tubo_mostra_a_pressao_em_bar_e_escurece_com_ela() {
    let mut b = Bench::new();
    b.part("PPE1", "F1", (0, 300));
    b.part("PVWM1", "S1", (60, 200));
    let tube = b.tube(("F1", "1"), ("S1", "1"), false);
    b.run(3);
    let reading = b.pages[0].doc.sim.tube_reading(tube).unwrap();
    assert_eq!(reading.estado, NoFluido::Suprimento);
    assert_eq!(texto(reading), "6,0 bar");
    assert!(matches!(pintura(reading), Pintura::Cor(..)));
}

#[test]
fn tubo_de_oleo_ligado_a_pecas_de_ar_e_engano() {
    let mut b = Bench::new();
    b.part("PPE1", "F1", (0, 300));
    b.part("PVWM1", "S1", (60, 200));
    let tube = b.tube(("F1", "1"), ("S1", "1"), true);
    b.run(3);
    assert!(b.pages[0].doc.sim.mixed_fluid_wires.contains(&tube));
    assert_eq!(
        pintura(b.pages[0].doc.sim.tube_reading(tube).unwrap()),
        Pintura::Erro
    );
}

#[test]
fn gerador_de_vacuo_depende_da_alimentacao_na_via_1() {
    let gerador = global_concept_dictionary()
        .get_by_fluidsim_class("PAV1")
        .unwrap();
    assert_eq!(gerador.canonical_pins, ["1", "2"]);
    let mut b = Bench::new();
    b.part("PPE1", "F1", (0, 300));
    b.part("PVWM1", "S1", (60, 200));
    b.part("PAV1", "V1", (120, 120));
    b.part("PVWM1", "S2", (180, 200));
    b.tube(("F1", "1"), ("S1", "1"), false);
    let entrada = b.tube(("S1", "2"), ("V1", "1"), false);
    // A via 1 de S2 fica fechada em repouso, vedando o tubo de sucção.
    let succao = b.tube(("V1", "2"), ("S2", "1"), false);
    b.run(3);
    let leitura = |b: &Bench, id| b.pages[0].doc.sim.tube_reading(id).unwrap();
    assert!(!leitura(&b, entrada).vacuo);
    assert!(!leitura(&b, succao).vacuo);

    b.switch("S1", true);
    b.run(3);
    assert_eq!(texto(leitura(&b, entrada)), "6,0 bar");
    assert_eq!(texto(leitura(&b, succao)), "Vácuo");
    assert_ne!(pintura(leitura(&b, entrada)), pintura(leitura(&b, succao)));

    b.switch("S1", false);
    b.run(3);
    assert_eq!(leitura(&b, entrada).kpa, 0);
    assert!(!leitura(&b, succao).vacuo);
}

#[test]
fn ventosa_faz_vacuo_com_ar_na_via_1_e_comuta_o_vacuostato_no_mesmo_passo() {
    let mut b = Bench::new();
    b.part("PPE1", "F1", (60, 150));
    b.part("PVWM1", "S1", (60, 90));
    let cup = b.native(10507, "A1", (78, 111));
    assert_eq!(b.port("A1", "Y1+"), (84, 105));
    assert_eq!(b.port("A1", "Y1-"), (90, 105));
    assert_eq!(b.port("A1", "1"), (81, 120));
    assert_eq!(b.port("A1", "3"), (96, 120));
    // O solenoide do ejetor fica sempre ligado; o ar chega pela válvula S1.
    b.native(3008, "+24V", b.port("A1", "Y1+"));
    b.native(3009, "0V", b.port("A1", "Y1-"));
    b.tube(("F1", "1"), ("S1", "1"), false);
    let tube = b.tube(("S1", "2"), ("A1", "1"), false);
    let detector = b.native(7576, "A1", (156, 90));
    for on in [false, true, false] {
        b.switch("S1", on);
        b.run(1);
        let sim = &b.pages[0].doc.sim;
        assert_eq!(sim.get(cup).vacuum_active, on);
        assert_eq!(sim.get(cup).active, on);
        assert_eq!(sim.get(detector).sensor_triggered, on);
    }

    // Óleo na via 1 não alimenta o ejetor.
    b.doc()
        .items
        .iter_mut()
        .find(|i| i.id == tube)
        .unwrap()
        .subvariant = 1;
    b.switch("S1", true);
    b.run(1);
    let sim = &b.pages[0].doc.sim;
    assert!(sim.mixed_fluid_wires.contains(&tube));
    assert!(!sim.get(cup).vacuum_active);
}

#[test]
fn ventosa_sem_ar_na_via_1_nao_faz_vacuo_so_com_o_solenoide() {
    let mut b = Bench::new();
    b.part("PPE1", "F1", (90, 150));
    let cup = b.native(10507, "A1", (78, 111));
    b.native(3008, "+24V", b.port("A1", "Y1+"));
    b.native(3009, "0V", b.port("A1", "Y1-"));
    b.run(2);
    assert!(!b.pages[0].doc.sim.get(cup).vacuum_active);
    let tube = b.tube(("F1", "1"), ("A1", "1"), false);
    b.run(2);
    let sim = &b.pages[0].doc.sim;
    assert_eq!(sim.tube_reading(tube).unwrap().estado, NoFluido::Suprimento);
    assert!(sim.get(cup).vacuum_active);
}

#[test]
fn atuadores_com_eletrovalvula_so_se_movem_com_ar_na_via_1() {
    for tipo in [10500, 10502, 10506, 10508, 10509] {
        let mut b = Bench::new();
        b.part("PPE1", "F1", (300, 300));
        let id = b.native(tipo, "A1", (60, 60));
        b.native(3008, "+24V", b.port("A1", "Y1+"));
        b.native(3009, "0V", b.port("A1", "Y1-"));
        b.run(10);
        let st = b.pages[0].doc.sim.get(id);
        assert_eq!(st.actuator_pos_permille, 0, "{tipo} mexeu sem ar");
        assert_eq!(st.motor_dir, 0, "{tipo} mexeu sem ar");
        b.tube(("F1", "1"), ("A1", "1"), false);
        b.run(10);
        let st = b.pages[0].doc.sim.get(id);
        assert!(st.actuator_pos_permille > 0, "{tipo} parado com ar");
    }

    // A mola não precisa de ar: o 10501 avança sozinho, desligado.
    let mut b = Bench::new();
    let id = b.native(10501, "A1", (60, 60));
    b.run(10);
    assert_eq!(b.pages[0].doc.sim.get(id).actuator_pos_permille, 1000);
}

#[test]
fn ventosa_simples_agarra_com_o_vacuo_da_via_2_do_gerador() {
    let mut b = Bench::new();
    b.part("PPE1", "F1", (60, 120));
    b.part("PVWM1", "S1", (60, 90));
    b.part("PAV1", "V1", (84, 90));
    b.part("PAV1S", "A1", (90, 111));
    let cup = b.doc().items.iter().find(|i| i.tag == "A1").unwrap().id;
    assert_eq!(b.port("A1", "1"), (90, 111));
    b.tube(("F1", "1"), ("S1", "1"), false);
    b.tube(("S1", "2"), ("V1", "1"), false);
    let tube = b.tube(("V1", "2"), ("A1", "1"), false);
    for on in [false, true, false] {
        b.switch("S1", on);
        b.run(1);
        let sim = &b.pages[0].doc.sim;
        assert_eq!(sim.tube_reading(tube).unwrap().vacuo, on);
        assert_eq!(sim.get(cup).vacuum_active, on);
        assert_eq!(sim.get(cup).active, on);
    }
}

#[test]
fn vacuostatos_vigiam_a_ventosa_simples_e_o_gerador_pela_tag() {
    let mut b = Bench::new();
    b.part("PPE1", "F1", (60, 120));
    b.part("PVWM1", "S1", (60, 90));
    b.part("PAV1", "V1", (84, 90));
    b.part("PAV1S", "A1", (90, 111));
    b.tube(("F1", "1"), ("S1", "1"), false);
    b.tube(("S1", "2"), ("V1", "1"), false);
    b.tube(("V1", "2"), ("A1", "1"), false);
    let na_ventosa = b.native(7576, "A1", (156, 90));
    let no_gerador = b.native(7588, "V1", (204, 90));
    // Com a TAG de origem, vigia a única ventosa da folha.
    let sem_tag = b.native(7576, "-P", (252, 90));
    let outro = b.native(7576, "B9", (300, 90));
    for on in [false, true, false] {
        b.switch("S1", on);
        b.run(1);
        let sim = &b.pages[0].doc.sim;
        assert_eq!(sim.get(na_ventosa).sensor_triggered, on);
        assert_eq!(sim.get(no_gerador).sensor_triggered, on);
        assert_eq!(sim.get(sem_tag).sensor_triggered, on);
        assert!(!sim.get(outro).sensor_triggered);
    }
}

#[test]
fn pressostato_de_ar_respeita_a_pressao_de_ajuste_e_ignora_o_vacuo() {
    let mut b = Bench::new();
    b.part("PPE1", "F1", (60, 120));
    b.part("PVWM1", "S1", (60, 90));
    b.part("PAV1", "V1", (84, 90));
    b.part("PSW1", "B1", (60, 30));
    b.part("PSW1", "B2", (120, 30));
    b.part("PSW1", "B3", (180, 30));
    b.tube(("F1", "1"), ("S1", "1"), false);
    b.tube(("S1", "2"), ("V1", "1"), false);
    b.tube(("S1", "2"), ("B1", "1"), false);
    b.tube(("S1", "2"), ("B2", "1"), false);
    // B3 fica na linha de vácuo do gerador.
    b.tube(("V1", "2"), ("B3", "1"), false);
    let id = |b: &mut Bench, tag: &str| b.doc().items.iter().find(|i| i.tag == tag).unwrap().id;
    let (b1, b2, b3) = (id(&mut b, "B1"), id(&mut b, "B2"), id(&mut b, "B3"));
    for (tag, valor) in [("B1", "4 bar"), ("B2", "8 bar")] {
        b.doc()
            .items
            .iter_mut()
            .find(|i| i.tag == tag)
            .unwrap()
            .value = valor.into();
    }
    b.switch("S1", true);
    b.run(3);
    let sim = &b.pages[0].doc.sim;
    // A fonte dá 6 bar: chega para o ajuste de 4 bar, não para o de 8 bar.
    assert!(sim.is_active(b1));
    assert!(!sim.is_active(b2));
    assert!(!sim.is_active(b3));
    b.switch("S1", false);
    b.run(3);
    assert!(!b.pages[0].doc.sim.is_active(b1));
}

// --- Válvula configurável -------------------------------------------------------------------

#[test]
fn valvula_configuravel_5_2_comanda_o_cilindro_pelo_solenoide() {
    let mut b = Bench::new();
    b.part("PPE1", "F1", (0, 300));
    b.valve(
        &ConfigValvula::predefinida_5_2(),
        "1V1",
        (120, 102),
        ["", ""],
    );
    b.part("PAL2", "1A1", (126, 12));
    let cyl = cylinder_ports("PAL2");
    b.tube(("F1", "1"), ("1V1", "1"), false);
    b.tube(("1V1", "4"), ("1A1", &cyl[0]), false);
    b.tube(("1V1", "2"), ("1A1", &cyl[1]), false);
    b.branch(300, (SWITCH, "S1"), (SOLENOID, "1Y1"));
    b.run(20);
    let rest = b.stroke("1A1");
    assert!(!b.active("1V1"));
    b.switch("S1", true);
    b.run(30);
    assert!(b.active("1V1"));
    assert_eq!(b.stroke("1A1"), 1000 - rest, "o solenoide comuta a válvula");
    b.switch("S1", false);
    b.run(30);
    assert_eq!(b.stroke("1A1"), rest, "a mola devolve-a");
}

#[test]
fn valvula_configuravel_manual_com_mola_e_um_botao() {
    let mut cfg = ConfigValvula::predefinida_3_2();
    cfg.esquerdo = Lado {
        manual: Some(Manual::Botao),
        ..Lado::default()
    };
    let mut b = Bench::new();
    b.part("PPE1", "F1", (0, 300));
    b.valve(&cfg, "1S1", (120, 102), ["", ""]);
    b.part("PAL1", "1A1", (126, 12));
    b.tube(("F1", "1"), ("1S1", "1"), false);
    b.tube(("1S1", "2"), ("1A1", &cylinder_ports("PAL1")[0]), false);
    let item = b.pages[0]
        .doc
        .items
        .iter()
        .find(|i| i.tag == "1S1")
        .unwrap();
    assert!(is_item_manual(item));
    assert!(cade_simu_rs::sim::rules::is_item_momentary(item));
    b.run(5);
    assert_eq!(b.stroke("1A1"), 0);
    b.switch("1S1", true);
    b.run(30);
    assert_eq!(b.stroke("1A1"), 1000);
    b.switch("1S1", false);
    b.run(30);
    assert_eq!(b.stroke("1A1"), 0);
}

#[test]
fn valvula_configuravel_pilotada_por_pressao() {
    let mut cfg = ConfigValvula::predefinida_3_2();
    cfg.esquerdo = Lado {
        eletro: Some(Eletro::Piloto),
        ..Lado::default()
    };
    let mut b = Bench::new();
    b.part("PPE1", "F1", (0, 300));
    b.part("PVWM1", "S1", (60, 200));
    b.valve(&cfg, "1V1", (180, 102), ["", ""]);
    b.part("PAL1", "1A1", (186, 12));
    b.tube(("F1", "1"), ("S1", "1"), false);
    b.tube(("F1", "1"), ("1V1", "1"), false);
    b.tube(("S1", "2"), ("1V1", "12"), false);
    b.tube(("1V1", "2"), ("1A1", &cylinder_ports("PAL1")[0]), false);
    b.run(5);
    assert_eq!(b.stroke("1A1"), 0);
    b.switch("S1", true);
    b.run(30);
    assert_eq!(b.stroke("1A1"), 1000, "o piloto 12 comuta a válvula");
    b.switch("S1", false);
    b.run(30);
    assert_eq!(b.stroke("1A1"), 0);
}

#[test]
fn servopilotada_nao_comuta_sem_alimentacao() {
    let mut cfg = ConfigValvula::predefinida_3_2();
    cfg.esquerdo.pilotada = true;
    let mut b = Bench::new();
    b.valve(&cfg, "1V1", (120, 102), ["", ""]);
    b.branch(300, (SWITCH, "S1"), (SOLENOID, "1Y1"));
    b.switch("S1", true);
    b.run(5);
    assert!(
        !b.active("1V1"),
        "sem ar na via 1 o servo não empurra o carretel"
    );
    b.part("PPE1", "F1", (0, 300));
    b.tube(("F1", "1"), ("1V1", "1"), false);
    b.run(5);
    assert!(b.active("1V1"));
}

#[test]
fn valvula_configuravel_de_oleo_4_3_para_ao_centro() {
    let mut b = Bench::new();
    b.part(h::RESERVATORIO, "T1", (0, 200));
    b.part(h::RESERVATORIO, "T2", (90, 203));
    b.part(h::RESERVATORIO, "T3", (150, 209));
    b.part(h::BOMBA, "P1", (0, 150));
    b.part(h::LIMITADORA, "V9", (90, 153));
    b.valve(
        &ConfigValvula::predefinida_4_3(),
        "1V1",
        (60, 84),
        ["YA", "YB"],
    );
    b.part(h::CILINDRO_DUPLO, "1A1", (63, 12));
    b.tube(("P1", "S"), ("T1", "T"), true);
    b.tube(("V9", "T"), ("T2", "T"), true);
    b.tube(("1V1", "T"), ("T3", "T"), true);
    b.tube(("P1", "P"), ("V9", "P"), true);
    b.tube(("P1", "P"), ("1V1", "P"), true);
    b.tube(("1V1", "A"), ("1A1", "A"), true);
    b.tube(("1V1", "B"), ("1A1", "B"), true);
    b.branch(300, (SWITCH, "SA"), (SOLENOID, "YA"));
    b.branch(340, (SWITCH, "SB"), (SOLENOID, "YB"));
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
    assert!(b.pages[0].doc.sim.mixed_fluid_wires.is_empty());
}

/// As válvulas de sempre como predefinições: a tabela de vias é a mesma em cada posição.
#[test]
fn predefinicoes_tem_as_tabelas_das_valvulas_antigas() {
    fn pares(v: &Valvula) -> Vec<(String, String)> {
        let mut p: Vec<(String, String)> = v
            .pares_ligados()
            .iter()
            .map(|ParVias { a, b }| {
                let (a, b) = (a.clone(), b.clone());
                if a <= b {
                    (a, b)
                } else {
                    (b, a)
                }
            })
            .collect();
        p.sort();
        p
    }
    let estados = [
        EstadoCarretel::Repouso,
        EstadoCarretel::Acionado,
        EstadoCarretel::Centro,
    ];
    type Antiga = Box<dyn Fn(EstadoCarretel) -> Valvula>;
    let casos: Vec<(&str, ConfigValvula, Antiga)> = vec![
        (
            "3/2 (PVWM1, PVWE1)",
            ConfigValvula::predefinida_3_2(),
            Box::new(|e| valvula_3_2_nc(e, Vec::new())),
        ),
        (
            "5/2 (PVWE4, PVWM8)",
            ConfigValvula::predefinida_5_2(),
            Box::new(|e| valvula_5_2(e, Vec::new())),
        ),
        (
            "5/3 centro fechado (PVWE5)",
            ConfigValvula::predefinida_5_3(),
            Box::new(|e| valvula_5_3(e, Centro53::Fechado)),
        ),
        (
            "5/3 centro em escape (PVWE5E)",
            {
                let mut c = ConfigValvula::predefinida_5_3();
                c.casas[1] = vec![(2, 3), (4, 5)];
                c
            },
            Box::new(|e| valvula_5_3(e, Centro53::Escape)),
        ),
        (
            "5/3 centro sob pressão (PVWE5P)",
            {
                let mut c = ConfigValvula::predefinida_5_3();
                c.casas[1] = vec![(1, 2), (1, 4)];
                c
            },
            Box::new(|e| valvula_5_3(e, Centro53::Pressao)),
        ),
        (
            "4/2 (HV42E, HV42M)",
            ConfigValvula::predefinida_4_2(),
            Box::new(valvula_4_2),
        ),
        (
            "4/3 centro fechado (HV43F)",
            ConfigValvula::predefinida_4_3(),
            Box::new(|e| valvula_4_3(e, Centro43::Fechado)),
        ),
        (
            "4/3 em circulação (HV43C)",
            {
                let mut c = ConfigValvula::predefinida_4_3();
                c.casas[1] = vec![(1, 3)];
                c
            },
            Box::new(|e| valvula_4_3(e, Centro43::Circulacao)),
        ),
    ];
    for (nome, cfg, antiga) in casos {
        for e in estados {
            let old = antiga(e);
            if old.estado != e || (e == EstadoCarretel::Centro && !old.tem_centro()) {
                continue;
            }
            let new = Valvula::nova(e, cfg.tabela(), Vec::new());
            assert_eq!(pares(&new), pares(&old), "{nome} em {e:?}");
        }
        // Em repouso, a predefinição desenha-se e simula na mesma posição que a antiga.
        let rest = if cfg.casas.len() == 3 {
            EstadoCarretel::Centro
        } else {
            EstadoCarretel::Repouso
        };
        assert_eq!(cfg.estado_da_posicao(cfg.inicial), rest, "{nome}");
    }
}

#[test]
fn valvula_configuravel_sobrevive_a_gravar_em_todos_os_formatos_nativos() {
    let mut cfg = ConfigValvula::predefinida_5_3();
    cfg.esquerdo.manual = Some(Manual::Alavanca);
    cfg.descricao = Some("Válvula do avanço; lenta".into());
    let mut b = Bench::new();
    b.valve(&cfg, "1V1", (120, 102), ["Y1", "Y2"]);
    let dir = std::env::temp_dir().join(format!("rustsimu_fase10_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for ext in ["json", "toml", "qet"] {
        let path = dir.join(format!("valvula.{ext}"));
        io::save_project(&path, &b.pages, 0).unwrap();
        let back = io::load_project(&path).unwrap().pages;
        let item = back[0]
            .doc
            .items
            .iter()
            .find(|i| i.tag == "1V1")
            .unwrap_or_else(|| panic!("válvula perdida em {ext}"));
        let read = ConfigValvula::de_codigo(item.symbol_id_or_slug().unwrap())
            .unwrap_or_else(|| panic!("configuração perdida em {ext}"));
        assert_eq!(read, cfg, "{ext}");
        assert_eq!(item.fluid_links(), ["Y1", "Y2"], "{ext}");
    }
    let _ = std::fs::remove_dir_all(&dir);
}

// --- Biblioteca e painel ------------------------------------------------------------------

#[test]
fn painel_muda_a_valvula_colocada_e_desfaz() {
    use cade_simu_rs::canvas_view::CanvasMessage;
    use cade_simu_rs::{CadeSimuApp, Message};
    let (mut app, _) = CadeSimuApp::new();
    let _ = app.update(Message::NewDocument);
    let preset = ConfigValvula::predefinida_5_2();
    let _ = app.update(Message::Canvas(CanvasMessage::PlaceCanonicalComponent {
        symbol_id: preset.codigo(),
        x: 120,
        y: 102,
    }));
    let item = app.doc.items.last().unwrap().clone();
    assert_eq!(item.tag, "1V1");
    assert_eq!(item.symbol_id.as_deref(), Some(preset.codigo().as_str()));
    assert_eq!(item.pins[0..5], ["4", "2", "5", "1", "3"].map(String::from));
    assert!(item.fluid_links().iter().all(|l| l.is_empty()));

    app.selected_id = Some(item.id);
    let mut c = preset.clone();
    c.casas.push(vec![]);
    c.casas.swap(1, 2);
    c.inicial = 1;
    let _ = app.update(Message::SetValveConfig(c.codigo()));
    let changed = app.doc.items.iter().find(|i| i.id == item.id).unwrap();
    assert_eq!(changed.qet_type.as_deref(), Some(c.codigo().as_str()));
    assert!(app.is_modified);

    // Um código inválido não muda nada.
    let _ = app.update(Message::SetValveConfig("VALV:V=9".into()));
    let still = app.doc.items.iter().find(|i| i.id == item.id).unwrap();
    assert_eq!(still.qet_type.as_deref(), Some(c.codigo().as_str()));

    let _ = app.update(Message::Undo);
    let back = app.doc.items.iter().find(|i| i.id == item.id).unwrap();
    assert_eq!(back.qet_type.as_deref(), Some(preset.codigo().as_str()));
}
