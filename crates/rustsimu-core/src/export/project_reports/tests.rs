mod cables;
mod pages;
mod parts;
mod sheets;

use super::*;
use crate::editing::align::settle_placed;
use crate::editing::{draw_wire, place_native};
use crate::model::SchematicDocument;

const CONTACTOR: i32 = 2001;
const TERMINAL_1P: i32 = 4011;
const TERMINAL_3P: i32 = 4016;

fn put(doc: &mut SchematicDocument, tipo: i32, at: (i32, i32), tag: &str) -> i32 {
    let id = place_native(doc, tipo, at, 0, true).unwrap();
    settle_placed(doc, id);
    let item = doc.items.iter_mut().find(|i| i.id == id).unwrap();
    if !tag.is_empty() {
        item.tag = tag.into();
    }
    id
}

fn page(name: &str, doc: SchematicDocument) -> ProjectPage {
    ProjectPage::new(0, name, doc)
}

/// Alimentação, disjuntor, contactor, régua de três bornes e motor, por esta ordem.
fn motor() -> ProjectPage {
    let mut doc = SchematicDocument::default();
    doc.title_block.title = "Bomba <1> & \"2\"".into();
    doc.title_block.entity = "Oficina".into();
    let parts = [
        (3005, ""),
        (6003, "-Q1"),
        (CONTACTOR, "-KM1"),
        (TERMINAL_3P, "-X1"),
        (1000, "-M1"),
    ];
    for (k, (tipo, tag)) in parts.into_iter().enumerate() {
        put(&mut doc, tipo, (60, 30 + 30 * k as i32), tag);
    }
    page("Potência", doc)
}

static NO_PHOTOS: Photos = Photos::new();

fn with<T>(pages: &[ProjectPage], parts: &PartsList, f: impl FnOnce(&Project) -> T) -> T {
    f(&Project {
        photos: &NO_PHOTOS,
        lang: AppLanguage::Pt,
        pages,
        parts,
        colors: WireColors::default(),
        name: "bomba",
    })
}

fn texts(row: &[Cell]) -> Vec<String> {
    row.iter()
        .map(|c| match c {
            Cell::Text(t) => t.clone(),
            Cell::Number(n) => n.to_string(),
            Cell::Money(c) | Cell::Length(c) | Cell::Product(c) => format!("{c:?}"),
            Cell::Inks(i) => ink_names(AppLanguage::Pt, i).join("|"),
            Cell::Link(a) => a.clone(),
            Cell::Photo(p) => format!("{}", p.is_some()),
        })
        .collect()
}

#[test]
fn cada_fio_vai_de_um_borne_ao_outro_com_a_sua_cor() {
    let pages = [motor()];
    let report = with(&pages, &PartsList::default(), |p| {
        build(p, Kind::Connections)
    });
    assert_eq!(report.sections.len(), 1);
    let rows: Vec<_> = report.sections[0].rows.iter().map(|r| texts(r)).collect();
    // 3 fases em 4 troços e o terra, da alimentação ao motor.
    assert_eq!(rows.len(), 13, "{rows:#?}");
    let find = |from: &str, pin: &str| {
        (rows.iter().find(|r| r[0] == from && r[1] == pin)).unwrap_or_else(|| panic!("{rows:#?}"))
    };
    let row = find("-Q1", "2");
    assert_eq!(row[2..6], ["-KM1", "1", "L1", "Marrom"]);
    let row = find("-KM1", "6");
    assert_eq!(row[2..6], ["-X1", "3", "L3", "Cinza"]);
    let earth = rows.iter().find(|r| r[4] == "PE").unwrap();
    assert_eq!((&*earth[2], &*earth[5]), ("-M1", "Verde/amarelo"));
}

#[test]
fn a_seccao_e_o_comprimento_entram_na_lista_de_ligacoes() {
    use crate::project::numbering::{self, change, WireChange};
    let mut pages = [motor()];
    let options = numbering::Options {
        page: None,
        all: true,
        first: 1,
        named: true,
    };
    numbering::number(&mut pages, options);
    let list = |pages: &[ProjectPage]| {
        with(pages, &PartsList::default(), |p| {
            build(p, Kind::Connections)
        })
    };
    let row = |report: &Report, from: &str, pin: &str| {
        let mut rows = report.sections[0].rows.iter().map(|r| texts(r));
        rows.find(|r| r[0] == from && r[1] == pin).unwrap()
    };
    let report = list(&pages);
    assert_eq!(report.columns.len(), 8, "sem dados não há colunas vazias");
    assert!(report.total.is_none());
    assert_eq!(row(&report, "-Q1", "2")[6], "1");

    let wires = connections::collect(AppLanguage::Pt, &pages, &WireColors::default());
    let items = &mut pages[0].doc.items;
    for (from, pin, section, cm) in [("-Q1", "2", "2,5", 120), ("-Q1", "4", "AWG 14", 80)] {
        let end = &wires
            .iter()
            .find(|c| c.from.tag == from && c.from.label == pin);
        let at = end.unwrap().from.at;
        let wire = items
            .iter()
            .find(|w| w.is_conductor() && ((w.x1, w.y1) == at || (w.x2, w.y2) == at));
        let ids = [wire.unwrap().id];
        change(items, &ids, &WireChange::Section(section.into()));
        change(items, &ids, &WireChange::Length(Some(cm)));
    }
    let report = list(&pages);
    let widths = |r: &Report| r.columns.iter().map(|c| c.width).sum::<f32>();
    assert_eq!(widths(&report), 1043.0);
    let first = row(&report, "-Q1", "2");
    assert_eq!(first[6..9], ["1", "2,5 mm²", "Some(120)"]);
    assert_eq!(row(&report, "-Q1", "4")[7..9], ["AWG 14", "Some(80)"]);
    assert_eq!(row(&report, "-Q1", "6")[7..9], ["", "None"]);
    let total = report.total.as_ref().unwrap();
    assert_eq!((total.column, total.cents), (8, 200));
    assert!(total.note.contains("11"), "{}", total.note);
    let csv = to_csv(AppLanguage::Pt, &report);
    assert!(csv.contains(";2,5 mm²;1,20;"), "{csv}");
}

#[test]
fn tres_bornes_na_mesma_rede_precisam_de_dois_fios() {
    let mut doc = SchematicDocument::default();
    for (x, tag) in [(30, "-S1"), (60, "-S2"), (120, "-S3")] {
        put(&mut doc, 7000, (x, 60), tag);
    }
    let top = |doc: &SchematicDocument, tag: &str| {
        let item = doc.items.iter().find(|i| i.tag == tag).unwrap();
        crate::sim::graph::item_pin_points(item)[0]
    };
    let (a, b, c) = (top(&doc, "-S1"), top(&doc, "-S2"), top(&doc, "-S3"));
    draw_wire(&mut doc, 4000, a, b, true);
    draw_wire(&mut doc, 4000, b, c, true);
    let wires = connections::collect(AppLanguage::Pt, &[page("a", doc)], &WireColors::default());
    let ends: Vec<_> = wires.iter().map(|w| (&*w.from.tag, &*w.to.tag)).collect();
    assert_eq!(ends, [("-S1", "-S2"), ("-S2", "-S3")]);
}

#[test]
fn uma_referencia_diz_em_que_folha_continua_o_fio() {
    let sheet = |tipo: i32, contact: &str| {
        let mut doc = SchematicDocument::default();
        let id = put(&mut doc, 7000, (60, 60), contact);
        let item = doc.items.iter().find(|i| i.id == id).unwrap();
        let pin = crate::sim::graph::item_pin_points(item)[0];
        let far = (pin.0, pin.1 - 12);
        let mut reference = item.clone();
        (reference.id, reference.tipo) = (900, tipo);
        reference.tag = "24V".into();
        (reference.x1, reference.y1) = far;
        doc.items.push(reference);
        draw_wire(&mut doc, 4000, far, pin, true);
        page(contact, doc)
    };
    let pages = [sheet(4013, "-S1"), sheet(4014, "-S2")];
    let wires = connections::collect(AppLanguage::Pt, &pages, &WireColors::default());
    assert_eq!(wires.len(), 2, "{wires:#?}");
    for (wire, other) in wires.iter().zip(["2.", "1."]) {
        let end = [&wire.from, &wire.to].into_iter().find(|e| e.pin.is_none());
        let end = end.unwrap();
        assert_eq!(end.tag, "Referência 24V");
        assert!(end.place.starts_with(other), "{end:?}");
    }
}

#[test]
fn uma_regua_diz_o_que_se_liga_a_cada_lado() {
    let mut first = motor();
    // Um borne solto da mesma régua, sem nada ligado, noutra folha.
    let mut doc = SchematicDocument::default();
    let id = put(&mut doc, TERMINAL_1P, (60, 60), "-X1");
    let item = doc.items.iter_mut().find(|i| i.id == id).unwrap();
    item.pins[0] = "10".into();
    item.pins[1] = "10".into();
    first.name = "Potência".into();
    let pages = [first, page("Comando", doc)];
    let report = with(&pages, &PartsList::default(), |p| build(p, Kind::Terminals));
    assert_eq!(report.sections.len(), 1);
    assert_eq!(report.sections[0].title, "-X1");
    let rows: Vec<_> = report.sections[0].rows.iter().map(|r| texts(r)).collect();
    assert_eq!(rows.len(), 4, "{rows:#?}");
    let numbers: Vec<_> = rows.iter().map(|r| &*r[2]).collect();
    assert_eq!(numbers, ["1", "2", "3", "10"]);
    assert!(rows[0][0].starts_with("-KM1:2 (1."), "{rows:#?}");
    assert_eq!((&*rows[0][1], &*rows[0][3]), ("Marrom", "Marrom"));
    assert!(rows[0][4].starts_with("-M1:U1 (1."), "{rows:#?}");
    assert_eq!(rows[3][0], "");
    assert!(rows[3][5].starts_with("2."));
}

#[test]
fn um_aparelho_diz_onde_estao_todas_as_suas_partes() {
    let mut doc = SchematicDocument::default();
    put(&mut doc, 7000, (60, 60), "-KM1");
    let pages = [motor(), page("Comando", doc)];
    let mut parts = PartsList::default();
    let rows = crate::project::parts::build_rows_in(AppLanguage::Pt, &pages, &parts);
    let motor = rows.iter().find(|r| r.tags == ["-M1"]).unwrap();
    parts.entries.entry(motor.key.clone()).or_default().excluded = true;
    let report = with(&pages, &parts, |p| build(p, Kind::Devices));
    let rows: Vec<_> = report.sections[0].rows.iter().map(|r| texts(r)).collect();
    assert!(rows.iter().all(|r| r[0] != "-M1"), "{rows:#?}");
    let contactor = rows.iter().find(|r| r[0] == "-KM1").unwrap();
    let places: Vec<&str> = contactor[4].split(", ").collect();
    assert_eq!(places.len(), 2);
    assert!(places[0].starts_with("1.") && places[1].starts_with("2."));
}

#[test]
fn os_textos_dos_relatorios_estao_no_catalogo() {
    let mut missing = Vec::new();
    for source in [
        include_str!("mod.rs"),
        include_str!("connections.rs"),
        include_str!("page.rs"),
    ] {
        let code: String = source.split_whitespace().collect::<Vec<_>>().join(" ");
        for call in [".tr(", ".format(", "=> \"", "(\""] {
            for after in code.split(call).skip(1) {
                let after = match call.ends_with('"') {
                    true => after,
                    false => match after.trim_start().strip_prefix('"') {
                        Some(key) => key,
                        None => continue,
                    },
                };
                let key = after.split('"').next().unwrap();
                // Um nome próprio começa por maiúscula; o resto são formatos e sinais.
                let plain = !key.contains('{') && key.chars().count() > 3;
                let word = plain && key.starts_with(char::is_uppercase);
                let called = !call.ends_with('"');
                if (called || word) && !AppLanguage::has_text(key) && key != "Total" {
                    missing.push(key.to_string());
                }
            }
        }
    }
    assert!(missing.is_empty(), "{missing:#?}");
}
