//! O ritmo da simulação, para um segundo dela durar um segundo, e o registo que mede a fluidez:
//! quando acaba cada imagem, quanto demora cada passo e quando chega cada comando. O registo só se faz
//! com `RUSTSIMU_TEMPOS=2`, ou `?tempos=2` na página do navegador; ver `examples/fluidez.py`.

use std::cell::Cell;

use web_time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Com `2`, as imagens seguem-se sem parar, para se ver qualquer demora.
pub(crate) fn on() -> bool {
    #[cfg(target_arch = "wasm32")]
    {
        thread_local!(static ON: bool = crate::app::desktop::mede() == 2);
        ON.with(|on| *on)
    }
    #[cfg(not(target_arch = "wasm32"))]
    std::env::var("RUSTSIMU_TEMPOS").is_ok_and(|v| v == "2")
}

/// Uma linha na saída de erros, ou na consola do navegador: a hora em milissegundos, o que foi e quanto demorou.
pub(crate) fn note(what: &str, took: Duration) {
    if !on() {
        return;
    }
    // A hora do navegador só tem milissegundos: conta-se a partir da primeira, com o relógio fino.
    thread_local!(static FIRST: (SystemTime, Instant) = (SystemTime::now(), Instant::now()));
    let now = FIRST.with(|(hour, start)| *hour + start.elapsed());
    let now = now.duration_since(UNIX_EPOCH).unwrap_or_default();
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    let line = format!("ritmo {:.2} {what} {:.2}", ms(now), ms(took));
    #[cfg(target_arch = "wasm32")]
    crate::app::desktop::regista(&line);
    #[cfg(not(target_arch = "wasm32"))]
    eprintln!("{line}");
}

/// Faz `work` e regista quanto demorou.
pub(crate) fn timed<T>(what: &str, work: impl FnOnce() -> T) -> T {
    let start = Instant::now();
    let done = work();
    note(what, start.elapsed());
    done
}

/// O relógio da interface só toca entre duas imagens, sempre um pouco depois da hora. O atraso que se
/// junta recupera-se com um passo a mais.
#[derive(Default)]
pub struct Rhythm {
    due: Cell<Option<Instant>>,
}

impl Rhythm {
    /// Quantos passos de `tick` dar agora: um, ou dois quando já se perdeu um e `most` deixa. Depois
    /// de uma pausa maior começa-se de novo, sem correr atrás do tempo parado.
    pub(crate) fn steps(&self, tick: Duration, most: u32) -> u32 {
        self.steps_at(Instant::now(), tick, most)
    }

    /// Se já passa da hora do passo seguinte.
    pub(crate) fn is_late(&self) -> bool {
        self.is_late_at(Instant::now())
    }

    fn is_late_at(&self, now: Instant) -> bool {
        self.due.get().is_some_and(|due| now >= due)
    }

    fn steps_at(&self, now: Instant, tick: Duration, most: u32) -> u32 {
        let due = (self.due.get()).filter(|due| now.saturating_duration_since(*due) < tick * 4);
        let due = due.unwrap_or(now);
        let steps = if now >= due + tick { most.min(2) } else { 1 };
        self.due.set(Some(due + tick * steps));
        steps
    }
}

#[cfg(test)]
mod tests;
