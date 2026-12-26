use super::place::STEP;
use super::*;
use rustsimu_core::editing::selection::Paste;
use rustsimu_core::editing::transform::Op;
use rustsimu_core::editing::Shape;
use rustsimu_core::project::{numbering, wires};
use rustsimu_core::sheet::pages::PageProperties;
use rustsimu_core::sheet::sheet_tree::Group;

mod project;
mod wiring;

/// Uma peça ou um cabo do catálogo entram na folha com os dados preenchidos.
#[test]
fn um_artigo_entra_na_folha_com_os_dados() {
    let mut e = Editor::new(Vec::new(), 0, Default::default());
    let article = |reference: &str, value: &str| Article {
        reference: reference.into(),
        brand: "ACME".into(),
        price: "10".into(),
        value: value.into(),
        ..Default::default()
    };
    e.set_tool(Tool::Place(LibraryPart::Native(9000)));
    e.article = Some(article("LC1D09", "24 V"));
    assert_eq!(e.tap(90.0, 90.0, 2.0), Tapped::Changed);
    let item = e.selected_item().unwrap();
    assert_eq!((item.value.as_str(), item.show_value), ("24 V", 1));
    assert_eq!(item.article.as_deref(), Some("ACME|LC1D09"));
    assert!(e.article.is_none());

    e.set_tool(Tool::Shape(Shape::Cable));
    e.article = Some(article("OLFLEX 4G1,5", "4G1,5"));
    e.tap(150.0, 90.0, 2.0);
    assert_eq!(e.tap(210.0, 90.0, 2.0), Tapped::NewCable);
    assert_eq!(e.selected_item().unwrap().value, "4G1,5");
    let rows = rustsimu_core::project::parts::build_rows_in(AppLanguage::Pt, &e.pages, &e.parts);
    let priced = rows.iter().filter(|r| r.unit_cents == Some(1000)).count();
    assert_eq!((rows.len(), priced), (2, 2));

    // Trocar de ferramenta larga o artigo: a peça seguinte é uma peça qualquer.
    e.article = Some(article("LC1D09", ""));
    e.set_tool(Tool::Place(LibraryPart::Native(9000)));
    e.tap(300.0, 90.0, 2.0);
    assert!(e.selected_item().unwrap().article.is_none());
}

fn editor() -> Editor {
    Editor::new(Vec::new(), 0, PartsList::default())
}

fn place(e: &mut Editor, tipo: i32, x: f32, y: f32) -> i32 {
    e.set_tool(Tool::Place(LibraryPart::Native(tipo)));
    assert_eq!(e.tap(x, y, 2.0), Tapped::Changed);
    assert_eq!(e.tool, Tool::Select, "depois de colocar volta a selecionar");
    e.selected.expect("a peça nova fica selecionada")
}

#[test]
fn escrever_uma_palavra_e_um_so_passo() {
    let mut e = editor();
    let id = place(&mut e, 9000, 30.0, 30.0);
    let write = |e: &mut Editor, key: &str, text: &str| {
        e.edit_merged(key, |doc| doc.items[0].tag = text.into());
    };
    let before = e.item(id).unwrap().tag.clone();
    for text in ["K", "KM", "KM7"] {
        write(&mut e, "nome", text);
    }
    write(&mut e, "outro campo", "KM8");
    e.undo();
    assert_eq!(e.item(id).unwrap().tag, "KM7");
    // Depois de desfazer, o que se escreve é um passo novo.
    write(&mut e, "nome", "KM9");
    e.undo();
    assert_eq!(e.item(id).unwrap().tag, "KM7");
    e.undo();
    assert_eq!(e.item(id).unwrap().tag, before);
}

#[test]
fn colocar_ligar_mover_e_desfazer() {
    let mut e = editor();
    let button = place(&mut e, 8000, 60.0, 60.0);
    let pins = rustsimu_core::sim::graph::item_pin_points(e.item(button).unwrap());
    let (px, py) = pins[0];

    e.set_tool(Tool::Wire(4000));
    assert!(e.start_wire_drag(px as f32 + 1.0, py as f32, 3.0));
    let to = (px as f32 + 30.0, py as f32 - 30.0);
    assert_eq!(e.wire_preview(to.0, to.1, 3.0).len(), 2, "um canto");
    assert_eq!(e.tap(to.0, to.1, 3.0), Tapped::Changed);
    assert!(e.wire_from().is_some(), "acabou no vazio: continua");
    e.set_tool(Tool::Select);

    // Só se arrasta o que está selecionado, e os fios vão atrás.
    assert!(!e.start_drag(60.0, 60.0, 2.0, false));
    e.tap(px as f32, (py + pins[1].1) as f32 / 2.0, 2.0);
    assert_eq!(e.selected, Some(button));
    let before = e.doc().clone();
    assert!(e.start_drag(60.0, 66.0, 2.0, false));
    assert!(e.drag_to(72.0, 66.0));
    assert!(!e.drag_to(72.5, 66.0), "menos de um passo não mexe");
    e.end_drag();
    let moved = rustsimu_core::sim::graph::item_pin_points(e.item(button).unwrap())[0];
    assert_eq!(moved, (px + 12, py));
    assert!(wires::is_connection_point(
        &e.doc()
            .items
            .iter()
            .filter(|i| i.is_wire())
            .cloned()
            .collect::<Vec<_>>(),
        moved.0,
        moved.1
    ));
    assert!(e.undo());
    assert_eq!(*e.doc(), before);
    assert!(e.redo());
    assert!(e.undo() && e.undo() && e.undo());
    assert!(!e.undo() && e.doc().items.is_empty());
    assert!(e.modified);
}

#[test]
fn nos_formas_e_campo_de_texto() {
    let mut e = editor();
    e.set_tool(Tool::Junction);
    assert_eq!(e.tap(30.0, 30.0, 2.0), Tapped::Changed);
    assert_eq!(e.tap(60.0, 30.0, 2.0), Tapped::Changed);
    assert_eq!(e.doc().items.iter().filter(|i| i.is_junction()).count(), 2);

    // Dois toques: o primeiro marca, o segundo desenha; a caixa mostra-se a meio.
    e.set_tool(Tool::Shape(Shape::Rect));
    assert_eq!(e.tap(90.0, 90.0, 2.0), Tapped::Selection);
    assert_eq!(e.wire_preview(150.0, 120.0, 2.0).len(), 4);
    assert_eq!(e.tap(150.0, 120.0, 2.0), Tapped::Changed);
    let rect = e.selected_item().unwrap();
    assert_eq!((rect.tipo, rect.x1, rect.y2), (2, 90, 120));
    assert_eq!(e.wire_from(), None);

    // O balde pinta o retângulo por dentro, com a última cor escolhida.
    let rect_id = rect.id;
    e.fill_color = 0x00E5_3935;
    e.set_tool(Tool::Fill);
    assert_eq!(e.tap(120.0, 105.0, 2.0), Tapped::Changed);
    let filled = e.item(rect_id).unwrap();
    assert_eq!((filled.tipo, filled.color), (4, 0x00E5_3935));
    assert_eq!(e.tap(400.0, 400.0, 2.0), Tapped::Selection);

    // A arrastar: a linha sai de onde se pegou.
    e.set_tool(Tool::Shape(Shape::Line));
    assert!(e.start_wire_drag(30.0, 150.0, 2.0));
    assert_eq!(e.wire_preview(90.0, 150.0, 2.0).len(), 1);
    assert_eq!(e.tap(90.0, 150.0, 2.0), Tapped::Changed);
    assert_eq!(e.selected_item().unwrap().tipo, 1);

    // Um toque duplo no mesmo sítio põe o campo de texto e pede o texto.
    e.set_tool(Tool::Shape(Shape::TextField));
    e.tap(200.0, 200.0, 2.0);
    assert!(matches!(e.tap(200.0, 200.0, 2.0), Tapped::NewText(_)));
    assert_eq!(e.tool, Tool::Select);
    let field = e.selected_item().unwrap();
    assert_eq!((field.tipo, field.subvariant), (8, 1));
    assert!(e.undo());
    assert!(e.selected_item().is_none_or(|i| i.tipo != 8));
}

/// Um bloco entra de uma vez, com TAGs livres e os fios numerados, e sai num só passo.
#[test]
fn um_bloco_pronto_entra_e_sai_de_uma_vez() {
    let mut e = editor();
    e.doc_mut().settings.auto_number = 1;
    let circuit = rustsimu_core::editing::circuits::gallery()[0].clone();
    let held = |e: &Editor| Held {
        circuit: circuit.clone(),
        filling: Filling::free(&circuit, &e.pages),
    };
    let first = held(&e);
    e.set_tool(Tool::Circuit(first.clone()));
    let shown = e.preview(&e.tool.clone(), 40.0, 40.0).unwrap();
    assert_eq!(e.tap(40.0, 40.0, 3.0), Tapped::Changed);
    assert_eq!(e.tool, Tool::Select);
    let count = e.doc().items.len();
    assert_eq!(e.chosen.len(), count);
    let boxes = (e.doc().items.iter()).filter(|i| !i.is_wire());
    let left = boxes
        .map(|i| rustsimu_core::symbols::identity::item_bounds(i).0)
        .min();
    assert!(left >= Some(shown.area.0), "{left:?} {:?}", shown.area);
    let wires = |e: &Editor| -> Vec<String> {
        let items = e.doc().items.iter().filter(|i| i.is_conductor());
        items.map(|i| i.tag.clone()).collect()
    };
    assert!(wires(&e).iter().all(|n| !n.is_empty()), "{:?}", wires(&e));

    // O segundo, encostado à margem, fica dentro da folha e com outras TAGs.
    let second = Held {
        filling: first.filling.again(&circuit, &e.pages),
        ..first
    };
    assert_eq!(second, held(&e));
    e.set_tool(Tool::Circuit(second));
    let shown = e.preview(&e.tool.clone(), 329.0, 232.0).unwrap();
    assert!(
        shown.area.2 <= 324 && shown.area.3 <= 228,
        "{:?}",
        shown.area
    );
    assert_eq!(e.tap(329.0, 232.0, 3.0), Tapped::Changed);
    assert!(e.doc().items.len() >= 2 * count);
    let motors = |e: &Editor| -> Vec<String> {
        let items = e.doc().items.iter().filter(|i| i.tag.contains('M'));
        let mut tags: Vec<String> = items.map(|i| i.tag.clone()).collect();
        tags.sort();
        tags.dedup();
        tags
    };
    assert_eq!(motors(&e).len(), 4, "{:?}", motors(&e));

    assert!(e.undo());
    assert_eq!(e.doc().items.len(), count);
    assert!(e.undo());
    assert!(e.doc().items.is_empty());
    assert!(e.redo());
    assert_eq!(e.doc().items.len(), count);
}

#[test]
fn desfazer_com_um_fio_a_meio_tira_o_ultimo_canto() {
    let mut e = editor();
    e.set_tool(Tool::Wire(4000));
    for (x, y) in [(30.0, 30.0), (60.0, 30.0), (60.0, 60.0)] {
        e.tap(x, y, 2.0);
    }
    assert_eq!(e.doc().items.len(), 2);
    assert!(e.undo());
    assert_eq!((e.doc().items.len(), e.wire_from()), (1, Some((60, 30))));
    assert!(e.undo());
    assert_eq!((e.doc().items.len(), e.wire_from()), (0, Some((30, 30))));
    assert!(e.undo());
    assert_eq!(e.wire_from(), None);
    assert!(!e.can_undo());
}

#[test]
fn um_arrasto_interrompido_nao_deixa_nada() {
    let mut e = editor();
    place(&mut e, 8000, 60.0, 60.0);
    let before = e.doc().clone();
    assert!(e.start_drag(60.0, 60.0, 3.0, false) && e.drag_to(90.0, 60.0));
    e.cancel_drag();
    assert_eq!(*e.doc(), before);
    assert!(e.transform(Op::RotateCw) && e.delete_selected() > 0);
    assert!(e.doc().items.is_empty() && e.selected.is_none());
}

#[test]
fn varias_pecas_copiar_colar_e_mover() {
    let mut e = editor();
    let a = place(&mut e, 8000, 60.0, 60.0);
    let b = place(&mut e, 8000, 150.0, 60.0);
    let far = place(&mut e, 8000, 400.0, 300.0);

    // Retângulo à volta das duas primeiras e Ctrl + clique na terceira.
    e.select_rect((40.0, 40.0), (170.0, 90.0), false);
    assert_eq!(e.chosen, HashSet::from([a, b]));
    let at = e
        .item(far)
        .map(|i| (i.x1 as f32 + 1.0, i.y1 as f32 + 1.0))
        .unwrap();
    assert!(e.toggle_at(at.0, at.1, 3.0));
    assert_eq!(e.chosen.len(), 3);
    assert!(e.toggle_at(at.0, at.1, 3.0));
    assert_eq!(e.chosen, HashSet::from([a, b]));

    // Arrastar uma leva as duas.
    let x_b = e.item(b).unwrap().x1;
    let grip = e
        .item(a)
        .map(|i| (i.x1 as f32 + 1.0, i.y1 as f32 + 1.0))
        .unwrap();
    assert!(e.start_drag(grip.0, grip.1, 2.0, false));
    assert!(e.drag_to(grip.0 + 30.0, grip.1));
    e.end_drag();
    assert_eq!(e.item(b).unwrap().x1, x_b + 30);

    // Copiar e colar: peças novas, com outra TAG, e a seleção passa para elas.
    let pieces = e.copy();
    assert_eq!(e.paste(pieces, Paste::Shifted(10)), 2);
    assert_eq!(e.doc().items.len(), 5);
    assert!(!e.chosen.contains(&a) && e.chosen.len() == 2);
    let tags: HashSet<_> = e.doc().items.iter().map(|i| i.tag.clone()).collect();
    assert_eq!(tags.len(), 5, "cada botão com a sua TAG");

    // Setas, agrupar, apagar e desfazer.
    let x0 = e.selected_item().unwrap().x1;
    assert!(e.nudge(1, 0));
    assert_eq!(e.selected_item().unwrap().x1, x0 + STEP);
    assert!(e.group().is_some());
    let first = *e.chosen.iter().next().unwrap();
    e.select(Some(first));
    assert_eq!(e.chosen.len(), 2, "o grupo seleciona-se inteiro");
    assert_eq!(e.delete_selected(), 2);
    assert_eq!(e.doc().items.len(), 3);
    e.undo();
    assert_eq!(e.doc().items.len(), 5);
    e.select_all();
    assert_eq!(e.chosen.len(), 5);
    e.invert_selection();
    assert!(e.chosen.is_empty() && e.selected.is_none());
}
