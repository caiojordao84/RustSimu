//! A simulação de um projeto pesado noutra thread, para as imagens não esperarem por ela.
//!
//! A interface fica com as folhas como estavam no passo anterior até chegar o resultado. Quem vai mexer
//! na simulação (um botão, um aparelho) pede primeiro o que falta, com [`State::settle`]: assim nada se
//! perde nem se troca de ordem. Um projeto pequeno corre na vez da interface, como numa página do
//! navegador, que não tem threads.

use std::sync::mpsc::{channel, Receiver, Sender};

use rustsimu_core::model::{ProjectPage, SimState};
use rustsimu_core::sim;
use web_time::{Duration, Instant};

use crate::app::pace;
use crate::app::state::State;

/// A partir daqui um passo já se nota nas imagens.
const HEAVY: Duration = Duration::from_millis(3);
/// Abaixo disto volta para a vez da interface.
const LIGHT: Duration = Duration::from_millis(1);
/// O que fica para desenhar e para ouvir quem usa, depois de um passo que demorou mais do que o
/// ritmo dele. São duas ou três imagens.
const BREATH: Duration = Duration::from_millis(40);
/// Quanto se espera por uma imagem: com a página escondida não vem nenhuma.
const UNSEEN: Duration = Duration::from_millis(60);

/// O que se pede à thread.
struct Job {
    /// As folhas, se as que ela tem já não servem.
    pages: Option<Vec<ProjectPage>>,
    active: usize,
    all: bool,
    dt_ms: u64,
    steps: u32,
}

/// As folhas depois dos passos, e quanto demorou cada um.
type Done = (Vec<SimState>, Duration);

type Notify = Box<dyn Fn() + Send>;

#[derive(Default)]
pub struct Engine {
    thread: Option<(Sender<Job>, Receiver<Done>)>,
    /// Há um pedido por entregar.
    busy: bool,
    /// A thread tem as folhas como estão na interface.
    fresh: bool,
    heavy: bool,
    /// Na vez da interface, um passo já demora mais do que o ritmo: até quando se espera pelo
    /// seguinte. Sem isto os passos encadeiam-se, e a janela deixa de responder.
    breath: Option<Instant>,
    /// Na vez da interface, um passo leva mais de metade do ritmo: só se dá um de cada vez.
    slow: bool,
    /// Quando acabou o último passo demorado, se ainda não se desenhou.
    unseen: Option<Instant>,
    pub(crate) rhythm: pace::Rhythm,
}

impl Engine {
    pub fn is_busy(&self) -> bool {
        self.busy
    }

    /// Ainda é a vez das imagens.
    pub fn is_breathing(&self) -> bool {
        self.breath.is_some_and(|until| Instant::now() < until)
    }

    /// O último passo demorado ainda não se viu: outro a seguir atrasava a imagem.
    pub fn is_unseen(&self) -> bool {
        self.unseen.is_some_and(|since| since.elapsed() < UNSEEN)
    }

    /// Saiu uma imagem. Diz se havia um passo à espera dela.
    pub fn seen(&mut self) -> bool {
        self.unseen.take().is_some()
    }

    /// Quantos passos se podem dar de seguida.
    pub fn most(&self) -> u32 {
        if self.slow {
            1
        } else {
            2
        }
    }

    /// Quantos passos dar na vez da interface: quem não acompanha o tempo não corre atrás dele.
    fn here(&self, steps: u32) -> u32 {
        if self.breath.is_some() {
            steps.min(1)
        } else {
            steps
        }
    }

    /// Um passo na vez da interface demorou `step`, com o ritmo a pedir um a cada `tick`.
    fn took_here(&mut self, step: Duration, tick: Duration) {
        self.breath = (step > tick).then(|| Instant::now() + BREATH);
        self.slow = step * 2 > tick;
        self.unseen = self.slow.then(Instant::now);
        self.took(step);
    }

    fn took(&mut self, step: Duration) {
        let limit = if self.heavy { LIGHT } else { HEAVY };
        self.heavy = step > limit && !cfg!(target_arch = "wasm32");
    }

    /// Larga o que estiver a fazer: a simulação parou ou recomeça.
    pub fn forget(&mut self) {
        *self = Self::default();
    }

    fn begin(&mut self, mut job: Job, pages: &[ProjectPage], notify: impl FnOnce() -> Notify) {
        if !self.fresh {
            job.pages = Some(pages.to_vec());
        }
        let thread = self.thread.get_or_insert_with(|| start(notify()));
        self.busy = thread.0.send(job).is_ok();
        self.fresh = self.busy;
        self.heavy &= self.busy;
    }

    /// Põe nas folhas o resultado do que se pediu. Sem `wait`, só se já cá estiver.
    fn finish(&mut self, pages: &mut [ProjectPage], wait: bool) -> bool {
        let Some((_, results)) = self.thread.as_ref().filter(|_| self.busy) else {
            return false;
        };
        let done = if wait {
            results.recv().ok()
        } else {
            match results.try_recv() {
                Err(std::sync::mpsc::TryRecvError::Empty) => return false,
                done => done.ok(),
            }
        };
        self.busy = false;
        let Some((sims, step)) = done else {
            // A thread acabou mal: continua-se na vez da interface.
            self.forget();
            return false;
        };
        for (page, sim) in pages.iter_mut().zip(sims) {
            page.doc.sim = sim;
        }
        self.took(step);
        true
    }
}

fn start(notify: Notify) -> (Sender<Job>, Receiver<Done>) {
    let (jobs, asked) = channel::<Job>();
    let (results, done) = channel::<Done>();
    let work = move || {
        let mut pages = Vec::new();
        for job in asked {
            if let Some(new) = job.pages {
                pages = new;
            }
            let start = Instant::now();
            for _ in 0..job.steps {
                pace::timed("passo", || {
                    sim::step_project(&mut pages, job.active, job.all, job.dt_ms)
                });
            }
            let step = start.elapsed() / job.steps.max(1);
            let sims = pages.iter().map(|page| page.doc.sim.clone()).collect();
            if results.send((sims, step)).is_err() {
                return;
            }
            notify();
        }
    };
    #[cfg(not(target_arch = "wasm32"))]
    drop(
        std::thread::Builder::new()
            .name("simulação".into())
            .spawn(work),
    );
    #[cfg(target_arch = "wasm32")]
    drop(work);
    (jobs, done)
}

impl State {
    /// O tempo passa: `steps` passos do ritmo da folha. Diz se já se veem; se não, `notify` avisa
    /// quando for a vez de [`State::arrived`].
    pub fn advance(&mut self, steps: u32, notify: impl FnOnce() -> Notify) -> bool {
        let dt_ms = self.tick_ms();
        if self.engine.heavy {
            let job = Job {
                pages: None,
                active: self.editor.active,
                all: self.sim_all_pages,
                dt_ms,
                steps,
            };
            self.engine.begin(job, &self.editor.pages, notify);
            if self.engine.busy {
                return false;
            }
        }
        let steps = self.engine.here(steps);
        let start = Instant::now();
        for _ in 0..steps {
            pace::timed("passo", || self.step(dt_ms));
        }
        let step = start.elapsed() / steps.max(1);
        self.engine.took_here(step, Duration::from_millis(dt_ms));
        true
    }

    /// A thread avisou: diz se havia mesmo um resultado para mostrar.
    pub fn arrived(&mut self) -> bool {
        self.engine.finish(&mut self.editor.pages, false)
    }

    /// Espera pelo passo que estiver a meio. Depois disto pode mexer-se na simulação.
    pub fn settle(&mut self) {
        self.engine.finish(&mut self.editor.pages, true);
        self.engine.fresh = false;
    }
}

#[cfg(test)]
mod tests;
