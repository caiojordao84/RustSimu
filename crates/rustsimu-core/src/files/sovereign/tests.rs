use super::*;

#[test]
fn bobina_do_fluidsim_vira_a_nossa_e_os_fios_seguem() {
    let dict = crate::symbols::dictionary::global_concept_dictionary();
    let concept = dict.get_by_fluidsim_class("E_Y001").unwrap();
    let mut doc = SchematicDocument::default();
    let mut coil = SchematicItem::new_wire(1, 20000, 60, 60, 60, 60);
    coil.symbol_id = Some("E_Y001".into());
    coil.qet_type = Some("E_Y001".into());
    for (i, p) in concept.canonical_pins.iter().enumerate() {
        coil.pins[i] = p.clone();
    }
    coil.tag = "Y1".into();
    let pins = item_pin_points(&coil);
    assert_eq!(pins.len(), 2);
    doc.items.push(coil);
    doc.items.push(SchematicItem::new_wire(
        2,
        4000,
        pins[0].0,
        pins[0].1 - 30,
        pins[0].0,
        pins[0].1,
    ));
    doc.items.push(SchematicItem::new_wire(
        3,
        4000,
        pins[1].0,
        pins[1].1,
        pins[1].0,
        pins[1].1 + 30,
    ));

    assert_eq!(normalize(&mut doc), 1);
    let coil = doc.items.iter().find(|i| i.id == 1).unwrap();
    assert_eq!(coil.tipo, 9003);
    assert_eq!(coil.tag, "Y1");
    let new = item_pin_points(coil);
    for p in new {
        assert!(
            doc.items
                .iter()
                .any(|w| w.is_wire() && ((w.x1, w.y1) == p || (w.x2, w.y2) == p)),
            "borne {p:?} sem fio"
        );
    }
    assert!(doc
        .items
        .iter()
        .filter(|i| i.is_wire())
        .all(|w| w.x1 == w.x2 || w.y1 == w.y2));
}

#[test]
fn sem_correspondencia_fica_como_esta() {
    let mut item = SchematicItem::new_wire(1, 20000, 0, 0, 0, 0);
    for (i, p) in ["1", "3", "5"].iter().enumerate() {
        item.pins[i] = (*p).into();
    }
    assert!(pin_map(&item, 3, &["A".into(), "B".into(), "C".into()]).is_none());
    assert_eq!(
        pin_map(&item, 3, &["5".into(), "3".into(), "1".into()]),
        Some(vec![2, 1, 0])
    );
}
