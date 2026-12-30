//! O ritmo da simulação, para um segundo dela durar um segundo, e o registo que mede a fluidez:
//! quando acaba cada imagem, quanto demora cada passo e quando chega cada comando. O registo só se faz
//! com `RUSTSIMU_TEMPOS=2`; ver `examples/fluidez.py`.

use std::cell::Cell;

use web_time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// Com `2`, as imagens seguem-se sem parar, para se ver qualquer demora.
pub(crate) fn on() -> bool {
    std::env::var("RUSTSIMU_TEMPOS").is_ok_and(|v| v == "2")
}

/// Uma linha na saída de erros: a hora em milissegundos, o que foi e quanto demorou.
pub(crate) fn note(what: &str, took: Duration) {
    if !on() {
        return;
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let ms = |d: Duration| d.as_secs_f64() * 1000.0;
    eprintln!("ritmo {:.2} {what} {:.2}", ms(now), ms(took));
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
pub(crate) struct Rhythm {
    due: Cell<Option<Instant>>,
}

impl Rhythm {
    /// Quantos passos de `tick` dar agora: um, ou dois quando já se perdeu um. Depois de uma pausa
    /// maior começa-se de novo, sem correr atrás do tempo parado.
    pub(crate) fn steps(&self, tick: Duration) -> u32 {
        self.steps_at(Instant::now(), tick)
    }

    fn steps_at(&self, now: Instant, tick: Duration) -> u32 {
        let due = (self.due.get()).filter(|due| now.saturating_duration_since(*due) < tick * 4);
        let due = due.unwrap_or(now);
        let steps = if now >= due + tick { 2 } else { 1 };
        self.due.set(Some(due + tick * steps));
        steps
    }
}

#[cfg(test)]
mod tests;
