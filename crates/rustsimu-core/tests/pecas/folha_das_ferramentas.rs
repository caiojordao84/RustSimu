//! A folha de prova das sete ferramentas do lote I: a régua, o indicador de estado, a imagem, o
//! texto, o retângulo, a elipse e a lista de peças.

use super::ensaio::{fluid, write_proof};
use super::folha_da_regua;
use crate::comum::bancada::{Bench, LAMP};
use rustsimu_core::editing::place_image;
use rustsimu_core::editing::transform::{transform_selection, Op};
use rustsimu_core::model::title_block::stamp;
use rustsimu_core::model::{ProjectPage, SchematicDocument, SchematicItem, SheetImage, TextSide};
use rustsimu_core::project::checks::{inspect, Kind};
use rustsimu_core::sheet::parts_table::{self, Order};
use rustsimu_core::sim::fluids::mark_held;
use rustsimu_core::text::i18n::AppLanguage;

const TITLES: [&str; 5] = [
    "Régua de distâncias",
    "Indicador de estado",
    "Imagem",
    "Texto, retângulo e elipse",
    "Lista de peças",
];

fn write(doc: &mut SchematicDocument, text: &str, at: (i32, i32)) -> i32 {
    let id = doc.next_id();
    let mut item = SchematicItem::new_graphic(id, 8, at.0, at.1, at.0 + 10, at.1 + 10);
    item.trailing_str = text.into();
    item.sync_text_bounds();
    doc.items.push(item);
    id
}

fn item(doc: &mut SchematicDocument, id: i32) -> &mut SchematicItem {
    doc.items.iter_mut().find(|i| i.id == id).unwrap()
}

/// Dois cilindros parados, um recolhido e outro avançado, com contactos e válvulas de rolete.
fn indicator() -> Bench {
    let mut b = Bench::new(1);
    for (k, (tag, mm)) in [("1A1", 0.0), ("2A1", 200.0)].into_iter().enumerate() {
        let k = k as i32;
        let x = 60 + 141 * k;
        fluid(&mut b, "PAL2", tag, (x, 60));
        super::ensaio::set(&mut b, tag, "piston_position", mm);
        let (sheet, id) = b.id_of(tag);
        let (back, front) = (format!("{}S1", k + 1), format!("{}S2", k + 1));
        item(b.doc(sheet), id).set_fluid_links(&back, &front);
        for (n, sensor) in [&back, &front].into_iter().enumerate() {
            let at = x + 57 * n as i32;
            b.native(8012, sensor, (at, 99));
            fluid(&mut b, "PVWM3", sensor, (at, 150));
        }
        let text = [
            "Recolhido: atua os da ponta de trás",
            "Avançado: atua os da frente",
        ];
        write(b.doc(0), text[k as usize], (x, 36));
    }
    b
}

fn logo(name: &str) -> SheetImage {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../logos");
    SheetImage::read(&dir.join(name)).unwrap()
}

fn images() -> Bench {
    let mut b = Bench::new(1);
    let doc = b.doc(0);
    let turned = [
        ("Como vem", None),
        ("Rodada", Some(Op::RotateCw)),
        ("Espelhada", Some(Op::MirrorH)),
    ];
    for (k, (text, op)) in turned.into_iter().enumerate() {
        let x = 60 + 90 * k as i32;
        let id = place_image(doc, logo("LogoH.svg"), (x as f32, 60.0));
        if let Some(op) = op {
            assert!(transform_selection(doc, &[id].into(), op, 3));
        }
        write(doc, text, (x - 15, 90));
    }
    let boxes = [
        ("Numa caixa larga, na proporção", true, false),
        ("Na mesma caixa, deformada", false, false),
        ("À frente do fio", true, true),
    ];
    for (k, (text, keeps, front)) in boxes.into_iter().enumerate() {
        let x = 60 + 90 * k as i32;
        let id = place_image(doc, logo("icon.svg"), (x as f32, 141.0));
        let image = item(doc, id);
        (image.x1, image.x2, image.y1, image.y2) = (x - 30, x + 30, 126, 156);
        image.set_keeps_ratio(keeps);
        image.set_in_front(front);
        let wire = doc.next_id();
        doc.items.push(SchematicItem::new_wire(
            wire,
            4000,
            x - 36,
            141,
            x + 36,
            141,
        ));
        write(doc, text, (x - 30, 165));
    }
    b
}

fn drawings() -> Bench {
    let mut b = Bench::new(1);
    let doc = b.doc(0);
    for (k, side) in TextSide::ALL.into_iter().enumerate() {
        let id = write(
            doc,
            "Estação 1\nAvanço e recuo\ndo cilindro",
            (30 + 96 * k as i32, 42),
        );
        let text = item(doc, id);
        text.subvariant = 1;
        (text.x2, text.y2) = (text.x1 + 72, text.y1 + 24);
        text.set_text_side(side);
    }
    for (k, (tipo, front)) in [(2, false), (2, true), (3, false), (3, true)]
        .into_iter()
        .enumerate()
    {
        let x = 30 + 72 * k as i32;
        let wire = doc.next_id();
        doc.items
            .push(SchematicItem::new_wire(wire, 4000, x - 6, 120, x + 60, 120));
        let id = doc.next_id();
        let mut figure = SchematicItem::new_graphic(id, tipo, x, 102, x + 54, 138);
        figure.set_graphic_fill(true);
        figure.color = 0xD97706;
        figure.set_in_front(front);
        doc.items.push(figure);
        write(
            doc,
            ["Atrás do fio", "À frente do fio"][usize::from(front)],
            (x, 144),
        );
    }
    b
}

/// As mesmas peças em duas tabelas: iguais numa linha, e uma linha por aparelho.
fn lists() -> Bench {
    let mut b = Bench::new(1);
    for (k, (tipo, tag)) in (0..).zip([
        (9000, "K5"),
        (9000, "K6"),
        (9000, "K7"),
        (LAMP, "H5"),
        (LAMP, "H6"),
        (8008, "S5"),
    ]) {
        b.native(tipo, tag, (45 + 45 * k, 45));
    }
    for (x, each) in [(90.0, false), (240.0, true)] {
        let id = parts_table::place(
            AppLanguage::Pt,
            &mut b.pages,
            &Default::default(),
            0,
            (x, 125.0),
        );
        let table = item(b.doc(0), id);
        parts_table::set_one_per_device(table, each);
        let order = if each { Order::Tag } else { Order::Quantity };
        order.set(table);
    }
    b
}

fn build() -> Bench {
    let sheets = [
        folha_da_regua::build(),
        indicator(),
        images(),
        drawings(),
        lists(),
    ];
    let mut pages: Vec<ProjectPage> = Vec::new();
    for (n, (sheet, title)) in sheets.into_iter().zip(TITLES).enumerate() {
        let mut page = sheet.pages.into_iter().next().unwrap();
        (page.id, page.name) = (n + 1, title.into());
        let block = &mut page.doc.title_block;
        (block.title, block.file_ref) = (title.into(), "Prova ferramentas.toml".into());
        pages.push(page);
    }
    // Cada lista mostra só a folha dela.
    for table in pages[4].doc.items.iter_mut().filter(|i| i.tipo == 11) {
        parts_table::Scope::Sheet.set(table);
    }
    parts_table::refresh(AppLanguage::Pt, &mut pages, &Default::default());
    stamp(&mut pages, None);
    mark_held(&mut pages);
    Bench::of(pages)
}

/// Parado, cada cilindro mostra atuados o contacto e a válvula da ponta onde está.
#[test]
fn a_folha_mostra_o_que_diz() {
    let mut b = build();
    let doc = b.doc(1);
    let held = doc.items.iter().filter(|i| doc.sim.held.contains(&i.id));
    let mut tags: Vec<_> = held.map(|i| i.tag.as_str()).collect();
    tags.sort();
    assert_eq!(tags, ["1S1", "1S1", "2S2", "2S2"]);
    let doc = &b.pages[4].doc;
    let rows: Vec<usize> = (doc.items.iter().filter(|i| i.tipo == 11))
        .map(|i| &doc.tables.get(i.id).unwrap().labels)
        .map(|l| {
            l.iter()
                .filter(|l| l.text.as_bytes().get(1).is_some_and(u8::is_ascii_digit))
                .count()
        })
        .collect();
    assert_eq!(rows, [3, 6], "três tipos de aparelho, seis aparelhos");
    // Os fios destas folhas só lá estão para se ver o que fica por cima.
    let mut found = inspect(Default::default(), &b.pages[2..4]);
    found.retain(|f| f.kind != Kind::LooseWire);
    assert!(found.is_empty(), "{found:?}");
}

#[test]
#[ignore = "só a pedido: grava a folha em .provas"]
fn escreve_a_folha_das_ferramentas() {
    write_proof("ferramentas", &build().pages);
}
