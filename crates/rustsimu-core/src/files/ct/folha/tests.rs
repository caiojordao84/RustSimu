use super::*;
use crate::model::SchematicItem;

/// O formato da folha com um fio até este ponto.
fn formato_com(x: i32, y: i32) -> PageFormat {
    let mut doc = SchematicDocument::default();
    doc.items
        .push(SchematicItem::new_wire(1, 4005, 30, 30, x, y));
    ajusta(&mut doc);
    doc.settings.page_format()
}

#[test]
fn a_folha_e_a_mais_pequena_onde_o_desenho_cabe() {
    assert_eq!(formato_com(180, 180), PageFormat::A4Horizontal);
    assert_eq!(formato_com(180, 240), PageFormat::A3Format1);
    assert_eq!(formato_com(600, 240), PageFormat::Custom);
    // Cabe na A4, mas em cima da legenda.
    assert_eq!(formato_com(300, 219), PageFormat::A3Format1);
}

#[test]
fn um_desenho_enorme_fica_na_folha_maior() {
    let mut doc = SchematicDocument::default();
    doc.items
        .push(SchematicItem::new_wire(1, 4005, 0, 0, 9000, 0));
    ajusta(&mut doc);
    let s = &doc.settings;
    assert_eq!((s.custom_width_mm, s.custom_height_mm), (1189, 841));
}

#[test]
fn a_legenda_so_traz_a_data_do_ficheiro() {
    let l = legenda("FluidSIM Schaltkreis4 9.1.2005 18:17:45");
    assert_eq!(l.drawn_date, "09/01/2005");
    assert!([&l.title, &l.file_ref, &l.entity, &l.subtitle].map(|t| t.is_empty()) == [true; 4]);
    assert_eq!(legenda("Ensaio 4.0").drawn_date, "");
    assert_eq!(legenda("").drawn_date, "");
}
