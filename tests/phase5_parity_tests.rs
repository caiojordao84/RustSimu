use std::io::{BufRead, BufReader, Write};
use std::net::TcpListener;
use std::time::Duration;

use cade_simu_rs::dictionary::ConceptDictionary;
use cade_simu_rs::export::{export_to_svg, ExportOptions};
use cade_simu_rs::grid_norm::{normalize_imported_cad_to_grid, GRID_STEP};
use cade_simu_rs::io::{parse_cad_str, serialize_cad_bytes};
use cade_simu_rs::model::{MotorMode, SchematicDocument, SchematicItem, SUB_GRID_UNITS};
use cade_simu_rs::sim::arduino_serial::{
    decode_arduino_rx_frame, encode_arduino_tx_frame, ArduinoSerialWorker,
};
use cade_simu_rs::sim::io_bridge::PcSimuExchangeFrame;
use cade_simu_rs::sim::s7_tcp::{S7Client, S7ClientWorker, S7MockServer};
use cade_simu_rs::sim::step_simulation;
use cade_simu_rs::symbols::{find_symbol, symbol_catalog};

trait ItemExt {
    fn with_tag(self, tag: &str) -> Self;
}

impl ItemExt for SchematicItem {
    fn with_tag(mut self, tag: &str) -> Self {
        self.tag = tag.to_string();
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
fn phase5_catalog_256_symbols_grid_aligned_and_g03_norm() {
    let catalog = symbol_catalog();
    assert_eq!(
        catalog.len(),
        256,
        "Catalogo completo deve conter 239 + 17 (Barra 15) = 256 simbolos"
    );

    let sub = SUB_GRID_UNITS as i32;
    let dict = ConceptDictionary::build_builtin();

    let bar15_tipos: Vec<i32> = (10200..=10215).chain(std::iter::once(10220)).collect();
    assert_eq!(bar15_tipos.len(), 17);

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

    for tipo in bar15_tipos {
        assert!(find_symbol(tipo).is_some(), "Tipo {tipo} ausente");
        let c = dict
            .get_by_cade_tipo(tipo)
            .unwrap_or_else(|| panic!("Tipo {tipo} sem conceito"));
        assert_eq!(c.cade_tipo, Some(tipo));
    }

    // [G-03] Normalização de blocos complexos Barra 15 (10202, 10203, 10220) e export SVG/>9 pinos
    let mut doc = SchematicDocument::default();
    let mut logo = sym(1, 10202, 13, 19, "-PLC1");
    logo.x2 = 65;
    logo.y2 = 47;
    let mut s7 = sym(2, 10203, 100, 14, "-PLC2");
    s7.x2 = 149;
    s7.y2 = 43;
    let ard = sym(3, 10220, 181, 22, "-ARD1");
    doc.items.extend([logo, s7, ard]);

    let rep = normalize_imported_cad_to_grid(&mut doc);
    assert!(rep.items_adjusted >= 2);
    for it in &doc.items {
        assert_eq!(it.x1.rem_euclid(sub), 0);
        assert_eq!(it.y1.rem_euclid(sub), 0);
        if it.x2 != it.x1 || it.y2 != it.y1 {
            assert_eq!((it.x2 - it.x1).rem_euclid(GRID_STEP), 0);
            assert_eq!((it.y2 - it.y1).rem_euclid(GRID_STEP), 0);
        }
    }

    let svg = export_to_svg(&doc, None, ExportOptions::default());
    assert!(svg.contains("<svg"));

    let bytes = serialize_cad_bytes(&doc);
    let parsed = parse_cad_str(&String::from_utf8(bytes).expect("utf8")).expect("parse cad");
    assert_eq!(parsed.items.len(), 3);
}

#[test]
fn phase5_closed_loop_s7_1200_ladder_contactor_three_phase_motor() {
    // Malha fechada completa:
    // Botão S1 (8000) -> S7-1200 (10203) I0.0 -> Ladder [I0.0] -> -( )- Q0.0
    // -> S7-1200 Q0.0 -> Bobina -KM1 (9000) -> Contator 3P -KM1 (2001) -> Motor 3~ -M1 (1000)
    let mut doc = SchematicDocument::default();
    let v_pos = sym(1, 3008, 12, 12, "+24V");
    let v_neg = sym(2, 3009, 12, 204, "0V");
    let v_neg_top = sym(11, 3009, 45, 30, "0V");
    let src_3ph = sym(3, 3004, 150, 12, "3~");

    let s1 = sym(4, 8000, 54, 18, "-S1");
    let s7 = sym(5, 10203, 42, 48, "-PLC1");
    let km_coil = sym(6, 9000, 48, 96, "-KM1");

    // Rung Ladder em y=180 (abaixo do retorno 0V y=156, sem cruzamentos)
    let lad_in = sym(7, 10050, 24, 180, "I0.0");
    let lad_out = sym(8, 10060, 48, 180, "Q0.0");

    // Circuito de força Trifásico
    let km_pwr = sym(9, 2001, 150, 36, "-KM1");
    let motor = sym(10, 1000, 150, 66, "-M1");

    let l_plus = pin_pos(&s7, 0);
    let m_minus = pin_pos(&s7, 1);
    let i_m = pin_pos(&s7, 2);
    let i00 = pin_pos(&s7, 3);
    let l3_plus = pin_pos(&s7, 17);
    let m3_minus = pin_pos(&s7, 18);
    let q00 = pin_pos(&s7, 19);

    doc.items.extend([
        v_pos.clone(),
        v_neg.clone(),
        v_neg_top.clone(),
        src_3ph.clone(),
        s1.clone(),
        s7.clone(),
        km_coil.clone(),
        lad_in.clone(),
        lad_out.clone(),
        km_pwr.clone(),
        motor.clone(),
        // Barramento +24V vertical em x=24 (y=12..180) -> S1, L+, 3L+ e Ladder [I0.0]
        wire(100, pin_pos(&v_pos, 0), (24, 12)),
        wire(101, (24, 12), (24, 180)),
        wire(102, (24, 12), (pin_pos(&s1, 0).0, 12)),
        wire(103, (pin_pos(&s1, 0).0, 12), pin_pos(&s1, 0)),
        wire(104, pin_pos(&s1, 1), (pin_pos(&s1, 1).0, 39)),
        wire(105, (pin_pos(&s1, 1).0, 39), (i00.0, 39)),
        wire(106, (i00.0, 39), i00),
        wire(107, (24, 42), (l_plus.0, 42)),
        wire(108, (l_plus.0, 42), l_plus),
        wire(109, (24, 84), (l3_plus.0, 84)),
        wire(110, (l3_plus.0, 84), l3_plus),
        wire(111, pin_pos(&lad_in, 1), pin_pos(&lad_out, 0)),
        // Retorno 0V superior de M e 1M direto para v_neg_top em (45, 30) sem cruzar +24V
        wire(112, m_minus, pin_pos(&v_neg_top, 0)),
        wire(113, i_m, (i_m.0, 30)),
        wire(114, (i_m.0, 30), pin_pos(&v_neg_top, 0)),
        // Coletor 0V inferior (y=156 -> x=78 -> y=204 -> v_neg) para 3M, bobina -KM1 e Ladder Q0.0
        wire(115, (78, 156), (78, 204)),
        wire(116, (78, 204), pin_pos(&v_neg, 0)),
        wire(117, m3_minus, (m3_minus.0, 156)),
        wire(118, (m3_minus.0, 156), (78, 156)),
        wire(119, q00, pin_pos(&km_coil, 0)),
        wire(120, pin_pos(&km_coil, 1), (pin_pos(&km_coil, 1).0, 156)),
        wire(121, pin_pos(&lad_out, 1), (pin_pos(&lad_out, 1).0, 156)),
        // Circuito de potência trifásico: 3~ -> -KM1 (2001) -> -M1 (1000)
        wire(130, pin_pos(&src_3ph, 0), pin_pos(&km_pwr, 0)),
        wire(131, pin_pos(&src_3ph, 1), pin_pos(&km_pwr, 1)),
        wire(132, pin_pos(&src_3ph, 2), pin_pos(&km_pwr, 2)),
        wire(133, pin_pos(&km_pwr, 3), pin_pos(&motor, 0)),
        wire(134, pin_pos(&km_pwr, 4), pin_pos(&motor, 1)),
        wire(135, pin_pos(&km_pwr, 5), pin_pos(&motor, 2)),
    ]);

    // Repouso: S1 desligado -> motor parado
    step_simulation(&mut doc, 50);
    assert_eq!(doc.sim.get(5).plc_io_inputs & 1, 0);
    assert_eq!(doc.sim.get(5).plc_io_outputs & 1, 0);
    assert!(!doc.sim.get(6).active);
    assert_eq!(doc.sim.get(10).motor_dir, 0);

    // Pressiona S1: fecha I0.0 -> Ladder aciona Q0.0 -> energiza -KM1 -> Motor 3~ gira CW!
    doc.sim.get_mut(4).manual_latched = true;
    step_simulation(&mut doc, 50);
    assert_eq!(doc.sim.get(5).plc_io_inputs & 1, 1, "S7 DI I0.0 deve ligar");
    assert!(doc.sim.get(8).active, "Bobina Ladder Q0.0 deve energizar");
    assert_eq!(
        doc.sim.get(5).plc_io_outputs & 1,
        1,
        "S7 DO Q0.0 deve ligar"
    );
    assert!(
        doc.sim.get(6).active,
        "Contator -KM1 energizado pela DO Q0.0"
    );
    assert_eq!(doc.sim.get(10).motor_dir, 1, "Motor 3~ girando CW");
    assert_eq!(doc.sim.get(10).motor_mode, MotorMode::Direct);
}

#[test]
fn phase5_logo8_dry_relay_and_cursor_key() {
    let mut doc = SchematicDocument::default();
    let v_pos = sym(1, 3008, 12, 12, "+24V");
    let v_neg = sym(2, 3009, 12, 150, "0V");
    let logo = sym(3, 10202, 24, 36, "-PLC1");
    let lamp = sym(4, 9008, 30, 84, "-H1");

    // Rung: I1 (wired) AND C1 (cursor key) -> Q1
    let c_i1 = sym(5, 10050, 96, 36, "I1");
    let c_k1 = sym(6, 10050, 114, 36, "C1");
    let q1_coil = sym(7, 10060, 132, 36, "Q1");

    let p1 = pin_pos(&logo, 0);
    let p2 = pin_pos(&logo, 1);
    let i1 = pin_pos(&logo, 2);
    let q1_a = pin_pos(&logo, 10);
    let q1_b = pin_pos(&logo, 11);

    doc.items.extend([
        v_pos.clone(),
        v_neg.clone(),
        logo.clone(),
        lamp.clone(),
        c_i1.clone(),
        c_k1.clone(),
        q1_coil.clone(),
        // Alimentação +24V -> P1, I1, Q1.1 e Ladder
        wire(10, pin_pos(&v_pos, 0), (p1.0, 12)),
        wire(11, (p1.0, 12), p1),
        wire(12, (p1.0, 12), (i1.0, 12)),
        wire(13, (i1.0, 12), i1),
        wire(14, (i1.0, 12), (96, 12)),
        wire(15, (96, 12), pin_pos(&c_i1, 0)),
        wire(16, pin_pos(&c_i1, 1), pin_pos(&c_k1, 0)),
        wire(17, pin_pos(&c_k1, 1), pin_pos(&q1_coil, 0)),
        // 0V -> P2, Lamp X2 e retorno Q1_coil
        wire(18, pin_pos(&v_neg, 0), (18, 150)),
        wire(19, (18, 150), (18, 30)),
        wire(20, (18, 30), (p2.0, 30)),
        wire(21, (p2.0, 30), p2),
        wire(22, pin_pos(&v_pos, 0), (24, 12)),
        wire(23, q1_a, (12, 66)),
        // Relé seco Q1.1 (+24V) -> Q1.2 -> Lâmpada -H1 -> 0V
        wire(24, (12, 12), (12, 72)),
        wire(25, (12, 72), (q1_a.0, 72)),
        wire(26, (q1_a.0, 72), q1_a),
        wire(27, q1_b, pin_pos(&lamp, 0)),
        wire(28, pin_pos(&lamp, 1), (pin_pos(&lamp, 1).0, 150)),
        wire(29, (pin_pos(&lamp, 1).0, 150), pin_pos(&v_neg, 0)),
    ]);

    // C1 solta: lâmpada apagada
    step_simulation(&mut doc, 50);
    assert_eq!(doc.sim.get(3).plc_io_inputs & 1, 1, "LOGO! I1 ligada");
    assert!(!doc.sim.get(4).active, "Lâmpada apagada sem tecla C1");

    // Aciona cursor C1 (UP): relé seco Q1.1-Q1.2 fecha e acende -H1
    doc.sim.logo_cursor_keys = 1;
    step_simulation(&mut doc, 50);
    assert!(doc.sim.get(4).active, "Relé Q1 do LOGO! deve acender -H1");
}

#[test]
fn phase5_arduino_uno_io_directions_and_async_serial_worker() {
    // 1. Esquema com Arduino UNO: D2 (entrada) -> Ladder [D2] -> -( )- D13 (saída) -> Bobina -KM1
    let mut doc = SchematicDocument::default();
    let v_pos = sym(1, 3008, 12, 12, "+24V");
    let ard = sym(2, 10220, 24, 48, "-ARD1"); // default D0..D7=IN, D8..D13=OUT
    let km = sym(3, 9000, 72, 78, "-KM1");

    let lad_in = sym(4, 10050, 96, 12, "D2");
    let lad_out = sym(5, 10060, 120, 12, "D13");

    let d2 = pin_pos(&ard, 2);
    let d13 = pin_pos(&ard, 13);
    let gnd = pin_pos(&ard, 14);

    doc.items.extend([
        v_pos.clone(),
        ard.clone(),
        km.clone(),
        lad_in.clone(),
        lad_out.clone(),
        // D2 <- +24V
        wire(10, pin_pos(&v_pos, 0), (d2.0, 12)),
        wire(11, (d2.0, 12), d2),
        // Ladder single-rail
        wire(12, (d2.0, 12), pin_pos(&lad_in, 0)),
        wire(13, pin_pos(&lad_in, 1), pin_pos(&lad_out, 0)),
        // Saída D13 -> -KM1 -> GND sem cruzar o pino GND1 em (66, 48)
        wire(14, d13, (d13.0, 42)),
        wire(15, (d13.0, 42), (72, 42)),
        wire(16, (72, 42), pin_pos(&km, 0)),
        wire(17, pin_pos(&km, 1), (72, 96)),
        wire(18, (72, 96), (gnd.0, 96)),
        wire(19, (gnd.0, 96), gnd),
    ]);

    step_simulation(&mut doc, 50);
    assert_eq!(doc.sim.get(2).plc_io_inputs & (1 << 2), 1 << 2);
    assert_eq!(doc.sim.get(2).plc_io_outputs & (1 << 13), 1 << 13);
    assert!(doc.sim.get(3).active, "Saida D13 do Arduino energiza -KM1");

    // 2. Codec & Worker Serial Assíncrono em loopback TCP stream (sem hardware serial)
    assert_eq!(encode_arduino_tx_frame(0x3F00, 0x2000), "OUT:3F00:2000\n");
    let (in_mask, analog) = decode_arduino_rx_frame("IN:0005,512,1023,0,0,0,0").expect("rx");
    assert_eq!(in_mask, 0x0005);
    assert_eq!(analog[0], 512);
    assert_eq!(analog[1], 1023);

    let listener = TcpListener::bind("127.0.0.1:0").expect("bind loopback");
    let addr = listener.local_addr().unwrap();
    let srv_handle = std::thread::spawn(move || {
        let (mut sock, _) = listener.accept().unwrap();
        let mut r = BufReader::new(sock.try_clone().unwrap());
        let mut req = String::new();
        r.read_line(&mut req).unwrap();
        assert!(req.starts_with("OUT:3F00:2000"));
        sock.write_all(b"IN:000C,256,0,0,0,0,0\n").unwrap();
        sock.flush().unwrap();
    });

    let stream = std::net::TcpStream::connect(addr).expect("connect loopback");
    stream
        .set_read_timeout(Some(Duration::from_millis(200)))
        .ok();
    let worker = ArduinoSerialWorker::spawn_streams(stream.try_clone().unwrap(), stream, 0x3F00);
    worker.state().lock().unwrap().output_mask = 0x2000;

    std::thread::sleep(Duration::from_millis(80));
    {
        let st_arc = worker.state();
        let st = st_arc.lock().unwrap();
        assert!(st.frames_tx >= 1);
        assert!(st.frames_rx >= 1);
        assert_eq!(st.input_mask, 0x000C);
        assert_eq!(st.analog[0], 256);
    }
    worker.stop();
    let _ = srv_handle.join();
}

#[test]
fn phase5_pc_simu_bridge_and_s7_iso_on_tcp_mock_server() {
    // 1. Ponte PC_SIMU (10200 + 10201 + Ladder)
    let mut doc = SchematicDocument::default();
    let tbl_in = sym(1, 10200, 12, 12, "PC_IN");
    let tbl_out = sym(2, 10201, 48, 12, "PC_OUT");
    let v_pos = sym(3, 3008, 12, 48, "+24V");
    let c_i0 = sym(4, 10050, 24, 48, "I0.0");
    let coil_q0 = sym(5, 10060, 48, 48, "Q0.0");

    doc.items.extend([
        tbl_in,
        tbl_out,
        v_pos.clone(),
        c_i0.clone(),
        coil_q0.clone(),
        wire(10, pin_pos(&v_pos, 0), pin_pos(&c_i0, 0)),
        wire(11, pin_pos(&c_i0, 1), pin_pos(&coil_q0, 0)),
    ]);

    PcSimuExchangeFrame::decode_inputs("PCSIMU;IB0=01", &doc.items, &mut doc.sim)
        .expect("decode PC_SIMU");
    doc.sim.io_exchange_active = true;
    step_simulation(&mut doc, 30);

    let encoded = PcSimuExchangeFrame::encode_outputs(&doc.items, &doc.sim);
    assert!(encoded.contains("QB0=01"), "frame={encoded}");
    assert!(encoded.contains("Q0.0=1"), "frame={encoded}");

    // 2. Cliente S7 ISO-on-TCP + S7ClientWorker contra S7MockServer (porta local)
    let srv = S7MockServer::start([0xA5, 0x01, 0, 0, 0, 0, 0, 0]).expect("start S7MockServer");
    let addr_str = srv.addr().to_string();

    let mut client = S7Client::connect(&addr_str, 0, 1).expect("S7 ISO-on-TCP connect");
    let pe = client.read_pe(0, 2).expect("S7 read_pe");
    assert_eq!(pe, vec![0xA5, 0x01]);
    client.write_pa(0, &[0x3C, 0x09]).expect("S7 write_pa");
    assert_eq!(&srv.pa_mem.lock().unwrap()[..2], &[0x3C, 0x09]);
    drop(client);

    // Worker assíncrono não-bloqueante (respeitando `read_inputs = true`)
    *srv.pe_mem.lock().unwrap() = [0x5A, 0x0F, 0, 0, 0, 0, 0, 0];
    let worker = S7ClientWorker::spawn(addr_str, 0, 1, true);
    worker.image().lock().unwrap().pa_bytes[0] = 0x77;

    std::thread::sleep(Duration::from_millis(80));
    {
        let img_arc = worker.image();
        let img = img_arc.lock().unwrap();
        assert!(img.connected, "S7 worker conectado: {:?}", img.last_error);
        assert_eq!(img.pe_bytes[0], 0x5A);
        assert_eq!(img.pe_bytes[1], 0x0F);
    }
    assert_eq!(srv.pa_mem.lock().unwrap()[0], 0x77);
    worker.stop();
}
