#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use cade_simu_rs::app::CadeSimuApp;

pub fn main() -> iced::Result {
    cade_simu_rs::recovery::install_panic_log();
    let window = iced::window::Settings {
        size: iced::Size::new(1420.0, 880.0),
        icon: cade_simu_rs::app_icon::window_icon(),
        #[cfg(target_os = "linux")]
        platform_specific: iced::window::settings::PlatformSpecific {
            // Igual ao StartupWMClass do .desktop: o ambiente associa a janela ao ícone instalado.
            application_id: "RustSimu".to_string(),
            ..Default::default()
        },
        ..Default::default()
    };
    iced::application("RustSimu", CadeSimuApp::update, CadeSimuApp::view)
        .subscription(CadeSimuApp::subscription)
        .theme(CadeSimuApp::theme)
        .window(window)
        .run_with(CadeSimuApp::launch)
}
