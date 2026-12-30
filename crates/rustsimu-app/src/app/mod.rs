//! O arranque e o que está aberto: o estado, os projetos, a recuperação, a pasta e a placa gráfica.

pub mod bundled;
#[cfg(not(any(target_os = "android", target_arch = "wasm32")))]
pub(crate) mod desktop;
pub(crate) mod engine;
pub(crate) mod files;
pub(crate) mod gpu;
pub(crate) mod language;
pub(crate) mod link;
pub(crate) mod models;
pub(crate) mod open;
pub(crate) mod pace;
#[cfg(target_os = "android")]
pub(crate) mod picker;
pub mod projects;
pub(crate) mod recover;
pub(crate) mod start;
pub(crate) mod state;
#[cfg(target_arch = "wasm32")]
pub(crate) mod web;
pub mod worker;

/// A página faz as vezes do computador: as mesmas funções, com outro interior.
#[cfg(target_arch = "wasm32")]
pub(crate) use web as desktop;

/// Um trabalho demorado, fora da vez da interface: noutra thread ou, no navegador, que não as tem,
/// um instante depois, para a mensagem de espera chegar a ver-se.
pub(crate) fn background(work: impl FnOnce() + Send + 'static) {
    #[cfg(not(target_arch = "wasm32"))]
    std::thread::spawn(work);
    #[cfg(target_arch = "wasm32")]
    slint::Timer::single_shot(std::time::Duration::from_millis(60), work);
}
