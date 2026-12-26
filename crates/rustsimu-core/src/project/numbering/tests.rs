use std::collections::HashSet;

use super::nets::{slices, tags};
use super::*;
use crate::base::order::natural_cmp;
use crate::editing::{draw_wire, place_native};
use crate::model::{ProjectPage, SchematicDocument, SchematicItem};
use crate::sim::graph::{item_pin_points, point_on_segment};
use crate::text::i18n::AppLanguage;

const SUPPLY_3P: i32 = 3005;
const BREAKER_3P: i32 = 6003;
const CONTACTOR_3P: i32 = 2001;
const CONTACT_NO: i32 = 7000;
const TERMINAL: i32 = 4012;
const REFERENCE: i32 = 4013;

fn page(doc: SchematicDocument) -> ProjectPage {
    ProjectPage::new(1, "F", doc)
}

fn put(doc: &mut SchematicDocument, tipo: i32, at: (i32, i32)) -> i32 {
    place_native(doc, tipo, at, 0, true).unwrap()
}

fn wire(doc: &mut SchematicDocument, a: (i32, i32), b: (i32, i32)) {
    draw_wire(doc, 4000, a, b, true);
}

/// O número do fio que passa em `at`.
fn at(doc: &SchematicDocument, at: (i32, i32)) -> String {
    let w = (doc.items.iter())
        .find(|w| w.is_conductor() && point_on_segment(at.0, at.1, w.x1, w.y1, w.x2, w.y2))
        .expect("um fio");
    w.tag.clone()
}

fn shown(doc: &SchematicDocument) -> Vec<String> {
    let labels = labels(&doc.items).into_iter();
    let mut out: Vec<String> = labels.map(|l| l.1.text).collect();
    out.sort_by(|a, b| natural_cmp(a, b));
    out
}

const ALL: Options = Options {
    page: None,
    all: true,
    first: 1,
    named: true,
};

/// Alimentação, disjuntor e contactor nas três fases, e um fio à saída.
fn starter() -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    for x in [60, 66, 72] {
        wire(&mut doc, (x, 30), (x, 180));
    }
    let (supply, pins) = {
        let id = put(&mut doc, SUPPLY_3P, (60, 30));
        let item = doc.items.iter().find(|i| i.id == id).unwrap();
        (id, item_pin_points(item))
    };
    assert!(supply > 0 && pins.starts_with(&[(60, 30), (66, 30), (72, 30)]));
    put(&mut doc, BREAKER_3P, (60, 60));
    put(&mut doc, CONTACTOR_3P, (60, 120));
    doc
}

#[test]
fn os_polos_de_um_aparelho_ficam_seguidos() {
    let mut pages = [page(starter())];
    assert_eq!(number(&mut pages, ALL), 9);
    let doc = &pages[0].doc;
    let row = |y| [60, 66, 72].map(|x| at(doc, (x, y)));
    assert_eq!(row(40), ["L1", "L2", "L3"]);
    assert_eq!(row(100), ["1", "2", "3"]);
    assert_eq!(row(170), ["4", "5", "6"]);

    let plain = Options {
        named: false,
        first: 10,
        ..ALL
    };
    number(&mut pages, plain);
    let doc = &pages[0].doc;
    let row = |y| [60, 66, 72].map(|x| at(doc, (x, y)));
    assert_eq!(row(40), ["10", "11", "12"]);
    assert_eq!(row(170), ["16", "17", "18"]);
    assert_eq!(clear(&mut pages, None), 9);
    assert!(shown(&pages[0].doc).is_empty());
}

/// Dois contactos em série num ramo, com um borne no fim.
fn branch(x: i32) -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    wire(&mut doc, (x, 30), (x, 210));
    put(&mut doc, CONTACT_NO, (x, 60));
    put(&mut doc, CONTACT_NO, (x, 120));
    put(&mut doc, TERMINAL, (x, 171));
    doc
}

#[test]
fn so_os_que_faltam_ou_se_repetem() {
    let mut pages = [page(branch(60)), page(branch(60))];
    let missing = Options { all: false, ..ALL };
    rename(&mut pages, 0, 1, "5");
    assert_eq!(number(&mut pages, missing), 5);
    let row = |p: &ProjectPage| [40, 100, 160, 200].map(|y| at(&p.doc, (60, y)));
    assert_eq!(row(&pages[0]), ["5", "1", "2", "2"], "passa pelo borne");
    assert_eq!(row(&pages[1]), ["3", "4", "6", "6"]);
    assert_eq!(number(&mut pages, missing), 0, "já estão todos");

    // Um número repetido noutra folha dá lugar a outro; os nomes iguais ficam.
    rename(&mut pages, 1, 1, "5");
    assert_eq!(number(&mut pages, missing), 1);
    assert_eq!(row(&pages[1])[0], "3");
    rename(&mut pages, 0, 1, "24V");
    rename(&mut pages, 1, 1, "24V");
    assert_eq!(number(&mut pages, missing), 0);

    // Só uma folha: os números da outra não se usam nem mudam.
    let one = Options {
        page: Some(1),
        ..ALL
    };
    number(&mut pages, one);
    assert_eq!(row(&pages[0])[1], "1");
    assert_eq!(row(&pages[1]), ["3", "4", "5", "5"]);
}

#[test]
fn uma_referencia_leva_o_numero_para_outra_folha() {
    let mut pages = [page(branch(60)), page(branch(90))];
    for (p, x) in [(0, 60), (1, 90)] {
        let doc = &mut pages[p].doc;
        let id = doc.next_id();
        let mut link = SchematicItem::new_junction(id, x, if p == 0 { 210 } else { 30 });
        link.tipo = REFERENCE;
        link.tag = "A1".into();
        doc.items.push(link);
    }
    assert_eq!(number(&mut pages, ALL), 5);
    assert_eq!(at(&pages[0].doc, (60, 200)), at(&pages[1].doc, (90, 40)));
    let id = pages[1].doc.items[0].id;
    assert_eq!(Nets::of(&pages).number(&pages, 1, id), "3");
    rename(&mut pages, 1, id, "X");
    assert_eq!(at(&pages[0].doc, (60, 200)), "X");
}

fn step(pages: &mut [ProjectPage], change: impl FnOnce(&mut SchematicDocument)) {
    let before = pages.to_vec();
    change(&mut pages[0].doc);
    settle(&before, pages);
    let again = pages.to_vec();
    assert!(settle(&again, pages).is_empty(), "assenta à primeira");
    assert_eq!(pages, again);
}

#[test]
fn os_numeros_acompanham_o_desenho() {
    let mut pages = [page(Default::default()), page(branch(60))];
    number(&mut pages, ALL);
    set_automatic(&mut pages, true, true);
    assert!(is_automatic(&pages));

    // Um fio em L é um só potencial, com o número no troço maior.
    step(&mut pages, |d| wire(d, (90, 30), (60, 210)));
    assert_eq!(pages[0].doc.items.len(), 2);
    assert_eq!(
        at(&pages[0].doc, (90, 100)),
        "4",
        "1 a 3 estão na outra folha"
    );
    assert_eq!(shown(&pages[0].doc), ["4"]);
    // Uma derivação fica com o mesmo.
    step(&mut pages, |d| wire(d, (90, 120), (120, 120)));
    assert_eq!(at(&pages[0].doc, (110, 120)), "4");

    // Outro potencial, que depois se junta a este.
    step(&mut pages, |d| wire(d, (150, 30), (150, 210)));
    assert_eq!(at(&pages[0].doc, (150, 100)), "5");
    step(&mut pages, |d| wire(d, (120, 120), (150, 120)));
    assert_eq!(at(&pages[0].doc, (150, 100)), "4");

    // Um contacto no meio parte-o em dois; o de cima fica com o número.
    step(&mut pages, |d| {
        put(d, CONTACT_NO, (150, 60));
    });
    assert_eq!(at(&pages[0].doc, (150, 40)), "5", "o ramo solto");
    assert_eq!(at(&pages[0].doc, (150, 100)), "4");
    // Uma cópia é outro potencial.
    let before = pages.to_vec();
    let copy = vec![pages[0].doc.items[0].clone()];
    let how = crate::editing::selection::Paste::Duplicate(300);
    crate::editing::selection::paste(&mut pages, 0, copy, how);
    settle(&before, &mut pages);
    assert_eq!(pages[0].doc.items.last().unwrap().tag, "6");
    assert_eq!(at(&pages[1].doc, (60, 40)), "1", "a outra folha não mudou");
}

#[test]
fn a_alimentacao_da_o_nome_e_dois_nomes_nao_se_apagam() {
    let mut pages = [page(Default::default())];
    set_automatic(&mut pages, true, true);
    step(&mut pages, |d| wire(d, (60, 90), (60, 60)));
    assert_eq!(at(&pages[0].doc, (60, 70)), "1");
    step(&mut pages, |d| {
        put(d, SUPPLY_3P, (60, 30));
        wire(d, (60, 60), (60, 30));
    });
    assert_eq!(at(&pages[0].doc, (60, 70)), "L1");
    step(&mut pages, |d| {
        put(d, CONTACT_NO, (60, 60));
    });
    assert_eq!(at(&pages[0].doc, (60, 40)), "L1");
    assert_eq!(
        at(&pages[0].doc, (60, 80)),
        "1",
        "depois do contacto é outro"
    );

    step(&mut pages, |d| wire(d, (66, 30), (66, 45)));
    step(&mut pages, |d| wire(d, (66, 45), (60, 45)));
    assert_eq!(
        at(&pages[0].doc, (66, 40)),
        "L2",
        "um curto não apaga os nomes"
    );
    assert_eq!(at(&pages[0].doc, (60, 40)), "L1");
}

#[test]
fn a_seccao_e_o_comprimento_sao_do_fio() {
    // Um fio em três troços entre dois contactos e outro que sai de uma derivação.
    let mut doc = SchematicDocument::default();
    for (a, b) in [
        ((60, 30), (60, 90)),
        ((60, 90), (120, 90)),
        ((120, 90), (120, 150)),
    ] {
        wire(&mut doc, a, b);
    }
    wire(&mut doc, (300, 30), (300, 60));
    assert_eq!(runs(&doc.items), [vec![0, 1, 2], vec![3]]);
    let ids = [doc.items[1].id];
    change(&mut doc.items, &ids, &WireChange::Section("2,5".into()));
    change(&mut doc.items, &ids, &WireChange::Length(Some(1000)));
    change(&mut doc.items, &ids, &WireChange::ShowSection(true));
    assert_eq!(shown(&doc), ["2,5 mm²"]);
    assert_eq!(
        doc.items[..3]
            .iter()
            .map(|w| w.length_cm)
            .collect::<Vec<_>>(),
        [Some(334), Some(333), Some(333)]
    );
    let seen = info(&doc.items, doc.items[2].id);
    assert_eq!((&*seen.section, seen.length_cm), ("2,5", Some(1000)));
    assert_eq!(info(&doc.items, doc.items[3].id), WireInfo::default());

    // Uma derivação a meio separa os fios, e nenhum comprimento se perde.
    wire(&mut doc, (90, 90), (90, 150));
    assert_eq!(runs(&doc.items).len(), 3);
    // Intercalar uma peça reparte o comprimento pelos dois lados.
    put(&mut doc, CONTACT_NO, (120, 111));
    let total: u32 = doc.items.iter().filter_map(|w| w.length_cm).sum();
    assert_eq!(total, 1000);
    assert!(info(&doc.items, doc.items[0].id).length_cm < Some(1000));

    change(&mut doc.items, &ids, &WireChange::Length(None));
    change(&mut doc.items, &ids, &WireChange::Section("  ".into()));
    let seen = info(&doc.items, ids[0]);
    assert_eq!((&*seen.section, seen.length_cm), ("", None));
}

#[test]
fn um_barramento_nao_repete_o_numero_e_o_texto_foge_das_derivacoes() {
    let mut doc = SchematicDocument::default();
    wire(&mut doc, (30, 30), (300, 30));
    for x in (45..300).step_by(30) {
        wire(&mut doc, (x, 30), (x, 90));
    }
    // Uma derivação mesmo a meio.
    wire(&mut doc, (165, 30), (165, 60));
    let mut pages = [page(doc)];
    assert_eq!(number(&mut pages, ALL), 1);
    let items = &pages[0].doc.items;
    let found = labels(items);
    let on_bus: Vec<f32> = (found.iter())
        .filter(|(k, _)| items[*k].y1 == items[*k].y2)
        .map(|(_, l)| l.place.x)
        .collect();
    assert!((1..=3).contains(&on_bus.len()), "{on_bus:?}");
    for x in on_bus {
        let near = items.iter().filter(|w| w.x1 == w.x2);
        assert!(near.clone().count() > 5);
        for w in near {
            assert!((w.x1 as f32 - x).abs() > 1.5, "{x} em cima de {}", w.x1);
        }
    }
}

#[test]
fn metros_e_seccoes_escritos() {
    assert_eq!(parse_length("3,5 m"), Some(350));
    assert_eq!(parse_length(" 0.254"), Some(25));
    assert_eq!(parse_length(""), Some(0));
    assert_eq!(parse_length("-1"), None);
    assert_eq!(parse_length("três"), None);
    assert_eq!(length_text(AppLanguage::PtPt, 350), "3,5");
    assert_eq!(length_text(AppLanguage::En, 1025), "10.25");
    assert_eq!(length_text(AppLanguage::En, 1000), "10");
    assert_eq!(section_text("1,5"), "1,5 mm²");
    assert_eq!(section_text("AWG 14"), "AWG 14");
}

fn dressed() -> Vec<ProjectPage> {
    let mut pages = vec![page(starter())];
    number(&mut pages, ALL);
    let items = &mut pages[0].doc.items;
    let ids = [items[1].id];
    change(items, &ids, &WireChange::Section("2,5".into()));
    change(items, &ids, &WireChange::ShowSection(true));
    change(items, &ids, &WireChange::Length(Some(125)));
    pages
}

#[test]
fn os_dados_dos_fios_voltam_iguais_do_ficheiro() {
    let wires = |doc: &SchematicDocument| {
        let mut out: Vec<_> = (doc.items.iter().filter(|i| i.is_wire()))
            .map(|w| {
                let at = (w.x1.min(w.x2), w.y1.min(w.y2));
                let show = (w.show_tag == 1, w.show_value == 1);
                (at, w.tag.clone(), show, w.section.clone(), w.length_cm)
            })
            .collect();
        out.sort();
        out
    };
    let pages = dressed();
    let expected = wires(&pages[0].doc);
    assert!(expected.iter().any(|w| w.3.is_some() && w.4 == Some(125)));
    let dir = std::env::temp_dir();
    for ext in ["toml", "json", "qet"] {
        let path = dir.join(format!("rustsimu-fios-{}.{ext}", std::process::id()));
        crate::files::io::save_project(&path, &pages, 0).unwrap();
        let back = crate::files::io::load_project(&path).unwrap();
        assert_eq!(wires(&back.pages[0].doc), expected, "{ext}");
        // E outra vez, por cima do que se abriu.
        crate::files::io::save_project(&path, &back.pages, 0).unwrap();
        let again = crate::files::io::load_project(&path).unwrap();
        assert_eq!(wires(&again.pages[0].doc), expected, "{ext} de novo");
        let _ = std::fs::remove_file(&path);
    }
    let cad = crate::files::cad::serialize_cad_bytes(&pages[0].doc);
    let back =
        crate::files::cad::parse_cad_str(&crate::base::cp1252::decode_cad_bytes(&cad)).unwrap();
    assert_eq!(shown(&back)[..2], ["1", "2"], "o .cad só leva o número");
    assert!(back.items.iter().all(|i| i.section.is_none()));
}

#[test]
fn os_numeros_saem_na_exportacao() {
    let doc = &dressed()[0].doc;
    let texts = shown(doc);
    assert_eq!(texts.len(), 9, "{texts:?}");
    let svg = crate::export::export_to_svg(doc, None, crate::export::ExportOptions::default());
    let dxf = crate::export::export_to_dxf(doc, None, crate::export::ExportOptions::default());
    let dxf = String::from_utf8_lossy(&dxf);
    for text in &texts {
        assert!(svg.contains(&format!(">{text}</text>")), "{text}");
        assert!(dxf.contains(&format!("\n{text}\n")), "{text}");
    }
    assert!(svg.contains("L2 · 2,5 mm²"));
    let mut hidden = doc.clone();
    hidden.settings.view_flags = [0; 14];
    assert!(
        !crate::export::export_to_svg(&hidden, None, crate::export::ExportOptions::default())
            .contains("mm²")
    );
}

/// Em todos os exemplos: um número por potencial, e cada um à vista pelo menos uma vez.
#[test]
fn os_exemplos_numeram_se_sem_repetir() {
    let core = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let dirs = ["../../Projetos", "tests/fixtures/projetos"].map(|d| core.join(d));
    let mut seen = 0;
    for entry in dirs
        .iter()
        .flat_map(|d| std::fs::read_dir(d).unwrap())
        .flatten()
    {
        let path = entry.path();
        if path.extension().is_none_or(|e| e != "toml") {
            continue;
        }
        let mut pages = crate::files::io::load_project(&path).unwrap().pages;
        let count = number(&mut pages, ALL);
        let nets = Nets::of(&pages);
        assert_eq!(count, nets.len());
        let view = slices(&pages);
        let mut numbers = HashSet::new();
        for net in &nets.nets {
            let tags = tags(&view, net);
            assert_eq!(tags.len(), 1, "{path:?}");
            assert!(numbers.insert(tags[0].clone()), "{path:?}: {}", tags[0]);
            assert!((net.wires.iter()).any(|&(p, k)| view[p][k].show_tag == 1));
        }
        drop(view);
        assert_eq!(number(&mut pages, Options { all: false, ..ALL }), 0);
        seen += count;
    }
    // Só com o que está no git: um projeto pessoal em `Projetos/` não pode ser preciso.
    assert!(seen > 250, "{seen}");
}
