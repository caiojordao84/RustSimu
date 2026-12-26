//! Ligar os botões e as janelas do Slint às funções que mudam o que está aberto.
//!
//! Cada ficheiro da folha e das janelas tem uma função `connect`, que diz o que faz cada um dos
//! seus botões com a macro [`on!`].

use std::cell::RefCell;
use std::rc::Rc;

use slint::ComponentHandle;

use crate::app::state::State;
use crate::AppWindow;

/// A janela e o estado, para dar a cada botão.
#[derive(Clone)]
pub(crate) struct Link {
    window: slint::Weak<AppWindow>,
    pub(crate) state: Rc<RefCell<State>>,
}

impl Link {
    pub(crate) fn new(ui: &AppWindow, state: Rc<RefCell<State>>) -> Self {
        let window = ui.as_weak();
        Self { window, state }
    }

    /// Corre `what` com a janela e o estado, se a janela ainda existir.
    pub(crate) fn run(&self, what: impl FnOnce(&AppWindow, &mut State)) {
        if let Some(ui) = self.window.upgrade() {
            what(&ui, &mut self.state.borrow_mut());
        }
    }
}

/// `on!(dono, link, on_evento, |ui, s, argumentos| corpo)`: liga um evento de um dos `global` da
/// janela (`ui.app()`, `ui.global::<Articles>()`…).
macro_rules! on {
    ($owner:expr, $link:expr, $event:ident, |$ui:ident, $s:ident $(, $arg:ident)*| $body:expr) => {{
        let link = $link.clone();
        $owner.$event(move |$($arg),*| link.run(|$ui, $s| { $body; }));
    }};
}
pub(crate) use on;
