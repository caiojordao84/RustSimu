use cade_simu_rs::dictionary::ConceptDictionary;
use cade_simu_rs::export::{export_to_svg, ExportOptions};
use cade_simu_rs::io::{parse_cad_str, serialize_cad_bytes};
use cade_simu_rs::model::{SchematicDocument, SchematicItem, SUB_GRID_UNITS};
use cade_simu_rs::sim::grafcet::eval_grafcet_expr;
use cade_simu_rs::sim::logic::bcd_to_7seg_mask;
use cade_simu_rs::sim::rules::toggle_component_on_click;
use cade_simu_rs::sim::step_simulation;
use cade_simu_rs::symbols::{find_symbol, symbol_catalog};

trait ItemExt {
    fn with_tag(self, tag: &str) -> Self;
    fn with_value(self, val: &str) -> Self;
}

impl ItemExt for SchematicItem {
    fn with_tag(mut self, tag: &str) -> Self {
        self.tag = tag.to_string();
        self
    }

    fn with_value(mut self, val: &str) -> Self {
        self.value = val.to_string();
        self
    }
}

fn sym(id: i32, tipo: i32, x: i32, y: i32, tag: &str) -> SchematicItem {
    find_symbol(tipo)
        .unwrap_or_else(|| panic!("Simbolo tipo {tipo} nao encontrado"))
        .instantiate(id, x, y, 0)
        .with_tag(tag)
}

fn pin_pos(item: &SchematicItem, pin_idx: usize) -> (i32, i32) {
    let def = find_symbol(item.tipo).expect("symbol def");
    def.world_pins(item)[pin_idx].2
}

fn wire(id: i32, a: (i32, i32), b: (i32, i32)) -> SchematicItem {
    SchematicItem::new_wire(id, 4000, a.0, a.1, b.0, b.1)
}

#[test]
fn phase4_catalog_239_symbols_subgrid_aligned_and_dictionary_complete() {
    let catalog = symbol_catalog();
    assert!(
        catalog.len() >= 239,
        "Catalogo deve conter no minimo 193 + 46 (Barras 12, 13, 14) = 239 simbolos"
    );

    let sub = SUB_GRID_UNITS as i32;
    let dict = ConceptDictionary::build_builtin();

    let phase4_tipos = [
        // Barra 12 (25)
        10000, 10010, 10020, 10030, 10056, 10057, 10080, 10081, 10082, 10097, 10083, 10084, 10085,
        10079, 10091, 10093, 10094, 10098, 10099, 10096, 10088, 10089, 10090, 10086, 10087,
        // Barra 13 (8)
        10050, 10051, 10052, 10053, 10092, 10060, 10061, 10062, // Barra 14 (13)
        10100, 10101, 10102, 10103, 10104, 10105, 10106, 10107, 10108, 10109, 10110, 10111, 10112,
    ];
    assert_eq!(phase4_tipos.len(), 46);

    for def in catalog {
        for p in &def.pins {
            assert_eq!(
                p.conn_pos.0.rem_euclid(sub),
                0,
                "Tipo {} pino '{}' X={} fora do sub-grid {}",
                def.tipo,
                p.default_label,
                p.conn_pos.0,
                sub
            );
            assert_eq!(
                p.conn_pos.1.rem_euclid(sub),
                0,
                "Tipo {} pino '{}' Y={} fora do sub-grid {}",
                def.tipo,
                p.default_label,
                p.conn_pos.1,
                sub
            );
        }
    }

    for tipo in phase4_tipos {
        assert!(find_symbol(tipo).is_some(), "Tipo {tipo} ausente");
        let c = dict
            .get_by_cade_tipo(tipo)
            .unwrap_or_else(|| panic!("Tipo {tipo} sem conceito no dicionario"));
        assert_eq!(c.cade_tipo, Some(tipo));
    }
}

#[test]
fn phase4_combinational_gates_inversion_chained_not_and_coil_drive() {
    let mut doc = SchematicDocument::default();
    let in_a = sym(1, 10086, 12, 12, "-IA");
    let in_b = sym(2, 10086, 12, 36, "-IB");

    // AND (10000) -> NOT1 (10056) -> NOT2 (10056) -> Visualiza (10087)
    // E saída do AND aciona bobina elétrica -KM1 (9000) ligada a 0V (3009)
    let gate_and = sym(3, 10000, 36, 24, "-G1");
    let gate_not1 = sym(4, 10056, 72, 24, "-G2");
    let gate_not2 = sym(5, 10056, 108, 24, "-G3");
    let vis = sym(6, 10087, 144, 27, "-Q1");

    let km1 = sym(7, 9000, 60, 60, "-KM1");
    let gnd = sym(8, 3009, 60, 96, "0V");

    doc.items.extend([
        in_a.clone(),
        in_b.clone(),
        gate_and.clone(),
        gate_not1.clone(),
        gate_not2.clone(),
        vis.clone(),
        km1.clone(),
        gnd.clone(),
        // A -> I1 do AND
        wire(
            20,
            pin_pos(&in_a, 0),
            (pin_pos(&in_a, 0).0, pin_pos(&gate_and, 0).1),
        ),
        wire(
            21,
            (pin_pos(&in_a, 0).0, pin_pos(&gate_and, 0).1),
            pin_pos(&gate_and, 0),
        ),
        // B -> I2 do AND
        wire(
            22,
            pin_pos(&in_b, 0),
            (pin_pos(&in_b, 0).0, pin_pos(&gate_and, 1).1),
        ),
        wire(
            23,
            (pin_pos(&in_b, 0).0, pin_pos(&gate_and, 1).1),
            pin_pos(&gate_and, 1),
        ),
        // AND.Q -> NOT1.I -> NOT1.Q -> NOT2.I -> NOT2.Q -> Visualiza
        wire(24, pin_pos(&gate_and, 2), pin_pos(&gate_not1, 0)),
        wire(25, pin_pos(&gate_not1, 1), pin_pos(&gate_not2, 0)),
        wire(26, pin_pos(&gate_not2, 1), pin_pos(&vis, 0)),
        // Derivação AND.Q -> -KM1.A1 e A2 -> 0V
        wire(
            27,
            pin_pos(&gate_and, 2),
            (pin_pos(&km1, 0).0, pin_pos(&gate_and, 2).1),
        ),
        wire(
            28,
            (pin_pos(&km1, 0).0, pin_pos(&gate_and, 2).1),
            pin_pos(&km1, 0),
        ),
        wire(29, pin_pos(&km1, 1), pin_pos(&gnd, 0)),
    ]);

    // 0 & 0 = 0 -> NOT1 = 1 -> NOT2 = 0 (zero glitch!), KM1 = OFF
    step_simulation(&mut doc, 50);
    assert!(!doc.sim.get(3).active);
    assert!(doc.sim.get(4).active, "NOT1 deve ser HIGH quando entrada=0");
    assert!(
        !doc.sim.get(5).active,
        "NOT2 deve permanecer LOW sem glitch"
    );
    assert!(!doc.sim.get(6).active);
    assert!(!doc.sim.get(7).active);

    // Liga A = 1, B = 0: AND = 0; se inverter pino I2 do AND (subvariant = 2 -> I1 && !I2) => AND = 1!
    doc.sim.get_mut(1).manual_latched = true;
    step_simulation(&mut doc, 50);
    assert!(!doc.sim.get(3).active);
    doc.items[2].subvariant = 2; // nega I2
    step_simulation(&mut doc, 50);
    assert!(
        doc.sim.get(3).active,
        "AND com I2 negado (1 && !0) deve ativar"
    );
    assert!(
        doc.sim.get(6).active,
        "Duplo NOT preserva nivel HIGH no Visualiza"
    );
    assert!(
        doc.sim.get(7).active,
        "Saida logica deve energizar contator eletrico -KM1"
    );

    // Testa OR, NAND, NOR, XOR rapidamente trocando tipo de gate_and (I1=1, I2=0, subvariant=0)
    doc.items[2].subvariant = 0;
    for (tipo, expected) in [(10010, true), (10020, true), (10030, false), (10057, true)] {
        doc.items[2].tipo = tipo;
        step_simulation(&mut doc, 50);
        assert_eq!(
            doc.sim.get(3).active,
            expected,
            "Porta tipo {tipo} com entradas (1, 0) esperava {expected}"
        );
    }
}

#[test]
fn phase4_bistable_rs_tff_and_logic_timers() {
    let mut doc = SchematicDocument::default();
    let in_s = sym(1, 10086, 12, 12, "-IS");
    let in_r = sym(2, 10086, 12, 42, "-IR");
    let ff_rs = sym(3, 10080, 36, 18, "-MRS");
    let ff_t = sym(4, 10081, 36, 60, "-MT");
    let ton = sym(5, 10082, 84, 15, "-T1").with_value("0.2");
    let tof = sym(6, 10083, 84, 45, "-T2").with_value("0.2");
    let tp = sym(7, 10097, 84, 75, "-T3").with_value("0.2");
    let clk_gen = sym(8, 10085, 84, 105, "-T4").with_value("0.1");

    doc.items.extend([
        in_s.clone(),
        in_r.clone(),
        ff_rs.clone(),
        ff_t.clone(),
        ton.clone(),
        tof.clone(),
        tp.clone(),
        clk_gen.clone(),
        wire(20, pin_pos(&in_s, 0), pin_pos(&ff_rs, 0)),
        wire(21, pin_pos(&in_r, 0), pin_pos(&ff_rs, 1)),
        wire(22, pin_pos(&in_s, 0), (30, pin_pos(&in_s, 0).1)),
        wire(23, (30, pin_pos(&in_s, 0).1), (30, pin_pos(&ff_t, 0).1)),
        wire(24, (30, pin_pos(&ff_t, 0).1), pin_pos(&ff_t, 0)),
        wire(25, pin_pos(&in_r, 0), (24, pin_pos(&in_r, 0).1)),
        wire(26, (24, pin_pos(&in_r, 0).1), (24, pin_pos(&ff_t, 1).1)),
        wire(27, (24, pin_pos(&ff_t, 1).1), pin_pos(&ff_t, 1)),
        // Temporizadores alimentados por in_s
        wire(28, pin_pos(&in_s, 0), (72, pin_pos(&in_s, 0).1)),
        wire(29, (72, pin_pos(&in_s, 0).1), (72, pin_pos(&clk_gen, 0).1)),
        wire(30, (72, pin_pos(&ton, 0).1), pin_pos(&ton, 0)),
        wire(31, (72, pin_pos(&tof, 0).1), pin_pos(&tof, 0)),
        wire(32, (72, pin_pos(&tp, 0).1), pin_pos(&tp, 0)),
        wire(33, (72, pin_pos(&clk_gen, 0).1), pin_pos(&clk_gen, 0)),
    ]);

    // Pulso Set -> RS ativa, T-FF divide (0->1), TP inicia pulso, TOF imediato, TON aguarda 200ms
    doc.sim.get_mut(1).manual_latched = true;
    step_simulation(&mut doc, 100);
    assert!(doc.sim.get(3).active, "RS setado");
    assert!(doc.sim.get(4).active, "T-FF 1a borda -> 1");
    assert!(!doc.sim.get(5).active, "TON antes de 200ms ainda 0");
    assert!(doc.sim.get(6).active, "TOF ligado com entrada 1");
    assert!(doc.sim.get(7).active, "TP ativo durante pulso 200ms");

    // Mantém entrada=1 por mais 120ms (total 220ms >= 200ms) -> TON liga, TP termina
    step_simulation(&mut doc, 120);
    assert!(doc.sim.get(5).active, "TON deve ligar apos 200ms");
    assert!(!doc.sim.get(7).active, "TP expira apos 200ms");

    // Solta S: RS mantém memória; TON zera; TOF segura por 200ms
    doc.sim.get_mut(1).manual_latched = false;
    step_simulation(&mut doc, 100);
    assert!(doc.sim.get(3).active, "RS memoriza Q=1");
    assert!(!doc.sim.get(5).active, "TON desliga quando IN=0");
    assert!(doc.sim.get(6).active, "TOF mantem saida antes de 200ms");
    step_simulation(&mut doc, 150);
    assert!(!doc.sim.get(6).active, "TOF desliga apos 200ms");

    // Novo pulso em CLK de T-FF alterna T-FF 1 -> 0; Reset limpa RS
    doc.sim.get_mut(1).manual_latched = true;
    doc.sim.get_mut(2).manual_latched = true;
    step_simulation(&mut doc, 50);
    assert!(!doc.sim.get(3).active, "RS prioridade de Reset");
    assert!(!doc.sim.get(4).active, "T-FF Reset zera Q");
}

#[test]
fn phase4_4bit_bcd_counter_decoder_7seg_display_and_cad_roundtrip() {
    let mut doc = SchematicDocument::default();
    let clk = sym(1, 10086, 12, 12, "-CLK");
    let rst = sym(2, 10086, 12, 36, "-RST");
    let cnt = sym(3, 10099, 42, 18, "-C1"); // 4-bit BCD Decade 0..9
    let dec = sym(4, 10096, 84, 18, "-DEC"); // 11 pinos!
    let disp_7seg = sym(5, 10089, 126, 18, "-H7");

    doc.items.extend([
        clk.clone(),
        rst.clone(),
        cnt.clone(),
        dec.clone(),
        disp_7seg.clone(),
        wire(20, pin_pos(&clk, 0), pin_pos(&cnt, 0)),
        wire(21, pin_pos(&rst, 0), (30, pin_pos(&rst, 0).1)),
        wire(22, (30, pin_pos(&rst, 0).1), (30, pin_pos(&cnt, 1).1)),
        wire(23, (30, pin_pos(&cnt, 1).1), pin_pos(&cnt, 1)),
    ]);

    // Liga Q0..Q3 do contador -> B0..B3 do decodificador em escada ortogonal sem cruzamentos
    for bit in 0..4 {
        let cq = pin_pos(&cnt, 2 + bit);
        let db = pin_pos(&dec, bit);
        if cq.1 == db.1 {
            doc.items.push(wire(30 + bit as i32, cq, db));
        } else {
            let x_turn = 75 - (bit as i32) * 6;
            doc.items
                .push(wire(30 + bit as i32 * 3, cq, (x_turn, cq.1)));
            doc.items
                .push(wire(31 + bit as i32 * 3, (x_turn, cq.1), (x_turn, db.1)));
            doc.items
                .push(wire(32 + bit as i32 * 3, (x_turn, db.1), db));
        }
    }
    // Liga saídas a..g (pinos 4..10) do decodificador -> pinos 0..6 do display 7 segmentos
    for seg in 0..7 {
        doc.items.push(wire(
            60 + seg as i32,
            pin_pos(&dec, 4 + seg),
            pin_pos(&disp_7seg, seg),
        ));
    }

    // Exportação SVG não deve dar panic mesmo com 11 pinos no tipo 10096
    let svg = export_to_svg(&doc, None, ExportOptions::default());
    assert!(svg.contains("<svg"));

    // Contar 0 -> 1 -> 5 -> 9 -> 0 (wrap BCD em 10 pulsos)
    step_simulation(&mut doc, 20);
    assert_eq!(doc.sim.get(3).logic_out, 0);
    assert_eq!(doc.sim.get(5).logic_out, bcd_to_7seg_mask(0));

    for step_num in 1..=10u8 {
        doc.sim.get_mut(1).manual_latched = true;
        step_simulation(&mut doc, 20);
        doc.sim.get_mut(1).manual_latched = false;
        step_simulation(&mut doc, 20);

        let expected = step_num % 10;
        assert_eq!(doc.sim.get(3).logic_out, expected);
        assert_eq!(doc.sim.get(5).logic_out, bcd_to_7seg_mask(expected));
    }

    // Preselector BCD 10090 clicado 7 vezes -> 7
    let mut doc_pre = SchematicDocument::default();
    let pre = sym(1, 10090, 24, 24, "-PRES");
    let bcd = sym(2, 10088, 60, 24, "-HPRE");
    doc_pre.items.push(pre.clone());
    doc_pre.items.push(bcd.clone());
    for bit in 0..4 {
        doc_pre.items.push(wire(
            10 + bit as i32,
            pin_pos(&pre, bit),
            pin_pos(&bcd, bit),
        ));
    }
    for _ in 0..7 {
        toggle_component_on_click(&mut doc_pre, 1);
    }
    step_simulation(&mut doc_pre, 20);
    assert_eq!(doc_pre.sim.get(2).logic_out, 7);

    // Round-trip .cad preservando tipos Barra 12..14
    let bytes = serialize_cad_bytes(&doc);
    let parsed = parse_cad_str(&String::from_utf8(bytes).expect("utf8")).expect("parse cad");
    assert!(parsed.items.iter().any(|i| i.tipo == 10096));
    assert!(parsed.items.iter().any(|i| i.tipo == 10089));
}

#[test]
fn phase4_ladder_scan_first_scan_edges_set_reset_and_coil_drive() {
    let mut doc = SchematicDocument::default();
    let rail_pos = sym(1, 3008, 12, 12, "+24V");
    let rail_neg = sym(2, 3009, 96, 12, "0V");
    let in_start = sym(3, 10086, 12, 120, "I0.0"); // botão virtual de borda ascendente
    let in_stop = sym(4, 10086, 36, 120, "I0.1"); // botão virtual de borda descendente

    // Rung 1 (y=24): First Scan (10092) -> Set M0.0 (10061) (single-rail / dual-rail)
    let c_fs = sym(5, 10092, 24, 24, "SM0.1");
    let b_set_fs = sym(6, 10061, 60, 24, "M0.0");

    // Rung 2 (y=48): [P] I0.0 (10052) -> -(S)- Q0.0 (10061)
    let c_pos = sym(7, 10052, 24, 48, "I0.0");
    let b_set_q = sym(8, 10061, 60, 48, "Q0.0");

    // Rung 3 (y=66): [N] I0.1 (10053) -> -(R)- Q0.0 (10062)
    let c_neg = sym(9, 10053, 24, 66, "I0.1");
    let b_rst_q = sym(10, 10062, 60, 66, "Q0.0");

    // Rung 4 (y=84): [ ] Q0.0 (10050) -> -( )- KM1 (10060) + contato elétrico 7000 (-KM1) -> lâmpada 9008
    let c_q = sym(11, 10050, 24, 84, "Q0.0");
    let b_km = sym(12, 10060, 60, 84, "KM1");
    let el_k = sym(13, 7000, 120, 24, "-KM1");
    let el_h = sym(14, 9008, 120, 48, "-H1");

    doc.items.extend([
        rail_pos.clone(),
        rail_neg.clone(),
        in_start,
        in_stop,
        c_fs.clone(),
        b_set_fs.clone(),
        c_pos.clone(),
        b_set_q.clone(),
        c_neg.clone(),
        b_rst_q.clone(),
        c_q.clone(),
        b_km.clone(),
        el_k.clone(),
        el_h.clone(),
        // Barramento + (x=24 de y=12 até y=84)
        wire(100, pin_pos(&rail_pos, 0), (24, 12)),
        wire(101, (24, 12), (24, 84)),
        // Barramento - (x=96 de y=12 até y=84)
        wire(102, pin_pos(&rail_neg, 0), (96, 84)),
        // Ligações horizontais dos rungs
        wire(103, pin_pos(&c_fs, 1), pin_pos(&b_set_fs, 0)),
        wire(104, pin_pos(&b_set_fs, 1), (96, 24)),
        wire(105, pin_pos(&c_pos, 1), pin_pos(&b_set_q, 0)),
        wire(106, pin_pos(&b_set_q, 1), (96, 48)),
        wire(107, pin_pos(&c_neg, 1), pin_pos(&b_rst_q, 0)),
        wire(108, pin_pos(&b_rst_q, 1), (96, 66)),
        wire(109, pin_pos(&c_q, 1), pin_pos(&b_km, 0)),
        wire(110, pin_pos(&b_km, 1), (96, 84)),
        // Circuito elétrico auxiliar (-KM1 -> -H1) sem cruzar rail_neg em (96,12)
        wire(111, pin_pos(&rail_pos, 0), (12, 6)),
        wire(112, (12, 6), (120, 6)),
        wire(113, (120, 6), pin_pos(&el_k, 0)),
        wire(114, pin_pos(&el_k, 1), pin_pos(&el_h, 0)),
        wire(115, pin_pos(&el_h, 1), (120, 72)),
        wire(116, (120, 72), (96, 72)),
    ]);

    // Tick 0: First Scan ativo -> M0.0 setado; Q0.0 ainda falso
    step_simulation(&mut doc, 20);
    assert!(doc.sim.get(5).active, "First Scan ativo no tick 0");
    assert_eq!(doc.sim.set_reset_vars.get("M0.0").copied(), Some(true));
    assert!(!doc.sim.get(14).active);

    // Tick 1: First Scan desliga automaticamente; M0.0 persiste
    step_simulation(&mut doc, 20);
    assert!(
        !doc.sim.get(5).active,
        "First Scan deve desligar apos tick 0"
    );
    assert_eq!(doc.sim.set_reset_vars.get("M0.0").copied(), Some(true));

    // Sobe I0.0 e I0.1: flanco |P| em I0.0 dispara Set Q0.0 -> KM1 -> acende -H1
    doc.sim.get_mut(3).manual_latched = true;
    doc.sim.get_mut(4).manual_latched = true;
    step_simulation(&mut doc, 20);
    assert!(
        doc.sim.get(7).active,
        "Contato |P| fecha no scan da borda de subida"
    );
    assert!(doc.sim.get(12).active, "Bobina KM1 ligada via Q0.0");
    assert!(doc.sim.get(14).active, "Lampada -H1 ligada pelo Ladder");

    // Tick seguinte com I0.0 mantido em 1: contato |P| abre, mas -(S)- mantém Q0.0 = true!
    step_simulation(&mut doc, 20);
    assert!(!doc.sim.get(7).active, "Contato |P| pulsa apenas 1 scan");
    assert!(doc.sim.get(14).active, "Set -(S)- mantem Q0.0 e -H1 ativos");

    // Cai I0.1 (1 -> 0): flanco |N| dispara Reset Q0.0 -> apaga KM1 e -H1
    doc.sim.get_mut(4).manual_latched = false;
    step_simulation(&mut doc, 20);
    assert!(
        doc.sim.get(9).active,
        "Contato |N| fecha na borda de descida"
    );
    assert!(!doc.sim.get(12).active, "KM1 desliga apos Reset Q0.0");
    assert!(!doc.sim.get(14).active, "Lampada -H1 apaga apos Reset");
}

#[test]
fn phase4_grafcet_divergences_and_or_jumps_and_action_qualifiers() {
    // Ciclo GRAFCET:
    // X0 (10100) [P: Q_INIT] --(T0: START)--> 10104 (Div E)
    //   |-- Ramo A: X1 (N: Q_A) --[NEXT]--> Action2 (D 200ms: Q_DLY)
    //   |-- Ramo B: X2 (S: Q_MEM)
    // X1, X2 --> 10105 (Conv E) --(T1: 300ms/X1)--> X3 (L 200ms: Q_LIM)
    // X3 --> 10109 (Div OU): T_ALT1 (ALT=1 -> jump L1 -> X0) vs T_ALT2 (ALT=0 -> X4)
    let mut doc = SchematicDocument::default();
    let in_start = sym(1, 10086, 12, 12, "START");
    let in_alt = sym(2, 10086, 12, 36, "ALT");

    let x0 = sym(10, 10100, 60, 12, "X0");
    let a_init = sym(11, 10103, 72, 12, "Q_INIT").with_value("P");
    let t0 = sym(12, 10102, 60, 24, "T0").with_value("START * _FAULT");
    let div_and = sym(13, 10104, 54, 42, "");

    let x1 = sym(14, 10101, 48, 54, "X1");
    let a_qa = sym(15, 10103, 60, 54, "Q_A").with_value("N");
    let a_qdly = sym(16, 10103, 78, 54, "Q_DLY").with_value("D 0.2s");

    let x2 = sym(17, 10101, 114, 54, "X2");
    let a_qmem = sym(18, 10103, 126, 54, "Q_MEM").with_value("S");

    let conv_and = sym(19, 10105, 54, 72, "");
    let t1 = sym(20, 10102, 60, 78, "T1").with_value("0.3s/X1");
    let x3 = sym(21, 10101, 60, 96, "X3");
    let a_lim = sym(22, 10103, 72, 96, "Q_LIM").with_value("L 0.2s");

    let div_or = sym(23, 10109, 54, 114, "");
    let t_alt1 = sym(24, 10102, 48, 126, "T_ALT1").with_value("ALT");
    let jump_out = sym(25, 10108, 48, 144, "L_RET");
    let jump_in = sym(26, 10107, 60, 0, "L_RET");
    let t_alt2 = sym(27, 10102, 84, 126, "T_ALT2").with_value("_ALT");
    let x4 = sym(28, 10101, 84, 144, "X4");

    doc.items.extend([
        in_start,
        in_alt,
        x0.clone(),
        a_init.clone(),
        t0.clone(),
        div_and.clone(),
        x1.clone(),
        a_qa.clone(),
        a_qdly.clone(),
        x2.clone(),
        a_qmem.clone(),
        conv_and.clone(),
        t1.clone(),
        x3.clone(),
        a_lim.clone(),
        div_or.clone(),
        t_alt1.clone(),
        jump_out.clone(),
        jump_in.clone(),
        t_alt2.clone(),
        x4.clone(),
        // Retorno jump_in -> X0.IN e X0.ACT -> a_init
        wire(100, pin_pos(&jump_in, 0), pin_pos(&x0, 0)),
        wire(101, pin_pos(&x0, 2), pin_pos(&a_init, 0)),
        wire(102, pin_pos(&x0, 1), pin_pos(&t0, 0)),
        wire(103, pin_pos(&t0, 1), pin_pos(&div_and, 0)),
        // Div E -> X1 e X2 (roteamento limpo sem cruzar outros pinos)
        wire(104, pin_pos(&div_and, 1), (48, 48)),
        wire(105, (48, 48), pin_pos(&x1, 0)),
        wire(106, pin_pos(&div_and, 2), (114, 48)),
        wire(107, (114, 48), pin_pos(&x2, 0)),
        // Ações em X1 encadeadas horizontalmente e ação em X2
        wire(108, pin_pos(&x1, 2), pin_pos(&a_qa, 0)),
        wire(109, pin_pos(&a_qa, 1), pin_pos(&a_qdly, 0)),
        wire(110, pin_pos(&x2, 2), pin_pos(&a_qmem, 0)),
        // Conv E <- X1, X2
        wire(111, pin_pos(&x1, 1), (48, 72)),
        wire(112, (48, 72), pin_pos(&conv_and, 0)),
        wire(113, pin_pos(&x2, 1), (114, 69)),
        wire(114, (114, 69), (66, 69)),
        wire(115, (66, 69), pin_pos(&conv_and, 1)),
        wire(116, pin_pos(&conv_and, 2), pin_pos(&t1, 0)),
        wire(117, pin_pos(&t1, 1), pin_pos(&x3, 0)),
        wire(118, pin_pos(&x3, 2), pin_pos(&a_lim, 0)),
        // Div OU: X3 -> T_ALT1 -> Salto L_RET vs T_ALT2 -> X4
        wire(119, pin_pos(&x3, 1), pin_pos(&div_or, 0)),
        wire(120, pin_pos(&div_or, 1), (48, 120)),
        wire(121, (48, 120), pin_pos(&t_alt1, 0)),
        wire(122, pin_pos(&t_alt1, 1), pin_pos(&jump_out, 0)),
        wire(123, pin_pos(&div_or, 2), (84, 120)),
        wire(124, (84, 120), pin_pos(&t_alt2, 0)),
        wire(125, pin_pos(&t_alt2, 1), pin_pos(&x4, 0)),
    ]);

    // Tick 0: Etapa inicial X0 ativa e ação pulso 'P' Q_INIT ativa somente no 1º tick
    step_simulation(&mut doc, 50);
    assert!(doc.sim.get(10).active, "X0 inicial deve iniciar ativo");
    assert!(doc.sim.get(11).active, "Acao P dispara na entrada de X0");
    assert!(doc.sim.logic_vars.get("Q_INIT").copied().unwrap_or(false));

    // Tick 1 (START ainda 0): X0 continua ativo, mas ação pulso 'P' desliga
    step_simulation(&mut doc, 50);
    assert!(doc.sim.get(10).active);
    assert!(!doc.sim.get(11).active, "Acao P nao permanece apos 1o tick");

    // Liga START=1 e ALT=1: X0 transiciona via Div E para X1 e X2 simultaneamente!
    doc.sim.get_mut(1).manual_latched = true;
    doc.sim.get_mut(2).manual_latched = true;
    step_simulation(&mut doc, 100);
    assert!(!doc.sim.get(10).active);
    assert!(doc.sim.get(14).active, "X1 ativo pela divergencia E");
    assert!(doc.sim.get(17).active, "X2 ativo pela divergencia E");
    assert!(doc.sim.get(15).active, "Acao N Q_A ativa");
    assert!(!doc.sim.get(16).active, "Acao D 0.2s ainda aguardando");
    assert_eq!(doc.sim.set_reset_vars.get("Q_MEM").copied(), Some(true));

    // Avança mais 200ms (total 200ms em X1): Acao D 0.2s ativa; T1 (0.3s/X1) ainda não vence
    step_simulation(&mut doc, 200);
    assert!(doc.sim.get(14).active);
    assert!(doc.sim.get(16).active, "Acao D 0.2s deve ativar aos 200ms");

    // Mais 120ms (total 320ms >= 0.3s): Conv E + T1 disparam -> X1 & X2 desativam, X3 ativa, Q_LIM ('L 0.2s') liga
    step_simulation(&mut doc, 120);
    assert!(!doc.sim.get(14).active);
    assert!(!doc.sim.get(17).active);
    assert!(
        doc.sim.get(21).active,
        "X3 deve ativar apos Conv E + 0.3s/X1"
    );
    assert!(doc.sim.get(22).active, "Acao L 0.2s liga no inicio de X3");
    assert_eq!(
        doc.sim.set_reset_vars.get("Q_MEM").copied(),
        Some(true),
        "Acao S deve permanecer memorizada mesmo apos sair de X2"
    );

    // Como ALT=1 e T_ALT1 = ALT estava true no tick seguinte, Divergencia OU + salto L_RET retornam a X0!
    doc.sim.get_mut(1).manual_latched = false; // garante que X0 nao re-dispare T0 imediatamente
    step_simulation(&mut doc, 50);
    assert!(
        doc.sim.get(10).active,
        "Salto L_RET deve reativar X0 na divergencia OU"
    );
    assert!(!doc.sim.get(21).active);

    // Teste direto do avaliador de expressões booleanas (parênteses, FP, FN, _)
    doc.sim.logic_vars.insert("A".to_string(), true);
    doc.sim.logic_vars.insert("B".to_string(), false);
    doc.sim.prev_logic_vars.insert("A".to_string(), false);
    assert!(eval_grafcet_expr("A * (_B + C)", &doc.items, &doc.sim));
    assert!(eval_grafcet_expr("FP A", &doc.items, &doc.sim));
    assert!(!eval_grafcet_expr("FN A", &doc.items, &doc.sim));
}
