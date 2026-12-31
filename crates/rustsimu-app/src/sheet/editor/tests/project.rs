//! O que muda o projeto todo: as folhas, os números dos fios, as propriedades e a tabela de peças.

use super::*;

#[test]
fn propriedades_do_projeto_em_todas_as_folhas_e_desfazer() {
    let mut e = editor();
    e.add_page(AppLanguage::default());
    let titles: Vec<_> = e
        .pages
        .iter()
        .map(|p| p.doc.title_block.title.clone())
        .collect();
    let mut info = rustsimu_core::sheet::pages::ProjectInfo::of(&e.pages, e.active);
    info.title = "QCG-01".into();
    assert!(e.set_project_info(&info));
    assert!(!e.set_project_info(&info), "nada mudou");
    assert!(e.pages.iter().all(|p| p.doc.title_block.title == "QCG-01"));
    assert!(e.undo());
    let back: Vec<_> = e
        .pages
        .iter()
        .map(|p| p.doc.title_block.title.clone())
        .collect();
    assert_eq!(back, titles);
}

#[test]
fn os_fios_novos_recebem_numero_e_desfazem_se_de_uma_vez() {
    use rustsimu_core::model::SchematicItem;
    let reference = |doc: &mut SchematicDocument, x: i32| {
        let id = doc.next_id();
        let mut link = SchematicItem::new_junction(id, x, 90);
        link.tipo = 4013;
        link.tag = "A".into();
        doc.items.push(link);
    };
    let wire = |e: &mut Editor, x: i32| {
        e.edit(|doc| {
            rustsimu_core::editing::draw_wire(doc, 4000, (x, 30), (x, 90), true);
        })
    };
    let tags = |e: &Editor| -> Vec<Vec<String>> {
        let page = |p: &ProjectPage| {
            let wires = p.doc.items.iter().filter(|i| i.is_wire());
            wires.map(|w| w.tag.clone()).collect()
        };
        e.pages.iter().map(page).collect()
    };
    let mut e = Editor::new(Vec::new(), 0, PartsList::default());
    e.edit_pages(|pages| numbering::set_automatic(pages, true, true));
    wire(&mut e, 30);
    wire(&mut e, 60);
    // Uma folha nova continua a numerar, sem repetir.
    e.insert_page(1, 0, AppLanguage::Pt);
    wire(&mut e, 30);
    assert_eq!(tags(&e), [vec!["1", "2"], vec!["3"]]);
    e.edit(|doc| reference(doc, 30));
    e.show_page(0);
    // A referência junta os dois: o número da outra folha muda, e volta ao desfazer.
    e.edit(|doc| reference(doc, 60));
    assert_eq!(tags(&e), [vec!["1", "2"], vec!["2"]]);
    e.undo();
    assert_eq!(tags(&e), [vec!["1", "2"], vec!["3"]]);
    assert_eq!(e.active, 0);
    e.redo();
    assert_eq!(tags(&e), [vec!["1", "2"], vec!["2"]]);

    // Escrever um número letra a letra é um só passo, nas duas folhas.
    let id = e.pages[1].doc.items[0].id;
    e.show_page(1);
    for text in ["2", "24", "24V"] {
        e.edit_pages_merged("n", |pages| numbering::rename(pages, 1, id, text));
    }
    assert_eq!(tags(&e), [vec!["1", "24V"], vec!["24V"]]);
    e.undo();
    assert_eq!(tags(&e), [vec!["1", "2"], vec!["2"]]);
}

#[test]
fn mudar_o_nome_de_um_sensor_muda_as_partes_eletricas_e_desfaz_se_de_uma_vez() {
    use rustsimu_core::sim::solver::{follow, followers};
    let mut e = editor();
    place(&mut e, 1125, 60.0, 60.0);
    place(&mut e, 1125, 120.0, 60.0);
    place(&mut e, 9000, 180.0, 60.0);
    e.edit(|doc| {
        let items = &mut doc.items;
        (items[0].tag, items[1].tag) = ("-PT01".into(), "-PT02".into());
        let body = &mut items[2];
        (body.tipo, body.tag) = (0, "PT01".into());
        body.pins = Default::default();
        body.symbol_id = Some("PSAN".into());
    });
    let tags = |e: &Editor| -> Vec<String> {
        let items = &e.doc().items;
        items.iter().map(|i| i.tag.clone()).collect()
    };
    let id = e.doc().items[2].id;
    let units = followers(&e.pages, 0, id);
    assert_eq!(units.len(), 1);
    // A meio da escrita o nome é o do outro sensor, e não o leva atrás.
    for text in ["", "PT", "PT02", "PT020"] {
        e.edit_pages_merged("n", |pages| {
            let item = pages[0].doc.items.iter_mut().find(|i| i.id == id);
            item.unwrap().tag = text.into();
            follow(pages, &units, text);
        });
    }
    assert_eq!(tags(&e), ["-PT020", "-PT02", "PT020"]);
    assert_eq!(followers(&e.pages, 0, id).len(), 1);
    e.undo();
    assert_eq!(tags(&e), ["-PT01", "-PT02", "PT01"]);
    e.redo();
    assert_eq!(tags(&e), ["-PT020", "-PT02", "PT020"]);
}

#[test]
fn desfazer_volta_a_folha_que_mudou() {
    let mut e = editor();
    place(&mut e, 8000, 60.0, 60.0);
    e.add_page(AppLanguage::default());
    assert_eq!((e.active, e.pages.len()), (1, 2));
    assert!(e.undo(), "tira a folha nova");
    assert_eq!((e.active, e.pages.len(), e.doc().items.len()), (0, 1, 1));
    assert!(e.undo());
    assert_eq!(e.active, 0);
    assert!(e.doc().items.is_empty());
}

#[test]
fn folhas_inserir_mover_apagar_e_desfazer() {
    let mut e = editor();
    let lang = AppLanguage::default();
    place(&mut e, 8000, 60.0, 60.0);
    e.add_page(lang);
    e.insert_page(0, 0, lang);
    let names = |e: &Editor| e.pages.iter().map(|p| p.name.clone()).collect::<Vec<_>>();
    assert_eq!(e.active, 0);
    assert_eq!(e.pages.iter().map(|p| p.id).collect::<Vec<_>>(), [1, 2, 3]);
    assert!(e.rename_page(0, " Capa "));
    assert!(!e.rename_page(0, "  "));
    assert!(e.move_page(0, 2));
    assert_eq!((e.active, names(&e)[2].as_str()), (2, "Capa"));
    assert_eq!(e.pages[0].doc.items.len(), 1, "o desenho vai com a folha");
    assert!(e.delete_page(0));
    assert_eq!(e.pages.len(), 2);
    assert!(e.undo());
    assert_eq!(e.pages.len(), 3);
    assert_eq!(e.pages[0].doc.items.len(), 1);
    assert!(e.redo());
    assert!(e.delete_page(0) && !e.delete_page(0), "a última fica");

    let mut props = PageProperties::of(&e.pages[e.active]);
    props.title = "Prensa".into();
    let group = Group::new("Quadro", "Comando");
    assert!(e.set_page_properties(&props, &group));
    assert!(!e.set_page_properties(&props, &group), "igual não conta");
    assert_eq!(e.doc().title_block.title, "Prensa");
}

#[test]
fn as_folhas_mudam_de_grupo_e_volta_se_atras() {
    let lang = AppLanguage::Pt;
    let mut e = editor();
    e.add_page(lang);
    e.add_page(lang);
    let start = e.pages.clone();
    let panel = Group::new("Quadro", "Comando");
    let groups = |e: &Editor| e.pages.iter().map(Group::of).collect::<Vec<_>>();
    let none = Group::default();

    // A folha agrupada fica à vista, e uma nova a seguir entra no mesmo grupo.
    e.show_page(1);
    assert!(e.regroup(&[1], |_| panel.clone()));
    assert!(
        !e.regroup(&[e.active], |_| panel.clone()),
        "igual não conta"
    );
    assert_eq!(Group::of(&e.pages[e.active]), panel);
    assert_eq!(groups(&e), [none.clone(), none.clone(), panel.clone()]);
    e.add_page(lang);
    assert_eq!((e.active, Group::of(&e.pages[3])), (3, panel.clone()));

    // Pelas propriedades, a folha vai ter com as do grupo num só passo.
    e.show_page(0);
    let mut props = PageProperties::of(&e.pages[0]);
    props.name = "Bomba".into();
    assert!(e.set_page_properties(&props, &panel));
    assert_eq!(e.pages[e.active].name, "Bomba");
    assert_eq!(e.active, 1);
    assert!(e.undo());
    assert_eq!(groups(&e), [none.clone(), none, panel.clone(), panel]);

    while e.undo() {}
    assert_eq!(e.pages.len(), 1);
    for _ in 0..2 {
        assert!(e.redo());
    }
    assert_eq!(e.pages, start);
}

#[test]
fn a_tabela_de_pecas_acompanha_o_que_se_faz() {
    let mut e = editor();
    place(&mut e, 9000, 60.0, 60.0);
    e.insert_parts_table((200.0, 120.0));
    let id = e.selected.unwrap();
    let height = |e: &Editor| e.item(id).map(|i| i.y2 - i.y1);
    assert!(!e.refresh_tables(), "já vem feita");
    let one = height(&e).unwrap();

    // Outra peça de outro género dá outra linha; desfazer tira-a.
    place(&mut e, 9010, 90.0, 60.0);
    assert!(e.refresh_tables());
    let two = height(&e).unwrap();
    assert!(two > one);
    for (back, expected) in [(true, one), (false, two)] {
        assert!(if back { e.undo() } else { e.redo() });
        e.refresh_tables();
        assert_eq!(height(&e), Some(expected));
    }

    // Anda como as outras peças e não muda de tamanho.
    let (x, y) = e.item(id).map(|i| (i.x1, i.y1)).unwrap();
    e.select(Some(id));
    assert!(e.start_drag(x as f32 + 6.0, y as f32 + 6.0, 1.0, true));
    e.drag_to(x as f32 + 36.0, y as f32 + 18.0);
    e.end_drag();
    let item = e.item(id).unwrap();
    assert_eq!((item.x1, item.y1), (x + 30, y + 12));
    assert_eq!(height(&e), Some(two));
    assert!(!e.refresh_tables());

    while e.undo() {}
    e.refresh_tables();
    assert_eq!(e.item(id), None);
}
