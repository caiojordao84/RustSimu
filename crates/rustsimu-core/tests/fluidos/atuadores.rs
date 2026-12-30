//! Atuadores com eletroválvula embutida e atuador linear elétrico, dos solenoides ao movimento.

use crate::bancada::Bench;
use crate::comum::{pin_pos, sym, wire};
use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::sim::step_simulation;
use rustsimu_core::symbols::config::{
    apply_native_actuator_config, parse_native_actuator_config, NativeActuatorConfig,
    NativeValveType,
};

/// Fonte de ar comprimido encostada à via 1 de um atuador com eletroválvula: sem ar ele não se move.
fn air_source(id: i32, actuator: &SchematicItem) -> SchematicItem {
    let via =
        rustsimu_core::symbols::pneu::atuadores::bornes_eletricos(actuator.tipo).expect("atuador");
    let (x, y) = pin_pos(actuator, via);
    let (_, ports) = rustsimu_core::symbols::pneu::svg_v1_classe("PPE1", false).expect("PPE1");
    let p = ports
        .iter()
        .find(|p| p.nome == "1")
        .expect("via 1 da fonte");
    let (x, y) = (x - p.x, y - p.y);
    let mut item = SchematicItem::new_wire(id, 20000, x, y, x, y);
    item.qet_type = Some("PPE1".into());
    item.symbol_id = Some("PPE1".into());
    item.concept_id = rustsimu_core::symbols::dictionary::global_concept_dictionary()
        .get_by_fluidsim_class("PPE1")
        .map(|c| c.concept_id.clone());
    item
}

#[test]
fn atuadores_com_eletrovalvula_so_se_movem_com_ar_na_via_1() {
    for tipo in [10500, 10502, 10506, 10508, 10509] {
        let mut b = Bench::new(1);
        b.part("PPE1", "F1", (300, 300));
        let id = b.native(tipo, "A1", (60, 60));
        b.native(3008, "+24V", b.port("A1", "Y1+"));
        b.native(3009, "0V", b.port("A1", "Y1-"));
        b.run(10);
        let st = b.pages[0].doc.sim.get(id);
        assert_eq!(st.actuator_pos_permille, 0, "{tipo} mexeu sem ar");
        assert_eq!(st.motor_dir, 0, "{tipo} mexeu sem ar");
        b.tube(("F1", "1"), ("A1", "1"), false);
        b.run(10);
        let st = b.pages[0].doc.sim.get(id);
        assert!(st.actuator_pos_permille > 0, "{tipo} parado com ar");
    }

    // A mola não precisa de ar: o 10501 avança sozinho, desligado.
    let mut b = Bench::new(1);
    let id = b.native(10501, "A1", (60, 60));
    b.run(10);
    assert_eq!(b.pages[0].doc.sim.get(id).actuator_pos_permille, 1000);
}

#[test]
fn atuadores_com_eletrovalvula_reed_e_vacuo() {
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

    // Pulso em Y2 (-PR) -> recua cilindro e apaga -H1. Cheia de um lado, a câmara tem de se
    // esvaziar antes de a haste arrancar.
    doc.sim.get_mut(4).manual_latched = true;
    for _ in 0..10 {
        step_simulation(&mut doc, 100);
    }
    assert_eq!(doc.sim.get(5).actuator_pos_permille, 0);
    assert!(!doc.sim.get(7).active, "Sinaleiro apaga ao recuar");

    // B) Válvula 5/3 Centro Fechado em 10502 retém curso intermediário
    let mut cfg53 = parse_native_actuator_config(&doc.items[4]);
    cfg53.valve_type = NativeValveType::Valve53Closed;
    cfg53.advance_speed_pct = 50;
    apply_native_actuator_config(&mut doc.items[4], &cfg53);
    doc.sim.get_mut(4).manual_latched = false;
    doc.sim.get_mut(3).manual_latched = true;
    for _ in 0..4 {
        step_simulation(&mut doc, 100);
    }
    // Fechada, ainda anda até o ar preso se equilibrar.
    doc.sim.get_mut(3).manual_latched = false;
    for _ in 0..20 {
        step_simulation(&mut doc, 100);
    }
    let mid = doc.sim.get(5).actuator_pos_permille;
    assert!(
        mid > 200 && mid < 800,
        "Posicao intermediaria esperada, obtido {mid}"
    );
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
    use rustsimu_core::symbols::pneu::atuadores;
    use rustsimu_core::symbols::svg_symbol::{get_parsed_svg, SvgFill, SvgShape};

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

    // Válvula 5/3C e velocidades de fábrica. O desenho vê-se em quartos de volta, onde a marca do
    // eixo tem coordenadas certas.
    for (y1, y2, sentido, quarto, marca) in [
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
        let antes = doc.sim.get(5).stepper_angle_tenths;
        step_simulation(&mut doc, 360);
        let mut st = doc.sim.get(5);
        assert_eq!(st.active, sentido != 0);
        assert_eq!(st.motor_dir, sentido);
        // O que andou, pelo lado mais curto: menos de meia volta em 360 ms.
        let andou = (st.stepper_angle_tenths - antes + 1800).rem_euclid(3600) - 1800;
        if sentido == 0 {
            let ficou = st.stepper_angle_tenths;
            step_simulation(&mut doc, 360);
            let agora = doc.sim.get(5).stepper_angle_tenths;
            assert_eq!(agora, ficou, "o ar preso trava-o");
        } else {
            let certo = andou * i32::from(sentido) > 300;
            assert!(certo, "andou {andou} para {sentido}");
        }
        st.stepper_angle_tenths = quarto;
        st.actuator_pos_permille = quarto * 1000 / 3600;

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
fn atuador_linear_eletrico_10550() {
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
        rustsimu_core::symbols::pneu::atuadores::chave(10550, true, &doc.sim.get(5)).unwrap()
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

/// Cilindro de dupla ação com válvula 5/2 de duas bobinas (-Y?1 avança, -Y?2 recua) e um fim de
/// curso de cada lado (-S?0 e -S?1).
fn cilindro_biestavel(id: i32, y: i32, letra: &str) -> SchematicItem {
    let mut item = sym(id, 10502, 240, y, &format!("-{letra}"));
    apply_native_actuator_config(
        &mut item,
        &NativeActuatorConfig {
            valve_type: NativeValveType::Valve52Bi,
            advance_speed_pct: 100,
            retract_speed_pct: 100,
            coil_advance_tag: format!("-Y{letra}1"),
            coil_retract_tag: format!("-Y{letra}2"),
            fc_retracted_tag: format!("-S{letra}0"),
            fc_extended_tag: format!("-S{letra}1"),
            fc_mid_tag: String::new(),
            mid_pos_pct: 50,
        },
    );
    item
}

#[test]
fn sequencia_a_mais_b_mais_a_menos_b_menos() {
    // Ciclo contínuo A+ B+ A- B- pelo método cascata de 2 grupos (-KM_G):
    // Grupo I (!KM_G): YA1 -> A+, depois SA1 aciona YB1 -> B+.
    // SB1 seta KM_G (selado por KM_G + SB0_NF).
    // Grupo II (KM_G): YA2 -> A-, depois SA0 aciona YB2 -> B-. Quando B=0, SB0_NF abre e reinicia.
    let mut doc = SchematicDocument::default();
    let v_pos = sym(1, 3008, 12, 12, "+24V");
    let v_neg = sym(2, 3009, 12, 180, "0V");

    // Dois cilindros 10502 dupla ação (válvula 5/2B, acoplados por tags)
    let cyl_a = cilindro_biestavel(3, 24, "A");
    let cyl_b = cilindro_biestavel(4, 96, "B");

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
