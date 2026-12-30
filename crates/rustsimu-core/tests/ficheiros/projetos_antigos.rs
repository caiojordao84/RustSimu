//! Projetos gravados antes de uma peça mudar de tamanho: os fios religam-se ao abrir.

mod ajustes;

use std::collections::BTreeSet;

use crate::comum::{catalog_symbols, library_item, load_document, Pasta};
use rustsimu_core::files::grid_migration::reconnect_moved_pins;
use rustsimu_core::model::{transform_offset_f32, SchematicDocument, SchematicItem};
use rustsimu_core::project::xref::compute_connected_components;
use rustsimu_core::sim::graph::{build_network_graph, item_pin_points};
use rustsimu_core::symbols::svg_symbol::get_parsed_svg;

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
fn projetos_antigos_ficam_com_todos_os_bornes_ligados() {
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

#[test]
fn fios_antigos_mantem_as_derivacoes() {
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
fn pecas_antigas_encostadas_continuam_ligadas() {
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
fn a_migracao_corre_uma_vez_e_fica_gravada() {
    let dir = Pasta::nova();
    let (part, old, new) = moved_part(300, 300);
    let far = (old.0, old.1 - 120);
    let wire = SchematicItem::new_wire(10, 4000, far.0, far.1, old.0, old.1);
    let legacy = old_document(vec![part, wire]);

    for ext in ["json", "toml", "qet"] {
        let path = dir.join(format!("antigo.{ext}"));
        rustsimu_core::files::io::save_document(&path, &legacy).expect("gravar");
        let mut text = std::fs::read_to_string(&path).expect("ler");
        // Ficheiros antigos não têm a marca de versão.
        for mark in [
            "\"pin_grid_version\": 0,",
            "pin_grid_version = 0",
            "cade_pin_grid=\"0\"",
        ] {
            text = text.replace(mark, "");
        }
        // Nem os dados que o .qet leva para sobreviver a outro programa.
        let lines = text.lines().filter(|l| !l.contains("name=\"rustsimu"));
        let text = lines.collect::<Vec<_>>().join("\n");
        assert!(!text.contains("pin_grid"), "{ext}");
        std::fs::write(&path, text).expect("escrever");

        let opened = load_document(&path).expect("abrir");
        assert!(connected(&opened, new, far), "{ext}: cabo solto");

        rustsimu_core::files::io::save_document(&path, &opened).expect("gravar");
        let again = load_document(&path).expect("reabrir");
        assert!(connected(&again, new, far), "{ext}: cabo solto ao reabrir");
    }
}

#[test]
fn gravar_um_qet_aberto_mantem_as_posicoes() {
    use rustsimu_core::{files::qet, model::ProjectPage};
    let dir = Pasta::nova();
    let path = dir.join("p.qet");
    let doc = rustsimu_core::files::starter::build_dol_starter_preset();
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

    let again = load_document(&path).expect("reabrir");
    assert_eq!(place(&again), place(&opened));
    assert_eq!(wires(&again), wires(&opened));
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
    use rustsimu_core::model::TUBO;
    for orientation in 0..8 {
        let mut part = SchematicItem::new_symbol(1, 20000, 300, 300, "A1");
        part.symbol_id = Some("PAL2".into());
        part.qet_type = Some("PAL2".into());
        part.orientation = orientation;
        let world = |x, y| {
            let (dx, dy) = rustsimu_core::model::transform_offset(x, y, orientation);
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
fn a_unidade_de_conservacao_simplificada_mantem_os_tubos_de_projetos_antigos() {
    use rustsimu_core::model::TUBO;
    // Também uma peça encostada à via 2, sem tubo.
    for (orientation, touching) in (0..8).flat_map(|o| [(o, false), (o, true)]) {
        let part = |id, class: &str, at: (i32, i32), orientation| {
            let mut part = SchematicItem::new_symbol(id, 20000, at.0, at.1, "0Z1");
            part.symbol_id = Some(class.into());
            part.qet_type = Some(class.into());
            part.orientation = orientation;
            part
        };
        let world = |x, y| {
            let (dx, dy) = rustsimu_core::model::transform_offset(x, y, orientation);
            (300 + dx, 300 + dy)
        };
        let (old, near, far) = (world(30, 0), world(-60, 0), world(90, 0));
        let unit = part(1, "PPE2", (300, 300), orientation);
        let new = item_pin_points(&unit);
        assert_eq!(new, [world(0, 0), world(12, 0)]);
        let mut items = vec![unit];
        let first = SchematicItem::new_wire(2, TUBO, 300, 300, near.0, near.1);
        items.push(first);
        items.push(match touching {
            true => part(3, "PPE1", old, 0),
            false => SchematicItem::new_wire(3, TUBO, old.0, old.1, far.0, far.1),
        });
        let mut doc = SchematicDocument {
            items,
            ..Default::default()
        };
        doc.pin_grid_version = 7;
        reconnect_moved_pins(&mut doc);
        let case = format!("rodada {orientation}, encostada {touching}");
        let end = if touching { old } else { far };
        assert!(connected(&doc, new[1], end), "{case}");
        assert!(connected(&doc, new[0], near), "{case}");
        assert!(!connected(&doc, new[0], new[1]), "{case}: vias juntas");
        for tube in doc.items.iter().filter(|i| i.is_wire()) {
            assert_eq!(tube.tipo, TUBO, "{case}");
        }
    }
}

#[test]
fn valvulas_a_metade_do_tamanho_mantem_os_tubos_de_projetos_antigos() {
    use rustsimu_core::model::TUBO;
    use rustsimu_core::symbols::pneu::valvula::{ConfigValvula, Eletro, Lado};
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
        let antigos =
            rustsimu_core::symbols::pneu::bornes_v3::bornes(classe).expect("bornes antigos");
        for orientation in [0, 1, 4] {
            let mut part = SchematicItem::new_symbol(1, 20000, 300, 300, "V1");
            part.symbol_id = Some(classe.clone());
            part.qet_type = Some(classe.clone());
            part.orientation = orientation;
            let world = |x, y| {
                let (dx, dy) = rustsimu_core::model::transform_offset(x, y, orientation);
                (300 + dx, 300 + dy)
            };
            let novos = item_pin_points(&part);
            // Os escapes que algumas passaram a ter ficam no fim.
            assert!(novos.len() >= antigos.len(), "{classe}");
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
            let (_, terminais) =
                rustsimu_core::symbols::pneu::svg_v1_classe(classe, false).unwrap();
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

/// Uma 5/2 da versão 3 em (300, 300): a via 5 passou de (294, 324) para (297, 309), nos dois
/// sentidos.
fn valvula_da_versao_3(tubos: &[[i32; 4]]) -> SchematicDocument {
    use rustsimu_core::model::TUBO;
    let mut part = SchematicItem::new_symbol(1, 20000, 300, 300, "V1");
    part.symbol_id = Some("PVWE4".to_string());
    part.qet_type = Some("PVWE4".to_string());
    let mut items = vec![part];
    for (k, &[x1, y1, x2, y2]) in tubos.iter().enumerate() {
        items.push(SchematicItem::new_wire(10 + k as i32, TUBO, x1, y1, x2, y2));
    }
    let mut doc = SchematicDocument {
        items,
        ..Default::default()
    };
    doc.pin_grid_version = 3;
    reconnect_moved_pins(&mut doc);
    doc
}

fn slanted(doc: &SchematicDocument) -> Vec<[i32; 4]> {
    let wires = doc.items.iter().filter(|i| i.is_wire());
    wires
        .filter(|w| w.x1 != w.x2 && w.y1 != w.y2)
        .map(|w| [w.x1, w.y1, w.x2, w.y2])
        .collect()
}

#[test]
fn um_borne_que_andou_nos_dois_sentidos_nao_entorta_o_tubo() {
    let via_5 = (297, 309);
    // O tubo chega de baixo, de cima, da esquerda e da direita.
    for longe in [(294, 400), (294, 200), (200, 324), (400, 324)] {
        let doc = valvula_da_versao_3(&[[294, 324, longe.0, longe.1]]);
        assert_eq!(slanted(&doc), [[0; 4]; 0], "{longe:?}");
        assert!(connected(&doc, via_5, longe), "{longe:?}");
    }
    // O borne estava a meio de um tubo que passa a direito: sai desse tubo um troço direito.
    let doc = valvula_da_versao_3(&[[294, 200, 294, 400]]);
    assert_eq!(slanted(&doc), [[0; 4]; 0]);
    assert!(connected(&doc, via_5, (294, 400)));
    // Um tubo que já estava torto continua a ser um só.
    let doc = valvula_da_versao_3(&[[294, 324, 200, 400]]);
    assert_eq!(slanted(&doc), [[297, 309, 200, 400]]);
}

#[test]
fn um_borne_que_juntava_um_cruzamento_deixa_o_ligado() {
    let doc = valvula_da_versao_3(&[[294, 250, 294, 400], [200, 324, 400, 324]]);
    assert_eq!(slanted(&doc), [[0; 4]; 0]);
    assert!(connected(&doc, (294, 400), (200, 324)));
    assert!(connected(&doc, (297, 309), (200, 324)));
}

/// Versão 6: a central hidráulica e as válvulas de óleo ficaram com 9 u entre as vias; os
/// vacuostatos passaram a ter `+`, `-` e `Q` por cima. Os cabos e os tubos seguem os bornes.
#[test]
fn pecas_de_oleo_e_vacuostatos_redesenhados_mantem_os_cabos() {
    use rustsimu_core::model::TUBO;
    for orientation in [0, 1, 4] {
        let world = |x: i32, y: i32| {
            let (dx, dy) = rustsimu_core::model::transform_offset(x, y, orientation);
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

/// Versão 7: o gerador, o voltímetro e os controladores de malha tinham os bornes todos em linha.
#[test]
fn instrumentos_redesenhados_mantem_os_cabos() {
    let dois: &[(i32, i32)] = &[(0, 0), (6, 0)];
    let tres: &[(i32, i32)] = &[(-6, 0), (0, 0), (6, 0)];
    for (classe, antigos) in [
        ("Generator", dois),
        ("VMeter", dois),
        ("LoopController", tres),
        ("LoopControllerPID", tres),
    ] {
        for orientation in [0, 1, 4] {
            let world = |(x, y): (i32, i32)| {
                let (dx, dy) = rustsimu_core::model::transform_offset(x, y, orientation);
                (300 + dx, 300 + dy)
            };
            let mut peca = SchematicItem::new_symbol(1, 20000, 300, 300, "P1");
            peca.symbol_id = Some(classe.into());
            peca.orientation = orientation;
            let novos = item_pin_points(&peca);
            let mut items = vec![peca];
            // Cada cabo sai para cima e acaba num sítio só dele.
            let longe = |k: usize| world((antigos[k].0, -60 - 6 * k as i32));
            for (k, &antigo) in antigos.iter().enumerate() {
                let (a, b) = (world(antigo), longe(k));
                let id = 10 + k as i32;
                items.push(SchematicItem::new_wire(id, 4000, a.0, a.1, b.0, b.1));
            }
            let mut doc = SchematicDocument {
                items,
                ..Default::default()
            };
            doc.pin_grid_version = 6;
            assert_eq!(reconnect_moved_pins(&mut doc), 1);
            for k in 0..antigos.len() {
                for (outro, novo) in novos.iter().enumerate() {
                    assert_eq!(
                        connected(&doc, *novo, longe(k)),
                        outro == k,
                        "{classe} rodado {orientation}: cabo {k}, borne {outro}"
                    );
                }
            }
            assert_eq!(reconnect_moved_pins(&mut doc), 0);
        }
    }
}

/// Versão 8: as válvulas comutadas e os módulos de passo, que só vinham de um `.ct`, tinham os
/// bornes onde o desenho dele os punha, com os números das portas por nome.
#[test]
fn blocos_de_um_ct_antigo_mantem_os_tubos_e_ganham_os_nomes() {
    use rustsimu_core::model::TUBO;
    use rustsimu_core::symbols::pneu::{blocos, classe::fluid_port_name};
    for classe in ["PVG1", "PVG1V", "PG1", "PG2"] {
        for orientation in [0, 1, 4] {
            let world = |(x, y): (i32, i32)| {
                let (dx, dy) = rustsimu_core::model::transform_offset(x, y, orientation);
                (600 + dx, 600 + dy)
            };
            let mut peca = SchematicItem::new_symbol(1, 20000, 600, 600, "1V1");
            peca.symbol_id = Some(classe.into());
            peca.orientation = orientation;
            let antigos = blocos::bornes_v7(classe);
            for (n, pin) in peca.pins.iter_mut().enumerate() {
                *pin = (n + 1).to_string();
            }
            // Os que saem para o lado da peça levam o tubo para fora; cada um acaba num sítio só dele.
            let longe = |k: usize| {
                let (_, x, y) = antigos[k];
                match x {
                    0 if y == 0 => world((0, -90)),
                    0 => world((0, 240)),
                    x if x < 0 => world((-150 - 6 * k as i32, y)),
                    _ => world((150 + 6 * k as i32, y)),
                }
            };
            let mut items = vec![peca];
            for (k, &(_, x, y)) in antigos.iter().enumerate() {
                let (a, b) = (world((x, y)), longe(k));
                let id = 10 + k as i32;
                items.push(SchematicItem::new_wire(id, TUBO, a.0, a.1, b.0, b.1));
            }
            let mut doc = SchematicDocument {
                items,
                ..Default::default()
            };
            doc.pin_grid_version = 7;
            let what = format!("{classe} rodado {orientation}");
            assert_eq!(reconnect_moved_pins(&mut doc), 1, "{what}");
            let peca = doc.items[0].clone();
            let novos = item_pin_points(&peca);
            let nomes: Vec<_> = (0..novos.len())
                .filter_map(|n| fluid_port_name(&peca, n))
                .collect();
            assert_eq!(peca.pins[0], nomes[0], "{what}");
            assert_eq!(peca.pins[2], nomes[2], "{what}");
            for (k, (nome, ..)) in antigos.iter().enumerate() {
                for (n, &novo) in novos.iter().enumerate() {
                    let certo = nomes[n] == *nome;
                    let ligado = connected(&doc, novo, longe(k));
                    assert_eq!(ligado, certo, "{what}: tubo {nome}, borne {}", nomes[n]);
                }
                assert!(nomes.iter().any(|n| n == nome), "{what}: {nome}");
            }
            assert_eq!(reconnect_moved_pins(&mut doc), 0);
        }
    }
}
