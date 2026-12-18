//! Projetos antigos com peças que o programa já não suporta: abrem, mostram-nas e guardam-nas.

use cade_simu_rs::app::{CadeSimuApp, Message};
use cade_simu_rs::export::{export_to_svg, ExportOptions};
use cade_simu_rs::io::{load_document, save_document};
use cade_simu_rs::model::{SchematicDocument, SchematicItem};
use cade_simu_rs::sim::{build_network_graph, press_component_on_sim, step_simulation};
use cade_simu_rs::symbols::{find_symbol, parse_vector_cmd, symbol_catalog, SymbolCategory};
use cade_simu_rs::symbols_retired::{is_retired_item, is_retired_tipo};
use std::path::{Path, PathBuf};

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

fn temp_file(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("rustsimu_retired_{}_{name}", std::process::id()))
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
    let reference = load_document(&fixture("json")).expect("json");
    for source in ["json", "cad", "qet"] {
        let opened = load_document(&fixture(source)).expect(source);
        for target in ["json", "toml", "cad", "qet"] {
            let path = temp_file(&format!("{source}.{target}"));
            save_document(&path, &opened).expect(target);
            let again = load_document(&path).expect(target);
            let _ = std::fs::remove_file(&path);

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
    assert!(doc.sim_state(3).potential.is_energized());
    assert!(!doc.sim_state(4).potential.is_energized());
    assert!(!doc.sim_state(1).active);
}

#[test]
fn opening_an_old_project_warns_about_unsupported_parts() {
    let (mut app, _) = CadeSimuApp::new();
    let _ = app.update(Message::FileOpened(Some(fixture("json"))));
    assert!(
        app.status_msg.contains("63 peça(s) já não suportada(s)"),
        "{}",
        app.status_msg
    );
    let _ = app.view();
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

    for ext in ["json", "toml", "qet"] {
        let path = temp_file(&format!("missing.{ext}"));
        save_document(&path, &doc).expect(ext);
        let again = load_document(&path).expect(ext);
        let _ = std::fs::remove_file(&path);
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

    let path = temp_file("library.qet");
    save_document(&path, &doc).expect("gravar .qet");
    let again = load_document(&path).expect("abrir .qet");
    let _ = std::fs::remove_file(&path);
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
    let save = |name: &str| {
        let path = temp_file(name);
        save_document(&path, &doc).expect("gravar .qet");
        let xml = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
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
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Projetos");
    for entry in std::fs::read_dir(dir).unwrap().flatten() {
        let Ok(doc) = load_document(&entry.path()) else {
            continue;
        };
        assert_eq!(doc.items.iter().filter(|i| is_retired_item(i)).count(), 0);
        let svg = export_to_svg(&doc, None, ExportOptions::default());
        assert!(
            !svg.contains("stroke-dasharray=\"3 2\""),
            "{}",
            entry.path().display()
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
