use cade_simu_rs::dictionary::ConceptDictionary;
use cade_simu_rs::grid_norm::{normalize_imported_cad_to_grid, GRID_STEP};
use cade_simu_rs::io::{
    apply_native_actuator_config, parse_cad_str, parse_native_actuator_config, serialize_cad_bytes,
    NativeActuatorConfig, NativeValveType,
};
use cade_simu_rs::model::{SchematicDocument, SchematicItem, SUB_GRID_UNITS};
use cade_simu_rs::sim::rules::toggle_component_on_click;
use cade_simu_rs::sim::step_simulation;
use cade_simu_rs::symbols::{find_symbol, symbol_catalog};

fn sym(id: i32, tipo: i32, x: i32, y: i32, tag: &str) -> SchematicItem {
    find_symbol(tipo)
        .unwrap_or_else(|| panic!("Simbolo tipo {tipo} nao encontrado no catalogo"))
        .instantiate(id, x, y, 0)
        .with_tag(tag)
}

trait ItemExt {
    fn with_tag(self, tag: &str) -> Self;
}

impl ItemExt for SchematicItem {
    fn with_tag(mut self, tag: &str) -> Self {
        self.tag = tag.to_string();
        self
    }
}

fn pin_pos(item: &SchematicItem, pin_idx: usize) -> (i32, i32) {
    let def = find_symbol(item.tipo).expect("symbol def");
    def.world_pins(item)[pin_idx].2
}

/// Fonte de ar comprimido encostada à via 1 de um atuador com eletroválvula: sem ar ele não se move.
fn air_source(id: i32, actuator: &SchematicItem) -> SchematicItem {
    let via = cade_simu_rs::pneu::atuadores::bornes_eletricos(actuator.tipo).expect("atuador");
    let (x, y) = pin_pos(actuator, via);
    let (_, ports) = cade_simu_rs::pneu::svg_v1_classe("PPE1", false).expect("PPE1");
    let p = ports
        .iter()
        .find(|p| p.nome == "1")
        .expect("via 1 da fonte");
    let (x, y) = (x - p.x, y - p.y);
    let mut item = SchematicItem::new_wire(id, 20000, x, y, x, y);
    item.qet_type = Some("PPE1".into());
    item.symbol_id = Some("PPE1".into());
    item.concept_id = cade_simu_rs::dictionary::global_concept_dictionary()
        .get_by_fluidsim_class("PPE1")
        .map(|c| c.concept_id.clone());
    item
}

fn wire(id: i32, a: (i32, i32), b: (i32, i32)) -> SchematicItem {
    SchematicItem::new_wire(id, 4000, a.0, a.1, b.0, b.1)
}

#[test]
fn phase3_catalog_193_symbols_subgrid_aligned_and_dictionary_complete() {
    let catalog = symbol_catalog();
    assert!(
        catalog.len() >= 193,
        "Catalogo completo deve conter ao menos 193 simbolos"
    );

    let sub = SUB_GRID_UNITS as i32;
    let dict = ConceptDictionary::build_builtin();

    let phase3_tipos = [
        7500, 7520, 7506, 7526, 7512, 7532, 7550, 7551, 7553, 7559, 7570, 7582, 7576, 7588, 7594,
        7600, 10500, 10501, 10502, 10503, 10504, 10505, 10506, 10507, 10508, 10509, 10550,
    ];

    for tipo in phase3_tipos {
        let s = find_symbol(tipo).unwrap_or_else(|| panic!("Falta tipo {tipo} no catalogo"));
        for p in &s.pins {
            assert_eq!(
                p.conn_pos.0.rem_euclid(sub),
                0,
                "Pino '{}' de tipo {} X={} fora do sub-grid {}",
                p.default_label,
                tipo,
                p.conn_pos.0,
                sub
            );
            assert_eq!(
                p.conn_pos.1.rem_euclid(sub),
                0,
                "Pino '{}' de tipo {} Y={} fora do sub-grid {}",
                p.default_label,
                tipo,
                p.conn_pos.1,
                sub
            );
        }
        let concept = dict
            .get_by_cade_tipo(tipo)
            .unwrap_or_else(|| panic!("Tipo {tipo} sem conceito no dicionario"));
        assert_eq!(concept.cade_tipo, Some(tipo));
    }
}

#[test]
fn phase3_detectors_pnp_npn_2wire_and_nc_behavior() {
    // 1. Teste PNP (7500 NA): +24V em (+), 0V em (-), Q alimenta bobina -KM1 ligada a 0V
    let mut doc = SchematicDocument::default();
    let v_pos = sym(1, 3008, 30, 18, "+24V");
    let v_neg = sym(2, 3009, 30, 90, "0V");
    let mut b1 = sym(3, 7500, 60, 36, "-B1");
    b1.value = "PNP".to_string();
    b1.extra_int1 = 0;
    let km1 = sym(4, 9000, 102, 48, "-KM1");

    let p_plus = pin_pos(&b1, 0);
    let p_minus = pin_pos(&b1, 1);
    let p_q = pin_pos(&b1, 2);
    let km_a1 = pin_pos(&km1, 0);
    let km_a2 = pin_pos(&km1, 1);

    doc.items.extend([
        v_pos.clone(),
        v_neg.clone(),
        b1,
        km1,
        wire(10, pin_pos(&v_pos, 0), p_plus),
        wire(11, pin_pos(&v_neg, 0), p_minus),
        wire(12, p_q, (km_a1.0, p_q.1)),
        wire(13, (km_a1.0, p_q.1), km_a1),
        wire(14, km_a2, (km_a2.0, 90)),
        wire(15, (km_a2.0, 90), pin_pos(&v_neg, 0)),
    ]);

    step_simulation(&mut doc, 50);
    assert!(!doc.sim.get(4).active, "PNP NA desligado sem alvo");

    toggle_component_on_click(&mut doc, 3);
    step_simulation(&mut doc, 50);
    assert!(doc.sim.get(3).sensor_triggered);
    assert!(
        doc.sim.get(4).active,
        "PNP NA deve energizar -KM1 quando detecta alvo"
    );

    // 2. Teste NPN (7500 convertido em NPN): carga ligada entre +24V e Q
    let mut doc_npn = SchematicDocument::default();
    let v_pos2 = sym(1, 3008, 30, 18, "+24V");
    let v_neg2 = sym(2, 3009, 30, 90, "0V");
    let mut b2 = sym(3, 7500, 60, 36, "-B2");
    b2.value = "NPN".to_string();
    b2.extra_int1 = 1;
    let km2 = sym(4, 9000, 102, 48, "-KM2");

    let b2_p = pin_pos(&b2, 0);
    let b2_m = pin_pos(&b2, 1);
    let b2_q = pin_pos(&b2, 2);
    let km2_a1 = pin_pos(&km2, 0);
    let km2_a2 = pin_pos(&km2, 1);

    doc_npn.items.extend([
        v_pos2.clone(),
        v_neg2.clone(),
        b2,
        km2,
        wire(10, pin_pos(&v_pos2, 0), b2_p),
        wire(11, b2_p, km2_a1),
        wire(12, pin_pos(&v_neg2, 0), b2_m),
        wire(13, b2_q, (b2_q.0, km2_a2.1)),
        wire(14, (b2_q.0, km2_a2.1), km2_a2),
    ]);

    step_simulation(&mut doc_npn, 50);
    assert!(
        !doc_npn.sim.get(4).active,
        "NPN NA sem alvo nao drena carga"
    );
    toggle_component_on_click(&mut doc_npn, 3);
    step_simulation(&mut doc_npn, 50);
    assert!(
        doc_npn.sim.get(4).active,
        "NPN NA deve drenar para 0V e energizar -KM2"
    );

    // 3. Teste NF (7520) em PNP: conduz em repouso, abre quando alvo presente
    doc.items[2].tipo = 7520;
    doc.sim.get_mut(3).manual_latched = false;
    step_simulation(&mut doc, 50);
    assert!(doc.sim.get(4).active, "Detector NF deve conduzir sem alvo");
    toggle_component_on_click(&mut doc, 3);
    step_simulation(&mut doc, 50);
    assert!(!doc.sim.get(4).active, "Detector NF deve abrir com alvo");

    // 4. Teste 2 Fios nativos (7594 NA e 7600 NF)
    let mut doc_2w = SchematicDocument::default();
    let p_hi = sym(1, 3008, 30, 12, "+24V");
    let p_lo = sym(2, 3009, 30, 96, "0V");
    let d2_na = sym(3, 7594, 60, 24, "-B3");
    let k3 = sym(4, 9000, 60, 54, "-KM3");
    let d2_nf = sym(5, 7600, 102, 24, "-B4");
    let k4 = sym(6, 9000, 102, 54, "-KM4");

    doc_2w.items.extend([
        p_hi.clone(),
        p_lo.clone(),
        d2_na.clone(),
        k3.clone(),
        d2_nf.clone(),
        k4.clone(),
        wire(10, pin_pos(&p_hi, 0), pin_pos(&d2_na, 0)),
        wire(11, pin_pos(&d2_na, 1), pin_pos(&k3, 0)),
        wire(12, pin_pos(&k3, 1), pin_pos(&p_lo, 0)),
        wire(13, pin_pos(&p_hi, 0), pin_pos(&d2_nf, 0)),
        wire(14, pin_pos(&d2_nf, 1), pin_pos(&k4, 0)),
        wire(15, pin_pos(&k4, 1), pin_pos(&p_lo, 0)),
    ]);

    step_simulation(&mut doc_2w, 50);
    assert!(!doc_2w.sim.get(4).active, "7594 2F NA aberto em repouso");
    assert!(doc_2w.sim.get(6).active, "7600 2F NF fechado em repouso");

    toggle_component_on_click(&mut doc_2w, 3);
    toggle_component_on_click(&mut doc_2w, 5);
    step_simulation(&mut doc_2w, 50);
    assert!(doc_2w.sim.get(4).active, "7594 2F NA fecha quando acionado");
    assert!(!doc_2w.sim.get(6).active, "7600 2F NF abre quando acionado");
}

#[test]
fn phase3_photoelectric_barrier_emitter_7551_triggers_receiver_7553() {
    let mut doc = SchematicDocument::default();
    let v_pos = sym(1, 3008, 24, 12, "+24V");
    let v_neg = sym(2, 3009, 24, 90, "0V");
    let s_tx = sym(3, 8000, 48, 18, "-STX"); // alimenta ou corta o emissor TX
    let tx = sym(4, 7551, 48, 42, "-B1E");
    let rx = sym(5, 7553, 90, 42, "-B1R");
    let km = sym(6, 9000, 120, 54, "-KM1");

    let rx_q = pin_pos(&rx, 2);
    doc.items.extend([
        v_pos.clone(),
        v_neg.clone(),
        s_tx.clone(),
        tx.clone(),
        rx.clone(),
        km.clone(),
        // Alimentação do emissor via -STX
        wire(10, pin_pos(&v_pos, 0), pin_pos(&s_tx, 0)),
        wire(11, pin_pos(&s_tx, 1), pin_pos(&tx, 0)),
        wire(12, pin_pos(&tx, 1), pin_pos(&v_neg, 0)),
        // Alimentação contínua do receptor RX
        wire(13, pin_pos(&v_pos, 0), pin_pos(&rx, 0)),
        wire(14, pin_pos(&rx, 1), pin_pos(&v_neg, 0)),
        // Saída Q de RX para bobina -KM1
        wire(15, rx_q, (pin_pos(&km, 0).0, rx_q.1)),
        wire(16, (pin_pos(&km, 0).0, rx_q.1), pin_pos(&km, 0)),
        wire(17, pin_pos(&km, 1), pin_pos(&v_neg, 0)),
    ]);

    // Emissor desligado -> Receptor não recebe feixe
    step_simulation(&mut doc, 50);
    assert!(!doc.sim.get(4).active, "Emissor TX desligado");
    assert!(!doc.sim.get(6).active, "Receptor RX sem feixe nao conduz");

    // Liga emissor TX (-STX fechado) -> Receptor RX recebe feixe e energiza -KM1
    doc.sim.get_mut(3).manual_latched = true;
    step_simulation(&mut doc, 50);
    assert!(doc.sim.get(4).active, "Emissor TX emitindo feixe");
    assert!(
        doc.sim.get(5).sensor_triggered,
        "Receptor RX recebeu feixe de 7551"
    );
    assert!(
        doc.sim.get(6).active,
        "Receptor RX energiza -KM1 ao receber feixe"
    );

    // Obstruir feixe clicando no emissor 7551 -> interrompe feixe
    toggle_component_on_click(&mut doc, 4);
    step_simulation(&mut doc, 50);
    assert!(!doc.sim.get(4).active, "Emissor obstruido");
    assert!(
        !doc.sim.get(6).active,
        "Receptor RX desliga com feixe obstruido"
    );
}

#[test]
fn phase3_cad_roundtrip_and_grid_norm_for_native_actuators() {
    let mut doc = SchematicDocument::default();
    let mut det = sym(1, 7500, 17, 25, "-B1");
    det.x2 = 22;
    det.y2 = 34;

    let mut cyl = sym(2, 10502, 59, 41, "-A1");
    cyl.x2 = 88;
    cyl.y2 = 64;
    let cfg = NativeActuatorConfig {
        valve_type: NativeValveType::Valve53Closed,
        advance_speed_pct: 75,
        retract_speed_pct: 40,
        coil_advance_tag: "-Y1".to_string(),
        coil_retract_tag: "-Y2".to_string(),
        fc_retracted_tag: "-S1".to_string(),
        fc_extended_tag: "-S2".to_string(),
        fc_mid_tag: "-B3".to_string(),
        mid_pos_pct: 60,
    };
    apply_native_actuator_config(&mut cyl, &cfg);

    let mut lin = sym(3, 10550, 120, 72, "-M1");
    let cfg_lin = NativeActuatorConfig {
        valve_type: NativeValveType::Direct,
        advance_speed_pct: 90,
        retract_speed_pct: 80,
        coil_advance_tag: String::new(),
        coil_retract_tag: String::new(),
        fc_retracted_tag: "-FC0".to_string(),
        fc_extended_tag: "-FC1".to_string(),
        fc_mid_tag: String::new(),
        mid_pos_pct: 50,
    };
    apply_native_actuator_config(&mut lin, &cfg_lin);

    doc.items.extend([det, cyl, lin]);

    // Grid normalization G-01 / G-03
    let rep = normalize_imported_cad_to_grid(&mut doc);
    assert!(rep.items_adjusted >= 2);
    for item in &doc.items {
        assert_eq!(item.x1.rem_euclid(SUB_GRID_UNITS as i32), 0);
        assert_eq!(item.y1.rem_euclid(SUB_GRID_UNITS as i32), 0);
        if item.x2 != item.x1 || item.y2 != item.y1 {
            assert_eq!((item.x2 - item.x1).rem_euclid(GRID_STEP), 0);
            assert_eq!((item.y2 - item.y1).rem_euclid(GRID_STEP), 0);
        }
    }

    // Round-trip .cad estendido (9 pinos + ints estendidos + trailing_str)
    let bytes = serialize_cad_bytes(&doc);
    let text = String::from_utf8(bytes).expect("utf8");
    let parsed = parse_cad_str(&text).expect("parse .cad");
    assert_eq!(parsed.items.len(), 3);

    let parsed_cyl = parsed.items.iter().find(|i| i.id == 2).expect("cyl 10502");
    let parsed_cfg = parse_native_actuator_config(parsed_cyl);
    assert_eq!(parsed_cfg, cfg);

    let parsed_lin = parsed.items.iter().find(|i| i.id == 3).expect("lin 10550");
    let parsed_lin_cfg = parse_native_actuator_config(parsed_lin);
    assert_eq!(parsed_lin_cfg.advance_speed_pct, 90);
    assert_eq!(parsed_lin_cfg.retract_speed_pct, 80);
    assert_eq!(parsed_lin_cfg.fc_retracted_tag, "-FC0");
    assert_eq!(parsed_lin_cfg.fc_extended_tag, "-FC1");
}

#[test]
fn phase3_electropneumatic_actuators_valves_reed_and_vacuum() {
    // A) Cilindro Magnético 10504 com válvula 5/2B, acoplado a detector magnético reed 7512 (-B1) e FC mecânico 8012 (-S2)
    let mut doc = SchematicDocument::default();
    let v_pos = sym(1, 3008, 12, 12, "+24V");
    let v_neg = sym(2, 3009, 12, 120, "0V");
    let p_adv = sym(3, 8000, 36, 18, "-PA"); // pulso avanço Y1
    let p_ret = sym(4, 8000, 72, 18, "-PR"); // pulso recuo Y2

    let mut cyl = sym(5, 10504, 36, 60, "-A1");
    let mut cfg = parse_native_actuator_config(&cyl);
    cfg.valve_type = NativeValveType::Valve52Bi;
    cfg.advance_speed_pct = 100;
    cfg.retract_speed_pct = 100;
    cfg.fc_retracted_tag = "-S1".to_string();
    cfg.fc_extended_tag = "-B1".to_string();
    apply_native_actuator_config(&mut cyl, &cfg);

    let reed_b1 = sym(6, 7512, 120, 36, "-B1");
    let lamp_out = sym(7, 9008, 150, 48, "-H1");

    let reed_q = pin_pos(&reed_b1, 2);
    doc.items.extend([
        v_pos.clone(),
        v_neg.clone(),
        p_adv.clone(),
        p_ret.clone(),
        cyl.clone(),
        reed_b1.clone(),
        lamp_out.clone(),
        // Y1+ via -PA, Y1- a 0V
        wire(10, pin_pos(&v_pos, 0), pin_pos(&p_adv, 0)),
        wire(11, pin_pos(&p_adv, 1), pin_pos(&cyl, 0)),
        wire(12, pin_pos(&cyl, 1), pin_pos(&v_neg, 0)),
        // Y2+ via -PR, Y2- a 0V
        wire(13, pin_pos(&v_pos, 0), pin_pos(&p_ret, 0)),
        wire(14, pin_pos(&p_ret, 1), pin_pos(&cyl, 2)),
        wire(15, pin_pos(&cyl, 3), pin_pos(&v_neg, 0)),
        // Alimentação reed 7512 (-B1) + lâmpada -H1
        wire(16, pin_pos(&v_pos, 0), pin_pos(&reed_b1, 0)),
        wire(17, pin_pos(&reed_b1, 1), pin_pos(&v_neg, 0)),
        wire(18, reed_q, (pin_pos(&lamp_out, 0).0, reed_q.1)),
        wire(
            19,
            (pin_pos(&lamp_out, 0).0, reed_q.1),
            pin_pos(&lamp_out, 0),
        ),
        wire(20, pin_pos(&lamp_out, 1), pin_pos(&v_neg, 0)),
        air_source(30, &cyl),
    ]);

    // Pulso breve em Y1 (-PA): válvula 5/2B comuta para +1
    doc.sim.get_mut(3).manual_latched = true;
    step_simulation(&mut doc, 200);
    assert_eq!(doc.sim.get(5).valve_spool, 1);

    // Solta pulso Y1 -> 5/2B mantém memória e continua até fim de curso (1000‰)
    doc.sim.get_mut(3).manual_latched = false;
    step_simulation(&mut doc, 500);
    assert_eq!(doc.sim.get(5).actuator_pos_permille, 1000);
    assert!(
        doc.sim.get(6).sensor_triggered,
        "Reed 7512 (-B1) deve acoplar no fim de curso"
    );
    assert!(
        doc.sim.get(7).active,
        "Sinaleiro -H1 deve acender pelo reed -B1"
    );

    // Pulso em Y2 (-PR) -> recua cilindro e apaga -H1
    doc.sim.get_mut(4).manual_latched = true;
    step_simulation(&mut doc, 600);
    assert_eq!(doc.sim.get(5).actuator_pos_permille, 0);
    assert!(!doc.sim.get(7).active, "Sinaleiro apaga ao recuar");

    // B) Válvula 5/3 Centro Fechado em 10502 retém curso intermediário
    let mut cfg53 = parse_native_actuator_config(&doc.items[4]);
    cfg53.valve_type = NativeValveType::Valve53Closed;
    cfg53.advance_speed_pct = 50;
    apply_native_actuator_config(&mut doc.items[4], &cfg53);
    doc.sim.get_mut(4).manual_latched = false;
    doc.sim.get_mut(3).manual_latched = true;
    step_simulation(&mut doc, 400); // ~400 permille
    let mid = doc.sim.get(5).actuator_pos_permille;
    assert!(
        mid > 200 && mid < 800,
        "Posicao intermediaria esperada, obtido {mid}"
    );
    doc.sim.get_mut(3).manual_latched = false;
    step_simulation(&mut doc, 400);
    assert_eq!(
        doc.sim.get(5).actuator_pos_permille,
        mid,
        "5/3 centro fechado deve reter posicao"
    );

    // C) Ventosa 10507 gera vácuo e aciona vacuostato 7576
    let mut doc_vac = SchematicDocument::default();
    let vp = sym(1, 3008, 12, 12, "+24V");
    let vn = sym(2, 3009, 12, 96, "0V");
    let sv = sym(3, 8000, 36, 18, "-SV");
    let vent = sym(4, 10507, 36, 54, "-V1");
    let vac_sw = sym(5, 7576, 96, 36, "-V1");
    let h_vac = sym(6, 9008, 132, 48, "-H2");

    let vq = pin_pos(&vac_sw, 2);
    doc_vac.items.extend([
        vp.clone(),
        vn.clone(),
        sv.clone(),
        vent.clone(),
        vac_sw.clone(),
        h_vac.clone(),
        wire(10, pin_pos(&vp, 0), pin_pos(&sv, 0)),
        wire(11, pin_pos(&sv, 1), pin_pos(&vent, 0)),
        wire(12, pin_pos(&vent, 1), pin_pos(&vn, 0)),
        wire(13, pin_pos(&vp, 0), pin_pos(&vac_sw, 0)),
        wire(14, pin_pos(&vac_sw, 1), pin_pos(&vn, 0)),
        wire(15, vq, (pin_pos(&h_vac, 0).0, vq.1)),
        wire(16, (pin_pos(&h_vac, 0).0, vq.1), pin_pos(&h_vac, 0)),
        wire(17, pin_pos(&h_vac, 1), pin_pos(&vn, 0)),
        air_source(30, &vent),
    ]);

    step_simulation(&mut doc_vac, 50);
    assert!(!doc_vac.sim.get(4).vacuum_active);
    assert!(!doc_vac.sim.get(6).active);

    doc_vac.sim.get_mut(3).manual_latched = true;
    step_simulation(&mut doc_vac, 100);
    assert!(doc_vac.sim.get(4).vacuum_active, "10507 deve ativar vacuo");
    assert!(
        doc_vac.sim.get(5).sensor_triggered,
        "Vacuostato 7576 deve acoplar"
    );
    assert!(doc_vac.sim.get(6).active, "Sinaleiro de vacuo deve acender");
}

#[test]
fn motor_pneumatico_10509_inverte_a_seta_e_conserva_o_angulo_no_centro() {
    use cade_simu_rs::pneu::atuadores;
    use cade_simu_rs::svg_symbol::{get_parsed_svg, SvgFill, SvgShape};

    let mut doc = SchematicDocument::default();
    let pos = sym(1, 3008, 12, 12, "+24V");
    let neg = sym(2, 3009, 12, 120, "0V");
    let s1 = sym(3, 8000, 36, 18, "-S1");
    let s2 = sym(4, 8000, 72, 18, "-S2");
    let motor = sym(5, 10509, 36, 60, "-M1");
    let air = air_source(30, &motor);
    doc.items.extend([
        air,
        wire(10, pin_pos(&pos, 0), pin_pos(&s1, 0)),
        wire(11, pin_pos(&s1, 1), pin_pos(&motor, 0)),
        wire(12, pin_pos(&motor, 1), pin_pos(&neg, 0)),
        wire(13, pin_pos(&pos, 0), pin_pos(&s2, 0)),
        wire(14, pin_pos(&s2, 1), pin_pos(&motor, 2)),
        wire(15, pin_pos(&motor, 3), pin_pos(&neg, 0)),
        pos,
        neg,
        s1,
        s2,
        motor,
    ]);

    // Válvula 5/3C e velocidades de fábrica. Cada comando de 360 ms gira 90°.
    for (y1, y2, sentido, angulo, marca) in [
        (false, false, 0, 0, (81.0, 16.0)),
        (true, false, 1, 900, (72.0, 25.0)),
        (false, false, 0, 900, (72.0, 25.0)),
        (true, true, 0, 900, (72.0, 25.0)),
        (false, true, -1, 0, (81.0, 16.0)),
        (false, true, -1, 2700, (72.0, 7.0)),
        (true, false, 1, 0, (81.0, 16.0)),
    ] {
        doc.sim.get_mut(3).manual_latched = y1;
        doc.sim.get_mut(4).manual_latched = y2;
        step_simulation(&mut doc, 360);
        let st = doc.sim.get(5);
        assert_eq!(st.active, sentido != 0);
        assert_eq!(st.motor_dir, sentido);
        assert_eq!(st.stepper_angle_tenths, angulo);

        let chave = atuadores::chave(10509, true, &st).unwrap();
        let svg = get_parsed_svg(&chave).unwrap();
        let ponto = svg.shapes.iter().find_map(|s| match s {
            SvgShape::Circle {
                cx,
                cy,
                fill: SvgFill::Solid,
                is_terminal: false,
                ..
            } => Some((*cx, *cy)),
            _ => None,
        });
        assert_eq!(ponto, Some(marca), "{chave}");
        let ponta = svg.shapes.iter().find_map(|s| match s {
            SvgShape::Polygon {
                points,
                fill: SvgFill::Solid,
            } => points.first().copied(),
            _ => None,
        });
        let arco = svg.shapes.iter().find_map(|s| match s {
            // O arco da rotação, à volta do corpo (os solenoides também estão acima da âncora).
            SvgShape::Polyline { points }
                if points
                    .iter()
                    .all(|&(ax, ay)| ((ax - 72.0).hypot(ay - 16.0) - 32.0).abs() < 0.1) =>
            {
                Some(points)
            }
            _ => None,
        });
        assert_eq!(arco.is_some(), sentido != 0, "{chave}");
        assert_eq!(ponta.is_some(), sentido != 0, "{chave}");
        if let (Some(arco), Some((x, y))) = (arco, ponta) {
            assert!(arco.iter().all(|&(ax, ay)| {
                ax < 72.0 && ((ax - 72.0).hypot(ay - 16.0) - 32.0).abs() < 0.1
            }));
            let (fim_x, fim_y) = arco.last().unwrap();
            assert!((x - fim_x).hypot(y - fim_y) < 6.0, "{chave}");
            assert!(
                x < 72.0 && (y - 16.0) * f32::from(sentido) < -24.0,
                "{chave}"
            );
        }
    }
}

#[test]
fn phase3_electric_linear_actuator_10550_husillo() {
    let mut doc = SchematicDocument::default();
    let v_pos = sym(1, 3008, 12, 12, "+24V");
    let v_neg = sym(2, 3009, 12, 96, "0V");
    let s_adv = sym(3, 8000, 36, 18, "-S_AV");
    let s_ret = sym(4, 8000, 72, 18, "-S_RET");

    let mut lin = sym(5, 10550, 36, 54, "-M1");
    let mut cfg = parse_native_actuator_config(&lin);
    cfg.advance_speed_pct = 100;
    cfg.retract_speed_pct = 100;
    cfg.fc_retracted_tag = "-FC0".to_string();
    cfg.fc_extended_tag = "-FC1".to_string();
    apply_native_actuator_config(&mut lin, &cfg);

    let fc1 = sym(6, 8012, 132, 36, "-FC1");
    let h_done = sym(7, 9008, 132, 66, "-H_FIM");

    doc.items.extend([
        v_pos.clone(),
        v_neg.clone(),
        s_adv.clone(),
        s_ret.clone(),
        lin.clone(),
        fc1.clone(),
        h_done.clone(),
        wire(10, pin_pos(&v_pos, 0), pin_pos(&s_adv, 0)),
        wire(11, pin_pos(&s_adv, 1), pin_pos(&lin, 0)), // AV
        wire(12, pin_pos(&v_pos, 0), pin_pos(&s_ret, 0)),
        wire(13, pin_pos(&s_ret, 1), pin_pos(&lin, 1)), // RET
        wire(14, pin_pos(&lin, 2), pin_pos(&v_neg, 0)), // COM
        // Circuito de fim de curso -FC1 -> sinaleiro -H_FIM
        wire(15, pin_pos(&v_pos, 0), pin_pos(&fc1, 0)),
        wire(16, pin_pos(&fc1, 1), pin_pos(&h_done, 0)),
        wire(17, pin_pos(&h_done, 1), pin_pos(&v_neg, 0)),
    ]);

    // Em repouso: FC0 ativo (pos=0), FC1 aberto
    step_simulation(&mut doc, 50);
    assert_eq!(doc.sim.get(5).actuator_pos_permille, 0);
    assert!(!doc.sim.get(7).active);

    // Energiza AV-COM -> avança até 1000‰ e fecha -FC1 -> acende -H_FIM
    doc.sim.get_mut(3).manual_latched = true;
    step_simulation(&mut doc, 600);
    assert_eq!(doc.sim.get(5).actuator_pos_permille, 1000);
    assert!(
        doc.sim.get(6).active,
        "Fim de curso -FC1 fecha no curso maximo do 10550"
    );
    assert!(
        doc.sim.get(7).active,
        "Sinaleiro -H_FIM deve acender no fim de curso"
    );

    // Desliga AV, energiza RET-COM -> retorna a 0
    doc.sim.get_mut(3).manual_latched = false;
    doc.sim.get_mut(4).manual_latched = true;
    step_simulation(&mut doc, 600);
    assert_eq!(doc.sim.get(5).actuator_pos_permille, 0);
    assert!(!doc.sim.get(7).active);

    // O desenho mostra o comando e o curso: sem comando, a haste fica onde parou; com RET recua.
    let key = |doc: &SchematicDocument| {
        cade_simu_rs::pneu::atuadores::chave(10550, true, &doc.sim.get(5)).unwrap()
    };
    let hold = |doc: &mut SchematicDocument, adv: bool, ret: bool, ms: u64| {
        doc.sim.get_mut(3).manual_latched = adv;
        doc.sim.get_mut(4).manual_latched = ret;
        step_simulation(doc, ms);
    };
    hold(&mut doc, true, false, 600);
    assert_eq!(key(&doc), "ATUADOR:10550:1000:1");
    hold(&mut doc, false, false, 50);
    assert_eq!(key(&doc), "ATUADOR:10550:1000:0");
    hold(&mut doc, false, true, 100);
    let pos = doc.sim.get(5).actuator_pos_permille;
    assert!(pos > 0 && pos < 1000, "{pos}");
    assert_eq!(key(&doc), format!("ATUADOR:10550:{}:-1", pos / 20 * 20));
}

#[test]
fn phase3_electropneumatic_sequence_a_plus_b_plus_a_minus_b_minus() {
    // Ciclo contínuo A+ B+ A- B- pelo método cascata de 2 grupos (-KM_G):
    // Grupo I (!KM_G): YA1 -> A+, depois SA1 aciona YB1 -> B+.
    // SB1 seta KM_G (selado por KM_G + SB0_NF).
    // Grupo II (KM_G): YA2 -> A-, depois SA0 aciona YB2 -> B-. Quando B=0, SB0_NF abre e reinicia.
    let mut doc = SchematicDocument::default();
    let v_pos = sym(1, 3008, 12, 12, "+24V");
    let v_neg = sym(2, 3009, 12, 180, "0V");

    // Dois cilindros 10502 dupla ação (válvula 5/2B, acoplados por tags)
    let mut cyl_a = sym(3, 10502, 240, 24, "-A");
    apply_native_actuator_config(
        &mut cyl_a,
        &NativeActuatorConfig {
            valve_type: NativeValveType::Valve52Bi,
            advance_speed_pct: 100,
            retract_speed_pct: 100,
            coil_advance_tag: "-YA1".to_string(),
            coil_retract_tag: "-YA2".to_string(),
            fc_retracted_tag: "-SA0".to_string(),
            fc_extended_tag: "-SA1".to_string(),
            fc_mid_tag: String::new(),
            mid_pos_pct: 50,
        },
    );
    let mut cyl_b = sym(4, 10502, 240, 96, "-B");
    apply_native_actuator_config(
        &mut cyl_b,
        &NativeActuatorConfig {
            valve_type: NativeValveType::Valve52Bi,
            advance_speed_pct: 100,
            retract_speed_pct: 100,
            coil_advance_tag: "-YB1".to_string(),
            coil_retract_tag: "-YB2".to_string(),
            fc_retracted_tag: "-SB0".to_string(),
            fc_extended_tag: "-SB1".to_string(),
            fc_mid_tag: String::new(),
            mid_pos_pct: 50,
        },
    );

    // Chave liga ciclo (-SC), relé de grupo (-KM_G = 9000), solenoides (-YA1..-YB2 = 9003)
    let sc = sym(5, 8000, 36, 18, "-SC");
    let g1_nc = sym(6, 7001, 36, 48, "-KMG"); // Grupo I
    let ya1 = sym(7, 9003, 36, 90, "-YA1");
    let sa1 = sym(8, 8012, 66, 66, "-SA1");
    let yb1 = sym(9, 9003, 66, 90, "-YB1");

    let sb1 = sym(10, 8012, 102, 48, "-SB1");
    let kmg_no_seal = sym(11, 7000, 132, 48, "-KMG");
    let sb0_nc = sym(12, 8013, 132, 66, "-SB0");
    let kmg_coil = sym(13, 9000, 102, 90, "-KMG");

    let g2_no = sym(14, 7000, 168, 48, "-KMG"); // Grupo II
    let ya2 = sym(15, 9003, 168, 90, "-YA2");
    let sa0 = sym(16, 8012, 198, 66, "-SA0");
    let yb2 = sym(17, 9003, 198, 90, "-YB2");

    let air_a = air_source(200, &cyl_a);
    let air_b = air_source(201, &cyl_b);
    doc.items.extend([
        v_pos.clone(),
        v_neg.clone(),
        cyl_a,
        cyl_b,
        air_a,
        air_b,
        sc.clone(),
        g1_nc.clone(),
        ya1.clone(),
        sa1.clone(),
        yb1.clone(),
        sb1.clone(),
        kmg_no_seal.clone(),
        sb0_nc.clone(),
        kmg_coil.clone(),
        g2_no.clone(),
        ya2.clone(),
        sa0.clone(),
        yb2.clone(),
        // Alimentação +24V via -SC para barra 30
        wire(100, pin_pos(&v_pos, 0), pin_pos(&sc, 0)),
        wire(101, pin_pos(&sc, 1), (pin_pos(&sc, 1).0, 36)),
        wire(102, (pin_pos(&sc, 1).0, 36), (pin_pos(&g2_no, 0).0, 36)),
        wire(103, (pin_pos(&g1_nc, 0).0, 36), pin_pos(&g1_nc, 0)),
        wire(104, (pin_pos(&sb1, 0).0, 36), pin_pos(&sb1, 0)),
        wire(
            105,
            (pin_pos(&kmg_no_seal, 0).0, 36),
            pin_pos(&kmg_no_seal, 0),
        ),
        wire(106, pin_pos(&g2_no, 0), (pin_pos(&g2_no, 0).0, 36)),
        // Saída Grupo I -> YA1 e (SA1 -> YB1)
        wire(107, pin_pos(&g1_nc, 1), (pin_pos(&g1_nc, 1).0, 62)),
        wire(108, (pin_pos(&g1_nc, 1).0, 62), (pin_pos(&sa1, 0).0, 62)),
        wire(109, (pin_pos(&g1_nc, 1).0, 62), pin_pos(&ya1, 0)),
        wire(110, (pin_pos(&sa1, 0).0, 62), pin_pos(&sa1, 0)),
        wire(111, pin_pos(&sa1, 1), pin_pos(&yb1, 0)),
        // Lógica KMG: SB1 OU (KMG_NO && SB0_NC) -> KMG_COIL
        wire(112, pin_pos(&sb1, 1), (pin_pos(&sb1, 1).0, 84)),
        wire(113, (pin_pos(&sb1, 1).0, 84), pin_pos(&kmg_coil, 0)),
        wire(114, pin_pos(&kmg_no_seal, 1), pin_pos(&sb0_nc, 0)),
        wire(115, pin_pos(&sb0_nc, 1), (pin_pos(&sb0_nc, 1).0, 84)),
        wire(116, (pin_pos(&sb0_nc, 1).0, 84), (pin_pos(&sb1, 1).0, 84)),
        // Saída Grupo II -> YA2 e (SA0 -> YB2)
        wire(117, pin_pos(&g2_no, 1), (pin_pos(&g2_no, 1).0, 62)),
        wire(118, (pin_pos(&g2_no, 1).0, 62), (pin_pos(&sa0, 0).0, 62)),
        wire(119, (pin_pos(&g2_no, 1).0, 62), pin_pos(&ya2, 0)),
        wire(120, (pin_pos(&sa0, 0).0, 62), pin_pos(&sa0, 0)),
        wire(121, pin_pos(&sa0, 1), pin_pos(&yb2, 0)),
        // Retorno comum 0V de todas as bobinas (y = 114 até 0V em 12,180)
        wire(122, pin_pos(&ya1, 1), (pin_pos(&ya1, 1).0, 114)),
        wire(123, pin_pos(&yb1, 1), (pin_pos(&yb1, 1).0, 114)),
        wire(124, pin_pos(&kmg_coil, 1), (pin_pos(&kmg_coil, 1).0, 114)),
        wire(125, pin_pos(&ya2, 1), (pin_pos(&ya2, 1).0, 114)),
        wire(126, pin_pos(&yb2, 1), (pin_pos(&yb2, 1).0, 114)),
        wire(127, (pin_pos(&ya1, 1).0, 114), (pin_pos(&yb2, 1).0, 114)),
        wire(128, (pin_pos(&ya1, 1).0, 114), (pin_pos(&v_neg, 0).0, 114)),
        wire(129, (pin_pos(&v_neg, 0).0, 114), pin_pos(&v_neg, 0)),
    ]);

    // Fecha chave de partida -SC
    doc.sim.get_mut(5).manual_latched = true;

    // Executa ticks passo a passo observando as 4 fases do ciclo: A+, B+, A-, B-
    let mut saw_a_plus = false;
    let mut saw_b_plus = false;
    let mut saw_a_minus = false;
    let mut saw_b_minus = false;

    for _ in 0..80 {
        step_simulation(&mut doc, 100);
        let pos_a = doc.sim.get(3).actuator_pos_permille;
        let pos_b = doc.sim.get(4).actuator_pos_permille;
        if pos_a == 1000 && pos_b == 0 {
            saw_a_plus = true;
        }
        if saw_a_plus && pos_a == 1000 && pos_b == 1000 {
            saw_b_plus = true;
        }
        if saw_b_plus && pos_a == 0 && pos_b == 1000 {
            saw_a_minus = true;
        }
        if saw_a_minus && pos_a == 0 && pos_b == 0 {
            saw_b_minus = true;
            break;
        }
    }

    assert!(saw_a_plus, "Ciclo deve atingir A+ (A=1000, B=0)");
    assert!(saw_b_plus, "Ciclo deve atingir B+ (A=1000, B=1000)");
    assert!(saw_a_minus, "Ciclo deve atingir A- (A=0, B=1000)");
    assert!(saw_b_minus, "Ciclo deve completar B- retornando a (0, 0)");
}
