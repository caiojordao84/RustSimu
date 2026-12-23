//! Todos os bornes na grade, no catálogo inteiro, e projetos antigos religados ao abrir.

use std::collections::BTreeSet;

use cade_simu_rs::canonical::global_dictionary;
use cade_simu_rs::grid_migration::reconnect_moved_pins;
use cade_simu_rs::grid_norm::{GRID_STEP, SUB_GRID_STEP};
use cade_simu_rs::model::{transform_offset_f32, SchematicDocument, SchematicItem};
use cade_simu_rs::sim::graph::{build_network_graph, item_pin_points};
use cade_simu_rs::svg_symbol::{get_parsed_canonical_svg, get_parsed_svg, ParsedSvgSymbol};
use cade_simu_rs::symbols::{find_symbol, symbol_catalog};
use cade_simu_rs::xref::compute_connected_components;

/// Peças nativas com algum borne no meio módulo (3 u). A geometria vem do CADe_SIMU original e
/// não pode mudar, senão os `.cad` deixam de abrir ligados. Uma peça nova não entra aqui sem motivo.
const NATIVE_HALF_MODULE: &[i32] = &[
    6008, 6009, 6010, 6011, 6012, 6013, 6014, 7002, 7003, 7006, 7007, 7010, 7011, 7014, 7015,
    // Vacuostatos: `+`, `-` e `Q` a 3 u uns dos outros, por cima da tomada de vácuo.
    7576, 7588, 8002, 8003, 8006, 8007, 8010, 8011, 8014, 8015, 8018, 8019, 8032,
    // Atuadores com eletroválvula: as vias de ar ficam a 3 u umas das outras, como nas válvulas.
    10500, 10501, 10502, 10503, 10504, 10505, 10506, 10507, 10508, 10509,
];

fn library_item(id: i32, slug: &str, x: i32, y: i32) -> SchematicItem {
    let mut item = SchematicItem::new_symbol(id, 20000, x, y, "-X");
    item.qet_type = Some(slug.to_string());
    item
}

fn catalog_symbols() -> Vec<(String, ParsedSvgSymbol)> {
    let dict = global_dictionary().expect("catálogo");
    dict.catalog
        .elements
        .iter()
        .map(|e| {
            let symbol = get_parsed_svg(&e.slug)
                .unwrap_or_else(|| panic!("'{}' não tem desenho legível", e.slug));
            (e.slug.clone(), symbol)
        })
        .collect()
}

fn off_grid(v: f32) -> bool {
    let step = SUB_GRID_STEP as f32;
    (v - (v / step).round() * step).abs() > 0.02
}

#[test]
fn every_library_terminal_is_on_the_grid() {
    let mut failures = Vec::new();
    for (slug, symbol) in catalog_symbols() {
        let pins = symbol.terminals();
        if pins.iter().any(|p| off_grid(p.0) || off_grid(p.1)) {
            failures.push(format!("{slug}: {pins:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn fitting_never_merges_two_terminals() {
    for (slug, symbol) in catalog_symbols() {
        let same =
            |a: &(f32, f32), b: &(f32, f32)| (a.0 - b.0).abs() < 0.02 && (a.1 - b.1).abs() < 0.02;
        let (old, new) = (&symbol.pre_grid_terminals, symbol.terminals());
        for i in 0..old.len() {
            for j in 0..i {
                assert!(
                    same(&old[i], &old[j]) || !same(&new[i], &new[j]),
                    "{slug}: bornes {j} e {i} no mesmo ponto"
                );
            }
        }
    }
}

#[test]
fn symbol_states_share_the_same_terminals() {
    let dict = global_dictionary().expect("catálogo");
    let rounded = |s: &ParsedSvgSymbol| -> BTreeSet<(i32, i32)> {
        let round = |p: (f32, f32)| (p.0.round() as i32, p.1.round() as i32);
        s.terminals().into_iter().map(round).collect()
    };
    for e in dict.catalog.elements.iter().filter(|e| e.states.len() > 1) {
        let idle = get_parsed_canonical_svg(&e.slug, '0').expect("repouso");
        let active = get_parsed_canonical_svg(&e.slug, '1').expect("ativo");
        assert_eq!(rounded(&idle), rounded(&active), "{}", e.slug);
    }
}

#[test]
fn native_terminals_follow_the_module_with_declared_exceptions() {
    let mut half = Vec::new();
    for sym in symbol_catalog() {
        let on = |step: i32| {
            sym.pins
                .iter()
                .all(|p| p.conn_pos.0 % step == 0 && p.conn_pos.1 % step == 0)
        };
        assert!(on(SUB_GRID_STEP), "tipo {} fora da grade", sym.tipo);
        if !on(GRID_STEP) {
            half.push(sym.tipo);
        }
    }
    half.sort_unstable();
    assert_eq!(half, NATIVE_HALF_MODULE);
}

#[test]
fn native_drawings_have_the_terminals_where_the_simulation_expects_them() {
    let dict = global_dictionary().expect("catálogo");
    let mut checked = 0;
    for e in &dict.catalog.elements {
        if e.family != "cade_native" {
            continue;
        }
        let tipo = e.slug.split('_').next().and_then(|t| t.parse().ok());
        let Some(sym) = tipo.and_then(find_symbol) else {
            continue;
        };
        let native: BTreeSet<(i32, i32)> = sym.pins.iter().map(|p| p.conn_pos).collect();
        let drawn: BTreeSet<(i32, i32)> = get_parsed_svg(&e.slug)
            .expect("desenho")
            .terminals()
            .into_iter()
            .map(|p| (p.0.round() as i32, p.1.round() as i32))
            .collect();
        assert_eq!(native, drawn, "{}", e.slug);
        checked += 1;
    }
    assert!(checked > 50, "só {checked} comparados");
}

#[test]
fn library_parts_are_simulated_at_the_drawn_terminals() {
    let dict = global_dictionary().expect("catálogo");
    for e in dict.catalog.elements.iter().filter(|e| e.is_wireable()) {
        let item = library_item(1, &e.slug, 0, 0);
        let drawn: Vec<(i32, i32)> = get_parsed_svg(&e.slug)
            .expect("desenho")
            .terminals()
            .into_iter()
            .map(|p| (p.0.round() as i32, p.1.round() as i32))
            .collect();
        assert_eq!(item_pin_points(&item), drawn, "{}", e.slug);
    }
}

// --- Projetos antigos ---------------------------------------------------------------------------

/// Bornes tal como estavam antes do ajuste, no mundo.
fn old_pins(item: &SchematicItem) -> Vec<(i32, i32)> {
    let symbol = get_parsed_svg(item.qet_type.as_deref().expect("slug")).expect("desenho");
    symbol
        .pre_grid_terminals
        .iter()
        .map(|&(x, y)| {
            let (rx, ry) = transform_offset_f32(x, y, item.orientation);
            (
                (item.x1 as f32 + rx).round() as i32,
                (item.y1 as f32 + ry).round() as i32,
            )
        })
        .collect()
}

fn connected(doc: &SchematicDocument, a: (i32, i32), b: (i32, i32)) -> bool {
    let graph = build_network_graph(&doc.items, 0);
    let nets = compute_connected_components(&graph);
    let net = |p: (i32, i32)| nets[graph.node_at(p.0, p.1).expect("ponto na rede")];
    net(a) == net(b)
}

fn old_document(items: Vec<SchematicItem>) -> SchematicDocument {
    let mut doc = SchematicDocument {
        items,
        ..Default::default()
    };
    doc.pin_grid_version = 0;
    doc
}

#[test]
fn old_projects_keep_every_terminal_wired() {
    let mut tested = 0;
    for (slug, symbol) in catalog_symbols() {
        if symbol.pre_grid_terminals.is_empty() {
            continue;
        }
        for orientation in [0, 1, 4] {
            let mut part = library_item(1, &slug, 3000, 3000);
            part.orientation = orientation;
            let old = old_pins(&part);
            if old.iter().collect::<BTreeSet<_>>().len() != old.len() {
                continue; // Já estavam em curto antes.
            }
            // Cada borne com o seu cabo até um ponto afastado e único.
            let far = |k: usize| (1_000_003 + 1009 * k as i32, 731_987 + 2003 * k as i32);
            let mut items = vec![part];
            for (k, p) in old.iter().enumerate() {
                let (fx, fy) = far(k);
                items.push(SchematicItem::new_wire(
                    10 + k as i32,
                    4000,
                    p.0,
                    p.1,
                    fx,
                    fy,
                ));
            }
            let mut doc = old_document(items);
            reconnect_moved_pins(&mut doc);

            let new = item_pin_points(&doc.items[0]);
            let graph = build_network_graph(&doc.items, 0);
            let nets = compute_connected_components(&graph);
            let net = |p: (i32, i32)| {
                let node = graph.node_at(p.0, p.1);
                nets[node.unwrap_or_else(|| panic!("{slug} {orientation}: {p:?} fora da rede"))]
            };
            for (k, &pin) in new.iter().enumerate() {
                for j in 0..new.len() {
                    assert_eq!(
                        net(pin) == net(far(j)),
                        k == j,
                        "{slug} orientação {orientation}: borne {k}, cabo {j}"
                    );
                }
            }
            tested += 1;
        }
    }
    assert!(tested > 1000, "só {tested} casos");
}

/// Peça cujo primeiro borne muda de sítio.
fn moved_part(x: i32, y: i32) -> (SchematicItem, (i32, i32), (i32, i32)) {
    catalog_symbols()
        .into_iter()
        .filter(|(_, s)| s.pre_grid_terminals.len() == 2)
        .map(|(slug, _)| library_item(1, &slug, x, y))
        .find_map(|part| {
            let (old, new) = (old_pins(&part), item_pin_points(&part));
            (old[0] != new[0] && old[0] != old[1]).then_some((part, old[0], new[0]))
        })
        .expect("existe uma peça ajustada")
}

#[test]
fn old_wires_keep_their_branches() {
    let (part, old, new) = moved_part(300, 300);
    // O ramal (90) sai do meio do cabo (10) que chega ao borne.
    let branch = (old.0, old.1 - 60);
    let mut doc = old_document(vec![
        part,
        SchematicItem::new_wire(10, 4000, old.0, old.1 - 120, old.0, old.1),
        SchematicItem::new_wire(90, 4000, branch.0, branch.1, branch.0 + 80, branch.1),
    ]);
    assert_eq!(reconnect_moved_pins(&mut doc), 1);
    assert!(connected(&doc, new, (old.0, old.1 - 120)));
    assert!(connected(&doc, new, (branch.0 + 80, branch.1)));
}

#[test]
fn old_parts_touching_a_passing_wire_or_another_part_stay_connected() {
    let (part, old, new) = moved_part(300, 300);
    let mut doc = old_document(vec![
        part.clone(),
        SchematicItem::new_wire(10, 4000, old.0 - 90, old.1, old.0 + 90, old.1),
    ]);
    reconnect_moved_pins(&mut doc);
    assert!(connected(&doc, new, (old.0 - 90, old.1)));
    assert!(connected(&doc, new, (old.0 + 90, old.1)));

    // Borne contra borne, sem cabo: um contacto nativo encostado à peça.
    let contact = SchematicItem::new_symbol(2, 7000, old.0, old.1, "-K1");
    let pins = item_pin_points(&contact);
    let mut doc = old_document(vec![part, contact]);
    reconnect_moved_pins(&mut doc);
    assert!(connected(&doc, new, pins[0]));
}

#[test]
fn migration_runs_once_and_survives_saving() {
    let dir = std::env::temp_dir().join(format!("rustsimu_grelha_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("pasta");
    let (part, old, new) = moved_part(300, 300);
    let far = (old.0, old.1 - 120);
    let wire = SchematicItem::new_wire(10, 4000, far.0, far.1, old.0, old.1);
    let legacy = old_document(vec![part, wire]);

    for ext in ["json", "toml", "qet"] {
        let path = dir.join(format!("antigo.{ext}"));
        cade_simu_rs::io::save_document(&path, &legacy).expect("gravar");
        let mut text = std::fs::read_to_string(&path).expect("ler");
        // Ficheiros antigos não têm a marca de versão.
        for mark in [
            "\"pin_grid_version\": 0,",
            "pin_grid_version = 0",
            "cade_pin_grid=\"0\"",
        ] {
            text = text.replace(mark, "");
        }
        assert!(!text.contains("pin_grid"), "{ext}");
        if ext == "qet" {
            eprintln!("TXT {text}");
        }
        std::fs::write(&path, text).expect("escrever");

        let opened = cade_simu_rs::io::load_document(&path).expect("abrir");
        assert!(connected(&opened, new, far), "{ext}: cabo solto");

        cade_simu_rs::io::save_document(&path, &opened).expect("gravar");
        let again = cade_simu_rs::io::load_document(&path).expect("reabrir");
        assert!(connected(&again, new, far), "{ext}: cabo solto ao reabrir");
    }
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn saving_an_opened_qet_project_keeps_positions() {
    use cade_simu_rs::{model::ProjectPage, qet};
    let dir = std::env::temp_dir().join(format!("rustsimu_qet_{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("pasta");
    let path = dir.join("p.qet");
    let doc = cade_simu_rs::io::build_dol_starter_preset();
    qet::export_doc_to_qet(&doc, &path).expect("gravar");

    // O mesmo caminho da aplicação: abrir, mover uma peça e gravar por cima do projeto aberto.
    let project = qet::load_qet_file(&path).expect("abrir");
    let mut opened = qet::diagram_to_document(&project, 0);
    let motor = opened
        .items
        .iter_mut()
        .find(|i| i.tipo == 1000)
        .expect("motor");
    motor.y1 += 30;
    motor.y2 += 30;
    let place = |d: &SchematicDocument| -> BTreeSet<(i32, i32, i32)> {
        let parts = d.items.iter().filter(|i| !i.is_wire() && !i.is_junction());
        parts.map(|i| (i.tipo, i.x1, i.y1)).collect()
    };
    let wires = |d: &SchematicDocument| d.items.iter().filter(|i| i.is_wire()).count();
    let pages = [ProjectPage::with_origin(
        1,
        "Folha 1",
        opened.clone(),
        Some(0),
    )];
    qet::export_pages_to_qet(&pages, 0, &path, Some(&project), &Default::default())
        .expect("gravar por cima");

    let again = cade_simu_rs::io::load_document(&path).expect("reabrir");
    assert_eq!(place(&again), place(&opened));
    assert_eq!(wires(&again), wires(&opened));
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn disjuntores_encurtados_mantem_os_cabos_de_projetos_antigos() {
    // Até à versão 2, os bornes de baixo do 6003 estavam a 21 u; agora a 12 u, como no CADe_SIMU.
    for orientation in [0, 1] {
        let mut part = SchematicItem::new_symbol(1, 6003, 300, 300, "-Q1");
        part.orientation = orientation;
        let new = item_pin_points(&part);
        let old: Vec<(i32, i32)> = [(0, 21), (6, 21), (12, 21)]
            .iter()
            .map(|&(x, y)| {
                let (rx, ry) = transform_offset_f32(x as f32, y as f32, orientation);
                (300 + rx.round() as i32, 300 + ry.round() as i32)
            })
            .collect();
        let far = |p: (i32, i32)| (p.0 + 60, p.1 + 60);
        let mut items = vec![part];
        for (k, &o) in old.iter().enumerate() {
            let f = far(o);
            items.push(SchematicItem::new_wire(
                10 + k as i32,
                4000,
                o.0,
                o.1,
                f.0,
                f.1,
            ));
        }
        let mut doc = SchematicDocument {
            items,
            ..Default::default()
        };
        doc.pin_grid_version = 1;
        assert_eq!(reconnect_moved_pins(&mut doc), 1);
        for (k, &o) in old.iter().enumerate() {
            assert!(
                connected(&doc, new[3 + k], far(o)),
                "borne {} rodado {orientation}",
                3 + k
            );
        }
        // Um projeto já na versão atual não é tocado.
        assert_eq!(reconnect_moved_pins(&mut doc), 0);
    }
}

/// Até à versão 4, os atuadores com eletroválvula tinham os bornes dos solenoides a 12 u, por baixo
/// do corpo; agora ficam por cima e as vias de ar ocupam a linha de baixo.
#[test]
fn atuadores_com_eletrovalvula_mantem_os_cabos_dos_solenoides() {
    for orientation in [0, 1] {
        let mut part = SchematicItem::new_symbol(1, 10502, 300, 300, "-A1");
        part.orientation = orientation;
        let new = item_pin_points(&part);
        let old: Vec<(i32, i32)> = [(0, 12), (6, 12), (12, 12), (18, 12)]
            .iter()
            .map(|&(x, y)| {
                let (rx, ry) = transform_offset_f32(x as f32, y as f32, orientation);
                (300 + rx.round() as i32, 300 + ry.round() as i32)
            })
            .collect();
        let far = |p: (i32, i32)| (p.0 + 60, p.1 + 60);
        let mut items = vec![part];
        for (k, &o) in old.iter().enumerate() {
            let f = far(o);
            items.push(SchematicItem::new_wire(
                10 + k as i32,
                4000,
                o.0,
                o.1,
                f.0,
                f.1,
            ));
        }
        let mut doc = SchematicDocument {
            items,
            ..Default::default()
        };
        doc.pin_grid_version = 4;
        assert_eq!(reconnect_moved_pins(&mut doc), 1);
        for (k, &o) in old.iter().enumerate() {
            assert!(
                connected(&doc, new[k], far(o)),
                "borne {k} rodado {orientation}"
            );
        }
        assert_eq!(reconnect_moved_pins(&mut doc), 0);
    }
}

/// O cilindro de ar de duplo efeito tinha os bornes a 30 unidades. O tubo antigo continua a
/// direito e um troço novo leva-o ao borne.
#[test]
fn cilindro_de_ar_redesenhado_mantem_os_tubos_de_projetos_antigos() {
    use cade_simu_rs::model::TUBO;
    for orientation in 0..8 {
        let mut part = SchematicItem::new_symbol(1, 20000, 300, 300, "A1");
        part.symbol_id = Some("PAL2".into());
        part.qet_type = Some("PAL2".into());
        part.orientation = orientation;
        let world = |x, y| {
            let (dx, dy) = cade_simu_rs::model::transform_offset(x, y, orientation);
            (300 + dx, 300 + dy)
        };
        let (old, far, new) = (world(30, 0), world(30, 18), world(15, 0));
        assert_eq!(item_pin_points(&part)[1], new);
        let mut doc = SchematicDocument {
            items: vec![
                part,
                SchematicItem::new_wire(2, TUBO, old.0, old.1, far.0, far.1),
            ],
            ..Default::default()
        };
        doc.pin_grid_version = 2;
        assert_eq!(reconnect_moved_pins(&mut doc), 1);
        assert!(connected(&doc, new, far), "rodado {orientation}");
        for tube in doc.items.iter().filter(|i| i.is_wire()) {
            assert_eq!(tube.tipo, TUBO);
            assert!(tube.x1 == tube.x2 || tube.y1 == tube.y2, "tubo na diagonal");
        }
    }
}

#[test]
fn valvulas_a_metade_do_tamanho_mantem_os_tubos_de_projetos_antigos() {
    use cade_simu_rs::model::TUBO;
    use cade_simu_rs::pneu::valvula::{ConfigValvula, Eletro, Lado};
    let mut pilotada = ConfigValvula::predefinida_5_2();
    pilotada.esquerdo = Lado {
        eletro: Some(Eletro::Piloto),
        ..Lado::default()
    };
    let classes = [
        "PVWE4".to_string(),
        "PVWE3".to_string(),
        "PVWP4".to_string(),
        "HV43C".to_string(),
        "PVG2".to_string(),
        "PVS1".to_string(),
        "PVS2".to_string(),
        "PVS4".to_string(),
        "PVP1".to_string(),
        "PRV".to_string(),
        "PAV1".to_string(),
        "PAR2".to_string(),
        "HMOTO".to_string(),
        "HCILD".to_string(),
        pilotada.codigo(),
    ];
    for classe in &classes {
        let antigos = cade_simu_rs::pneu::bornes_v3::bornes(classe).expect("bornes antigos");
        for orientation in [0, 1, 4] {
            let mut part = SchematicItem::new_symbol(1, 20000, 300, 300, "V1");
            part.symbol_id = Some(classe.clone());
            part.qet_type = Some(classe.clone());
            part.orientation = orientation;
            let world = |x, y| {
                let (dx, dy) = cade_simu_rs::model::transform_offset(x, y, orientation);
                (300 + dx, 300 + dy)
            };
            let novos = item_pin_points(&part);
            assert_eq!(novos.len(), antigos.len(), "{classe}");
            // Cada borne antigo com o seu tubo até um ponto afastado e único.
            let far = |k: usize| world(200 + 7 * k as i32, 500 + 11 * k as i32);
            let mut items = vec![part];
            for (k, (_, x, y)) in antigos.iter().enumerate() {
                let (a, b) = (world(*x, *y), far(k));
                let mut tubo = SchematicItem::new_wire(10 + k as i32, TUBO, a.0, a.1, b.0, b.1);
                tubo.subvariant = i32::from(classe.starts_with("HV"));
                items.push(tubo);
            }
            let mut doc = SchematicDocument {
                items,
                ..Default::default()
            };
            doc.pin_grid_version = 3;
            reconnect_moved_pins(&mut doc);
            // O borne com o nome antigo continua ligado ao seu tubo, e só a ele.
            let (_, terminais) = cade_simu_rs::pneu::svg_v1_classe(classe, false).unwrap();
            for (k, (nome, _, _)) in antigos.iter().enumerate() {
                let i = terminais.iter().position(|t| &t.nome == nome).unwrap();
                for j in 0..antigos.len() {
                    assert_eq!(
                        connected(&doc, novos[i], far(j)),
                        k == j,
                        "{classe} rodada {orientation}: borne {nome}, tubo {j}"
                    );
                }
            }
            for tubo in doc.items.iter().filter(|i| i.is_wire()) {
                assert_eq!(tubo.tipo, TUBO, "{classe}");
            }
        }
    }
}

/// Versão 6: a central hidráulica e as válvulas de óleo ficaram com 9 u entre as vias; os
/// vacuostatos passaram a ter `+`, `-` e `Q` por cima. Os cabos e os tubos seguem os bornes.
#[test]
fn pecas_de_oleo_e_vacuostatos_redesenhados_mantem_os_cabos() {
    use cade_simu_rs::model::TUBO;
    for orientation in [0, 1, 4] {
        let world = |x: i32, y: i32| {
            let (dx, dy) = cade_simu_rs::model::transform_offset(x, y, orientation);
            (300 + dx, 300 + dy)
        };
        // Bomba: a sucção S estava a 24 u da pressão P.
        let mut bomba = SchematicItem::new_symbol(1, 20000, 300, 300, "P1");
        bomba.symbol_id = Some("HBOMB".into());
        bomba.qet_type = Some("HBOMB".into());
        bomba.orientation = orientation;
        let (old, far, new) = (world(0, 24), world(12, 30), world(0, 9));
        assert_eq!(item_pin_points(&bomba)[1], new);
        let mut doc = SchematicDocument {
            items: vec![
                bomba,
                SchematicItem::new_wire(2, TUBO, old.0, old.1, far.0, far.1),
            ],
            ..Default::default()
        };
        doc.pin_grid_version = 5;
        assert_eq!(reconnect_moved_pins(&mut doc), 1);
        assert!(connected(&doc, new, far), "bomba rodada {orientation}");

        // Vacuostato: +, - e Q estavam em (0,0), (0,12) e (6,6).
        let mut vac = SchematicItem::new_symbol(1, 7576, 300, 300, "-P1");
        vac.orientation = orientation;
        let new = item_pin_points(&vac);
        let old = [world(0, 0), world(0, 12), world(6, 6)];
        let far = |p: (i32, i32)| (p.0 + 60, p.1 + 60);
        let mut items = vec![vac];
        for (k, &o) in old.iter().enumerate() {
            let f = far(o);
            items.push(SchematicItem::new_wire(
                10 + k as i32,
                4000,
                o.0,
                o.1,
                f.0,
                f.1,
            ));
        }
        let mut doc = SchematicDocument {
            items,
            ..Default::default()
        };
        doc.pin_grid_version = 5;
        assert_eq!(reconnect_moved_pins(&mut doc), 1);
        for (k, &o) in old.iter().enumerate() {
            assert!(
                connected(&doc, new[k], far(o)),
                "vacuostato {k} rodado {orientation}"
            );
        }
        assert_eq!(reconnect_moved_pins(&mut doc), 0);
    }
}
