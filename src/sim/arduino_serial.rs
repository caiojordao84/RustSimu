//! Comunicação Serial Assíncrona para Arduino UNO (`10220`, `9600` / `19200` baud, `8E1`)
//! (`RE: 0x008706c0` + `0x00871660`).

use std::io::{BufRead, BufReader, Read, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Configuração serial de uma placa Arduino UNO (`DLG 278` / `EDITAR_ARDUINO.cpp`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ArduinoSerialConfig {
    pub port_name: String,
    pub baud_rate: u32,
    pub parity_even_8e1: bool,
    pub dir_mask: u16,
    pub connect_on_sim: bool,
}

impl Default for ArduinoSerialConfig {
    fn default() -> Self {
        Self {
            port_name: "/dev/ttyUSB0".to_string(),
            baud_rate: 9600,
            parity_even_8e1: true,
            dir_mask: 0x3F00,
            connect_on_sim: false,
        }
    }
}

/// Estado vivo sincronizado pela thread serial não-bloqueante do Arduino UNO.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ArduinoSerialState {
    pub dir_mask: u16,
    pub output_mask: u16,
    pub input_mask: u16,
    pub analog: [u16; 6],
    pub frames_tx: u64,
    pub frames_rx: u64,
}

/// Codifica quadro de saída TX para o firmware do Arduino UNO (`OUT:<DIR4>:<OUT4>\n`).
pub fn encode_arduino_tx_frame(dir_mask: u16, out_mask: u16) -> String {
    format!("OUT:{:04X}:{:04X}\n", dir_mask & 0x3FFF, out_mask & 0x3FFF)
}

/// Decodifica quadro de entrada RX recebido do Arduino UNO (`IN:<HEX4>[,A0..A5]`).
pub fn decode_arduino_rx_frame(line: &str) -> Option<(u16, [u16; 6])> {
    let body = line.trim().strip_prefix("IN:")?;
    let mut parts = body.split(',');
    let hex_in = parts.next()?.trim();
    let in_mask = u16::from_str_radix(hex_in, 16).ok()? & 0x3FFF;
    let mut analog = [0u16; 6];
    for (slot, part) in analog.iter_mut().zip(parts) {
        if let Ok(v) = part.trim().parse::<u16>() {
            *slot = v.min(1023);
        }
    }
    Some((in_mask, analog))
}

/// Worker assíncrono em thread dedicada para troca de frames sem bloquear a UI.
pub struct ArduinoSerialWorker {
    stop_flag: Arc<AtomicBool>,
    state: Arc<Mutex<ArduinoSerialState>>,
    handle: Option<JoinHandle<()>>,
}

impl ArduinoSerialWorker {
    /// Inicia worker sobre qualquer par de streams (`Read + Write`), permitindo testes em loopback sem hardware.
    pub fn spawn_streams<R, W>(mut reader: R, mut writer: W, dir_mask: u16) -> Self
    where
        R: Read + Send + 'static,
        W: Write + Send + 'static,
    {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let state = Arc::new(Mutex::new(ArduinoSerialState {
            dir_mask,
            ..Default::default()
        }));
        let stop_bg = Arc::clone(&stop_flag);
        let st_bg = Arc::clone(&state);

        let handle = thread::spawn(move || {
            let mut buf_reader = BufReader::new(&mut reader);
            let mut line = String::new();
            while !stop_bg.load(Ordering::Relaxed) {
                let (dir, out) = match st_bg.lock() {
                    Ok(g) => (g.dir_mask, g.output_mask),
                    Err(_) => break,
                };
                let tx = encode_arduino_tx_frame(dir, out);
                if writer.write_all(tx.as_bytes()).is_err() || writer.flush().is_err() {
                    break;
                }
                if let Ok(mut g) = st_bg.lock() {
                    g.frames_tx = g.frames_tx.saturating_add(1);
                }

                line.clear();
                match buf_reader.read_line(&mut line) {
                    Ok(0) => break,
                    Ok(_) => {
                        if let Some((in_mask, analog)) = decode_arduino_rx_frame(&line) {
                            if let Ok(mut g) = st_bg.lock() {
                                g.input_mask = in_mask;
                                g.analog = analog;
                                g.frames_rx = g.frames_rx.saturating_add(1);
                            }
                        }
                    }
                    Err(ref e)
                        if matches!(
                            e.kind(),
                            std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                        ) => {}
                    Err(_) => break,
                }
                thread::sleep(Duration::from_millis(10));
            }
        });

        Self {
            stop_flag,
            state,
            handle: Some(handle),
        }
    }

    pub fn state(&self) -> Arc<Mutex<ArduinoSerialState>> {
        Arc::clone(&self.state)
    }

    pub fn stop(mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}

impl Drop for ArduinoSerialWorker {
    fn drop(&mut self) {
        self.stop_flag.store(true, Ordering::Relaxed);
        if let Some(h) = self.handle.take() {
            let _ = h.join();
        }
    }
}
