use super::*;

#[test]
fn variador_e_testes_das_protecoes() {
    let mut doc = SchematicDocument::default();
    let mut vfd = SchematicItem::new_symbol(1, 1054, 100, 100, "-U1");
    vfd.value = "35".into();
    doc.items.push(vfd);
    doc.items
        .push(SchematicItem::new_symbol(2, 1056, 300, 100, "-U1"));
    doc.items
        .push(SchematicItem::new_symbol(3, 1058, 500, 100, "-U2"));
    doc.items
        .push(SchematicItem::new_symbol(4, 6005, 700, 100, "-F1"));
    assert_eq!(drive_for(&doc, 2), Some(1), "o acessório abre o principal");
    assert_eq!(drive_for(&doc, 4), None);
    let (x1, y1, x2, y2) = crate::symbols::identity::item_bounds(&doc.items[1]);
    let mid = ((x1 + x2) as f32 / 2.0, (y1 + y2) as f32 / 2.0);
    assert_eq!(drive_at(&doc, mid.0, mid.1), Some(1));
    let ids: Vec<i32> = sheet_drives(&doc).iter().map(|i| i.id).collect();
    assert_eq!(ids, [1, 3]);

    let vfd = DriveView::of(&doc.items[0], &doc.sim.get(1));
    assert_eq!(
        (vfd.unit, vfd.min, vfd.max, vfd.setpoint),
        ("Hz", 0.0, 120.0, 35.0)
    );
    assert_eq!(vfd.tenths(42.26), 425);
    assert_eq!(vfd.tenths(500.0), 1200);
    let dc = DriveView::of(&doc.items[2], &doc.sim.get(3));
    assert_eq!((dc.unit, dc.min, dc.setpoint), ("V", -240.0, 120.0));
    crate::sim::set_drive_setpoint(&mut doc, 3, -600);
    assert_eq!(
        DriveView::of(&doc.items[2], &doc.sim.get(3)).setpoint,
        -60.0
    );

    assert_eq!(SimTest::of(&doc.items[3]), Some(SimTest::Rcd));
    assert_eq!(SimTest::of(&doc.items[0]), None);
    assert!(!SimTest::Rcd.run(&mut doc, 4), "desarmado não dispara");
    doc.sim.get_mut(4).manual_latched = true;
    assert!(SimTest::Rcd.run(&mut doc, 4));
    assert!(doc.sim.get(4).fault);
}

#[test]
fn a_leitura_diz_se_o_aparelho_esta_a_trabalhar() {
    let mut doc = crate::files::starter::build_dol_starter_preset();
    let lang = AppLanguage::default();
    let all = readings(lang, &doc, 30);
    assert!(!all.is_empty() && all.iter().all(|r| !r.active));
    let id = all[0].id;
    doc.sim.get_mut(id).active = true;
    let on = readings(lang, &doc, 30);
    assert!(on.iter().all(|r| r.active == (r.id == id)));
}

#[test]
fn os_atuadores_mostram_o_curso() {
    // Todos os que têm curso: os cilindros, a garra, o rotativo e o linear elétrico.
    for tipo in (10500..=10506).chain([10508, 10550]) {
        let mut doc = SchematicDocument::default();
        doc.items.clear();
        doc.items
            .push(SchematicItem::new_symbol(1, tipo, 100, 100, "-A1"));
        let read = |doc: &SchematicDocument| {
            let r = readings(AppLanguage::default(), doc, 30).remove(0);
            (r.tag, r.value, r.active)
        };
        // O rotativo lê-se em graus, dos 180 que gira.
        let [rest, half] = match tipo {
            10508 => ["Ângulo: 0°", "Ângulo: 76°"],
            _ => ["0 %", "42 %"],
        };
        assert_eq!(read(&doc), ("-A1".into(), rest.into(), false), "{tipo}");
        // Parado a meio do curso, sem comando, continua fora do repouso.
        doc.sim.get_mut(1).actuator_pos_permille = 420;
        assert_eq!(read(&doc), ("-A1".into(), half.into(), true), "{tipo}");
    }
}

#[test]
fn partida_direta_tem_comandos_e_protecoes() {
    let doc = crate::files::starter::build_dol_starter_preset();
    let (controls, protections) = sheet_commands(&doc);
    assert!(!controls.is_empty(), "a partida direta tem botões");
    assert!(protections.iter().all(|p| is_protection(p)));
    let first = controls[0];
    let (x1, y1, x2, y2) = crate::symbols::identity::item_bounds(first);
    let hit = command_at(&doc, (x1 + x2) as f32 / 2.0, (y1 + y2) as f32 / 2.0);
    assert!(hit.is_some());
    assert_eq!(command_at(&doc, -1000.0, -1000.0), None);
}

#[test]
fn leitura_do_cilindro_segue_a_haste() {
    let mut project = crate::files::io::load_project(
        &std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../Projetos/Prensa Eletro-hidráulica.json"),
    )
    .unwrap();
    let doc = &mut project.pages[0].doc;
    let id = doc.items.iter().find(|i| i.tag == "-A1").unwrap().id;
    doc.sim.get_mut(id).timer_elapsed_ms = 640;
    let shown = readings(AppLanguage::default(), doc, 30);
    assert!(
        shown
            .iter()
            .any(|r| r.tag == "-A1" && r.value == "64 %" && !r.timer),
        "{shown:?}"
    );
}

/// As válvulas de ar que se regulam em marcha usam a mesma janela dos variadores.
#[test]
fn uma_valvula_de_ar_regula_se_com_a_unidade_dela() {
    use crate::library::LibraryPart;
    let mut doc = SchematicDocument::default();
    for class in ["PVS4", "PVP1", "PVS4D", "PVR2F"] {
        let part = LibraryPart::Fluid(class.into());
        crate::editing::place_part_wired(&mut doc, &part, (100, 100), 0, false);
    }
    let of = |doc: &SchematicDocument, i: usize| {
        DriveView::of(&doc.items[i], &doc.sim.get(doc.items[i].id))
    };
    let flow = of(&doc, 0);
    assert_eq!(
        (flow.unit, flow.min, flow.max, flow.setpoint),
        ("%", 0.0, 100.0, 100.0)
    );
    let pressure = of(&doc, 1);
    assert_eq!(
        (pressure.unit, pressure.min, pressure.max, pressure.setpoint),
        ("MPa", 0.0, 2.0, 0.4)
    );
    // Aos passos de 0,05 bar.
    let id = doc.items[1].id;
    crate::sim::set_drive_setpoint(&mut doc, id, pressure.tenths(0.255));
    assert!((of(&doc, 1).setpoint - 0.255).abs() < 1e-4);
    assert_eq!(of(&doc, 2).modes.len(), 2, "a dupla tem duas");
    assert!(is_drive_part(&doc.items[0]) && !is_drive_part(&doc.items[3]));
}
