use super::*;
use crate::editing::{draw_wire, place_junction, place_native};
use crate::project::xref::compute_connected_components;
use crate::sim::graph::build_network_graph;

const CONTACTOR_3P: i32 = 2001;
const CONTACT_NO: i32 = 7000;

/// Os fios da folha, com as pontas por ordem.
fn wires(doc: &SchematicDocument) -> Vec<(Point, Point)> {
    let mut out: Vec<_> = (doc.items.iter())
        .filter(|i| i.is_wire())
        .map(|w| {
            let (p, q) = ((w.x1, w.y1), (w.x2, w.y2));
            (p.min(q), p.max(q))
        })
        .collect();
    out.sort();
    out
}

fn joined(doc: &SchematicDocument, a: Point, b: Point) -> bool {
    let graph = build_network_graph(&doc.items, 0);
    let net = compute_connected_components(&graph);
    net[graph.node_at(a.0, a.1).unwrap()] == net[graph.node_at(b.0, b.1).unwrap()]
}

fn pins(doc: &SchematicDocument, id: i32) -> Vec<Point> {
    item_pin_points(doc.items.iter().find(|i| i.id == id).unwrap())
}

/// A numeração automática, numa folha só.
fn settle_doc(before: &SchematicDocument, doc: &mut SchematicDocument) {
    let page = |doc: &SchematicDocument| [crate::model::ProjectPage::new(1, "", doc.clone())];
    let mut now = page(doc);
    crate::project::numbering::settle(&page(before), &mut now);
    *doc = now[0].doc.clone();
}

#[test]
fn um_contacto_corta_o_fio_e_fica_em_serie() {
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (60, 0), (60, 150), true);
    let id = place_native(&mut doc, CONTACT_NO, (60, 60), 0, true).unwrap();
    let p = pins(&doc, id);
    let (top, bottom) = (p[0].min(p[1]), p[0].max(p[1]));
    assert_eq!(wires(&doc), [((60, 0), top), (bottom, (60, 150))]);
    assert!(!joined(&doc, top, bottom), "deixou de estar em curto");
}

#[test]
fn desenhado_ao_contrario_ou_aos_bocados_da_o_mesmo() {
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (60, 150), (60, 66), true);
    draw_wire(&mut doc, 4000, (60, 66), (60, 0), true);
    place_junction(&mut doc, (60, 66));
    let id = place_native(&mut doc, CONTACT_NO, (60, 60), 0, true).unwrap();
    let p = pins(&doc, id);
    assert_eq!(
        wires(&doc),
        [((60, 0), p[0].min(p[1])), (p[0].max(p[1]), (60, 150))]
    );
    let loose = doc.items.iter().any(|i| i.tipo == 4001 && i.y1 == 66);
    assert!(!loose, "o nó do meio sai com o fio");
}

#[test]
fn um_contactor_corta_as_tres_fases() {
    let mut doc = SchematicDocument::default();
    let probe = crate::symbols::find_symbol(CONTACTOR_3P)
        .unwrap()
        .instantiate(1, 60, 60, 0);
    let mut xs: Vec<i32> = item_pin_points(&probe).iter().map(|p| p.0).collect();
    xs.sort();
    xs.dedup();
    assert_eq!(xs.len(), 3);
    for &x in &xs {
        draw_wire(&mut doc, 4000, (x, 0), (x, 180), true);
    }
    let id = place_native(&mut doc, CONTACTOR_3P, (60, 60), 0, true).unwrap();
    assert_eq!(wires(&doc).len(), 6);
    let p = pins(&doc, id);
    for x in xs {
        let pole: Vec<Point> = p.iter().copied().filter(|q| q.0 == x).collect();
        assert!(!joined(&doc, pole[0], pole[1]));
    }
}

#[test]
fn os_bornes_do_mesmo_lado_nao_cortam_o_barramento() {
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (0, 60), (180, 60), true);
    place_native(&mut doc, CONTACTOR_3P, (60, 60), 0, true).unwrap();
    assert_eq!(wires(&doc), [((0, 60), (180, 60))]);
}

#[test]
fn uma_derivacao_a_meio_nao_se_perde() {
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (60, 0), (60, 150), true);
    draw_wire(&mut doc, 4000, (60, 66), (120, 66), true);
    let before = wires(&doc);
    place_native(&mut doc, CONTACT_NO, (60, 60), 0, true).unwrap();
    assert_eq!(wires(&doc), before);
    // Um fio que só cruza, sem nó, não é uma derivação.
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (60, 0), (60, 150), true);
    draw_wire(&mut doc, 4000, (0, 66), (120, 66), true);
    place_native(&mut doc, CONTACT_NO, (60, 60), 0, true).unwrap();
    assert_eq!(wires(&doc).len(), 3);
}

#[test]
fn com_a_opcao_desligada_ou_num_tubo_nada_muda() {
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (60, 0), (60, 150), true);
    place_native(&mut doc, CONTACT_NO, (60, 60), 0, false).unwrap();
    assert_eq!(wires(&doc).len(), 1);
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, crate::model::TUBO, (60, 0), (60, 150), true);
    place_native(&mut doc, CONTACT_NO, (60, 60), 0, true).unwrap();
    assert_eq!(wires(&doc).len(), 1);
}

#[test]
fn largada_a_um_passo_do_fio_chega_se_a_ele() {
    let place = |x: i32| {
        let mut doc = SchematicDocument::default();
        draw_wire(&mut doc, 4000, (60, 0), (60, 150), true);
        let id = place_native(&mut doc, CONTACT_NO, (x, 60), 0, true).unwrap();
        (pins(&doc, id)[0].0, wires(&doc).len())
    };
    assert_eq!(place(63), (60, 2));
    assert_eq!(place(57), (60, 2));
    assert_eq!(place(66), (66, 1), "mais longe fica onde a puseram");
    // Já ligada a outro fio, não sai de lá.
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (60, 0), (60, 150), true);
    draw_wire(&mut doc, 4000, (63, 60), (120, 60), true);
    let id = place_native(&mut doc, CONTACT_NO, (63, 60), 0, true).unwrap();
    assert_eq!(pins(&doc, id)[0].0, 63);
    let ids: std::collections::HashSet<i32> = doc.items.iter().map(|i| i.id).collect();
    assert_eq!(
        ids.len(),
        doc.items.len(),
        "o nó não fica com o número da peça"
    );
}

#[test]
fn os_numeros_dos_fios() {
    let tags = |tipo| {
        let mut doc = SchematicDocument::default();
        doc.settings.auto_number = 1;
        let before = doc.clone();
        draw_wire(&mut doc, 4000, (60, 0), (60, 150), true);
        settle_doc(&before, &mut doc);
        let before = doc.clone();
        place_native(&mut doc, tipo, (60, 60), 0, true).unwrap();
        settle_doc(&before, &mut doc);
        let out: Vec<String> = (doc.items.iter().filter(|i| i.is_wire()))
            .map(|w| w.tag.clone())
            .collect();
        out
    };
    assert_eq!(
        tags(CONTACT_NO),
        ["1", "2"],
        "outro potencial, outro número"
    );
    assert_eq!(tags(4012), ["1", "1"], "num borne o fio é o mesmo");
}

#[test]
fn um_condutor_importado_passa_a_fios_novos() {
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (60, 0), (60, 150), true);
    draw_wire(&mut doc, 4000, (60, 150), (120, 150), false);
    doc.items[0].qet_uuid = Some("cond_0".into());
    doc.items[1].qet_uuid = Some("cond_0#canto".into());
    place_native(&mut doc, CONTACT_NO, (60, 60), 0, true).unwrap();
    assert!(doc.items.iter().all(|i| i.qet_uuid.is_none()));
}

fn remove(doc: &mut SchematicDocument, id: i32) -> usize {
    remove_items(doc, &HashSet::from([id]), true)
}

#[test]
fn apagar_a_peca_intercalada_repoe_o_fio() {
    for auto_number in [0, 1] {
        for tipo in [CONTACT_NO, CONTACTOR_3P, 4012, 5000] {
            let mut doc = SchematicDocument::default();
            doc.settings.auto_number = auto_number;
            let settle = |doc: &mut SchematicDocument, was: &SchematicDocument| {
                settle_doc(was, doc);
                doc.clone()
            };
            let empty = doc.clone();
            for (x, cm) in [(60, 300), (66, 301), (72, 7)] {
                draw_wire(&mut doc, 4000, (x, 0), (x, 180), true);
                let wire = doc.items.last_mut().unwrap();
                (wire.section, wire.length_cm) = (Some("1,5".into()), Some(cm));
            }
            let whole = settle(&mut doc, &empty);
            let before = doc.items.clone();
            let id = place_native(&mut doc, tipo, (60, 60), 0, true).unwrap();
            let cut = settle(&mut doc, &whole);
            assert!(wires(&doc).len() > 3, "{tipo}");
            assert!(remove(&mut doc, id) > 0, "{tipo}");
            settle(&mut doc, &cut);
            assert_eq!(doc.items, before, "{tipo}");
        }
    }
}

#[test]
fn a_bobina_e_a_opcao_desligada_deixam_o_fio_aberto() {
    for (tipo, close) in [(9000, true), (9008, true), (CONTACT_NO, false)] {
        let mut doc = SchematicDocument::default();
        draw_wire(&mut doc, 4000, (60, 0), (60, 150), true);
        let id = place_native(&mut doc, tipo, (60, 60), 0, true).unwrap();
        assert_eq!(wires(&doc).len(), 2, "{tipo}");
        assert_eq!(remove_items(&mut doc, &HashSet::from([id]), close), 0);
        assert_eq!(wires(&doc).len(), 2, "{tipo}");
    }
}

#[test]
fn duas_pecas_seguidas_apagadas_juntas_repoem_o_fio() {
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (60, 0), (60, 150), true);
    let first = place_native(&mut doc, CONTACT_NO, (60, 30), 0, true).unwrap();
    let second = place_native(&mut doc, CONTACT_NO, (60, 90), 0, true).unwrap();
    assert_eq!(wires(&doc).len(), 3);
    assert_eq!(
        remove_items(&mut doc, &HashSet::from([first, second]), true),
        2
    );
    assert_eq!(wires(&doc), [((60, 0), (60, 150))]);
}

/// Um botão com um contacto de selo ao lado, ligado por cima e por baixo.
fn sealed() -> (SchematicDocument, i32, i32) {
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (60, 0), (60, 150), true);
    let button = place_native(&mut doc, CONTACT_NO, (60, 60), 0, true).unwrap();
    let seal = place_native(&mut doc, CONTACT_NO, (90, 60), 0, true).unwrap();
    let p = pins(&doc, seal);
    let (top, bottom) = (p[0].min(p[1]), p[0].max(p[1]));
    draw_wire(&mut doc, 4000, top, (60, top.1), true);
    draw_wire(&mut doc, 4000, bottom, (60, bottom.1), true);
    (doc, button, seal)
}

#[test]
fn um_contacto_em_paralelo_nao_fica_em_curto() {
    // Nem o do lado, com os fios a chegarem de lado, nem o que está em linha.
    for pick in [0, 1] {
        let (mut doc, button, seal) = sealed();
        let (gone, left) = if pick == 0 {
            (button, seal)
        } else {
            (seal, button)
        };
        assert_eq!(remove(&mut doc, gone), 0);
        let p = pins(&doc, left);
        assert!(!joined(&doc, p[0], p[1]));
    }
    // Os dois ao mesmo tempo: já não há o que ficar em curto.
    let (mut doc, button, seal) = sealed();
    assert_eq!(
        remove_items(&mut doc, &HashSet::from([button, seal]), true),
        1
    );
}

#[test]
fn uma_derivacao_no_borne_fica_com_um_no() {
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (60, 0), (60, 150), true);
    let id = place_native(&mut doc, CONTACT_NO, (60, 60), 0, true).unwrap();
    draw_wire(&mut doc, 4000, (60, 60), (120, 60), true);
    assert_eq!(remove(&mut doc, id), 1);
    assert_eq!(wires(&doc), [((60, 0), (60, 150)), ((60, 60), (120, 60))]);
    let nodes: Vec<Point> = (doc.items.iter())
        .filter(|i| i.tipo == 4001)
        .map(|i| (i.x1, i.y1))
        .collect();
    assert_eq!(nodes, [(60, 60)]);
    assert!(joined(&doc, (60, 150), (120, 60)));
}

#[test]
fn fios_de_tipos_diferentes_encostam_se() {
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (60, 0), (60, 150), true);
    let id = place_native(&mut doc, CONTACT_NO, (60, 60), 0, true).unwrap();
    let low = doc.items.iter_mut().find(|i| i.is_wire() && i.y2 == 150);
    low.unwrap().tipo = 4009;
    assert_eq!(remove(&mut doc, id), 1);
    assert_eq!(wires(&doc).len(), 2);
    assert!(joined(&doc, (60, 0), (60, 150)));
}
