#[test]
fn alt_clique_e_shift_nas_formas() {
    assert_eq!(constrain_shape(true, (0, 0), (40, 6), true), (40, 0));
    assert_eq!(constrain_shape(true, (0, 0), (5, 40), true), (0, 40));
    assert_eq!(constrain_shape(true, (0, 0), (30, -25), true), (30, -30));
    assert_eq!(constrain_shape(false, (0, 0), (-10, 30), true), (-30, 30));
    assert_eq!(constrain_shape(false, (0, 0), (-10, 30), false), (-10, 30));
    let mut doc = SchematicDocument::default();
    doc.items
        .push(SchematicItem::new_symbol(1, 1, 100, 100, "-K1"));
    doc.items
        .push(SchematicItem::new_symbol(2, 1, 100, 100, "-K2"));
    let (x1, y1, x2, y2) = crate::symbols::identity::item_bounds(&doc.items[0]);
    let (x, y) = ((x1 + x2) / 2, (y1 + y2) / 2);
    let top = hit_test(&doc.items, x, y).unwrap();
    let below = cycle_hit(&doc.items, Some(top), x, y).unwrap();
    assert_ne!(top, below, "passa à de baixo");
    assert_eq!(
        cycle_hit(&doc.items, Some(below), x, y),
        Some(top),
        "e volta"
    );
    assert_eq!(cycle_hit(&doc.items, None, 9000, 9000), None);
}

use super::*;
use crate::text::i18n::AppLanguage;

/// Do borne 1 de um disjuntor ao borne 1 de um contactor, as três fases de uma vez.
#[test]
fn as_tres_fases_tracam_se_de_uma_vez() {
    use crate::model::{FERRAMENTA_3F, FERRAMENTA_3F_N};
    let mut doc = SchematicDocument::default();
    let breaker = place_native(&mut doc, 6003, (60, 60), 0, false).unwrap();
    let contactor = place_native(&mut doc, 2001, (60, 120), 0, false).unwrap();
    let pins = |doc: &SchematicDocument, id| {
        let part = doc.items.iter().find(|i| i.id == id).unwrap();
        crate::sim::graph::item_pin_points(part)
    };
    let (from, to) = (pins(&doc, breaker), pins(&doc, contactor));
    draw_wire(&mut doc, FERRAMENTA_3F, from[3], to[0], true);
    let wires: Vec<_> = doc.items.iter().filter(|i| i.is_wire()).collect();
    assert_eq!(wires.len(), 3);
    for (k, w) in wires.iter().enumerate() {
        assert_eq!((w.tipo, (w.x1, w.y1)), (4000, from[3 + k]));
        assert_eq!((w.x2, w.y2), to[k]);
    }
    // Na horizontal ficam uns por baixo dos outros, e o quarto é o neutro.
    let route = bundle_route(FERRAMENTA_3F_N, (30, 30), (90, 33));
    let kinds: Vec<i32> = route.iter().map(|(kind, _)| *kind).collect();
    assert_eq!(kinds, [4000, 4000, 4000, 4009]);
    assert_eq!(route[3].1, ((30, 48), (90, 48)));
    assert!(bundle_route(FERRAMENTA_3F, (30, 30), (30, 30)).is_empty());
    assert!(bundle_route(4000, (30, 30), (30, 90)).is_empty());
}

#[test]
fn a_ponta_de_um_fio_leva_o_vizinho_e_o_no() {
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (30, 30), (90, 30), true);
    draw_wire(&mut doc, 4000, (60, 30), (60, 90), true);
    let ids: Vec<i32> = doc.items.iter().map(|i| i.id).collect();
    let [line, node, branch] = ids[..] else {
        panic!("{ids:?}");
    };
    let at = |doc: &SchematicDocument, id| {
        let i = doc.items.iter().find(|i| i.id == id).unwrap();
        ((i.x1, i.y1), (i.x2, i.y2))
    };
    // A derivação anda pela linha fora: o nó vai com ela.
    assert!(move_wire_end(&mut doc, branch, 0, (75, 30)));
    settle_wire_end(&mut doc, (75, 30));
    assert_eq!(at(&doc, node).0, (75, 30));
    assert_eq!(at(&doc, line), ((30, 30), (90, 30)), "a linha fica");
    // No vazio já não une nada: o nó sai.
    assert!(move_wire_end(&mut doc, branch, 0, (75, 60)));
    settle_wire_end(&mut doc, (75, 60));
    assert!(!doc.items.iter().any(|i| i.is_junction()));
    // De volta ao meio da linha, ganha outro.
    assert!(move_wire_end(&mut doc, branch, 0, (75, 30)));
    settle_wire_end(&mut doc, (75, 30));
    assert!(doc.items.iter().any(|i| i.is_junction()));
    // Dois fios seguidos: o segundo vai com a ponta do primeiro.
    draw_wire(&mut doc, 4000, (90, 30), (150, 30), false);
    let next = doc.items.last().unwrap().id;
    assert!(move_wire_end(&mut doc, line, 1, (90, 45)));
    assert_eq!(at(&doc, next), ((90, 45), (150, 30)));
    assert!(
        !move_wire_end(&mut doc, line, 1, (30, 30)),
        "não fecha em si"
    );
}

#[test]
fn um_contacto_fica_com_a_tag_do_seu_contactor() {
    let mut doc = SchematicDocument::default();
    let coil = place_native(&mut doc, 9000, (60, 60), 0, true).unwrap();
    let contact = place_native(&mut doc, 7000, (90, 60), 0, true).unwrap();
    let tag = |id| doc.items.iter().find(|i| i.id == id).unwrap().tag.clone();
    assert!(!tag(coil).is_empty());
    assert_eq!(tag(coil), tag(contact));
}

#[test]
fn o_fio_faz_um_canto_e_liga_a_meio_de_outro() {
    let mut doc = SchematicDocument::default();
    draw_wire(&mut doc, 4000, (0, 30), (90, 30), true);
    draw_wire(&mut doc, 4000, (0, 90), (45, 30), true);
    let wires = doc.items.iter().filter(|i| i.is_wire()).count();
    assert_eq!(wires, 3, "um a direito e dois a 90 graus");
    let junctions: Vec<_> = doc.items.iter().filter(|i| i.is_junction()).collect();
    assert_eq!(junctions.len(), 1);
    assert_eq!((junctions[0].x1, junctions[0].y1), (45, 30));
    assert_eq!(
        nearest_connection(&doc.items, 46.0, 31.0, 2.2),
        Some((45, 30))
    );
}

#[test]
fn ajustar_a_grade_pode_desligar_se() {
    assert_eq!(snap_point(10.4, 7.6, true), (9, 9));
    assert_eq!(snap_point(10.4, 7.6, false), (10, 8));
    use crate::model::GridDensity;
    let all = GridDensity::ALL.map(|d| GridDensity::from_code(d.code()));
    assert_eq!(all, GridDensity::ALL.map(Some));
}

#[test]
fn guias_ligam_ao_que_esta_na_mesma_linha_ou_coluna() {
    let mut doc = SchematicDocument::default();
    let a = place_junction(&mut doc, (30, 60));
    place_junction(&mut doc, (90, 30));
    place_junction(&mut doc, (12, 12));
    let none = std::collections::HashSet::new();
    let guides = alignment_guides(&doc.items, (30, 30), &none);
    assert_eq!(guides, vec![((30, 30), (30, 60)), ((30, 30), (90, 30))]);
    let skip = std::collections::HashSet::from([a]);
    assert_eq!(alignment_guides(&doc.items, (30, 30), &skip).len(), 1);
}

#[test]
fn balde_acha_a_figura_fechada() {
    let mut doc = SchematicDocument::default();
    let rect = place_shape(&mut doc, AppLanguage::Pt, Shape::Rect, (0, 0), (60, 30)).unwrap();
    let circle = place_shape(
        &mut doc,
        AppLanguage::Pt,
        Shape::Circle,
        (100, 0),
        (140, 40),
    )
    .unwrap();
    place_shape(&mut doc, AppLanguage::Pt, Shape::Line, (0, 80), (60, 80));
    assert_eq!(closed_shape_at(&doc, 30.0, 15.0), Some(rect));
    assert_eq!(closed_shape_at(&doc, 120.0, 20.0), Some(circle));
    assert_eq!(closed_shape_at(&doc, 101.0, 1.0), None);
    assert_eq!(closed_shape_at(&doc, 30.0, 80.0), None);
}

#[test]
fn formas_nos_e_imagens() {
    let lang = crate::text::i18n::AppLanguage::default();
    let mut doc = SchematicDocument::default();
    let node = place_junction(&mut doc, (30, 30));
    assert!(doc.items.iter().any(|i| i.id == node && i.is_junction()));
    assert_eq!(
        place_shape(&mut doc, lang, Shape::Rect, (0, 0), (0, 0)),
        None
    );
    let arc = place_shape(&mut doc, lang, Shape::Arc, (0, 0), (30, 30)).unwrap();
    let arc = doc.items.iter().find(|i| i.id == arc).unwrap();
    assert_eq!((arc.tipo, arc.aux_coords[1]), (10, 90));
    // Um toque só: o campo de texto fica com o tamanho de partida, de cima para baixo.
    let field = place_shape(&mut doc, lang, Shape::TextField, (60, 60), (60, 60)).unwrap();
    let field = doc.items.iter().find(|i| i.id == field).unwrap();
    assert_eq!(
        (field.tipo, field.subvariant, field.x1, field.y1),
        (8, 1, 60, 60)
    );
    assert!(!field.trailing_str.is_empty());
    let svg = br#"<svg xmlns="http://www.w3.org/2000/svg" width="80" height="40"/>"#;
    let picture = SheetImage::of("a.svg".into(), svg.to_vec()).unwrap();
    let image = place_image(&mut doc, picture, (60.0, 60.0));
    let image = doc.items.iter().find(|i| i.id == image).unwrap();
    assert_eq!((image.tipo, image.trailing_str.as_str()), (9, "a.svg"));
    assert_eq!((image.x2 - image.x1, image.y2 - image.y1), (48, 24));

    // Esticada pelo canto de baixo, fica na proporção dela; a deformar, vai aonde se leva.
    let mut image = image.clone();
    let from = (image.x1, image.y1);
    let to = |dx, dy| (from.0 + dx, from.1 + dy);
    assert_eq!(stretched_end(&image, from, to(90, 10), false), to(90, 45));
    assert_eq!(stretched_end(&image, from, to(10, 60), false), to(120, 60));
    assert_eq!(stretched_end(&image, from, to(-90, 10), false), to(-90, 45));
    image.set_keeps_ratio(false);
    assert_eq!(stretched_end(&image, from, to(90, 10), false), to(90, 10));
}
