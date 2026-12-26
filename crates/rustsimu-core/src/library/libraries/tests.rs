use super::*;
use crate::model::symbol::LibraryLink;
use crate::model::{ProjectDocument, ProjectPage, SchematicDocument, SchematicItem};
use crate::sim::graph::item_pin_points;

const PT: AppLanguage = AppLanguage::Pt;

/// Uma pasta só para um teste, que se apaga no fim.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("rustsimu-bib-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn ours(tipo: i32) -> Symbol {
    let def = crate::symbols::find_symbol_ref(tipo).unwrap();
    Symbol::from_ours(def, PT).unwrap()
}

/// Uma biblioteca com uma cópia de cada peça nossa que se pode redesenhar.
fn everything(libraries: &mut Libraries, name: &str) -> String {
    let key = libraries.create(name).unwrap();
    libraries
        .change(&key, |library| {
            for def in bases() {
                let mut symbol = Symbol::from_ours(def, PT).unwrap();
                symbol.id = format!("s{}", def.tipo);
                library.symbols.push(symbol);
            }
        })
        .unwrap();
    key
}

#[test]
fn cada_peca_nossa_serve_de_ponto_de_partida() {
    let mut count = 0;
    for def in bases() {
        let symbol = Symbol::from_ours(def, PT).unwrap_or_else(|| panic!("{}", def.tipo));
        let made = define(&format!("prova/{}", def.tipo), &symbol)
            .unwrap_or_else(|e| panic!("{} {}: {e}", def.tipo, def.name));
        assert_eq!(made.base(), Some(def.tipo));
        let at = |s: &SymbolDef| s.pins.iter().map(|p| p.conn_pos).collect::<Vec<_>>();
        assert_eq!(at(made.def()), at(def), "{}", def.name);
        let names = |s: &SymbolDef| s.pins.iter().map(|p| p.default_label).collect::<Vec<_>>();
        assert_eq!(names(made.def()), names(def), "{}", def.name);
        // O desenho é o mesmo, sem os círculos dos bornes, que são da folha.
        let theirs =
            crate::symbols::svg_symbol::get_parsed_svg(made.def().drawing().unwrap().idle).unwrap();
        let mine = crate::symbols::svg_symbol::get_parsed_svg(def.svg_paths().unwrap().0).unwrap();
        assert_eq!(
            theirs.shapes.len(),
            mine.shapes.len() - mine.terminals().len(),
            "{}",
            def.name
        );
        assert!(theirs.terminals().is_empty());
        count += 1;
    }
    assert!(count > 170, "{count}");
}

#[test]
fn o_desenho_escreve_se_e_le_se_igual() {
    for def in bases() {
        let symbol = Symbol::from_ours(def, PT).unwrap();
        for text in [&symbol.drawing, &symbol.active] {
            if !text.is_empty() {
                assert_eq!(&drawing::read(text).unwrap().write(), text, "{}", def.name);
            }
        }
    }
}

/// O mesmo desenho como outro programa o guardaria: outra escala e origem, com estilos, um grupo
/// rodado e sem marcas nos bornes.
fn foreign(symbol: &Symbol, lying: bool) -> String {
    let xml = roxmltree::Document::parse(&symbol.drawing).unwrap();
    let group = xml.descendants().find(|n| n.has_tag_name("g")).unwrap();
    let inner = &symbol.drawing
        [group.first_child().unwrap().range().start..group.last_child().unwrap().range().end];
    let turn = if lying { "rotate(-90)" } else { "" };
    format!(
        "<?xml version=\"1.0\"?><svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100mm\" \
         height=\"100mm\" viewBox=\"-300 -300 600 600\"><style>.t{{stroke:#000;fill:none}}</style>\
         <rect x=\"-300\" y=\"-300\" width=\"600\" height=\"600\" fill=\"white\"/>\
         <g class=\"t\" style=\"stroke-width:0.8\" transform=\"translate(12.5 -40) scale(0.5) {turn}\">{inner}</g></svg>"
    )
}

#[test]
fn um_desenho_de_fora_fica_a_medida_da_nossa_peca() {
    // Contacto NA e NF, contactor de três polos, disjuntor, bobina, lâmpada, fusível.
    for tipo in [7000, 7001, 2000, 6003, 9000, 9008, 5000] {
        let ours = ours(tipo);
        for lying in [false, true] {
            let text = foreign(&ours, lying);
            let read = Symbol::from_svg(&text, "Um", &ours.like)
                .unwrap_or_else(|e| panic!("{tipo} {lying}: {e}"));
            assert_eq!(read.terminals, ours.terminals, "{tipo} {lying}");
            define("fora/um", &read).unwrap();
            let area = |s: &Symbol| drawing::read(&s.drawing).unwrap().area();
            let (a, b) = (area(&read), area(&ours));
            for (a, b) in [(a.0, b.0), (a.1, b.1), (a.2, b.2), (a.3, b.3)] {
                // Os nossos acabam a 4 do borne, onde a folha põe o círculo.
                assert!((a - b).abs() < 5.0, "{tipo} {lying}: {a} {b}");
            }
        }
    }
}

#[test]
fn um_desenho_de_fora_guarda_circulos_textos_e_tracejados() {
    let text = r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 80">
        <path d="M20 0V20M20 60V80" stroke="black"/>
        <circle cx="20" cy="40" r="20" style="fill:none;stroke:#000000"/>
        <line x1="4" y1="40" x2="36" y2="40" stroke="#000" stroke-dasharray="3 2"/>
        <text x="14" y="44" font-size="10">CR</text>
        </svg>"##;
    let symbol = Symbol::from_svg(text, "Relay coil", "t9000").unwrap();
    assert_eq!(symbol.id, "relay-coil");
    let read = drawing::read(&symbol.drawing).unwrap();
    use crate::symbols::svg_symbol::SvgShape as S;
    let count = |f: fn(&S) -> bool| read.shapes.iter().filter(|s| f(s)).count();
    assert_eq!(count(|s| matches!(s, S::Circle { .. })), 1);
    assert_eq!(count(|s| matches!(s, S::Line { dashed: true, .. })), 1);
    assert_eq!(
        count(|s| matches!(s, S::Text { text, .. } if text == "CR")),
        1
    );
    assert_eq!(symbol.terminals.len(), 2);
}

#[test]
fn os_bornes_marcados_num_desenho_trazem_os_nomes() {
    let text = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="-10 -10 80 80" data-standard="48px">
        <path d="M0 0V48M48 0V48M0 24H48" stroke="black"/>
        <circle class="qet-terminal" cx="0" cy="0" r="4" fill="red" data-name="L1"/>
        <circle id="c7" class="qet-terminal" cx="0" cy="48" r="4" fill="red" data-label="T1"/>
        </svg>"#;
    let symbol = Symbol::from_svg(text, "Barra", "").unwrap();
    let read: Vec<_> = (symbol.terminals.iter())
        .map(|t| (t.name.as_str(), t.x, t.y))
        .collect();
    // Já está nas medidas da folha: a 48 um do outro, e não a 96.
    assert_eq!(read, [("L1", 0, 0), ("T1", 0, 48)]);
    assert!(!symbol.drawing.contains("<circle"));
}

#[test]
fn um_desenho_sem_bornes_que_se_vejam_diz_o_que_falta() {
    let text = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 40 40">
        <rect x="5" y="5" width="30" height="30" stroke="black" fill="none"/></svg>"#;
    assert!(Symbol::from_svg(text, "Caixa", "t9000").is_err());
    // Sozinho serve: é só um desenho.
    let drawing = Symbol::from_svg(text, "Caixa", "").unwrap();
    assert!(drawing.terminals.is_empty());
    let made = define("fora/caixa", &drawing).unwrap();
    assert_eq!(made.base(), None);
    assert!(Symbol::from_svg("isto não é um desenho", "x", "").is_err());
    assert!(Symbol::from_svg("<svg xmlns=\"http://www.w3.org/2000/svg\"/>", "x", "").is_err());
}

const HAND_WRITTEN: &str = r#"
name = "NEMA"

[[symbols]]
name = "Contact NO"
like = "t7000"
drawing = "contact.svg"
terminals = [{ name = "1", x = 0, y = 0 }, { name = "2", x = 0.0, y = 96.0 }]

[[symbols]]
id = "fora"
drawing = "../../segredo.svg"

[[symbols]]
id = "torto"
drawing = "contact.svg"
terminals = [{ name = "1", x = 5, y = 0 }]

[[symbols]]
id = "curto"
like = "t7000"
drawing = "contact.svg"
"#;

#[test]
fn le_uma_biblioteca_escrita_a_mao_e_diz_o_que_esta_mal() {
    let folder = Folder::new("mao");
    let dir = folder.0.join("NEMA");
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(folder.0.join("segredo.svg"), &ours(7000).drawing).unwrap();
    std::fs::write(dir.join("contact.svg"), &ours(7000).drawing).unwrap();
    std::fs::write(dir.join(FILE), HAND_WRITTEN).unwrap();
    let mut libraries = Libraries::open(folder.0.clone());
    let library = libraries.get("NEMA").unwrap();
    assert_eq!(library.symbols.len(), 1);
    assert_eq!(library.symbols[0].id, "contact");
    let wrong: Vec<&str> = library.problems.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(wrong, ["fora", "torto", "curto"]);
    // Com símbolos por ler, não se reescreve: perdia-os.
    assert!(libraries.put("NEMA", None, ours(7001)).is_err());
    assert_eq!(
        std::fs::read_to_string(dir.join(FILE)).unwrap(),
        HAND_WRITTEN
    );

    // Corrigido por fora, volta a ler-se.
    let fixed = HAND_WRITTEN
        .split("[[symbols]]")
        .take(2)
        .collect::<Vec<_>>();
    std::fs::write(dir.join(FILE), fixed.join("[[symbols]]")).unwrap();
    assert!(libraries.reload());
    assert!(!libraries.reload());
    assert!(libraries.get("NEMA").unwrap().problems.is_empty());
    let id = libraries.put("NEMA", None, ours(7001)).unwrap();
    assert!(dir.join(format!("{id}.svg")).exists());
    // O ficheiro com o nome que o utilizador lhe deu continua a ser o do símbolo dele.
    assert!(std::fs::read_to_string(dir.join(FILE))
        .unwrap()
        .contains("contact.svg"));
}

#[test]
fn guarda_muda_e_apaga_simbolos() {
    let folder = Folder::new("guarda");
    let mut libraries = Libraries::open(folder.0.clone());
    let key = libraries.create("Minha / ABNT").unwrap();
    assert!(libraries.folder(&key).unwrap().starts_with(&folder.0));
    assert_eq!(libraries.get(&key).unwrap().title(), "Minha / ABNT");
    assert_ne!(libraries.create("Minha / ABNT").unwrap(), key);
    let a = libraries.put(&key, None, ours(7000)).unwrap();
    let b = libraries.put(&key, None, ours(7000)).unwrap();
    assert_ne!(a, b);
    let renamed = Symbol {
        name: "Outro nome".into(),
        ..ours(7000)
    };
    assert_eq!(libraries.put(&key, Some(&a), renamed).unwrap(), a);
    // O texto do ficheiro aguenta aspas, barras e linhas.
    let notes = "Símbolos \"da\" escola\nC:\\pasta";
    libraries.rename(&key, "ABNT", notes).unwrap();
    let read = Libraries::open(folder.0.clone());
    let library = read.get(&key).unwrap();
    assert_eq!((library.title(), library.symbols.len()), ("ABNT", 2));
    assert_eq!(library.description, notes);
    assert_eq!(library.get(&a).unwrap().title(), "Outro nome");
    assert_eq!(read.search("outro").count(), 1);
    assert_eq!(read.search("na").count(), 2, "também pela peça nossa que é");

    let mine = libraries.folder(&key).unwrap().join("notas.txt");
    std::fs::write(&mine, "minhas").unwrap();
    libraries.remove_symbol(&key, &b).unwrap();
    assert_eq!(libraries.get(&key).unwrap().symbols.len(), 1);
    assert!(!libraries
        .folder(&key)
        .unwrap()
        .join(format!("{b}.svg"))
        .exists());
    libraries.remove(&key).unwrap();
    assert!(libraries.get(&key).is_none());
    assert!(mine.exists(), "só se apaga o que é da biblioteca");
}

#[test]
fn leva_uma_biblioteca_num_zip() {
    let (here, there) = (Folder::new("zip-a"), Folder::new("zip-b"));
    let mut mine = Libraries::open(here.0.clone());
    let key = mine.create("NEMA").unwrap();
    let id = mine.put(&key, None, ours(7000)).unwrap();
    let zip = mine.export(&key).unwrap();
    let mut theirs = Libraries::open(there.0.clone());
    let incoming = Incoming::read(&zip).unwrap();
    let (got, merged) = theirs.import(&incoming, false).unwrap();
    assert_eq!((got.as_str(), merged.added), (key.as_str(), 1));
    assert_eq!(
        theirs.get(&key).unwrap().symbols,
        mine.get(&key).unwrap().symbols
    );

    let changed = Symbol {
        id: id.clone(),
        ..ours(7001)
    };
    mine.change(&key, |l| l.symbols[0] = changed.clone())
        .unwrap();
    let incoming = Incoming::read(&mine.export(&key).unwrap()).unwrap();
    assert_eq!(theirs.compare(&incoming).different, 1);
    theirs.import(&incoming, false).unwrap();
    assert_ne!(theirs.get(&key).unwrap().symbols[0], changed);
    let (_, merged) = theirs.import(&incoming, true).unwrap();
    assert_eq!((merged.updated, merged.different), (1, 0));
    assert_eq!(theirs.get(&key).unwrap().symbols[0], changed);
    assert!(Incoming::read(b"nada").is_err());
}

#[test]
fn um_simbolo_troca_de_desenho_e_de_peca() {
    let text = foreign(&ours(7000), true);
    let loose = Symbol::from_svg(&text, "Um", "").unwrap();
    assert_eq!(loose.terminals.len(), 2);
    let mut contact = loose.as_part("t7000").unwrap();
    assert_eq!(contact.terminals, ours(7000).terminals);
    contact.terminals[0].name = "3".into();
    // Com o desenho de outro, conserva os nomes; e o acionado tem de ter os bornes no sítio.
    let other = contact.redrawn(&foreign(&ours(7001), false)).unwrap();
    assert_eq!(other.terminals, contact.terminals);
    assert_ne!(other.drawing, contact.drawing);
    let both = contact.with_active(&ours(7001).drawing).unwrap();
    assert!(!both.active.is_empty());
    assert!(contact.with_active(&ours(2001).drawing).is_err());
    assert!(contact.as_part("t2001").is_err());
    assert_eq!(both.as_part("").unwrap().like, "");
    let shown = both.preview(true, true).unwrap();
    assert!(roxmltree::Document::parse(&shown).is_ok());
    assert!(shown.contains(">3</text>"));
}

#[test]
fn a_copia_dos_nossos_simbolos_tem_todos() {
    let folder = Folder::new("copia");
    let mut libraries = Libraries::open(folder.0.clone());
    let key = libraries.copy_ours("Cópia", PT).unwrap();
    let read = Libraries::open(folder.0.clone());
    let library = read.get(&key).unwrap();
    assert_eq!(library.symbols.len(), bases().count());
    assert!(library.problems.is_empty());
}

fn example() -> ProjectDocument {
    let doc = crate::files::starter::build_dol_starter_preset();
    ProjectDocument::new(vec![ProjectPage::new(1, "Partida", doc)], 0)
}

/// O contacto da nossa peça com os bornes um módulo mais afastados.
fn taller(tipo: i32) -> Symbol {
    let mut symbol = ours(tipo);
    symbol.id = "alto".into();
    symbol.terminals[0].name = "1".into();
    symbol.terminals[1].name = "2".into();
    symbol.terminals[1].y += 48;
    symbol
}

#[test]
fn um_projeto_com_outra_biblioteca_simula_igual() {
    let folder = Folder::new("simula");
    let mut libraries = Libraries::open(folder.0.clone());
    let key = everything(&mut libraries, "Igual");
    let run = |doc: &mut SchematicDocument| {
        let mut seen = Vec::new();
        for step in 0..40 {
            match step {
                5 => crate::sim::rules::set_manual_by_tag(doc, "-S1", true),
                12 => crate::sim::rules::set_manual_by_tag(doc, "-S1", false),
                _ => {}
            }
            crate::sim::solver::step_simulation(doc, 50);
            let states = doc.items.iter().map(|i| doc.sim.get(i.id));
            seen.push(states.collect::<Vec<_>>());
        }
        seen
    };
    let before = example();
    let mut after = before.clone();
    let changed = apply(&mut after.pages, libraries.get(&key).unwrap());
    let parts = |p: &ProjectDocument| {
        let items = p.pages[0].doc.items.iter();
        items
            .filter(|i| base(&format!("t{}", i.tipo)).is_some())
            .count()
    };
    assert_eq!(changed, parts(&before));
    let (a, b) = (
        run(&mut before.pages[0].doc.clone()),
        run(&mut after.pages[0].doc.clone()),
    );
    assert_eq!(a, b);
    // Aplicar outra vez não muda nada, e voltar atrás dá a folha que era.
    assert_eq!(apply(&mut after.pages, libraries.get(&key).unwrap()), 0);
    assert_eq!(restore(&mut after.pages), changed);
    assert_eq!(after.pages[0].doc.items, before.pages[0].doc.items);
}

#[test]
fn os_fios_seguem_os_bornes_do_simbolo_novo() {
    let mut doc = SchematicDocument::default();
    let id = crate::editing::place_native(&mut doc, 7000, (60, 60), 0, false).unwrap();
    doc.items
        .push(SchematicItem::new_wire(90, 4000, 60, 30, 60, 60));
    doc.items
        .push(SchematicItem::new_wire(91, 4000, 60, 72, 60, 102));
    let to = define("alta/alto", &taller(7000)).unwrap();
    assert!(redraw(&mut doc, id, Some(to)));
    let part = doc.items.iter().find(|i| i.id == id).unwrap();
    assert_eq!(item_pin_points(part), [(60, 60), (60, 78)]);
    assert_eq!(part.pins[..2], ["1".to_string(), "2".to_string()]);
    assert!(doc
        .items
        .iter()
        .any(|i| i.is_wire() && (i.y1, i.y2) == (78, 102)));
    assert!(redraw(&mut doc, id, None));
    let part = doc.items.iter().find(|i| i.id == id).unwrap();
    assert_eq!(item_pin_points(part), [(60, 60), (60, 72)]);
    assert_eq!(part.pins[..2], ["13".to_string(), "14".to_string()]);
    // Um símbolo de outra peça não serve.
    let coil = define("alta/bobina", &ours(9000)).unwrap();
    assert!(!redraw(&mut doc, id, Some(coil)));
}

#[test]
fn o_projeto_leva_os_simbolos_e_as_duas_versoes() {
    let folder = Folder::new("projeto");
    let mut doc = SchematicDocument::default();
    for (i, x) in [30, 60, 90].into_iter().enumerate() {
        crate::editing::place_native(&mut doc, 7000, (x, 60), 0, false).unwrap();
        doc.items[i].tag = format!("-K{i}");
    }
    let mut old = ours(7000);
    old.id = "alto".into();
    let (old, new) = (
        define("projeto/alto", &old).unwrap(),
        define("projeto/alto", &taller(7000)).unwrap(),
    );
    let ids: Vec<i32> = doc.items.iter().map(|i| i.id).collect();
    redraw(&mut doc, ids[0], Some(old));
    redraw(&mut doc, ids[1], Some(new));
    // Um símbolo que é só desenho, com dois bornes.
    let only = Symbol {
        id: "marca".into(),
        name: "Marca".into(),
        like: String::new(),
        ..ours(7000)
    };
    let only = define("projeto/marca", &only).unwrap();
    let mut item = only.def().instantiate(50, 120, 60, 1);
    item.library = Some(only.link());
    doc.items.push(item);
    let pins: Vec<_> = doc.items.iter().map(item_pin_points).collect();
    let pages = vec![ProjectPage::new(1, "Um", doc)];
    for ext in ["toml", "json", "qet"] {
        let path = folder.0.join(format!("p.{ext}"));
        crate::files::io::save_project(&path, &pages, 0).unwrap();
        let read = crate::files::io::load_project(&path).unwrap();
        let items = &read.pages[0].doc.items;
        assert_eq!(items.len(), 4, "{ext}");
        let got: Vec<_> = items.iter().map(item_pin_points).collect();
        assert_eq!(got, pins, "{ext}");
        let links: Vec<_> = (items.iter())
            .map(|i| i.library.as_ref().and_then(LibraryLink::definition))
            .map(|d| d.map(std::ptr::from_ref))
            .collect();
        let wanted = [Some(old), Some(new), None, Some(only)].map(|d| d.map(std::ptr::from_ref));
        assert_eq!(links, wanted, "{ext}");
        assert_eq!(read.symbols.len(), 3, "{ext}");
        // Guardado outra vez, é o mesmo projeto.
        let again = ProjectDocument::new(read.pages.clone(), 0);
        assert_eq!(again.symbols, read.symbols, "{ext}");
    }
    // O `.cad` só conhece as nossas: ficam as peças, sem o desenho solto.
    let path = folder.0.join("p.cad");
    crate::files::io::save_document(&path, &pages[0].doc).unwrap();
    let read = crate::files::io::load_project(&path).unwrap();
    let kinds: Vec<i32> = read.pages[0].doc.items.iter().map(|i| i.tipo).collect();
    assert_eq!(kinds, [7000, 7000, 7000]);
}

#[test]
fn uma_peca_de_biblioteca_coloca_se_como_a_nossa() {
    let folder = Folder::new("coloca");
    let mut libraries = Libraries::open(folder.0.clone());
    let key = libraries.create("Coloca").unwrap();
    let coil = libraries.put(&key, None, ours(9000)).unwrap();
    let contact = libraries.put(&key, None, ours(7000)).unwrap();
    let mut doc = SchematicDocument::default();
    let part = |id: &str| crate::library::LibraryPart::User(format!("{key}/{id}"));
    for (part, x) in [(part(&coil), 30), (part(&coil), 60), (part(&contact), 90)] {
        assert_eq!(
            crate::library::LibraryPart::from_code(&part.code()),
            Some(part.clone())
        );
        assert!(crate::library::part_svg(&part, true).is_some());
        let id = crate::editing::place_part_wired(&mut doc, &part, (x, 60), 0, true).unwrap();
        let item = doc.items.iter().find(|i| i.id == id).unwrap();
        assert_eq!(crate::library::LibraryPart::of(item), Some(part));
    }
    let tags: Vec<&str> = doc.items.iter().map(|i| i.tag.as_str()).collect();
    let mut plain = SchematicDocument::default();
    for (tipo, x) in [(9000, 30), (9000, 60), (7000, 90)] {
        crate::editing::place_native(&mut plain, tipo, (x, 60), 0, true).unwrap();
    }
    let ours: Vec<&str> = plain.items.iter().map(|i| i.tag.as_str()).collect();
    assert_eq!(tags, ours);
    // Na lista de peças é a mesma peça.
    let name = |d: &SchematicDocument| crate::symbols::identity::part_name(&d.items[0]);
    assert_eq!(name(&doc), name(&plain));
}

#[test]
fn a_verificacao_nao_muda_com_o_desenho() {
    let folder = Folder::new("verifica");
    let mut libraries = Libraries::open(folder.0.clone());
    let key = everything(&mut libraries, "Verifica");
    let mut project = example();
    let look = |p: &ProjectDocument| crate::project::checks::inspect(PT, &p.pages).len();
    let before = look(&project);
    apply(&mut project.pages, libraries.get(&key).unwrap());
    assert_eq!(look(&project), before);
}

#[test]
fn atualizar_leva_as_pecas_a_versao_da_biblioteca() {
    let folder = Folder::new("atualiza");
    let mut libraries = Libraries::open(folder.0.clone());
    let key = libraries.create("Atualiza").unwrap();
    let id = libraries.put(&key, None, ours(7000)).unwrap();
    let mut doc = SchematicDocument::default();
    let part = crate::library::LibraryPart::User(format!("{key}/{id}"));
    crate::editing::place_part_wired(&mut doc, &part, (60, 60), 0, true).unwrap();
    let mut pages = vec![ProjectPage::new(1, "Um", doc)];
    let library = |l: &Libraries| l.get(&key).unwrap().clone();
    assert_eq!(outdated(&pages, &library(&libraries)), 0);
    libraries.put(&key, Some(&id), taller(7000)).unwrap();
    let library = library(&libraries);
    assert_eq!(outdated(&pages, &library), 1);
    assert_eq!(item_pin_points(&pages[0].doc.items[0])[1], (60, 72));
    assert_eq!(refresh(&mut pages, &library), 1);
    assert_eq!(item_pin_points(&pages[0].doc.items[0])[1], (60, 78));
    assert_eq!(
        (outdated(&pages, &library), refresh(&mut pages, &library)),
        (0, 0)
    );
}
