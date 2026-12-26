use super::*;
use crate::project::checks;
use crate::sim::solver::step_simulation_pages;

const LANG: AppLanguage = AppLanguage::Pt;
const SHEET: (f32, f32) = (330.0, 233.0);

struct Bench {
    pages: Vec<ProjectPage>,
}

impl Bench {
    fn blank() -> Self {
        let page = ProjectPage::new(1, "Folha 1", SchematicDocument::default());
        Self { pages: vec![page] }
    }

    fn items(&self) -> &[SchematicItem] {
        &self.pages[0].doc.items
    }

    fn put(&mut self, circuit: &Circuit, at: Point) -> Placed {
        let filling = Filling::free(circuit, &self.pages);
        let at = circuit.settle((900.0, 600.0), at);
        circuit.place(&mut self.pages, 0, &filling, at, true)
    }

    fn switch(&mut self, tag: &str, on: bool) {
        let manual = |i: &&SchematicItem| i.tag == tag && crate::sim::rules::is_item_manual(i);
        let ids: Vec<i32> = self.items().iter().filter(manual).map(|i| i.id).collect();
        assert!(!ids.is_empty(), "{tag}");
        for id in ids {
            self.pages[0].doc.sim.get_mut(id).manual_latched = on;
        }
    }

    fn press(&mut self, tag: &str) {
        self.switch(tag, true);
        self.run(4);
        self.switch(tag, false);
        self.run(4);
    }

    fn run(&mut self, ticks: usize) {
        for _ in 0..ticks {
            step_simulation_pages(&mut self.pages, 50);
        }
    }

    fn state(&self, tag: &str, tipo: i32) -> bool {
        let item = self.items().iter().find(|i| i.tag == tag && i.tipo == tipo);
        self.pages[0].doc.sim.is_active(item.expect(tag).id)
    }

    fn stroke(&self, tag: &str) -> u64 {
        let item = self.items().iter().find(|i| i.tag == tag).expect(tag);
        self.pages[0].doc.sim.get(item.id).timer_elapsed_ms
    }

    fn until(&mut self, what: &str, done: impl Fn(&Self) -> bool) {
        for _ in 0..400 {
            if done(self) {
                return;
            }
            self.run(1);
        }
        panic!("não aconteceu: {what}");
    }

    fn findings(&self) -> Vec<String> {
        let found = checks::inspect(LANG, &self.pages).into_iter();
        found
            .map(|f| format!("{:?} {} {}", f.kind, f.detail, f.place))
            .collect()
    }
}

fn block(name: &str) -> &'static Circuit {
    let found = gallery().iter().find(|c| c.card.name == name);
    found.expect(name)
}

#[test]
fn os_blocos_do_programa_estao_certos() {
    for circuit in gallery() {
        let mut b = Bench::blank();
        b.put(circuit, (24, 24));
        let name = &circuit.card.name;
        assert_eq!(b.findings(), Vec::<String>::new(), "{name}");
        let (x0, y0, x1, y1) = circuit.bounds();
        assert!(x0 >= 0 && y0 >= 0, "{name}");
        assert!(
            x1 <= 330 && y1 <= 215,
            "{name} não cabe na folha: {x1} {y1}"
        );
        for text in [name, &circuit.card.group, &circuit.card.description] {
            assert!(!text.is_empty());
            assert_ne!(AppLanguage::En.tr(text), text, "por traduzir");
        }
    }
}

/// Para ver os desenhos: `SAIDA=pasta cargo test -p rustsimu-core --lib desenha_os_blocos -- --ignored`.
#[test]
#[ignore]
fn desenha_os_blocos() {
    let dir = std::env::var("SAIDA").unwrap();
    for (n, circuit) in gallery().iter().enumerate() {
        let options = crate::export::ExportOptions::default();
        let svg = crate::export::export_drawn_region_to_svg(&circuit.doc, options);
        std::fs::write(format!("{dir}/bloco{n}.svg"), svg.unwrap_or_default()).unwrap();
    }
}

/// Cada um no seu separador, com o texto na língua do utilizador e as TAGs que vai ter.
#[test]
fn os_blocos_do_programa_mostram_se_como_vao_ficar() {
    let domains: Vec<(&str, u8)> = (gallery().iter())
        .map(|c| (c.card.group.as_str(), c.domain()))
        .collect();
    for (group, domain) in domains {
        let expected = match group {
            "Pneumática" => 1,
            "Hidráulica" => 2,
            _ => 0,
        };
        assert_eq!(domain, expected, "{group}");
    }
    let direct = block("Partida direta");
    let english = direct.localized(AppLanguage::En);
    assert_ne!(english.card.name, direct.card.name);
    assert_eq!(english.doc.title_block.title, english.card.name);
    let mut bench = Bench::blank();
    bench.put(direct, (40, 40));
    let filling = Filling::free(direct, &bench.pages);
    let shown = direct.dressed(&filling);
    let tags = |items: &[SchematicItem]| -> BTreeSet<String> {
        let own = items.iter().filter(|i| tags::has_own(i));
        own.map(|i| i.tag.clone()).collect()
    };
    let (before, after) = (tags(bench.items()), tags(&shown.items));
    assert!(before.is_disjoint(&after), "{after:?}");

    // Outra vez: os valores ficam, as TAGs andam.
    let devices = direct.devices(LANG);
    let motor = devices.iter().find(|d| d.tag.contains("M1")).unwrap();
    let mut filling = filling;
    filling.set_value(motor, "3 kW");
    bench.put(direct, (150, 40));
    let next = filling.again(direct, &bench.pages);
    assert_eq!(next.value(motor), "3 kW");
    assert_ne!(next.tag(&motor.tag), filling.tag(&motor.tag));
    let saved = next.with_saved_tags();
    assert_eq!(
        (saved.value(motor), saved.tag(&motor.tag)),
        ("3 kW", &*motor.tag)
    );
}

#[test]
fn a_partida_direta_liga_e_desliga_em_cada_copia() {
    let mut b = Bench::blank();
    let first = b.put(block("Partida direta"), (24, 24));
    let second = b.put(block("Partida direta"), (240, 24));
    assert_eq!(first.ids.len(), second.ids.len());
    assert!(second.links.is_empty());
    assert_eq!(b.findings(), Vec::<String>::new());
    let tags: BTreeSet<&str> = (b.items().iter().filter(|i| second.ids.contains(&i.id)))
        .filter(|i| tags::has_own(i))
        .map(|i| i.tag.as_str())
        .collect();
    let expected = ["-F3", "-F4", "-H2", "-KM2", "-M2", "-Q2", "-S2", "-S3"];
    assert_eq!(tags.into_iter().collect::<Vec<_>>(), expected);

    b.switch("-Q1", true);
    b.switch("-Q2", true);
    b.run(4);
    b.press("-S1");
    assert!(b.state("-M1", 1000) && b.state("-H1", 9008));
    assert!(!b.state("-M2", 1000), "a segunda cópia é outro motor");
    b.press("-S3");
    assert!(b.state("-M2", 1000));
    b.press("-S0");
    assert!(!b.state("-M1", 1000) && b.state("-M2", 1000));
}

#[test]
fn a_inversao_nao_deixa_entrar_os_dois() {
    let mut b = Bench::blank();
    b.put(block("Inversão de marcha"), (24, 24));
    b.switch("-Q1", true);
    b.run(4);
    b.press("-S1");
    assert!(b.state("-KM1", 9000) && b.state("-M1", 1000));
    b.press("-S2");
    assert!(b.state("-KM1", 9000) && !b.state("-KM2", 9000));
    b.press("-S0");
    b.press("-S2");
    assert!(!b.state("-KM1", 9000) && b.state("-KM2", 9000));
    assert!(b.state("-M1", 1000));
}

#[test]
fn a_estrela_passa_a_triangulo() {
    let mut b = Bench::blank();
    b.put(block("Partida estrela-triângulo"), (24, 24));
    b.switch("-Q1", true);
    b.run(4);
    b.press("-S1");
    assert!(b.state("-KM3", 9000) && !b.state("-KM2", 9000), "estrela");
    assert!(b.state("-M1", 1001));
    b.run(110);
    assert!(!b.state("-KM3", 9000) && b.state("-KM2", 9000), "triângulo");
    assert!(b.state("-M1", 1001));
    b.press("-S0");
    assert!(!b.state("-KM1", 9000) && !b.state("-M1", 1001));
}

#[test]
fn os_cilindros_dos_blocos_andam() {
    let mut b = Bench::blank();
    b.put(block("Ciclo automático de um cilindro"), (24, 24));
    b.put(block("Ciclo automático de um cilindro"), (24, 200));
    assert_eq!(b.findings(), Vec::<String>::new());
    b.run(4);
    // `S1` e `S2` na primeira cópia, `S3` e `S4` na segunda.
    b.press("-S3");
    b.until("avançar", |b| b.stroke("2A1") > 940);
    assert_eq!(b.stroke("1A1"), 0);
    b.until("recuar", |b| b.stroke("2A1") == 0);
    b.switch("-S2", true);
    b.until("avançar o primeiro", |b| b.stroke("1A1") > 940);
    b.until("recuar o primeiro", |b| b.stroke("1A1") < 60);
    assert_eq!(b.stroke("2A1"), 0);

    let mut b = Bench::blank();
    b.put(block("Cilindro hidráulico com válvula 4/3"), (24, 24));
    b.run(4);
    b.switch("-S1", true);
    b.until("avançar com óleo", |b| b.stroke("1A1") > 940);
    b.switch("-S1", false);
    b.switch("-S2", true);
    b.until("recuar com óleo", |b| b.stroke("1A1") < 60);

    let mut b = Bench::blank();
    b.put(block("Cilindro com válvula manual"), (24, 24));
    let valve = b.items().iter().find(|i| i.tag == "1V1").unwrap().id;
    b.run(4);
    let start = b.stroke("1A1");
    b.pages[0].doc.sim.get_mut(valve).manual_latched = true;
    b.until("andar com a alavanca", |b| {
        b.stroke("1A1").abs_diff(start) > 900
    });
}

#[test]
fn o_comando_com_selo_mantem_se() {
    let mut b = Bench::blank();
    b.put(block("Liga e desliga com selo"), (24, 24));
    b.run(4);
    b.press("-S1");
    assert!(b.state("-KM1", 9000) && b.state("-H1", 9008));
    b.press("-S0");
    assert!(!b.state("-KM1", 9000));
}

fn wire(id: i32, from: Point, to: Point) -> SchematicItem {
    SchematicItem::new_wire(id, 4000, from.0, from.1, to.0, to.1)
}

fn native(id: i32, tipo: i32, tag: &str, at: Point) -> SchematicItem {
    let mut item = crate::symbols::find_symbol(tipo)
        .unwrap()
        .instantiate(id, at.0, at.1, 0);
    item.tag = tag.into();
    item
}

fn sheet(items: Vec<SchematicItem>) -> Bench {
    let mut b = Bench::blank();
    b.pages[0].doc.items = items;
    b
}

fn saved(b: &Bench, chosen: &[i32]) -> Option<Circuit> {
    let card = Card {
        name: "Selo".into(),
        group: "Comando".into(),
        ..Default::default()
    };
    let chosen = chosen.iter().copied().collect();
    Circuit::from_selection(card, &b.pages, 0, &chosen, &PartsList::default())
}

#[test]
fn guardar_leva_os_nos_que_unem_e_o_ficheiro_devolve_o_mesmo() {
    let mut b = sheet(vec![
        native(1, 9000, "-KM1", (90, 60)),
        wire(2, (90, 30), (90, 60)),
        wire(3, (90, 45), (120, 45)),
        SchematicItem::new_junction(4, 90, 45),
        native(5, 7000, "-KM1", (120, 45)),
        wire(6, (60, 30), (90, 30)),
        SchematicItem::new_junction(7, 90, 30),
        wire(8, (90, 30), (150, 30)),
    ]);
    b.pages[0].doc.items[1].tag = "12".into();
    b.pages[0].doc.items[2].tag = "BUS".into();
    assert!(saved(&b, &[]).is_none() && saved(&b, &[4]).is_none());
    let circuit = saved(&b, &[1, 2, 3, 5]).unwrap();
    // O nó do ramal vai; o que só unia fios de fora não.
    let kinds: Vec<i32> = circuit.doc.items.iter().map(|i| i.tipo).collect();
    assert_eq!(kinds, [9000, 4000, 4000, 4001, 7000]);
    let (x, y, _, _) = circuit.bounds();
    assert!((18..=24).contains(&x) && (18..=24).contains(&y), "{x} {y}");
    let names: Vec<String> = circuit.devices(LANG).into_iter().map(|d| d.name).collect();
    assert_eq!(names, ["Contator / relé"]);

    let dir = std::env::temp_dir().join(format!("rustsimu-blocos-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut shelf = Shelf::open(dir.clone());
    shelf.save(circuit.clone(), "").unwrap();
    let again = Shelf::open(dir.clone());
    assert_eq!(**again.get("Selo").unwrap(), circuit);
    assert_eq!(groups(&again), ["Comando"]);
    // Também se abre como projeto, e um projeto qualquer serve de bloco.
    let project = crate::files::io::load_project(&dir.join("Selo.toml")).unwrap();
    assert_eq!(project.pages[0].doc.items, circuit.doc.items);
    let plain = dir.join("Quadro.json");
    crate::files::io::save_project(&plain, &b.pages, 0).unwrap();
    let imported = shelf.import(&plain).unwrap();
    assert_eq!(imported.card.name, "Quadro");
    assert_eq!(imported.doc.items.len(), b.items().len());
    std::fs::remove_dir_all(&dir).unwrap();

    // O número do fio é do projeto de onde veio; um nome fica.
    b.pages[0].doc.items.clear();
    b.put(&circuit, (60, 60));
    let wires: Vec<&str> = (b.items().iter().filter(|i| i.is_wire()))
        .map(|i| i.tag.as_str())
        .collect();
    assert_eq!(wires, ["", "BUS"]);
}

#[test]
fn o_bloco_liga_se_ao_que_esta_fora_e_nao_se_mexe_por_dentro() {
    // Duas bobinas com o borne de cima solto: no bloco ficam como estão.
    let b = sheet(vec![
        native(1, 8000, "-S1", (60, 60)),
        native(2, 9000, "-KM1", (60, 84)),
    ]);
    let circuit = saved(&b, &[1, 2]).unwrap();
    let mut b = sheet(vec![
        native(1, 8001, "-S0", (60, 30)),
        wire(2, (30, 99), (90, 99)),
    ]);
    let placed = b.put(&circuit, (60, 63));
    let ends: Vec<(Point, Point)> = placed.links.iter().map(|l| (l.from, l.to)).collect();
    // O fio de cima chega ao botão; entre o botão e a bobina do bloco não aparece nenhum.
    assert_eq!(ends, [((60, 42), (60, 63))]);
    // A bobina acaba em cima do fio que lá estava: fica o nó.
    let dots: Vec<Point> = (b.items().iter().filter(|i| i.is_junction()))
        .map(|i| (i.x1, i.y1))
        .collect();
    assert_eq!(dots, [(60, 99)]);
    let filling = Filling::free(&circuit, &b.pages);
    assert_eq!((filling.tag("-S1"), filling.tag("km1")), ("-S2", "-KM2"));

    // Sem ligações automáticas não se traça nada.
    let mut b = sheet(vec![native(1, 8001, "-S0", (60, 30))]);
    assert!(circuit
        .preview(b.pages[0].doc.clone(), (60, 63), false)
        .is_empty());
    assert_eq!(
        circuit
            .preview(b.pages[0].doc.clone(), (60, 63), true)
            .len(),
        1
    );
    circuit.place(&mut b.pages, 0, &Filling::default(), (60, 63), false);
    assert_eq!(b.items().len(), 3);
}

#[test]
fn as_ligacoes_deduzidas_ficam_as_mesmas() {
    // Cilindro e válvula sem nada escrito: `1V1` com `1Y1`, `A` com os únicos fins de curso.
    let mut b = Bench::blank();
    let doc = &mut b.pages[0].doc;
    for (class, tag, x) in [("PAL2", "-A9", 60), ("PVWE4", "1V1", 120)] {
        let (id, _) = crate::editing::place_by_id(doc, class, (x, 60), 0).unwrap();
        doc.items.iter_mut().find(|i| i.id == id).unwrap().tag = tag.into();
    }
    for (tipo, tag, x) in [(8012, "-S1", 60), (8012, "-S2", 90), (9003, "1Y1", 120)] {
        let id = doc.next_id();
        doc.items.push(native(id, tipo, tag, (x, 120)));
    }
    let circuit = saved(&b, &[1, 2, 3, 4, 5]).unwrap();
    let placed = b.put(&circuit, (180, 60));
    let links = |b: &Bench, id: i32| {
        let item = b.items().iter().find(|i| i.id == id).unwrap();
        item.fluid_links().map(str::to_string)
    };
    // O cilindro que lá estava deixou de ser o único: fica escrito o que era dele.
    assert_eq!(links(&b, 1), ["S1", "S2"]);
    assert_eq!(links(&b, placed.ids[0]), ["S3", "S4"]);
    // As válvulas continuam a deduzir-se.
    assert_eq!(links(&b, 2), ["", ""]);
    assert_eq!(links(&b, placed.ids[1]), ["", ""]);

    // Uma TAG escrita à mão leva atrás quem a usa.
    let mut filling = Filling::free(&circuit, &b.pages);
    filling.set_tag("1Y1", "-Y50");
    let placed = circuit.place(&mut b.pages, 0, &filling, (30, 300), true);
    assert_eq!(links(&b, placed.ids[1]), ["Y50", ""]);
}

#[test]
fn os_valores_mudam_so_no_aparelho() {
    let circuit = block("Partida estrela-triângulo");
    let timer = |b: &Bench| {
        let item = b.items().iter().find(|i| i.tipo == 9004).unwrap();
        item.timer_effective_seconds()
    };
    let mut b = Bench::blank();
    let mut filling = Filling::free(circuit, &b.pages);
    let device = circuit.devices(LANG).into_iter().find(|d| d.tag == "-KT1");
    let device = device.unwrap();
    assert_eq!((device.value.as_str(), device.seconds), ("5", true));
    filling.set_value(&device, "8,5");
    circuit.place(&mut b.pages, 0, &filling, (24, 24), true);
    assert_eq!(timer(&b), 8.5);
}

#[test]
fn o_bloco_nao_sai_da_folha() {
    for circuit in gallery() {
        for at in [(0, 0), (330, 0), (165, 230), (-50, 900)] {
            let at = circuit.settle(SHEET, at);
            let (x0, y0, x1, y1) = circuit.area_at(at);
            assert!(x0 >= 6 && y0 >= 6 && x1 <= 324 && y1 <= 227, "{at:?}");
            assert_eq!((at.0 % 3, at.1 % 3), (0, 0));
        }
    }
    // Um que não cabe fica onde se pôs.
    assert_eq!(block("Partida direta").settle((60.0, 60.0), (9, 9)), (9, 9));
}
