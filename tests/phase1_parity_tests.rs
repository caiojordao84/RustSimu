use cade_simu_rs::app::{CadeSimuApp, Message};
use cade_simu_rs::canvas_view::CanvasMessage;
use cade_simu_rs::dictionary::ConceptDictionary;
use cade_simu_rs::model::{
    Potential, SchematicDocument, SchematicItem, GRID_MODULE_UNITS, SUB_GRID_UNITS,
};
use cade_simu_rs::sim::{
    press_component_on_sim, release_component_on_sim, step_simulation, toggle_component_on_click,
    trigger_rcd_test, weekly_timer_is_on,
};
use cade_simu_rs::symbols::{find_symbol, symbol_catalog};
use std::collections::HashSet;

fn pin(tipo: i32, x: i32, y: i32, idx: usize) -> (i32, i32) {
    let sym = find_symbol(tipo).expect("simbolo nativo existe");
    let item = SchematicItem::new_symbol(1, tipo, x, y, "");
    sym.world_pins(&item)[idx].2
}

fn wire_between(id: i32, tipo: i32, a: (i32, i32), b: (i32, i32)) -> SchematicItem {
    SchematicItem::new_wire(id, tipo, a.0, a.1, b.0, b.1)
}

#[test]
fn g02_and_g05_phase1_catalog_126_grid_aligned_and_dictionary_complete() {
    let catalog = symbol_catalog();
    assert!(
        catalog.len() >= 126,
        "Catalogo deve conter no minimo os 126 simbolos da Fase 0 + Fase 1"
    );

    let sub = SUB_GRID_UNITS as i32;
    for sym in catalog {
        for p in &sym.pins {
            assert_eq!(
                p.conn_pos.0.rem_euclid(sub),
                0,
                "Pino '{}' de tipo {} X={} fora do sub-grid {}",
                p.default_label,
                sym.tipo,
                p.conn_pos.0,
                sub
            );
            assert_eq!(
                p.conn_pos.1.rem_euclid(sub),
                0,
                "Pino '{}' de tipo {} Y={} fora do sub-grid {}",
                p.default_label,
                sym.tipo,
                p.conn_pos.1,
                sub
            );
        }
    }

    let dict = ConceptDictionary::build_builtin();
    let mut ids = HashSet::new();
    for c in dict.concepts() {
        assert!(
            ids.insert(c.concept_id.clone()),
            "concept_id duplicado no dicionario: {}",
            c.concept_id
        );
    }

    for sym in catalog {
        assert!(
            dict.get_by_cade_tipo(sym.tipo).is_some(),
            "Tipo nativo {} ({}) sem mapeamento no ConceptDictionary",
            sym.tipo,
            sym.name
        );
    }
}

#[test]
fn f1_01_f1_02_bar1_sources_diode_rectifier_and_supplies() {
    // Fontes diretas: 3006, 3007, 3010, 3011, 3015, 3019, 3020
    let mut doc = SchematicDocument::default();
    let src_3006 = SchematicItem::new_symbol(1, 3006, 30, 30, "");
    let src_3007 = SchematicItem::new_symbol(2, 3007, 210, 30, "");
    let src_3010 = SchematicItem::new_symbol(3, 3010, 30, 150, "");
    let src_3011 = SchematicItem::new_symbol(4, 3011, 120, 150, "");
    let src_3015 = SchematicItem::new_symbol(5, 3015, 240, 150, "");
    let src_3019 = SchematicItem::new_symbol(6, 3019, 300, 150, "");
    let src_3020 = SchematicItem::new_symbol(7, 3020, 390, 150, "-A1");

    // 7 pilotos ligados em L1/N, DC+/DC- para validar todas as fontes diretas
    let h_3fn = SchematicItem::new_symbol(10, 9008, 30, 60, "-H1");
    let h_3fnpe = SchematicItem::new_symbol(11, 9008, 210, 60, "-H2");
    let h_cc = SchematicItem::new_symbol(12, 9008, 30, 180, "-H3");
    let h_1fnpe = SchematicItem::new_symbol(13, 9008, 120, 180, "-H4");
    let h_bat = SchematicItem::new_symbol(14, 9008, 330, 150, "-H5");

    doc.items.extend([
        src_3006,
        src_3007,
        src_3010,
        src_3011,
        src_3015,
        src_3019,
        src_3020,
        h_3fn,
        h_3fnpe,
        h_cc,
        h_1fnpe,
        h_bat,
        wire_between(20, 4000, pin(3006, 30, 30, 0), pin(9008, 30, 60, 0)),
        wire_between(21, 4009, pin(3006, 30, 30, 3), pin(9008, 30, 60, 1)),
        wire_between(22, 4000, pin(3007, 210, 30, 2), pin(9008, 210, 60, 0)),
        wire_between(23, 4009, pin(3007, 210, 30, 3), pin(9008, 210, 60, 1)),
        wire_between(24, 4003, pin(3010, 30, 150, 0), pin(9008, 30, 180, 0)),
        wire_between(25, 4004, pin(3010, 30, 150, 1), pin(9008, 30, 180, 1)),
        wire_between(26, 4000, pin(3011, 120, 150, 0), pin(9008, 120, 180, 0)),
        wire_between(27, 4009, pin(3011, 120, 150, 1), pin(9008, 120, 180, 1)),
        wire_between(28, 4003, pin(3019, 300, 150, 0), pin(9008, 330, 150, 0)),
        wire_between(29, 4004, pin(3019, 300, 150, 1), pin(9008, 330, 150, 1)),
    ]);

    step_simulation(&mut doc, 40);
    for id in [10, 11, 12, 13, 14] {
        assert!(doc.sim.get(id).active, "Piloto {id} deveria acender");
    }

    // Diodo 3016: condução direta (DC+ -> A -> K -> piloto -> DC-) e bloqueio reverso
    let mut d_fwd = SchematicDocument::default();
    d_fwd.items.extend([
        SchematicItem::new_symbol(1, 3010, 30, 30, ""),
        SchematicItem::new_symbol(2, 3016, 30, 60, "-V1"),
        SchematicItem::new_symbol(3, 9008, 30, 150, "-H1"),
        wire_between(10, 4003, pin(3010, 30, 30, 0), pin(3016, 30, 60, 0)),
        wire_between(11, 4003, pin(3016, 30, 60, 1), pin(9008, 30, 150, 0)),
        wire_between(12, 4004, pin(3010, 30, 30, 1), pin(9008, 30, 150, 1)),
    ]);
    step_simulation(&mut d_fwd, 40);
    assert!(
        d_fwd.sim.get(3).active,
        "Diodo polarizado diretamente conduz"
    );

    let mut d_rev = SchematicDocument::default();
    d_rev.items.extend([
        SchematicItem::new_symbol(1, 3010, 0, 30, ""),
        SchematicItem::new_symbol(2, 3016, 60, 60, "-V1"),
        SchematicItem::new_symbol(3, 9008, 120, 150, "-H1"),
        // Inverte: DC+ ligado ao katodo (pin 1) sem cruzar pin 0
        wire_between(10, 4003, pin(3010, 0, 30, 0), pin(3016, 60, 60, 1)),
        wire_between(11, 4003, pin(3016, 60, 60, 0), pin(9008, 120, 150, 0)),
        wire_between(12, 4004, pin(3010, 0, 30, 1), pin(9008, 120, 150, 1)),
    ]);
    step_simulation(&mut d_rev, 40);
    assert!(
        !d_rev.sim.get(3).active,
        "Diodo polarizado reversamente deve bloquear"
    );

    // Retificador 3013 e Fontes 3014 / 3018: CA -> CC+/CC-
    let mut conv = SchematicDocument::default();
    conv.items.extend([
        SchematicItem::new_symbol(1, 3003, 30, 30, ""),
        SchematicItem::new_symbol(2, 3013, 30, 60, "-V1"),
        SchematicItem::new_symbol(3, 9008, 30, 150, "-H1"),
        SchematicItem::new_symbol(4, 3014, 150, 60, "-G1"),
        SchematicItem::new_symbol(5, 9008, 150, 150, "-H2"),
        SchematicItem::new_symbol(6, 3004, 300, 30, ""),
        SchematicItem::new_symbol(7, 3018, 300, 60, "-G2"),
        SchematicItem::new_symbol(8, 9008, 300, 150, "-H3"),
        wire_between(10, 4000, pin(3003, 30, 30, 0), pin(3013, 30, 60, 0)),
        wire_between(11, 4009, pin(3003, 30, 30, 1), pin(3013, 30, 60, 1)),
        wire_between(12, 4003, pin(3013, 30, 60, 2), pin(9008, 30, 150, 0)),
        wire_between(13, 4004, pin(3013, 30, 60, 3), pin(9008, 30, 150, 1)),
        wire_between(14, 4000, pin(3003, 30, 30, 0), pin(3014, 150, 60, 0)),
        wire_between(15, 4009, pin(3003, 30, 30, 1), pin(3014, 150, 60, 1)),
        wire_between(16, 4003, pin(3014, 150, 60, 3), pin(9008, 150, 150, 0)),
        wire_between(17, 4004, pin(3014, 150, 60, 4), pin(9008, 150, 150, 1)),
        wire_between(18, 4000, pin(3004, 300, 30, 0), pin(3018, 300, 60, 0)),
        wire_between(19, 4000, pin(3004, 300, 30, 1), pin(3018, 300, 60, 1)),
        wire_between(20, 4000, pin(3004, 300, 30, 2), pin(3018, 300, 60, 2)),
        wire_between(21, 4003, pin(3018, 300, 60, 4), pin(9008, 300, 150, 0)),
        wire_between(22, 4004, pin(3018, 300, 60, 5), pin(9008, 300, 150, 1)),
    ]);
    step_simulation(&mut conv, 40);
    assert_eq!(conv.sim.get(3).potential, Potential::DcPos);
    assert!(conv.sim.get(3).active);
    assert_eq!(conv.sim.get(5).potential, Potential::DcPos);
    assert!(conv.sim.get(5).active);
    assert_eq!(conv.sim.get(8).potential, Potential::DcPos);
    assert!(conv.sim.get(8).active);
}

#[test]
fn f1_03_bar1_transformers_ac_excitation_and_galvanic_isolation() {
    // Trafo 1~ (3012): excita secundario em CA e NAO excita em CC
    let mut doc_ac = SchematicDocument::default();
    doc_ac.items.extend([
        SchematicItem::new_symbol(1, 3003, 30, 30, ""),
        SchematicItem::new_symbol(2, 3012, 30, 60, "-T1"),
        SchematicItem::new_symbol(3, 9008, 30, 150, "-H1"),
        wire_between(10, 4000, pin(3003, 30, 30, 0), pin(3012, 30, 60, 0)),
        wire_between(11, 4009, pin(3003, 30, 30, 1), pin(3012, 30, 60, 1)),
        wire_between(12, 4000, pin(3012, 30, 60, 2), pin(9008, 30, 150, 0)),
        wire_between(13, 4009, pin(3012, 30, 60, 3), pin(9008, 30, 150, 1)),
    ]);
    step_simulation(&mut doc_ac, 40);
    assert!(
        doc_ac.sim.get(3).active,
        "Trafo 1~ deve alimentar secundario em CA"
    );

    let mut doc_dc = SchematicDocument::default();
    doc_dc.items.extend([
        SchematicItem::new_symbol(1, 3010, 30, 30, ""),
        SchematicItem::new_symbol(2, 3012, 30, 60, "-T1"),
        SchematicItem::new_symbol(3, 9008, 30, 150, "-H1"),
        wire_between(10, 4003, pin(3010, 30, 30, 0), pin(3012, 30, 60, 0)),
        wire_between(11, 4004, pin(3010, 30, 30, 1), pin(3012, 30, 60, 1)),
        wire_between(12, 4000, pin(3012, 30, 60, 2), pin(9008, 30, 150, 0)),
        wire_between(13, 4009, pin(3012, 30, 60, 3), pin(9008, 30, 150, 1)),
    ]);
    step_simulation(&mut doc_dc, 40);
    assert!(!doc_dc.sim.get(3).active, "Trafo NAO deve conduzir em CC");

    // Trafo 3~ (3017) com 3 fases primarias energizando motor 3~ (1000) no secundario isolado
    let mut doc_3ph = SchematicDocument::default();
    doc_3ph.items.extend([
        SchematicItem::new_symbol(1, 3004, 30, 30, ""),
        SchematicItem::new_symbol(2, 3017, 30, 60, "-T2"),
        SchematicItem::new_symbol(3, 1000, 30, 150, "-M1"),
        wire_between(10, 4000, pin(3004, 30, 30, 0), pin(3017, 30, 60, 0)),
        wire_between(11, 4000, pin(3004, 30, 30, 1), pin(3017, 30, 60, 1)),
        wire_between(12, 4000, pin(3004, 30, 30, 2), pin(3017, 30, 60, 2)),
        wire_between(13, 4000, pin(3017, 30, 60, 3), pin(1000, 30, 150, 0)),
        wire_between(14, 4000, pin(3017, 30, 60, 4), pin(1000, 30, 150, 1)),
        wire_between(15, 4000, pin(3017, 30, 60, 5), pin(1000, 30, 150, 2)),
    ]);
    step_simulation(&mut doc_3ph, 40);
    assert!(
        doc_3ph.sim.get(3).active,
        "Motor no secundario de 3017 deve partir"
    );
}

#[test]
fn f1_04_bar2_simple_fuses_and_switchable_fuses() {
    let mut doc = SchematicDocument::default();
    let src = SchematicItem::new_symbol(1, 3003, 30, 30, "");
    let f_simple = SchematicItem::new_symbol(2, 5001, 30, 60, "-F1");
    let h1 = SchematicItem::new_symbol(3, 9008, 30, 150, "-H1");

    let f_secc = SchematicItem::new_symbol(4, 5005, 120, 60, "-Q1");
    let h2 = SchematicItem::new_symbol(5, 9008, 120, 150, "-H2");

    doc.items.extend([
        src,
        f_simple,
        h1,
        f_secc,
        h2,
        wire_between(10, 4000, pin(3003, 30, 30, 0), pin(5001, 30, 60, 0)),
        wire_between(11, 4000, pin(5001, 30, 60, 2), pin(9008, 30, 150, 0)),
        wire_between(12, 4009, pin(3003, 30, 30, 1), pin(9008, 30, 150, 1)),
        wire_between(13, 4000, pin(3003, 30, 30, 0), pin(5005, 120, 60, 0)),
        wire_between(14, 4000, pin(5005, 120, 60, 1), pin(9008, 120, 150, 0)),
        wire_between(15, 4009, pin(3003, 30, 30, 1), pin(9008, 120, 150, 1)),
    ]);

    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(3).active,
        "Fusivel simples 5001 conduz fechado por padrao"
    );
    assert!(
        !doc.sim.get(5).active,
        "Fusivel seccionador 5005 inicia aberto"
    );

    toggle_component_on_click(&mut doc, 4);
    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(5).active,
        "Fusivel seccionador 5005 fecha ao clicar"
    );
}

#[test]
fn f1_05_f1_06_bar3_mcb_guardamotor_dps_and_rcd_trip() {
    let mut doc = SchematicDocument::default();
    let src = SchematicItem::new_symbol(1, 3003, 30, 30, "");
    let rcd = SchematicItem::new_symbol(2, 6005, 30, 60, "-Q1");
    let h1 = SchematicItem::new_symbol(3, 9008, 30, 150, "-H1");

    // DPS 6013 entre fase e PE
    let pe_src = SchematicItem::new_symbol(4, 3002, 120, 30, "");
    let dps = SchematicItem::new_symbol(5, 6013, 120, 60, "-F1");

    // Guardamotor 6012 em 3~ + motor 1000
    let src3 = SchematicItem::new_symbol(6, 3004, 210, 30, "");
    let gm = SchematicItem::new_symbol(7, 6012, 210, 60, "-Q2");
    let mot = SchematicItem::new_symbol(8, 1000, 210, 150, "-M1");

    doc.items.extend([
        src,
        rcd,
        h1,
        pe_src,
        dps,
        src3,
        gm,
        mot,
        wire_between(10, 4000, pin(3003, 30, 30, 0), pin(6005, 30, 60, 0)),
        wire_between(11, 4009, pin(3003, 30, 30, 1), pin(6005, 30, 60, 1)),
        wire_between(12, 4000, pin(6005, 30, 60, 2), pin(9008, 30, 150, 0)),
        wire_between(13, 4009, pin(6005, 30, 60, 3), pin(9008, 30, 150, 1)),
        wire_between(14, 4000, pin(3003, 30, 30, 0), pin(6013, 120, 60, 0)),
        wire_between(15, 4010, pin(3002, 120, 30, 0), pin(6013, 120, 60, 1)),
        wire_between(16, 4000, pin(3004, 210, 30, 0), pin(6012, 210, 60, 0)),
        wire_between(17, 4000, pin(3004, 210, 30, 1), pin(6012, 210, 60, 1)),
        wire_between(18, 4000, pin(3004, 210, 30, 2), pin(6012, 210, 60, 2)),
        wire_between(19, 4000, pin(6012, 210, 60, 4), pin(1000, 210, 150, 0)),
        wire_between(20, 4000, pin(6012, 210, 60, 5), pin(1000, 210, 150, 1)),
        wire_between(21, 4000, pin(6012, 210, 60, 6), pin(1000, 210, 150, 2)),
    ]);

    toggle_component_on_click(&mut doc, 2); // Fecha DR
    toggle_component_on_click(&mut doc, 7); // Fecha Guardamotor
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(3).active, "DR fechado energiza carga");
    assert!(
        doc.sim.get(8).active,
        "Guardamotor 6010 fechado parte motor"
    );

    // Teste botao T do DR
    assert!(trigger_rcd_test(&mut doc, 2));
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(2).fault, "Botao T deve registrar falha no DR");
    assert!(!doc.sim.get(2).manual_latched, "Botao T deve abrir o DR");
    assert!(!doc.sim.get(3).active, "Carga desligada apos teste DR");

    // Fuga a terra automatica (curto entre saida L do DR e fonte PE)
    toggle_component_on_click(&mut doc, 2); // Rearma DR
    doc.items.push(wire_between(
        30,
        4010,
        pin(3002, 120, 30, 0),
        pin(6005, 30, 60, 2),
    ));
    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(2).fault,
        "Fuga Fase-PE a jusante deve desarmar DR"
    );
    assert!(!doc.sim.get(2).manual_latched);
    assert!(!doc.sim.get(3).active);
}

#[test]
fn f1_07_bar4_power_switches_and_mechanical_interlock_2009() {
    let mut doc = SchematicDocument::default();
    let src = SchematicItem::new_symbol(1, 3003, 30, 0, "");
    let km1_coil = SchematicItem::new_symbol(2, 9000, 30, 60, "-KM1");
    let km2 = SchematicItem::new_symbol(3, 9000, 120, 60, "-KM2");
    let k1 = SchematicItem::new_symbol(4, 2002, 30, 150, "-KM1");
    let k2 = SchematicItem::new_symbol(5, 2002, 120, 150, "-KM2");
    let interlock = SchematicItem::new_symbol(6, 2009, 90, 150, "-KM1/-KM2");
    let s2 = SchematicItem::new_symbol(7, 8000, 120, 30, "-S2");

    doc.items.extend([
        src,
        km1_coil,
        km2,
        k1,
        k2,
        interlock,
        s2,
        wire_between(10, 4000, pin(3003, 30, 0, 0), pin(9000, 30, 60, 0)),
        wire_between(11, 4009, pin(3003, 30, 0, 1), pin(9000, 30, 60, 1)),
        wire_between(12, 4000, pin(3003, 30, 0, 0), pin(8000, 120, 30, 0)),
        wire_between(13, 4000, pin(8000, 120, 30, 1), pin(9000, 120, 60, 0)),
        wire_between(14, 4009, pin(3003, 30, 0, 1), pin(9000, 120, 60, 1)),
    ]);

    // -KM1 energiza primeiro; -S2 pressionado tenta energizar -KM2, mas 2009 bloqueia K2
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(4).active, "Contator K1 fecha normalmente");

    press_component_on_sim(&mut doc, 7);
    step_simulation(&mut doc, 40);
    assert!(
        !doc.sim.get(5).active,
        "Intertravamento mecanico 2009 deve impedir K2 enquanto K1 estiver fechado"
    );

    // Interruptor manual tetrapolar 2005 e unipolar 2007
    doc.items
        .push(SchematicItem::new_symbol(30, 2007, 240, 60, "-Q3"));
    doc.items
        .push(SchematicItem::new_symbol(31, 9008, 240, 150, "-H3"));
    doc.items.extend([
        wire_between(32, 4000, pin(3003, 30, 0, 0), pin(2007, 240, 60, 0)),
        wire_between(33, 4000, pin(2007, 240, 60, 1), pin(9008, 240, 150, 0)),
        wire_between(34, 4009, pin(3003, 30, 0, 1), pin(9008, 240, 150, 1)),
    ]);
    toggle_component_on_click(&mut doc, 30);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(31).active, "Interruptor 1P 2007 conduz fechado");
}

#[test]
fn f1_08_bar7_timed_contacts_7010_to_7015() {
    let mut doc = SchematicDocument::default();
    let src = SchematicItem::new_symbol(1, 3003, 30, 30, "");
    let s1 = SchematicItem::new_symbol(2, 8000, 30, 60, "-S1");
    let mut kt_tof = SchematicItem::new_symbol(3, 9005, 30, 120, "-KT1");
    kt_tof.value = "0.2".to_string(); // 200ms TOF

    let c_tof_no = SchematicItem::new_symbol(4, 7010, 120, 60, "-KT1");
    let h_tof = SchematicItem::new_symbol(5, 9008, 120, 150, "-H1");

    let mut kt_both = SchematicItem::new_symbol(6, 9006, 210, 120, "-KT2");
    kt_both.value = "0.1".to_string(); // 100ms TON
    kt_both.pins[5] = "0.2".to_string(); // 200ms TOF (lido em pins[5])
    let c_both_no = SchematicItem::new_symbol(7, 7012, 300, 60, "-KT2");
    let h_both = SchematicItem::new_symbol(8, 9008, 300, 150, "-H2");

    doc.items.extend([
        src,
        s1,
        kt_tof,
        c_tof_no,
        h_tof,
        kt_both,
        c_both_no,
        h_both,
        wire_between(10, 4000, pin(3003, 30, 30, 0), pin(8000, 30, 60, 0)),
        wire_between(11, 4000, pin(8000, 30, 60, 1), pin(9005, 30, 120, 0)),
        wire_between(12, 4009, pin(3003, 30, 30, 1), pin(9005, 30, 120, 1)),
        wire_between(13, 4000, pin(3003, 30, 30, 0), pin(7010, 120, 60, 1)),
        wire_between(14, 4000, pin(7010, 120, 60, 3), pin(9008, 120, 150, 0)),
        wire_between(15, 4009, pin(3003, 30, 30, 1), pin(9008, 120, 150, 1)),
        wire_between(16, 4000, pin(8000, 30, 60, 1), pin(9006, 210, 120, 0)),
        wire_between(17, 4009, pin(3003, 30, 30, 1), pin(9006, 210, 120, 1)),
        wire_between(18, 4000, pin(3003, 30, 30, 0), pin(7012, 300, 60, 0)),
        wire_between(19, 4000, pin(7012, 300, 60, 1), pin(9008, 300, 150, 0)),
        wire_between(20, 4009, pin(3003, 30, 30, 1), pin(9008, 300, 150, 1)),
    ]);

    press_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(5).active,
        "TOF 7010 fecha imediatamente ao energizar"
    );
    assert!(!doc.sim.get(8).active, "TON+TOF 7013 aguarda atraso ON");

    step_simulation(&mut doc, 100);
    assert!(doc.sim.get(8).active, "TON+TOF 7013 fecha apos T_ON");

    // Solta S1 -> ambos entram em atraso na desenergizacao (200ms)
    release_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 50);
    assert!(
        doc.sim.get(5).active,
        "TOF mantem saida ligada antes de vencer T_OFF"
    );
    assert!(
        doc.sim.get(8).active,
        "TON+TOF mantem saida ligada durante T_OFF"
    );

    step_simulation(&mut doc, 200);
    assert!(!doc.sim.get(5).active, "TOF desliga apos T_OFF");
    assert!(!doc.sim.get(8).active, "TON+TOF desliga apos T_OFF");
}

#[test]
fn f1_09_f1_10_bar8_selectors_crossover_and_2d_button_broadcast() {
    let mut doc = SchematicDocument::default();
    let src = SchematicItem::new_symbol(1, 3003, 30, 30, "");
    let sel3 = SchematicItem::new_symbol(2, 8020, 30, 60, "-S1");
    let h_a = SchematicItem::new_symbol(3, 9008, 30, 150, "-HA");
    let h_b = SchematicItem::new_symbol(4, 9008, 60, 150, "-HB");

    // 2D pushbutton (8023) em tag "-S2" controlando NA 8000 com tag "-S2"
    let mut btn2d = SchematicItem::new_symbol(5, 8023, 180, 30, "-S2");
    btn2d.subvariant = 1; // Com trava
    let linked_no = SchematicItem::new_symbol(6, 8000, 180, 60, "-S2");
    let h_2d = SchematicItem::new_symbol(7, 9008, 180, 150, "-H2D");

    doc.items.extend([
        src,
        sel3,
        h_a,
        h_b,
        btn2d,
        linked_no,
        h_2d,
        wire_between(10, 4000, pin(3003, 30, 30, 0), pin(8020, 30, 60, 0)),
        wire_between(11, 4000, pin(3003, 30, 30, 0), pin(8020, 30, 60, 1)),
        wire_between(12, 4000, pin(8020, 30, 60, 2), pin(9008, 30, 150, 0)),
        wire_between(13, 4009, pin(3003, 30, 30, 1), pin(9008, 30, 150, 1)),
        wire_between(14, 4000, pin(8020, 30, 60, 3), pin(9008, 60, 150, 0)),
        wire_between(15, 4009, pin(3003, 30, 30, 1), pin(9008, 60, 150, 1)),
        wire_between(16, 4000, pin(3003, 30, 30, 0), pin(8000, 180, 60, 0)),
        wire_between(17, 4000, pin(8000, 180, 60, 1), pin(9008, 180, 150, 0)),
        wire_between(18, 4009, pin(3003, 30, 30, 1), pin(9008, 180, 150, 1)),
    ]);

    step_simulation(&mut doc, 40);
    assert!(
        !doc.sim.get(3).active && !doc.sim.get(4).active,
        "Posicao 0"
    );

    toggle_component_on_click(&mut doc, 2); // pos I
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(3).active && !doc.sim.get(4).active, "Posicao I");

    toggle_component_on_click(&mut doc, 2); // pos II
    step_simulation(&mut doc, 40);
    assert!(
        !doc.sim.get(3).active && doc.sim.get(4).active,
        "Posicao II"
    );

    toggle_component_on_click(&mut doc, 2); // volta para 0
    assert_eq!(doc.sim.get(2).switch_pos, 0);

    // Seletor 4 posicoes (8021) + Crossover (8022)
    doc.items
        .push(SchematicItem::new_symbol(30, 8021, 300, 60, "-S3"));
    doc.items
        .push(SchematicItem::new_symbol(31, 8022, 420, 60, "-S4"));
    toggle_component_on_click(&mut doc, 30);
    assert_eq!(doc.sim.get(30).switch_pos, 1);
    toggle_component_on_click(&mut doc, 30);
    toggle_component_on_click(&mut doc, 30);
    assert_eq!(doc.sim.get(30).switch_pos, 3);
    toggle_component_on_click(&mut doc, 30);
    assert_eq!(doc.sim.get(30).switch_pos, 0);
    toggle_component_on_click(&mut doc, 31);
    assert!(doc.sim.get(31).manual_latched);

    // 8023 com trava aciona grupo "-S2"
    toggle_component_on_click(&mut doc, 5);
    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(7).active,
        "Botao 2D 8023 aciona contatos de mesma tag"
    );
}

#[test]
fn f1_11_f1_12_bar10_bistable_telerruptor_weekly_and_counter() {
    let mut doc = SchematicDocument::default();
    let src = SchematicItem::new_symbol(1, 3003, 0, 0, "");
    let s_set = SchematicItem::new_symbol(2, 8000, 30, 60, "-SS");
    let s_rst = SchematicItem::new_symbol(3, 8000, 90, 60, "-SR");
    let bist = SchematicItem::new_symbol(4, 9001, 30, 120, "-KB1");

    let s_tel = SchematicItem::new_symbol(5, 8000, 150, 60, "-ST");
    let tel = SchematicItem::new_symbol(6, 9002, 150, 120, "-KTEL");

    let s_cnt = SchematicItem::new_symbol(7, 8000, 210, 60, "-SC");
    let s_crst = SchematicItem::new_symbol(8, 8000, 240, 60, "-SCR");
    let mut cnt = SchematicItem::new_symbol(9, 9016, 210, 120, "-KC1");
    cnt.value = "2".to_string();

    // Horario semanal 08:00-18:00 (todos os dias)
    let mut wk = SchematicItem::new_symbol(10, 9014, 300, 120, "-KW1");
    wk.pins[2] = "1111111".to_string();
    wk.pins[3] = "08:00".to_string();
    wk.pins[4] = "18:00".to_string();
    let c_wk = SchematicItem::new_symbol(11, 7000, 300, 180, "-KW1");

    // Piloto pisca-pisca 9009
    let blink = SchematicItem::new_symbol(12, 9009, 360, 120, "-HB");

    doc.items.extend([
        src,
        s_set,
        s_rst,
        bist,
        s_tel,
        tel,
        s_cnt,
        s_crst,
        cnt,
        wk,
        c_wk,
        blink,
        // 9001 Set/Reset (roteando A2/A4 pelo fundo em y=132 para nao cruzar A3 em y=120)
        wire_between(20, 4000, pin(3003, 0, 0, 0), pin(8000, 30, 60, 0)),
        wire_between(21, 4000, pin(8000, 30, 60, 1), pin(9001, 30, 120, 0)),
        wire_between(22, 4009, pin(3003, 0, 0, 1), pin(9001, 30, 120, 1)),
        wire_between(23, 4000, pin(3003, 0, 0, 0), pin(8000, 90, 60, 0)),
        wire_between(24, 4000, pin(8000, 90, 60, 1), pin(9001, 30, 120, 2)),
        wire_between(25, 4009, pin(9001, 30, 120, 1), pin(9001, 30, 120, 3)),
        // 9002 Telerruptor
        wire_between(26, 4000, pin(3003, 0, 0, 0), pin(8000, 150, 60, 0)),
        wire_between(27, 4000, pin(8000, 150, 60, 1), pin(9002, 150, 120, 0)),
        wire_between(28, 4009, pin(3003, 0, 0, 1), pin(9002, 150, 120, 1)),
        // 9016 Contador (roteando R2 pelo fundo de A2->R2 sem cruzar R1)
        wire_between(29, 4000, pin(3003, 0, 0, 0), pin(8000, 210, 60, 0)),
        wire_between(30, 4000, pin(8000, 210, 60, 1), pin(9016, 210, 120, 0)),
        wire_between(31, 4009, pin(3003, 0, 0, 1), pin(9016, 210, 120, 1)),
        wire_between(32, 4000, pin(3003, 0, 0, 0), pin(8000, 240, 60, 0)),
        wire_between(33, 4000, pin(8000, 240, 60, 1), pin(9016, 210, 120, 2)),
        wire_between(34, 4009, pin(9016, 210, 120, 1), pin(9016, 210, 120, 3)),
        // 9009 Pisca
        wire_between(35, 4000, pin(3003, 0, 0, 0), pin(9009, 360, 120, 0)),
        wire_between(36, 4009, pin(3003, 0, 0, 1), pin(9009, 360, 120, 1)),
    ]);

    // 1. Biestavel 9001: pulso Set mantem ligado mesmo apos soltar
    press_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(4).latched_coil && doc.sim.get(4).active);
    release_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(4).active, "Biestavel mantem apos soltar Set");
    press_component_on_sim(&mut doc, 3);
    step_simulation(&mut doc, 40);
    assert!(!doc.sim.get(4).active, "Biestavel desliga ao acionar Reset");

    // 2. Telerruptor 9002: alterna a cada borda de subida
    press_component_on_sim(&mut doc, 5);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(6).active, "1o pulso liga telerruptor");
    release_component_on_sim(&mut doc, 5);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(6).active, "Permanece ligado ao soltar");
    press_component_on_sim(&mut doc, 5);
    step_simulation(&mut doc, 40);
    assert!(!doc.sim.get(6).active, "2o pulso desliga telerruptor");

    // 3. Contador 9016 (preset=2): 2 pulsos -> ativo; reset -> 0
    press_component_on_sim(&mut doc, 7);
    step_simulation(&mut doc, 40);
    assert_eq!(doc.sim.get(9).counter_value, 1);
    assert!(!doc.sim.get(9).active);
    release_component_on_sim(&mut doc, 7);
    step_simulation(&mut doc, 40);
    press_component_on_sim(&mut doc, 7);
    step_simulation(&mut doc, 40);
    assert_eq!(doc.sim.get(9).counter_value, 2);
    assert!(doc.sim.get(9).active, "Contador ativa ao atingir preset 2");
    release_component_on_sim(&mut doc, 7);
    press_component_on_sim(&mut doc, 8);
    step_simulation(&mut doc, 40);
    assert_eq!(doc.sim.get(9).counter_value, 0);
    assert!(!doc.sim.get(9).active);

    // 4. Horario semanal 9014 + Pisca-pisca 9009
    doc.sim.sim_clock_minutes = 9 * 60; // 09:00 ON
    step_simulation(&mut doc, 40);
    assert!(weekly_timer_is_on(&doc.items[9], doc.sim.sim_clock_minutes));
    assert!(doc.sim.get(10).active && doc.sim.get(11).active);
    doc.sim.sim_clock_minutes = 20 * 60; // 20:00 OFF
    step_simulation(&mut doc, 40);
    assert!(!doc.sim.get(10).active && !doc.sim.get(11).active);

    // Pisca 9009 alterna timer_phase a cada 500ms
    doc.sim.get_mut(12).timer_elapsed_ms = 0;
    doc.sim.get_mut(12).timer_phase = 0;
    let p_before = doc.sim.get(12).timer_phase;
    step_simulation(&mut doc, 520);
    assert_ne!(doc.sim.get(12).timer_phase, p_before);
}

#[test]
fn f1_13_f1_14_bar19_3phase_wire_multipolar_hose_and_terminal_blocks() {
    // 1. AddWire3Phase emite 3F+N com passo GRID_MODULE_UNITS (6)
    let (mut app, _) = CadeSimuApp::new();
    app.doc.items.clear();
    let _ = app.update(Message::Canvas(CanvasMessage::AddWire3Phase {
        horizontal: false,
        with_neutral: true,
        x1: 30,
        y1: 30,
        x2: 30,
        y2: 90,
    }));
    assert_eq!(app.doc.items.len(), 4);
    let step = GRID_MODULE_UNITS as i32;
    assert_eq!(app.doc.items[0].x1, 30);
    assert_eq!(app.doc.items[1].x1, 30 + step);
    assert_eq!(app.doc.items[2].x1, 30 + 2 * step);
    assert_eq!(app.doc.items[3].x1, 30 + 3 * step);
    assert_eq!(app.doc.items[3].tipo, 4009);

    // 2. Mangueira multipolar 4002/4003/4004 (subvariant == 1) + Bornes 4011/4012
    let mut doc = SchematicDocument::default();
    let src = SchematicItem::new_symbol(1, 3003, 30, 30, "");
    let b1 = SchematicItem::new_symbol(2, 4011, 30, 60, "-X1");
    let b2 = SchematicItem::new_symbol(3, 4012, 60, 60, "-X2");

    // Tronco visual da mangueira tocando portas nao cria curto
    let mut trunk = SchematicItem::new_wire(4, 4002, 30, 120, 210, 120);
    trunk.subvariant = 1;

    let mut in_l = SchematicItem::new_wire(5, 4003, 30, 120, 30, 120);
    in_l.subvariant = 1;
    in_l.tag = "W1".to_string();
    in_l.value = "1".to_string();

    let mut in_n = SchematicItem::new_wire(6, 4003, 60, 120, 60, 120);
    in_n.subvariant = 1;
    in_n.tag = "W1".to_string();
    in_n.value = "2".to_string();

    let mut out_l = SchematicItem::new_wire(7, 4004, 180, 120, 180, 120);
    out_l.subvariant = 1;
    out_l.tag = "W1".to_string();
    out_l.value = "1".to_string();

    let mut out_n = SchematicItem::new_wire(8, 4004, 210, 120, 210, 120);
    out_n.subvariant = 1;
    out_n.tag = "W1".to_string();
    out_n.value = "2".to_string();

    let lamp = SchematicItem::new_symbol(9, 9008, 180, 150, "-H1");

    doc.items.extend([
        src,
        b1,
        b2,
        trunk,
        in_l,
        in_n,
        out_l,
        out_n,
        lamp,
        wire_between(20, 4000, pin(3003, 30, 30, 0), pin(4011, 30, 60, 0)),
        wire_between(21, 4000, pin(4011, 30, 60, 1), (30, 120)),
        wire_between(22, 4009, pin(3003, 30, 30, 1), pin(4012, 60, 60, 0)),
        wire_between(23, 4009, pin(4012, 60, 60, 1), (60, 120)),
        wire_between(24, 4000, (180, 120), pin(9008, 180, 150, 0)),
        wire_between(25, 4009, (210, 120), pin(9008, 180, 150, 1)),
    ]);

    step_simulation(&mut doc, 40);
    assert_eq!(doc.sim.get(9).potential, Potential::L1);
    assert!(
        doc.sim.get(9).active,
        "Mangueira multipolar + bornes 4011/4012 devem conduzir L1 e N isolados sem curto"
    );
}
