use cade_simu_rs::app::{CadeSimuApp, Message};
use cade_simu_rs::canonical::{
    classify_element_kind, global_dictionary, is_native_cade_plc, CanonicalKind,
};
use cade_simu_rs::canvas_view::CanvasMessage;
use cade_simu_rs::dictionary::ConceptDictionary;
use cade_simu_rs::export::export_to_svg;
use cade_simu_rs::grid_norm::{
    normalize_image_bounds_to_grid, normalize_imported_cad_to_grid, GRID_STEP, SUB_GRID_STEP,
};
use cade_simu_rs::io::{migrate_legacy_rustsimu_items, parse_cad_bytes, serialize_cad_bytes};
use cade_simu_rs::model::{
    DocumentSettings, Potential, ProjectPage, SchematicDocument, SchematicItem, SUB_GRID_UNITS,
};
use cade_simu_rs::sim::{step_simulation, step_simulation_pages};
use cade_simu_rs::symbols::{detect_contact_kind, find_symbol, symbol_catalog, ContactKind};

fn world_pin(tipo: i32, x: i32, y: i32, pin_idx: usize) -> (i32, i32) {
    let sym = find_symbol(tipo).expect("simbolo nativo existe");
    let item = SchematicItem::new_symbol(1, tipo, x, y, "");
    sym.world_pins(&item)[pin_idx].2
}

#[test]
fn f0_01_solenoid_9003_and_dictionary() {
    let dict = ConceptDictionary::build_builtin();
    let concept = dict
        .get_by_id("el.coil.solenoid")
        .expect("conceito de eletrovalvula");
    assert_eq!(concept.cade_tipo, Some(9003));
    assert!(dict.get_by_cade_tipo(9003).is_some());
    assert!(find_symbol(9003).is_some());

    let mut doc = SchematicDocument::default();
    let src_l = SchematicItem::new_symbol(1, 3000, 30, 30, "");
    let src_n = SchematicItem::new_symbol(2, 3001, 30, 90, "");
    let sol = SchematicItem::new_symbol(3, 9003, 30, 48, "-Y1");
    let p_a1 = world_pin(9003, 30, 48, 0);
    let p_a2 = world_pin(9003, 30, 48, 1);

    doc.items.extend([
        src_l,
        src_n,
        sol,
        SchematicItem::new_wire(4, 4000, 30, 30, p_a1.0, p_a1.1),
        SchematicItem::new_wire(5, 4009, 30, 90, p_a2.0, p_a2.1),
    ]);

    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(3).active,
        "Bobina solenoide 9003 deve energizar"
    );
    assert_eq!(doc.sim.get(3).potential, Potential::L1);
}

#[test]
fn f0_02_graphic_tipos_and_legacy_migration() {
    let filled_rect = SchematicItem::new_graphic(1, 4, 12, 12, 48, 36);
    let filled_ellipse = SchematicItem::new_graphic(2, 5, 60, 12, 96, 36);
    let mut img = SchematicItem::new_graphic(3, 9, 108, 12, 156, 48);
    img.trailing_str = "painel.bmp".to_string();
    let mut arc = SchematicItem::new_graphic(4, 10, 168, 12, 204, 48);
    arc.aux_coords = [0, 90, 0, 0];

    for item in [&filled_rect, &filled_ellipse, &img, &arc] {
        assert!(item.is_graphic_object());
    }
    assert!(filled_rect.graphic_has_fill());
    assert!(filled_ellipse.graphic_has_fill());
    assert!(filled_rect.is_vector_graphic());
    assert!(arc.is_vector_graphic());
    assert!(!img.is_vector_graphic());
    assert!(img.is_image_graphic());

    let doc = SchematicDocument {
        items: vec![filled_rect, filled_ellipse, img, arc],
        ..Default::default()
    };
    let svg = export_to_svg(&doc, None, false);
    assert!(svg.contains("<rect "));
    assert!(svg.contains("<ellipse "));
    assert!(svg.contains("<path d=\"M "));
    assert!(svg.contains("painel.bmp"));

    let mut legacy = vec![
        SchematicItem::new_symbol(10, 9014, 30, 30, "-Y1"),
        {
            let mut old_img = SchematicItem::new_graphic(11, 5, 10, 10, 40, 40);
            old_img.trailing_str = "foto.png".to_string();
            old_img
        },
        {
            let mut old_arc = SchematicItem::new_graphic(12, 4, 50, 10, 80, 40);
            old_arc.aux_coords = [0, 180, 0, 0];
            old_arc
        },
    ];
    migrate_legacy_rustsimu_items(&mut legacy);
    assert_eq!(legacy[0].tipo, 9003);
    assert_eq!(legacy[1].tipo, 9);
    assert_eq!(legacy[2].tipo, 10);
}

#[test]
fn f0_03_mcb_6002_vs_guardamotor_6008() {
    let dict = ConceptDictionary::build_builtin();
    let c_mcb = dict
        .get_by_cade_tipo(6002)
        .expect("6002 deve estar mapeado");
    let c_gm = dict
        .get_by_cade_tipo(6008)
        .expect("6008 deve estar mapeado");
    assert_eq!(c_mcb.concept_id, "el.prot.mcb.2p");
    assert_eq!(c_gm.concept_id, "el.prot.motor_breaker.2p");

    for brk_tipo in [6002, 6008] {
        let mut doc = SchematicDocument::default();
        let l1 = SchematicItem::new_symbol(1, 3000, 30, 12, "");
        let brk = SchematicItem::new_symbol(2, brk_tipo, 30, 30, "-Q1");
        let lamp = SchematicItem::new_symbol(3, 9008, 30, 72, "-H1");
        let n_src = SchematicItem::new_symbol(4, 3001, 36, 108, "");

        let p_in = world_pin(brk_tipo, 30, 30, 0);
        let p_out = world_pin(brk_tipo, 30, 30, 2);
        let h_in = world_pin(9008, 30, 72, 0);
        let h_out = world_pin(9008, 30, 72, 1);

        doc.items.extend([
            l1,
            brk,
            lamp,
            n_src,
            SchematicItem::new_wire(5, 4000, 30, 12, p_in.0, p_in.1),
            SchematicItem::new_wire(6, 4000, p_out.0, p_out.1, h_in.0, h_in.1),
            SchematicItem::new_wire(7, 4009, h_out.0, h_out.1, 36, 108),
        ]);

        // Aberto inicialmente
        step_simulation(&mut doc, 40);
        assert!(!doc.sim.get(3).active);

        // Fecha disjuntor manualmente
        doc.sim.get_mut(2).manual_latched = true;
        step_simulation(&mut doc, 40);
        assert!(doc.sim.get(3).active);

        // Curto-circuito nos bornes de saída força desarme automático
        let p3 = world_pin(brk_tipo, 30, 30, 1);
        doc.items
            .push(SchematicItem::new_symbol(8, 3001, p3.0, p3.1, ""));
        doc.sim.get_mut(2).manual_latched = true;
        doc.items.push(SchematicItem::new_wire(
            9, 4000, p_out.0, p_out.1, p3.0, p3.1,
        ));
        doc.items.push(SchematicItem::new_wire(
            10,
            4000,
            world_pin(brk_tipo, 30, 30, 3).0,
            world_pin(brk_tipo, 30, 30, 3).1,
            p_out.0,
            p_out.1,
        ));
        step_simulation(&mut doc, 40);
        assert!(
            !doc.sim.get(2).manual_latched,
            "Disjuntor {brk_tipo} deve desarmar em curto"
        );
    }
}

#[test]
fn f0_04_spdt_changeover_contacts_7003_and_7007() {
    assert_eq!(
        detect_contact_kind(7003, &[]),
        Some(ContactKind::Changeover)
    );
    assert_eq!(
        detect_contact_kind(7007, &[]),
        Some(ContactKind::TimedChangeover)
    );

    let mut doc = SchematicDocument::default();
    let src_l = SchematicItem::new_symbol(1, 3000, 30, 12, "");
    let src_n = SchematicItem::new_symbol(2, 3001, 90, 120, "");
    let btn = SchematicItem::new_symbol(3, 8000, 30, 24, "-S1");
    let coil = SchematicItem::new_symbol(4, 9000, 30, 60, "-KM1");
    let mut ton = SchematicItem::new_symbol(5, 9004, 60, 60, "-KT1");
    ton.value = "1".to_string();
    let con_inst = SchematicItem::new_symbol(6, 7003, 90, 24, "-KM1");
    let con_ton = SchematicItem::new_symbol(7, 7007, 132, 24, "-KT1");
    let h_nc = SchematicItem::new_symbol(8, 9008, 90, 66, "-H1");
    let h_no = SchematicItem::new_symbol(9, 9008, 108, 66, "-H2");
    let h_ton_no = SchematicItem::new_symbol(10, 9008, 150, 66, "-H3");

    let c7003_com = world_pin(7003, 90, 24, 0);
    let c7003_nc = world_pin(7003, 90, 24, 1);
    let c7003_no = world_pin(7003, 90, 24, 2);
    let c7007_com = world_pin(7007, 132, 24, 0);
    let c7007_no = world_pin(7007, 132, 24, 2);

    doc.items.extend([
        src_l,
        src_n,
        btn,
        coil,
        ton,
        con_inst,
        con_ton,
        h_nc,
        h_no,
        h_ton_no,
        // Barramento L1 no topo
        SchematicItem::new_wire(11, 4000, 30, 12, c7007_com.0, 12),
        SchematicItem::new_wire(
            12,
            4000,
            30,
            12,
            world_pin(8000, 30, 24, 0).0,
            world_pin(8000, 30, 24, 0).1,
        ),
        SchematicItem::new_wire(
            13,
            4000,
            world_pin(8000, 30, 24, 1).0,
            world_pin(8000, 30, 24, 1).1,
            world_pin(9000, 30, 60, 0).0,
            world_pin(9000, 30, 60, 0).1,
        ),
        SchematicItem::new_wire(
            14,
            4000,
            world_pin(9000, 30, 60, 0).0,
            world_pin(9000, 30, 60, 0).1,
            world_pin(9004, 60, 60, 0).0,
            world_pin(9004, 60, 60, 0).1,
        ),
        SchematicItem::new_wire(15, 4000, c7003_com.0, 12, c7003_com.0, c7003_com.1),
        SchematicItem::new_wire(16, 4000, c7007_com.0, 12, c7007_com.0, c7007_com.1),
        SchematicItem::new_wire(
            17,
            4000,
            c7003_nc.0,
            c7003_nc.1,
            world_pin(9008, 90, 66, 0).0,
            world_pin(9008, 90, 66, 0).1,
        ),
        SchematicItem::new_wire(
            18,
            4000,
            c7003_no.0,
            c7003_no.1,
            world_pin(9008, 108, 66, 0).0,
            world_pin(9008, 108, 66, 0).1,
        ),
        SchematicItem::new_wire(
            19,
            4000,
            c7007_no.0,
            c7007_no.1,
            world_pin(9008, 150, 66, 0).0,
            world_pin(9008, 150, 66, 0).1,
        ),
        // Barramento Neutro em baixo
        SchematicItem::new_wire(20, 4009, 30, 120, 150, 120),
        SchematicItem::new_wire(
            21,
            4009,
            world_pin(9000, 30, 60, 1).0,
            world_pin(9000, 30, 60, 1).1,
            30,
            120,
        ),
        SchematicItem::new_wire(
            22,
            4009,
            world_pin(9004, 60, 60, 1).0,
            world_pin(9004, 60, 60, 1).1,
            60,
            120,
        ),
        SchematicItem::new_wire(
            23,
            4009,
            world_pin(9008, 90, 66, 1).0,
            world_pin(9008, 90, 66, 1).1,
            90,
            120,
        ),
        SchematicItem::new_wire(
            24,
            4009,
            world_pin(9008, 108, 66, 1).0,
            world_pin(9008, 108, 66, 1).1,
            108,
            120,
        ),
        SchematicItem::new_wire(
            25,
            4009,
            world_pin(9008, 150, 66, 1).0,
            world_pin(9008, 150, 66, 1).1,
            150,
            120,
        ),
    ]);

    // Em repouso: 7003 conduz pelo pino NF (-H1 ligado, -H2 desligado)
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(8).active, "7003 NC deve conduzir em repouso");
    assert!(!doc.sim.get(9).active);
    assert!(!doc.sim.get(10).active);

    // Pressiona -S1: -KM1 aciona imediatamente (7003 comuta para -H2), -KT1 inicia contagem
    doc.sim.get_mut(3).manual_latched = true;
    step_simulation(&mut doc, 50);
    assert!(!doc.sim.get(8).active);
    assert!(doc.sim.get(9).active, "7003 NA deve conduzir quando ativo");
    assert!(!doc.sim.get(10).active, "7007 ainda nao atingiu 1s");

    // Após completar 1s, 7007 comuta para 15-18 e acende -H3
    step_simulation(&mut doc, 1000);
    assert!(
        doc.sim.get(10).active,
        "7007 deve fechar 15-18 apos tempo On-Delay"
    );
}

#[test]
fn f0_05_native_cade_plc_wireable() {
    assert!(is_native_cade_plc(10200));
    assert!(is_native_cade_plc(10220));
    assert!(!is_native_cade_plc(9000));
    assert!(CanonicalKind::PlcModule.is_wireable());
    assert_eq!(
        classify_element_kind("cade_plc_logo", "cade_plc", "LOGO", 8),
        CanonicalKind::PlcModule
    );

    if let Some(dict) = global_dictionary() {
        let qet_plc = dict.get_by_id("007B2").expect("QET 007B2 presente");
        assert_eq!(qet_plc.kind, CanonicalKind::Block);
    }
}

#[test]
fn f0_06_and_g01_cad_grid_normalization_preserves_connectivity() {
    // Circuito com coordenadas fora da sub-grade (x=31, y=25) mas com fios ligados aos pinos originais
    let p_a1 = world_pin(9008, 31, 49, 0);
    let p_a2 = world_pin(9008, 31, 49, 1);

    let mut doc = SchematicDocument::default();
    doc.items
        .push(SchematicItem::new_symbol(1, 3000, 31, 25, ""));
    doc.items
        .push(SchematicItem::new_symbol(2, 9008, 31, 49, "-H1"));
    doc.items
        .push(SchematicItem::new_symbol(3, 3001, 31, 91, ""));
    doc.items
        .push(SchematicItem::new_wire(4, 4000, 31, 25, p_a1.0, p_a1.1));
    doc.items
        .push(SchematicItem::new_wire(5, 4009, p_a2.0, p_a2.1, 31, 91));

    let report = normalize_imported_cad_to_grid(&mut doc);
    assert!(report.items_adjusted >= 3);

    for item in &doc.items {
        assert_eq!(item.x1 % SUB_GRID_STEP, 0);
        assert_eq!(item.y1 % SUB_GRID_STEP, 0);
        if item.is_wire() {
            assert_eq!(item.x2 % SUB_GRID_STEP, 0);
            assert_eq!(item.y2 % SUB_GRID_STEP, 0);
        }
    }

    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(2).active,
        "Conectividade eletrica deve permanecer intacta apos normalizacao para a sub-grade"
    );

    let (nx, ny, nw, nh) = normalize_image_bounds_to_grid(11, 14, 7, 50);
    assert_eq!(nx % SUB_GRID_STEP, 0);
    assert_eq!(ny % SUB_GRID_STEP, 0);
    assert_eq!(nw % GRID_STEP, 0);
    assert_eq!(nh % GRID_STEP, 0);
    assert!(nw >= GRID_STEP * 2 && nh >= GRID_STEP * 2);

    let mut raw_doc = SchematicDocument::default();
    raw_doc
        .items
        .push(SchematicItem::new_symbol(1, 3000, 31, 25, ""));
    raw_doc
        .items
        .push(SchematicItem::new_symbol(2, 9008, 31, 49, "-H1"));
    raw_doc
        .items
        .push(SchematicItem::new_symbol(3, 3001, 31, 91, ""));
    raw_doc
        .items
        .push(SchematicItem::new_wire(4, 4000, 31, 25, p_a1.0, p_a1.1));
    raw_doc
        .items
        .push(SchematicItem::new_wire(5, 4009, p_a2.0, p_a2.1, 31, 91));

    let bytes = serialize_cad_bytes(&raw_doc);
    let mut parsed = parse_cad_bytes(&bytes).expect("parse_cad_bytes deve importar .cad");
    assert_eq!(parsed.items.len(), 5);
    for item in &parsed.items {
        assert_eq!(item.x1 % SUB_GRID_STEP, 0);
        assert_eq!(item.y1 % SUB_GRID_STEP, 0);
    }
    step_simulation(&mut parsed, 40);
    assert!(
        parsed.sim.get(2).active,
        "Circuito .cad importado fora da grade deve simular ativo apos auto-normalizacao"
    );
}

#[test]
fn g05_all_native_symbol_pins_aligned_to_subgrid() {
    let sub = SUB_GRID_UNITS as i32;
    for sym in symbol_catalog() {
        for pin in &sym.pins {
            assert_eq!(
                pin.conn_pos.0 % sub,
                0,
                "Simbolo {} pino {} ({}) X={} nao alinha a sub-grade {sub}",
                sym.tipo,
                pin.index,
                pin.default_label,
                pin.conn_pos.0
            );
            assert_eq!(
                pin.conn_pos.1 % sub,
                0,
                "Simbolo {} pino {} ({}) Y={} nao alinha a sub-grade {sub}",
                sym.tipo,
                pin.index,
                pin.default_label,
                pin.conn_pos.1
            );
        }
    }
}

#[test]
fn f0_07_and_f0_09_sim_timing_and_pause_step() {
    let mut s = DocumentSettings::default();
    assert_eq!(s.sim_tick_period_ms(), 40);
    assert_eq!(s.raw_cade_timer_ms(), 982);
    s.sim_speed = 50;
    assert_eq!(s.raw_cade_timer_ms(), 100);
    assert_eq!(s.sim_tick_period_ms(), 100);
    s.sim_speed = 60;
    assert_eq!(s.raw_cade_timer_ms(), 10);

    let (mut app, _) = CadeSimuApp::new();
    assert!(!app.sim_running);
    assert!(!app.sim_paused);

    let _ = app.update(Message::PauseSimulation);
    assert!(app.sim_running);
    assert!(app.sim_paused);

    let _ = app.update(Message::StepSimulation);
    assert!(app.sim_running);
    assert!(app.sim_paused);

    let _ = app.update(Message::StopSimulation);
    assert!(!app.sim_running);
    assert!(!app.sim_paused);
}

#[test]
fn f0_08_multipage_coil_and_cross_ref_4013_4014() {
    // Folha 1: fonte L1 -> botao fechado -> bobina -KM1 e referencia de saida 4013 "BUS_A"
    let mut doc1 = SchematicDocument::default();
    let l1 = SchematicItem::new_symbol(1, 3000, 30, 12, "");
    let n1 = SchematicItem::new_symbol(2, 3001, 30, 90, "");
    let sw = SchematicItem::new_symbol(3, 8008, 30, 24, "-S1");
    let coil = SchematicItem::new_symbol(4, 9000, 30, 54, "-KM1");
    let mut out_ref = SchematicItem::new_junction(5, 48, 42);
    out_ref.tipo = 4013;
    out_ref.tag = "BUS_A".to_string();

    let s_in = world_pin(8008, 30, 24, 0);
    let s_out = world_pin(8008, 30, 24, 1);
    let k_a1 = world_pin(9000, 30, 54, 0);
    let k_a2 = world_pin(9000, 30, 54, 1);

    doc1.items.extend([
        l1,
        n1,
        sw,
        coil,
        out_ref,
        SchematicItem::new_wire(6, 4000, 30, 12, s_in.0, s_in.1),
        SchematicItem::new_wire(7, 4000, s_out.0, s_out.1, k_a1.0, k_a1.1),
        SchematicItem::new_wire(8, 4000, k_a1.0, 42, 48, 42),
        SchematicItem::new_wire(9, 4009, k_a2.0, k_a2.1, 30, 90),
    ]);
    doc1.sim.get_mut(3).manual_latched = true;

    // Folha 2: contato -KM1 alimentando -H1, e referencia de entrada 4014 "BUS_A" alimentando -H2
    let mut doc2 = SchematicDocument::default();
    let p2_l1 = SchematicItem::new_symbol(101, 3000, 30, 12, "");
    let p2_n1 = SchematicItem::new_symbol(102, 3001, 90, 108, "");
    let km_no = SchematicItem::new_symbol(103, 7000, 30, 24, "-KM1");
    let h1 = SchematicItem::new_symbol(104, 9008, 30, 60, "-H1");
    let mut in_ref = SchematicItem::new_junction(105, 90, 12);
    in_ref.tipo = 4014;
    in_ref.tag = "BUS_A".to_string();
    let h2 = SchematicItem::new_symbol(106, 9008, 90, 60, "-H2");

    doc2.items.extend([
        p2_l1,
        p2_n1,
        km_no,
        h1,
        in_ref,
        h2,
        SchematicItem::new_wire(
            107,
            4000,
            30,
            12,
            world_pin(7000, 30, 24, 0).0,
            world_pin(7000, 30, 24, 0).1,
        ),
        SchematicItem::new_wire(
            108,
            4000,
            world_pin(7000, 30, 24, 1).0,
            world_pin(7000, 30, 24, 1).1,
            world_pin(9008, 30, 60, 0).0,
            world_pin(9008, 30, 60, 0).1,
        ),
        SchematicItem::new_wire(
            109,
            4000,
            90,
            12,
            world_pin(9008, 90, 60, 0).0,
            world_pin(9008, 90, 60, 0).1,
        ),
        SchematicItem::new_wire(
            110,
            4009,
            world_pin(9008, 30, 60, 1).0,
            world_pin(9008, 30, 60, 1).1,
            30,
            108,
        ),
        SchematicItem::new_wire(111, 4009, 30, 108, 90, 108),
        SchematicItem::new_wire(
            112,
            4009,
            world_pin(9008, 90, 60, 1).0,
            world_pin(9008, 90, 60, 1).1,
            90,
            108,
        ),
    ]);

    let mut pages = vec![
        ProjectPage::new(1, "Comando", doc1),
        ProjectPage::new(2, "Potencia/Sinal", doc2),
    ];

    step_simulation_pages(&mut pages, 40);
    assert!(pages[0].doc.sim.get(4).active, "-KM1 na Folha 1 ativo");
    assert!(
        pages[1].doc.sim.get(104).active,
        "-H1 na Folha 2 deve acender via contato -KM1"
    );
    assert!(
        pages[1].doc.sim.get(106).active,
        "-H2 na Folha 2 deve acender via referencia cruzada 4013/4014 BUS_A"
    );

    // Ao abrir a chave na Folha 1, bobina e potenciais cruzados devem desligar sem latch indevido
    pages[0].doc.sim.get_mut(3).manual_latched = false;
    step_simulation_pages(&mut pages, 40);
    assert!(!pages[0].doc.sim.get(4).active);
    assert!(!pages[1].doc.sim.get(104).active);
    assert!(
        !pages[1].doc.sim.get(106).active,
        "Referencia cruzada 4013/4014 deve desligar ao abrir fonte na Folha 1"
    );
}

#[test]
fn f0_10_and_f0_11_view_flags_displace_and_autonumber() {
    let mut s = DocumentSettings::default();
    assert!(s.show_tags_flag());
    assert!(s.show_pin_numbers_flag());
    assert!(s.show_values_flag());
    assert!(s.show_cajetin_flag());
    assert_eq!(s.line_displacement_offset(), 0.0);

    s.view_flags[0] = 0;
    s.view_flags[1] = 0;
    s.view_flags[2] = 0;
    s.view_flags[3] = 0;
    s.displace_lines = 1;
    assert!(!s.show_tags_flag());
    assert!(!s.show_pin_numbers_flag());
    assert!(!s.show_values_flag());
    assert!(!s.show_cajetin_flag());
    assert!((s.line_displacement_offset() - 1.5).abs() < f32::EPSILON);

    let (mut app, _) = CadeSimuApp::new();
    app.doc.items.clear();
    app.doc.settings.auto_number = 1;
    let _ = app.update(Message::Canvas(CanvasMessage::AddWire {
        tipo: 4000,
        x1: 30,
        y1: 30,
        x2: 60,
        y2: 30,
    }));
    let _ = app.update(Message::Canvas(CanvasMessage::AddWire {
        tipo: 4000,
        x1: 60,
        y1: 30,
        x2: 90,
        y2: 30,
    }));
    let wire_tags: Vec<&str> = app
        .doc
        .items
        .iter()
        .filter(|i| i.is_wire())
        .map(|i| i.tag.as_str())
        .collect();
    assert_eq!(wire_tags, vec!["1", "2"]);
}
