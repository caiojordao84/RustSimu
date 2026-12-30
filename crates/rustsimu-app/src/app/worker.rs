//! Thread que desenha a folha, para a interface nunca esperar pelo desenho.
//!
//! Só interessa o último pedido: se chegarem vários enquanto se desenha, os do meio
//! são ignorados.

use std::sync::{Arc, Condvar, Mutex};
use web_time::{Duration, Instant};

use crate::sheet::{Frame, SheetRenderer, View};

/// Lado maior, em píxeis, da imagem da folha inteira que se vê durante os gestos.
const OVERVIEW_PIXELS: f32 = 2048.0;

/// Parte visível da folha a desenhar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Area {
    pub view: View,
    pub width: f32,
    pub height: f32,
    pub dpr: f32,
}

#[derive(Default)]
struct Request {
    /// Folha nova, com o seu tamanho em unidades do mundo; `None` se não mudou.
    sheet: Option<(String, (f32, f32))>,
    area: Option<Area>,
    closed: bool,
}

/// O que a thread devolve.
pub enum Drawn {
    /// A parte visível, nítida, e quanto demorou.
    Visible(Frame, Area, Duration),
    /// A folha inteira, para mover e esticar durante os gestos.
    Overview(Frame),
}

type Shared = Arc<(Mutex<Request>, Condvar)>;

pub struct Worker {
    shared: Shared,
}

impl Worker {
    /// `deliver` é chamada na thread do desenho.
    pub fn new(deliver: impl Fn(Drawn) + Send + 'static) -> Self {
        let shared: Shared = Arc::default();
        let inner = shared.clone();
        // O navegador não tem threads, e lá a folha é sempre da placa gráfica.
        #[cfg(target_arch = "wasm32")]
        let _ = move || run(&inner, deliver);
        #[cfg(not(target_arch = "wasm32"))]
        std::thread::Builder::new()
            .name("folha".into())
            .spawn(move || run(&inner, deliver))
            .expect("thread do desenho");
        Self { shared }
    }

    pub fn request(&self, sheet: Option<(String, (f32, f32))>, area: Area) {
        let (lock, ready) = &*self.shared;
        let mut request = lock.lock().unwrap();
        if sheet.is_some() {
            request.sheet = sheet;
        }
        request.area = Some(area);
        ready.notify_one();
    }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let (lock, ready) = &*self.shared;
        if let Ok(mut request) = lock.lock() {
            request.closed = true;
        }
        ready.notify_one();
    }
}

fn run(shared: &Shared, deliver: impl Fn(Drawn)) {
    let (lock, ready) = &**shared;
    let mut renderer = SheetRenderer::new();
    // Folha cuja imagem inteira ainda falta desenhar.
    let mut overview: Option<(f32, f32)> = None;
    loop {
        let (sheet, area) = {
            let mut request = lock.lock().unwrap();
            while request.area.is_none() && overview.is_none() && !request.closed {
                request = ready.wait(request).unwrap();
            }
            if request.closed {
                return;
            }
            (request.sheet.take(), request.area.take())
        };
        if let Some(area) = area {
            let started = Instant::now();
            if let Some((svg, size)) = sheet {
                renderer.set_svg(&svg);
                overview = Some(size);
            }
            if let Some(f) = renderer.render(area.view, area.width, area.height, area.dpr) {
                deliver(Drawn::Visible(f, area, started.elapsed()));
            }
        } else if let Some((w, h)) = overview.take() {
            // Nada mais urgente: atualiza a folha inteira.
            let zoom = OVERVIEW_PIXELS / w.max(h);
            let view = View {
                zoom,
                ..Default::default()
            };
            if let Some(f) = renderer.render(view, w * zoom, h * zoom, 1.0) {
                deliver(Drawn::Overview(f));
            }
        }
    }
}

#[cfg(test)]
mod tests;
