//! Peças que saíram do catálogo: continuam a abrir-se, a desenhar-se e a gravar-se.

use std::path::{Path, PathBuf};

use crate::comum::{examples, load_document, Pasta};
use rustsimu_core::export::{export_to_svg, ExportOptions};
use rustsimu_core::files::io::save_document;
use rustsimu_core::model::symbol::SymbolCategory;
use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::sim::{build_network_graph, press_component_on_sim, step_simulation};
use rustsimu_core::symbols::symbols_retired::{is_retired_item, is_retired_tipo};
use rustsimu_core::symbols::{find_symbol, parse_vector_cmd, symbol_catalog};

/// Gravado com a última versão que ainda tinha estas peças: uma de cada, mais um comando elétrico.
fn fixture(ext: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("tests/fixtures/pecas_removidas.{ext}"))
}

fn retired(doc: &SchematicDocument) -> Vec<&SchematicItem> {
    doc.items
        .iter()
        .filter(|i| is_retired_tipo(i.tipo))
        .collect()
}

#[test]
fn retired_parts_are_out_of_the_palette_but_still_known() {
    assert!(symbol_catalog().iter().all(|s| !is_retired_tipo(s.tipo)));
    assert!(!SymbolCategory::ALL.contains(&SymbolCategory::Retired));
    let doc = load_document(&fixture("json")).expect("json");
    assert_eq!(retired(&doc).len(), 63);
    for item in retired(&doc) {
        assert!(find_symbol(item.tipo).is_some(), "tipo {}", item.tipo);
    }
}

#[test]
fn every_drawing_command_is_understood() {
    let doc = load_document(&fixture("json")).expect("json");
    let retired = retired(&doc)
        .into_iter()
        .filter_map(|i| find_symbol(i.tipo));
    for sym in symbol_catalog().iter().cloned().chain(retired) {
        for cmd in sym.idle_cmds.iter().chain(sym.active_cmds) {
            assert!(parse_vector_cmd(cmd).is_some(), "tipo {}: {cmd}", sym.tipo);
        }
    }
}

#[test]
fn retired_parts_survive_open_and_save_in_every_format() {
    let dir = Pasta::nova();
    let reference = load_document(&fixture("json")).expect("json");
    for source in ["json", "cad", "qet"] {
        let opened = load_document(&fixture(source)).expect(source);
        for target in ["json", "toml", "cad", "qet"] {
            let path = dir.join(format!("{source}.{target}"));
            save_document(&path, &opened).expect(target);
            let again = load_document(&path).expect(target);

            let (before, after) = (retired(&reference), retired(&again));
            assert_eq!(before.len(), after.len(), "{source} -> {target}");
            for (a, b) in before.iter().zip(&after) {
                let ctx = format!("{source} -> {target}, tipo {}", a.tipo);
                assert_eq!(a.tipo, b.tipo, "{ctx}");
                assert_eq!((a.x1, a.y1), (b.x1, b.y1), "{ctx}");
                assert_eq!(a.orientation, b.orientation, "{ctx}");
                assert_eq!((&a.tag, &a.value), (&b.tag, &b.value), "{ctx}");
                // O formato .cad só tem 8 bornes por peça nestas famílias.
                let pins = if [source, target].contains(&"cad") {
                    8
                } else {
                    9
                };
                assert_eq!(a.pins[..pins], b.pins[..pins], "{ctx}");
                assert_eq!(a.extra_int1, b.extra_int1, "{ctx}");
            }
        }
    }
}

#[test]
fn retired_parts_keep_wires_attached_and_do_not_conduct() {
    let mut doc = SchematicDocument::default();
    // Porta AND entre a fase e uma bobina: os cabos ficam presos aos bornes, sem passar corrente.
    let gate = find_symbol(10000).unwrap().instantiate(1, 60, 60, 0);
    let pins = find_symbol(10000).unwrap().world_pins(&gate);
    let (input, output) = (pins[0].2, pins[2].2);
    doc.items.push(gate);
    doc.items
        .push(find_symbol(3000).unwrap().instantiate(2, 30, input.1, 0));
    doc.items.push(SchematicItem::new_wire(
        3, 4000, 30, input.1, input.0, input.1,
    ));
    doc.items.push(SchematicItem::new_wire(
        4, 4000, output.0, output.1, 120, output.1,
    ));

    let net = build_network_graph(&doc.items, 0);
    assert_eq!(
        net.item_pin_nodes[&0][0],
        net.node_at(input.0, input.1).unwrap()
    );

    press_component_on_sim(&mut doc, 1);
    for _ in 0..5 {
        step_simulation(&mut doc, 100);
    }
    assert!(doc.sim.get(3).potential.is_energized());
    assert!(!doc.sim.get(4).potential.is_energized());
    assert!(!doc.sim.get(1).active);
}

#[test]
fn symbol_missing_from_the_catalog_is_drawn_and_kept() {
    let mut item = SchematicItem::new_symbol(1, 20000, 60, 60, "-A7");
    item.symbol_id = Some("007B2".to_string());
    assert!(is_retired_item(&item));
    let mut doc = SchematicDocument::default();
    doc.items.push(item);
    assert!(build_network_graph(&doc.items, 0).item_pin_nodes.is_empty());

    let svg = export_to_svg(&doc, None, ExportOptions::default());
    assert!(svg.contains("stroke-dasharray=\"3 2\"") && svg.contains("-A7"));

    let dir = Pasta::nova();
    for ext in ["json", "toml", "qet"] {
        let path = dir.join(format!("missing.{ext}"));
        save_document(&path, &doc).expect(ext);
        let again = load_document(&path).expect(ext);
        let kept = again.items.iter().find(|i| i.tag == "-A7").expect(ext);
        assert_eq!(kept.symbol_id_or_slug(), Some("007B2"), "{ext}");
    }
}

/// Peças da biblioteca sem equivalente nativo perdiam a identidade ao gravar em `.qet`.
#[test]
fn library_parts_keep_their_identity_and_pins_in_qet_files() {
    let mut doc = SchematicDocument::default();
    for (id, symbol) in [(1, "PVWE4"), (2, "PAL2"), (3, "02142")] {
        let mut item = SchematicItem::new_symbol(id, 20000, 60 * id, 60, format!("-U{id}"));
        item.symbol_id = Some(symbol.to_string());
        doc.items.push(item);
    }
    let before = build_network_graph(&doc.items, 0).item_pin_nodes.len();
    assert_eq!(before, 3);

    let dir = Pasta::nova();
    let path = dir.join("library.qet");
    save_document(&path, &doc).expect("gravar .qet");
    let again = load_document(&path).expect("abrir .qet");
    for item in &doc.items {
        let kept = again.items.iter().find(|i| i.tag == item.tag).unwrap();
        assert_eq!(kept.symbol_id, item.symbol_id);
        assert_eq!((kept.x1, kept.y1), (item.x1, item.y1));
    }
    assert_eq!(
        build_network_graph(&again.items, 0).item_pin_nodes.len(),
        before
    );
}

#[test]
fn saving_the_same_project_twice_gives_the_same_qet_file() {
    let mut doc = SchematicDocument::default();
    for id in 1..=20 {
        doc.items.push(SchematicItem::new_junction(id, 30 * id, 60));
    }
    let dir = Pasta::nova();
    let save = |name: &str| {
        let path = dir.join(name);
        save_document(&path, &doc).expect("gravar .qet");
        let xml = std::fs::read_to_string(&path).unwrap();
        // Ignora o nome e a data do projeto: interessa a ordem das peças.
        xml.lines()
            .filter(|l| l.contains("<element type"))
            .collect::<Vec<_>>()
            .join("\n")
    };
    let first = save("same_a.qet");
    assert!(first.contains("junction"));
    assert_eq!(first, save("same_b.qet"));
}

#[test]
fn sample_projects_export_without_missing_symbol_boxes() {
    for entry in examples() {
        let doc = load_document(&entry).unwrap_or_else(|e| panic!("{}: {e}", entry.display()));
        assert_eq!(doc.items.iter().filter(|i| is_retired_item(i)).count(), 0);
        let svg = export_to_svg(&doc, None, ExportOptions::default());
        assert!(
            !svg.contains("stroke-dasharray=\"3 2\""),
            "{}",
            entry.display()
        );
    }
}

#[test]
fn supported_parts_are_not_reported() {
    for tipo in [1000, 8000, 9000, 1053, 10500] {
        let item = find_symbol(tipo).unwrap().instantiate(1, 60, 60, 0);
        assert!(!is_retired_item(&item), "tipo {tipo}");
    }
    let mut fluidsim = SchematicItem::new_symbol(1, 20000, 60, 60, "-V1");
    fluidsim.symbol_id = Some("PVWE4".to_string());
    assert!(!is_retired_item(&fluidsim));
}

#[test]
fn opening_an_old_project_warns_about_unsupported_parts() {
    use rustsimu_core::files::conversion::retired_note;
    use rustsimu_core::text::i18n::AppLanguage;
    let project = rustsimu_core::files::io::load_project(&fixture("json")).unwrap();
    let note = retired_note(AppLanguage::PtPt, &project.pages).expect("tem peças retiradas");
    assert!(note.contains("63 peça(s) já não suportada(s)"), "{note}");
    let clean = rustsimu_core::model::ProjectPage::new(
        1,
        "Folha 1",
        rustsimu_core::files::starter::build_dol_starter_preset(),
    );
    assert!(retired_note(AppLanguage::PtPt, &[clean]).is_none());
}
