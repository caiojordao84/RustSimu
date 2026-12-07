//! Cliente S7 ISO-on-TCP nativo em Rust (porta TCP `102` / `0x66`, RFC 1006 TPKT + COTP + S7Comm `0x32`)
//! compatível com NetToPLCsim, PLCSIM e CLPs S7-1200/S7-1500/ET-200 reais (`RE: 0x0086e470`, `0x0086f450`).

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpListener, TcpStream, ToSocketAddrs};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub const S7_TCP_PORT: u16 = 102;
const AREA_PE: u8 = 0x81; // Entradas digitais I (PE)
const AREA_PA: u8 = 0x82; // Saídas digitais Q (PA)

/// Envolve um PDU no cabeçalho TPKT (RFC 1006).
fn wrap_tpkt(payload: &[u8]) -> Vec<u8> {
    let total = 4 + payload.len();
    let mut pkt = Vec::with_capacity(total);
    pkt.push(0x03); // Version 3
    pkt.push(0x00); // Reserved
    pkt.push(((total >> 8) & 0xFF) as u8);
    pkt.push((total & 0xFF) as u8);
    pkt.extend_from_slice(payload);
    pkt
}

/// Lê um quadro TPKT completo do stream.
fn read_tpkt(stream: &mut TcpStream) -> Result<Vec<u8>, String> {
    let mut hdr = [0u8; 4];
    stream
        .read_exact(&mut hdr)
        .map_err(|e| format!("Falha ao ler cabeçalho TPKT: {e}"))?;
    if hdr[0] != 0x03 {
        return Err(format!("Versão TPKT inválida: 0x{:02X}", hdr[0]));
    }
    let total = usize::from(u16::from_be_bytes([hdr[2], hdr[3]]));
    if total < 4 {
        return Err(format!("Tamanho TPKT inválido: {total}"));
    }
    let mut body = vec![0u8; total - 4];
    stream
        .read_exact(&mut body)
        .map_err(|e| format!("Falha ao ler payload TPKT: {e}"))?;
    Ok(body)
}

/// Monta solicitação COTP CR (`0xE0`) com TSAP para `rack`/`slot`.
fn build_cotp_cr(rack: u8, slot: u8) -> Vec<u8> {
    let dst_tsap_lo = ((rack & 0x07) << 5) | (slot & 0x1F);
    let cotp = [
        0x11, // Length indicator = 17
        0xE0, // CR Connect Request
        0x00,
        0x00, // Dst ref
        0x00,
        0x01, // Src ref
        0x00, // Class 0
        0xC0,
        0x01,
        0x0A, // TPDU size 1024
        0xC1,
        0x02,
        0x01,
        0x00, // Calling TSAP
        0xC2,
        0x02,
        0x01,
        dst_tsap_lo, // Called TSAP
    ];
    wrap_tpkt(&cotp)
}

fn build_s7_setup_comm(pdu_ref: u16) -> Vec<u8> {
    let mut payload = vec![
        0x02, 0xF0, 0x80, // COTP DT (Data Transfer)
        0x32, 0x01, // S7Comm Job Request
        0x00, 0x00, // Reserved
    ];
    payload.extend_from_slice(&pdu_ref.to_be_bytes());
    payload.extend_from_slice(&8u16.to_be_bytes()); // Param len
    payload.extend_from_slice(&0u16.to_be_bytes()); // Data len
    payload.extend_from_slice(&[
        0xF0, // Setup Communication
        0x00, // Reserved
        0x00, 0x01, // Max AmQ calling
        0x00, 0x01, // Max AmQ called
        0x01, 0xE0, // PDU size 480 bytes
    ]);
    wrap_tpkt(&payload)
}

fn build_s7_read_area(pdu_ref: u16, area: u8, start_byte: u16, count: u16) -> Vec<u8> {
    let bit_addr = u32::from(start_byte) * 8;
    let mut payload = vec![
        0x02, 0xF0, 0x80, // COTP DT
        0x32, 0x01, 0x00, 0x00,
    ];
    payload.extend_from_slice(&pdu_ref.to_be_bytes());
    payload.extend_from_slice(&14u16.to_be_bytes()); // Param len
    payload.extend_from_slice(&0u16.to_be_bytes()); // Data len
    payload.extend_from_slice(&[
        0x04, // Read Var
        0x01, // Item count = 1
        0x12, 0x0A, 0x10, // S7Any spec
        0x02, // Transport size = BYTE
    ]);
    payload.extend_from_slice(&count.to_be_bytes());
    payload.extend_from_slice(&0u16.to_be_bytes()); // DB number = 0
    payload.push(area);
    payload.push(((bit_addr >> 16) & 0xFF) as u8);
    payload.push(((bit_addr >> 8) & 0xFF) as u8);
    payload.push((bit_addr & 0xFF) as u8);
    wrap_tpkt(&payload)
}

fn build_s7_write_area(pdu_ref: u16, area: u8, start_byte: u16, data: &[u8]) -> Vec<u8> {
    let count = data.len() as u16;
    let bit_addr = u32::from(start_byte) * 8;
    let data_section_len = 4 + data.len() as u16;
    let mut payload = vec![
        0x02, 0xF0, 0x80, // COTP DT
        0x32, 0x01, 0x00, 0x00,
    ];
    payload.extend_from_slice(&pdu_ref.to_be_bytes());
    payload.extend_from_slice(&14u16.to_be_bytes()); // Param len
    payload.extend_from_slice(&data_section_len.to_be_bytes());
    payload.extend_from_slice(&[
        0x05, // Write Var
        0x01, // Item count
        0x12, 0x0A, 0x10, 0x02, // BYTE
    ]);
    payload.extend_from_slice(&count.to_be_bytes());
    payload.extend_from_slice(&0u16.to_be_bytes());
    payload.push(area);
    payload.push(((bit_addr >> 16) & 0xFF) as u8);
    payload.push(((bit_addr >> 8) & 0xFF) as u8);
    payload.push((bit_addr & 0xFF) as u8);
    // Data item header
    payload.push(0x00); // Return code reserved
    payload.push(0x04); // Transport size BIT/BYTE
    payload.extend_from_slice(&(count * 8).to_be_bytes());
    payload.extend_from_slice(data);
    wrap_tpkt(&payload)
}

/// Cliente síncrono S7 ISO-on-TCP (`PE` e `PA`).
pub struct S7Client {
    stream: TcpStream,
    pdu_ref: u16,
}

impl S7Client {
    /// Conecta ao CLP S7 (`"ip:port"` ou `"ip"` usando porta padrão `102`), executando handshake COTP + S7 Setup.
    pub fn connect(addr: &str, rack: u8, slot: u8) -> Result<Self, String> {
        let target = if addr.contains(':') {
            addr.to_string()
        } else {
            format!("{}:{S7_TCP_PORT}", addr.trim())
        };
        let sock_addr = target
            .to_socket_addrs()
            .map_err(|e| format!("Endereço S7 inválido '{target}': {e}"))?
            .next()
            .ok_or_else(|| format!("Endereço '{target}' não resolvido"))?;
        let mut stream = TcpStream::connect_timeout(&sock_addr, Duration::from_millis(800))
            .map_err(|e| format!("Falha ao conectar S7 '{target}': {e}"))?;
        let _ = stream.set_read_timeout(Some(Duration::from_millis(800)));
        let _ = stream.set_write_timeout(Some(Duration::from_millis(800)));

        // 1. COTP CR -> CC
        stream
            .write_all(&build_cotp_cr(rack, slot))
            .map_err(|e| format!("Erro envio COTP CR: {e}"))?;
        let cc = read_tpkt(&mut stream)?;
        if cc.get(1) != Some(&0xD0) {
            return Err("Resposta COTP não é Connection Confirm (0xD0)".to_string());
        }

        // 2. S7 Setup Communication
        let mut client = Self { stream, pdu_ref: 1 };
        let setup_pkt = build_s7_setup_comm(client.next_ref());
        client
            .stream
            .write_all(&setup_pkt)
            .map_err(|e| format!("Erro envio S7 Setup: {e}"))?;
        let resp = read_tpkt(&mut client.stream)?;
        if resp.len() < 17 || resp[3] != 0x32 || resp[4] != 0x03 {
            return Err("Handshake S7 Setup Communication recusado".to_string());
        }
        Ok(client)
    }

    fn next_ref(&mut self) -> u16 {
        self.pdu_ref = self.pdu_ref.wrapping_add(1).max(1);
        self.pdu_ref
    }

    /// Lê bytes da área `PE` (`0x81` - Entradas I).
    pub fn read_pe(&mut self, start_byte: u16, count: u16) -> Result<Vec<u8>, String> {
        self.read_area(AREA_PE, start_byte, count)
    }

    /// Lê bytes da área `PA` (`0x82` - Saídas Q).
    pub fn read_pa(&mut self, start_byte: u16, count: u16) -> Result<Vec<u8>, String> {
        self.read_area(AREA_PA, start_byte, count)
    }

    fn read_area(&mut self, area: u8, start_byte: u16, count: u16) -> Result<Vec<u8>, String> {
        let r = self.next_ref();
        let pkt = build_s7_read_area(r, area, start_byte, count);
        self.stream
            .write_all(&pkt)
            .map_err(|e| format!("Erro envio S7 Read: {e}"))?;
        let resp = read_tpkt(&mut self.stream)?;
        if resp.len() < 21 || resp[3] != 0x32 || resp[4] != 0x03 {
            return Err("Resposta S7 Read inválida".to_string());
        }
        // Offset após COTP DT (3) + S7 Ack_Data header (12) + Read param (2) = 17
        let rc = resp[17];
        if rc != 0xFF {
            return Err(format!("S7 Read retornou erro item 0x{rc:02X}"));
        }
        let data_start = 21;
        let end = data_start + usize::from(count);
        if resp.len() < end {
            return Err("Payload S7 Read truncado".to_string());
        }
        Ok(resp[data_start..end].to_vec())
    }

    /// Escreve bytes na área `PA` (`0x82` - Saídas Q).
    pub fn write_pa(&mut self, start_byte: u16, data: &[u8]) -> Result<(), String> {
        let r = self.next_ref();
        let pkt = build_s7_write_area(r, AREA_PA, start_byte, data);
        self.stream
            .write_all(&pkt)
            .map_err(|e| format!("Erro envio S7 Write: {e}"))?;
        let resp = read_tpkt(&mut self.stream)?;
        if resp.len() < 18 || resp[3] != 0x32 || resp[4] != 0x03 {
            return Err("Resposta S7 Write inválida".to_string());
        }
        if resp[17] != 0xFF {
            return Err(format!("S7 Write retornou erro 0x{:02X}", resp[17]));
        }
        Ok(())
    }
}

/// Imagem de processo compartilhada para polling não-bloqueante em background (`S7ClientWorker`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct S7ProcessImage {
    pub pe_bytes: [u8; 4],
    pub pa_bytes: [u8; 4],
    pub read_inputs: bool,
    pub connected: bool,
    pub last_error: Option<String>,
}

/// Worker assíncrono não-bloqueante do cliente S7 ISO-on-TCP.
pub struct S7ClientWorker {
    stop_flag: Arc<AtomicBool>,
    image: Arc<Mutex<S7ProcessImage>>,
    handle: Option<JoinHandle<()>>,
}

impl S7ClientWorker {
    pub fn spawn(addr: String, rack: u8, slot: u8, read_inputs: bool) -> Self {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let image = Arc::new(Mutex::new(S7ProcessImage {
            read_inputs,
            ..Default::default()
        }));
        let stop_bg = Arc::clone(&stop_flag);
        let img_bg = Arc::clone(&image);
        let handle = thread::spawn(move || {
            let mut client = match S7Client::connect(&addr, rack, slot) {
                Ok(c) => {
                    if let Ok(mut g) = img_bg.lock() {
                        g.connected = true;
                        g.last_error = None;
                    }
                    c
                }
                Err(e) => {
                    if let Ok(mut g) = img_bg.lock() {
                        g.connected = false;
                        g.last_error = Some(e);
                    }
                    return;
                }
            };

            while !stop_bg.load(Ordering::Relaxed) {
                let (want_read, pa_out) = match img_bg.lock() {
                    Ok(g) => (g.read_inputs, g.pa_bytes),
                    Err(_) => break,
                };
                if want_read {
                    if let Ok(pe) = client.read_pe(0, 2) {
                        if let Ok(mut g) = img_bg.lock() {
                            for (i, b) in pe.into_iter().take(4).enumerate() {
                                g.pe_bytes[i] = b;
                            }
                        }
                    }
                }
                if let Err(e) = client.write_pa(0, &pa_out[..2]) {
                    if let Ok(mut g) = img_bg.lock() {
                        g.connected = false;
                        g.last_error = Some(e);
                    }
                    break;
                }
                thread::sleep(Duration::from_millis(20));
            }
        });

        Self {
            stop_flag,
            image,
            handle: Some(handle),
        }
    }

    pub fn image(&self) -> Arc<Mutex<S7ProcessImage>> {
        Arc::clone(&self.image)
    }

    pub fn stop(mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for S7ClientWorker {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

/// Servidor Mock S7 ISO-on-TCP local para testes automatizados do protocolo (`127.0.0.1:0`).
pub struct S7MockServer {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    pub pe_mem: Arc<Mutex<[u8; 8]>>,
    pub pa_mem: Arc<Mutex<[u8; 8]>>,
    handle: Option<JoinHandle<()>>,
}

impl S7MockServer {
    pub fn start(initial_pe: [u8; 8]) -> Result<Self, String> {
        let listener =
            TcpListener::bind("127.0.0.1:0").map_err(|e| format!("Bind S7MockServer: {e}"))?;
        let addr = listener.local_addr().map_err(|e| format!("{e}"))?;
        listener.set_nonblocking(true).ok();

        let stop = Arc::new(AtomicBool::new(false));
        let pe_mem = Arc::new(Mutex::new(initial_pe));
        let pa_mem = Arc::new(Mutex::new([0u8; 8]));

        let s_bg = Arc::clone(&stop);
        let pe_bg = Arc::clone(&pe_mem);
        let pa_bg = Arc::clone(&pa_mem);

        let handle = thread::spawn(move || {
            while !s_bg.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut stream, _)) => {
                        let _ = stream.set_nonblocking(false);
                        let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
                        while !s_bg.load(Ordering::Relaxed) {
                            let req = match read_tpkt(&mut stream) {
                                Ok(r) => r,
                                Err(_) => break,
                            };
                            if req.len() >= 2 && req[1] == 0xE0 {
                                // COTP CR -> CC
                                let cc = [0x06, 0xD0, 0x00, 0x01, 0x00, 0x01, 0x00];
                                if stream.write_all(&wrap_tpkt(&cc)).is_err() {
                                    break;
                                }
                            } else if req.len() >= 14 && req[3] == 0x32 {
                                let pdu_ref = [req[7], req[8]];
                                // COTP DT (3 bytes: 0..3) + S7 Job header (10 bytes: 3..13) => func em req[13]
                                let func = req[13];
                                match func {
                                    0xF0 => {
                                        let ack = vec![
                                            0x02, 0xF0, 0x80, 0x32, 0x03, 0x00, 0x00, pdu_ref[0],
                                            pdu_ref[1], 0x00, 0x08, 0x00, 0x00, 0x00, 0x00, 0xF0,
                                            0x00, 0x00, 0x01, 0x00, 0x01, 0x01, 0xE0,
                                        ];
                                        if stream.write_all(&wrap_tpkt(&ack)).is_err() {
                                            break;
                                        }
                                    }
                                    0x04 if req.len() >= 27 => {
                                        let count =
                                            usize::from(u16::from_be_bytes([req[19], req[20]]));
                                        let area = req[23];
                                        let bit_addr = (u32::from(req[24]) << 16)
                                            | (u32::from(req[25]) << 8)
                                            | u32::from(req[26]);
                                        let start = (bit_addr / 8) as usize;
                                        let mem = if area == AREA_PE {
                                            *pe_bg.lock().unwrap()
                                        } else {
                                            *pa_bg.lock().unwrap()
                                        };
                                        let mut data = vec![0u8; count];
                                        for i in 0..count {
                                            if start + i < mem.len() {
                                                data[i] = mem[start + i];
                                            }
                                        }
                                        let bit_len = (count as u16) * 8;
                                        let data_len = (4 + count) as u16;
                                        let mut ack = vec![
                                            0x02,
                                            0xF0,
                                            0x80,
                                            0x32,
                                            0x03,
                                            0x00,
                                            0x00,
                                            pdu_ref[0],
                                            pdu_ref[1],
                                            0x00,
                                            0x02,
                                            (data_len >> 8) as u8,
                                            (data_len & 0xFF) as u8,
                                            0x00,
                                            0x00,
                                            0x04,
                                            0x01,
                                            0xFF,
                                            0x04,
                                            (bit_len >> 8) as u8,
                                            (bit_len & 0xFF) as u8,
                                        ];
                                        ack.extend_from_slice(&data);
                                        if stream.write_all(&wrap_tpkt(&ack)).is_err() {
                                            break;
                                        }
                                    }
                                    0x05 if req.len() >= 31 => {
                                        let count =
                                            usize::from(u16::from_be_bytes([req[19], req[20]]));
                                        let area = req[23];
                                        let bit_addr = (u32::from(req[24]) << 16)
                                            | (u32::from(req[25]) << 8)
                                            | u32::from(req[26]);
                                        let start = (bit_addr / 8) as usize;
                                        let payload = &req[31..req.len().min(31 + count)];
                                        if area == AREA_PA {
                                            let mut mem = pa_bg.lock().unwrap();
                                            for (i, &b) in payload.iter().enumerate() {
                                                if start + i < mem.len() {
                                                    mem[start + i] = b;
                                                }
                                            }
                                        }
                                        let ack = vec![
                                            0x02, 0xF0, 0x80, 0x32, 0x03, 0x00, 0x00, pdu_ref[0],
                                            pdu_ref[1], 0x00, 0x02, 0x00, 0x01, 0x00, 0x00, 0x05,
                                            0x01, 0xFF,
                                        ];
                                        if stream.write_all(&wrap_tpkt(&ack)).is_err() {
                                            break;
                                        }
                                    }
                                    _ => break,
                                }
                            }
                        }
                    }
                    Err(ref e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(5));
                    }
                    Err(_) => break,
                }
            }
        });

        Ok(Self {
            addr,
            stop,
            pe_mem,
            pa_mem,
            handle: Some(handle),
        })
    }

    pub fn addr(&self) -> SocketAddr {
        self.addr
    }
}

impl Drop for S7MockServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}
