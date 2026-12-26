use super::*;
use crate::model::{ProjectPage, SchematicDocument, SchematicItem};

#[test]
fn procurar_pela_tag_sem_maiusculas_nem_hifen() {
    let mut doc = SchematicDocument::default();
    doc.items
        .push(SchematicItem::new_symbol(1, 9000, 100, 100, "-KM1"));
    doc.items
        .push(SchematicItem::new_symbol(2, 9000, 200, 100, "-KM2"));
    doc.items
        .push(SchematicItem::new_symbol(3, 6000, 100, 200, "-S1"));
    let pages = vec![ProjectPage::new(1, "1", doc.clone())];
    let dir = collect_project_xrefs(&pages, 0, &doc);
    let tags = |q: &str| -> Vec<String> { dir.find(q).iter().map(|g| g.tag.clone()).collect() };
    assert_eq!(tags("km"), ["-KM1", "-KM2"]);
    assert_eq!(tags("-km2"), ["-KM2"]);
    assert_eq!(tags(" s1 "), ["-S1"]);
    assert_eq!(tags("").len(), 3);
    assert!(tags("Q9").is_empty());
    let group = dir.find("KM1")[0];
    let (kind, item) = group.entries().next().unwrap();
    assert_eq!((kind, item.id), (XrefEntryKind::Apparatus, 1));
}

#[test]
fn test_terminal_strip_kind_classification() {
    assert_eq!(TerminalStripKind::from_tag("-XP"), TerminalStripKind::Power);
    assert_eq!(TerminalStripKind::from_tag("XP1"), TerminalStripKind::Power);
    assert_eq!(TerminalStripKind::from_tag("-X0"), TerminalStripKind::Power);
    assert_eq!(
        TerminalStripKind::from_tag("-XC"),
        TerminalStripKind::Control
    );
    assert_eq!(
        TerminalStripKind::from_tag("XC2"),
        TerminalStripKind::Control
    );
    assert_eq!(
        TerminalStripKind::from_tag("-XT"),
        TerminalStripKind::Measurement
    );
    assert_eq!(
        TerminalStripKind::from_tag("-X1"),
        TerminalStripKind::General
    );
    assert_eq!(
        TerminalStripKind::from_tag("X2"),
        TerminalStripKind::General
    );
}

#[test]
fn test_calculate_grid_cell_bounds() {
    let (sheet_w, sheet_h) = (330.0, 240.0);
    assert_eq!(
        calculate_grid_cell_with_grid(10.0, 10.0, sheet_w, sheet_h, 8, 6),
        "A1"
    );
    assert_eq!(
        calculate_grid_cell_with_grid(165.0, 120.0, sheet_w, sheet_h, 8, 6),
        "D5"
    );
    assert_eq!(
        calculate_grid_cell_with_grid(320.0, 230.0, sheet_w, sheet_h, 8, 6),
        "F8"
    );
}

#[test]
fn test_multipage_xref_grouping_and_orphan_detection() {
    let mut doc1 = SchematicDocument::default();
    let mut coil = SchematicItem::new_symbol(1, 9000, 100, 100, "-KM1");
    coil.pins[0] = "A1".to_string();
    coil.pins[1] = "A2".to_string();
    doc1.items.push(coil);

    let mut doc2 = SchematicDocument::default();
    let mut contact = SchematicItem::new_symbol(2, 7000, 200, 200, "-KM1");
    contact.pins[0] = "13".to_string();
    contact.pins[1] = "14".to_string();
    doc2.items.push(contact);

    let mut orphan_contact = SchematicItem::new_symbol(3, 7000, 250, 250, "-KM2");
    orphan_contact.pins[0] = "13".to_string();
    orphan_contact.pins[1] = "14".to_string();
    doc2.items.push(orphan_contact);

    let pages = vec![
        ProjectPage::new(1, "Potência".to_string(), doc1.clone()),
        ProjectPage::new(2, "Comando".to_string(), doc2.clone()),
    ];

    let dir = collect_project_xrefs(&pages, 0, &doc1);
    assert_eq!(dir.total_pages, 2);

    let km1 = dir
        .groups
        .iter()
        .find(|g| g.tag == "-KM1")
        .expect("-KM1 group");
    assert!(km1.primary.is_some());
    assert_eq!(km1.primary.as_ref().unwrap().page_index, 0);
    assert_eq!(km1.contacts.len(), 1);
    assert_eq!(km1.contacts[0].page_index, 1);
    assert!(!km1.is_orphan_contact);
    assert!(!km1.has_duplicate_primary);

    let km2 = dir
        .groups
        .iter()
        .find(|g| g.tag == "-KM2")
        .expect("-KM2 group");
    assert!(km2.primary.is_none());
    assert_eq!(km2.contacts.len(), 1);
    assert!(km2.is_orphan_contact);
}

#[test]
fn test_terminal_strip_renumbering_spatial_order() {
    let mut doc = SchematicDocument::default();
    let mut t3 = SchematicItem::new_symbol(1, 7001, 100, 300, "-XP");
    t3.pins[0] = "99".to_string();
    doc.items.push(t3);

    let mut t1 = SchematicItem::new_symbol(2, 7001, 100, 100, "-XP");
    t1.pins[0] = "5".to_string();
    doc.items.push(t1);

    let mut t2 = SchematicItem::new_symbol(3, 7001, 100, 200, "-XP");
    t2.pins[0] = "5".to_string(); // duplicado
    doc.items.push(t2);

    let mut pages = vec![ProjectPage::new(1, "Painel".to_string(), doc.clone())];

    let dir_before = collect_project_xrefs(&pages, 0, &doc);
    assert_eq!(dir_before.terminal_strips.len(), 1);
    assert!(dir_before.terminal_strips[0].has_duplicates);

    assert!(renumber_strip("-XP", &mut pages));

    let dir_after = collect_project_xrefs(&pages, 0, &pages[0].doc);
    let strip = &dir_after.terminal_strips[0];
    assert!(!strip.has_duplicates);
    assert_eq!(strip.terminals.len(), 3);
    assert_eq!(strip.terminals[0].terminal_number, "1");
    assert_eq!(strip.terminals[1].terminal_number, "2");
    assert_eq!(strip.terminals[2].terminal_number, "3");
    assert!(!renumber_all_strips(&mut pages), "já estava numerada");
}

#[test]
fn renumerar_todas_as_reguas_de_varias_folhas() {
    let mut first = SchematicDocument::default();
    let mut a = SchematicItem::new_symbol(1, 7001, 100, 200, "-X1");
    a.pins[0] = "7".into();
    first.items.push(a);
    let mut b = SchematicItem::new_symbol(2, 7001, 100, 100, "-XC");
    b.pins[0] = "4".into();
    first.items.push(b);
    // Um contactor não é borne e fica como estava.
    let mut k = SchematicItem::new_symbol(3, 9000, 0, 0, "-K1");
    k.pins[0] = "A1".into();
    first.items.push(k);
    let mut second = SchematicDocument::default();
    let mut c = SchematicItem::new_symbol(4, 7001, 0, 0, "-X1");
    c.pins[0] = "7".into();
    c.pins[1] = "7".into();
    second.items.push(c);
    let mut pages = vec![
        ProjectPage::new(1, "1", first),
        ProjectPage::new(2, "2", second),
    ];
    assert_eq!(strip_tags(&pages), ["-X1", "-XC"]);
    assert!(renumber_all_strips(&mut pages));
    let pin = |p: usize, i: usize| pages[p].doc.items[i].pins[0].as_str();
    assert_eq!((pin(0, 0), pin(1, 0), pin(0, 1)), ("1", "2", "1"));
    assert_eq!(pin(0, 2), "A1");
    assert_eq!(pages[1].doc.items[0].pins[1], "2", "o outro lado do borne");
}
