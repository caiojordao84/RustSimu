//! Fontes, retificadores, transformadores e condutores.

use crate::comum::{pin, wire_between};
use rustsimu_core::model::{Potential, SchematicDocument, SchematicItem};
use rustsimu_core::sim::step_simulation;

#[test]
fn fontes_diodo_e_retificadores() {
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
fn transformador_so_trabalha_em_alternada_e_isola() {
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
    // Ao ligar, o secundário dá um impulso; assente a corrente do primário, não dá nada.
    for _ in 0..50 {
        step_simulation(&mut doc_dc, 40);
    }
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
fn mangueira_multipolar_e_bornes_nao_fazem_curto() {
    // Mangueira multipolar 4002/4003/4004 (subvariant == 1) + Bornes 4011/4012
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
