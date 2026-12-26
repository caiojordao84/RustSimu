//! Os fios: a cor pelo que levam, e o que lhes acontece ao rodar, ligar e apagar peças.

use std::collections::HashSet;

use crate::comum::examples;
use rustsimu_core::editing::transform::{transform_selection, Op};
use rustsimu_core::files::io::load_project;
use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::project::wires::{compute_roles, Conductor};
use rustsimu_core::sim::graph::item_pin_points;
use rustsimu_core::symbols::find_symbol;

const SUPPLY_3F: i32 = 3004;

const CONTACTOR_3P: i32 = 2001;

const COIL: i32 = 9000;

fn place(doc: &mut SchematicDocument, tipo: i32, x: i32, y: i32) -> SchematicItem {
    let id = doc.next_id();
    let item = find_symbol(tipo).unwrap().instantiate(id, x, y, 0);
    doc.items.push(item.clone());
    item
}

fn wire(doc: &mut SchematicDocument, a: (i32, i32), b: (i32, i32)) -> i32 {
    let id = doc.next_id();
    doc.items
        .push(SchematicItem::new_wire(id, 4000, a.0, a.1, b.0, b.1));
    id
}

fn is_orthogonal(i: &SchematicItem) -> bool {
    i.x1 == i.x2 || i.y1 == i.y2
}

#[test]
fn papel_dos_fios_atravessa_contactos_mas_nao_cargas() {
    let mut doc = SchematicDocument::default();
    let supply = place(&mut doc, SUPPLY_3F, 0, 0);
    let km = place(&mut doc, CONTACTOR_3P, 0, 60);
    let coil = place(&mut doc, COIL, 150, 150);
    let s = item_pin_points(&supply);
    let k = item_pin_points(&km);
    let c = item_pin_points(&coil);

    // Alimentação -> polos de cima do contactor (1, 3, 5), e polos de baixo (2, 4, 6) para fora.
    let top: Vec<i32> = (0..3).map(|i| wire(&mut doc, s[i], k[i])).collect();
    let out: Vec<i32> = (0..3)
        .map(|i| wire(&mut doc, k[3 + i], (k[3 + i].0, k[3 + i].1 + 30)))
        .collect();
    // L1 (depois do contactor) alimenta A1 da bobina; o fio de A2 fica sem papel.
    let l1_end = (k[3].0, k[3].1 + 30);
    wire(&mut doc, l1_end, (l1_end.0, 120));
    wire(&mut doc, (l1_end.0, 120), (c[0].0, 120));
    let a1 = wire(&mut doc, (c[0].0, 120), c[0]);
    let a2 = wire(&mut doc, c[1], (c[1].0, c[1].1 + 30));

    let roles = compute_roles(&doc.items);
    let expect = [Conductor::L1, Conductor::L2, Conductor::L3];
    for i in 0..3 {
        assert_eq!(roles.get(&top[i]), Some(&expect[i]), "entrada {i}");
        assert_eq!(roles.get(&out[i]), Some(&expect[i]), "saída {i}");
    }
    assert_eq!(roles.get(&a1), Some(&Conductor::L1));
    assert_eq!(roles.get(&a2), None);
}

#[test]
fn rodar_uma_peca_mantem_o_centro_e_os_fios_seguem() {
    let mut doc = SchematicDocument::default();
    let km = place(&mut doc, CONTACTOR_3P, 99, 99);
    let pins = item_pin_points(&km);
    let w = wire(&mut doc, pins[0], (pins[0].0, pins[0].1 - 30));
    let center = |d: &SchematicDocument| {
        let it = d.items.iter().find(|i| i.id == km.id).unwrap();
        let (a, b, c, e) = rustsimu_core::symbols::identity::item_bounds(it);
        ((a + c) as f32 / 2.0, (b + e) as f32 / 2.0)
    };
    let before = center(&doc);
    let targets = HashSet::from([km.id]);
    assert!(transform_selection(&mut doc, &targets, Op::RotateCw, 3));
    let after = center(&doc);
    assert!((before.0 - after.0).abs() <= 3.0 && (before.1 - after.1).abs() <= 3.0);

    // O fio continua preso ao borne 1, a 90°.
    let it = doc.items.iter().find(|i| i.id == km.id).unwrap().clone();
    let new_pin = item_pin_points(&it)[0];
    let attached: Vec<_> = doc
        .items
        .iter()
        .filter(|i| i.is_wire())
        .filter(|i| (i.x1, i.y1) == new_pin || (i.x2, i.y2) == new_pin)
        .collect();
    assert!(!attached.is_empty(), "o fio {w} soltou-se do borne");
    assert!(doc.items.iter().filter(|i| i.is_wire()).all(is_orthogonal));

    // Quatro rotações devolvem a peça ao sítio.
    for _ in 0..3 {
        transform_selection(&mut doc, &targets, Op::RotateCw, 3);
    }
    let back = doc.items.iter().find(|i| i.id == km.id).unwrap();
    assert_eq!(back.orientation, 0);
    assert_eq!((back.x1, back.y1), (km.x1, km.y1));

    // Em cada passo os bornes ficam na grelha.
    for op in [Op::RotateCw, Op::MirrorH, Op::RotateCcw, Op::MirrorV] {
        transform_selection(&mut doc, &targets, op, 3);
        let it = doc.items.iter().find(|i| i.id == km.id).unwrap();
        for (x, y) in item_pin_points(it) {
            assert_eq!((x % 3, y % 3), (0, 0), "{op:?}");
        }
    }
}

/// Apagar uma peça fecha o fio onde ela estava, mas nunca à custa das outras: dois bornes de
/// uma peça que estavam em redes diferentes continuam separados.
#[test]
fn apagar_uma_peca_dos_exemplos_nao_faz_curtos() {
    use rustsimu_core::project::xref::compute_connected_components;
    use rustsimu_core::sim::graph::build_network_graph;
    use std::collections::{BTreeSet, HashSet};

    let nets = |doc: &rustsimu_core::model::SchematicDocument| {
        let graph = build_network_graph(&doc.items, 0);
        let net = compute_connected_components(&graph);
        let mut apart: BTreeSet<(i32, usize, usize)> = BTreeSet::new();
        for (k, pins) in &graph.item_pin_nodes {
            for (n, p) in pins.iter().enumerate() {
                for (m, q) in pins[..n].iter().enumerate() {
                    if net[*p] != net[*q] {
                        apart.insert((doc.items[*k].id, m, n));
                    }
                }
            }
        }
        apart
    };
    let mut closed = 0;
    // Os outros formatos têm os mesmos circuitos.
    for path in examples() {
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let project = load_project(&path).unwrap();
        for page in &project.pages {
            let before = nets(&page.doc);
            for item in &page.doc.items {
                if item.is_wire() || item.is_junction() || item.is_graphic() {
                    continue;
                }
                let mut doc = page.doc.clone();
                let ids = HashSet::from([item.id]);
                let count = rustsimu_core::editing::splice::remove_items(&mut doc, &ids, true);
                closed += count;
                if count > 0 {
                    let after = nets(&doc);
                    let lost = before.iter().find(|p| p.0 != item.id && !after.contains(p));
                    assert_eq!(lost, None, "{}: {}", path.display(), item.tag);
                }
            }
        }
    }
    assert!(closed > 0, "nenhum exemplo tem uma peça em linha");
    println!("{closed} troços fechados");
}

/// Com as peças dos exemplos e sem os fios, ligar cada uma ao que tem em linha nunca junta
/// linhas diferentes das alimentações.
#[test]
fn ligar_bornes_alinhados_nos_exemplos_nao_faz_curtos() {
    use rustsimu_core::project::xref::compute_connected_components;
    use rustsimu_core::sim::graph::build_network_graph;
    use std::collections::{BTreeSet, HashMap};

    // As redes com mais de uma linha das alimentações.
    let shorts = |items: &[rustsimu_core::model::SchematicItem]| {
        let graph = build_network_graph(items, 0);
        let net = compute_connected_components(&graph);
        let mut lines: HashMap<usize, BTreeSet<String>> = HashMap::new();
        for (k, pins) in &graph.item_pin_nodes {
            let item = &items[*k];
            if !(3000..=3015).contains(&item.tipo) {
                continue;
            }
            let Some(sym) = rustsimu_core::symbols::find_symbol_ref(item.tipo) else {
                continue;
            };
            for (pin, node) in sym.world_pins(item).into_iter().zip(pins) {
                lines.entry(net[*node]).or_default().insert(pin.1);
            }
        }
        lines.values().filter(|l| l.len() > 1).count()
    };
    let mut linked = 0;
    for path in examples() {
        if path.extension().is_none_or(|e| e != "json") {
            continue;
        }
        let project = load_project(&path).unwrap();
        for page in &project.pages {
            for item in &page.doc.items {
                if item.is_wire() || item.is_junction() || item.is_graphic() {
                    continue;
                }
                // Sem fio nenhum: tudo o que está em linha se pode ligar.
                let mut doc = page.doc.clone();
                doc.items.retain(|i| !i.is_wire() && !i.is_junction());
                let before = shorts(&doc.items);
                let links = rustsimu_core::editing::align::link_part(&mut doc, item.id);
                linked += links.len();
                assert_eq!(
                    shorts(&doc.items),
                    before,
                    "{}: {}",
                    path.display(),
                    item.tag
                );
            }
        }
    }
    println!("{linked} fios");
    assert!(linked > 0);
}

/// O painel mostra as ligações pela ordem da folha, e não por uma diferente de cada vez que se abre.
#[test]
fn as_ligacoes_de_um_borne_seguem_a_ordem_da_folha() {
    let mut doc = SchematicDocument::default();
    let source = rustsimu_core::symbols::find_symbol(3008).expect("fonte");
    doc.items.push(source.instantiate(1, 60, 60, 0));
    let at = rustsimu_core::sim::graph::item_pin_points(&doc.items[0])[0];
    let lamp = rustsimu_core::symbols::find_symbol(9008).expect("sinaleiro");
    for id in 2..14 {
        let mut item = lamp.instantiate(id, 0, 0, 0);
        let pin = rustsimu_core::sim::graph::item_pin_points(&item)[0];
        (item.x1, item.y1) = (at.0 - pin.0, at.1 - pin.1);
        (item.x2, item.y2) = (item.x1, item.y1);
        doc.items.push(item);
    }
    let pins = rustsimu_core::project::xref::analyze_pin_connections(1, &doc, 0);
    let ids: Vec<i32> = pins[0].targets.iter().map(|t| t.item_id).collect();
    assert_eq!(ids, (2..14).collect::<Vec<_>>());
}

#[test]
fn ligacoes_de_um_borne_em_serie_e_em_paralelo() {
    use rustsimu_core::project::xref::{analyze_pin_connections, ElectricalConnectionType};

    let doc = rustsimu_core::files::starter::build_dol_starter_preset();

    // Na partida direta padrão:
    // - Item id 23: Botoeira Liga -S1 (NA 13-14)
    // - Item id 24: Contato de Selo -KM1 (NA 13-14)
    // - Item id 25: Bobina -KM1 (A1-A2)
    // O contato de selo e o botão liga estão em PARALELO entre si.
    // O botão liga e o selo estão em SÉRIE com a bobina.
    let conn_seal = analyze_pin_connections(24, &doc, 0);
    assert!(
        !conn_seal.is_empty(),
        "Contato de selo deve ter conexões mapeadas"
    );

    // Borne 13 do selo deve estar em paralelo com o botão liga -S1
    let pin_13_summary = conn_seal
        .iter()
        .find(|p| p.pin_label == "13")
        .expect("Borne 13");
    let parallel_to_s1 = pin_13_summary
        .targets
        .iter()
        .any(|t| t.tag.contains("S1") && t.conn_type == ElectricalConnectionType::Parallel);
    assert!(
        parallel_to_s1,
        "Borne 13 do selo -KM1 deve estar em paralelo com a botoeira -S1"
    );

    // Borne 14 do selo deve estar conectado à bobina -KM1:A1 em série
    let pin_14_summary = conn_seal
        .iter()
        .find(|p| p.pin_label == "14")
        .expect("Borne 14");
    let series_to_coil = pin_14_summary.targets.iter().any(|t| {
        t.tag.contains("KM1")
            && t.pin_label == "A1"
            && t.conn_type == ElectricalConnectionType::Series
    });
    assert!(
        series_to_coil,
        "Borne 14 do selo deve estar em série com o terminal A1 da bobina -KM1"
    );
}
