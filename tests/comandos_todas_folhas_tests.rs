//! Em simulação, o painel de comandos mostra e aciona as peças de todas as folhas.

use cade_simu_rs::model::{ProjectPage, SchematicDocument, SchematicItem};
use cade_simu_rs::ui::sim_panel::sheet_commands;
use cade_simu_rs::{CadeSimuApp, Message};

const BOTAO_NA: i32 = 8000;
const COMUTADOR_NA: i32 = 8010;

fn folha(id: usize, pecas: &[(i32, i32, &str)]) -> ProjectPage {
    let mut doc = SchematicDocument::default();
    for &(item, tipo, tag) in pecas {
        doc.items
            .push(SchematicItem::new_symbol(item, tipo, 60, 60 * item, tag));
    }
    ProjectPage::new(id, format!("Folha {}", id + 1), doc)
}

/// Duas folhas com o mesmo id de peça (1), para provar que não se confundem.
fn app() -> CadeSimuApp {
    let (mut app, _) = CadeSimuApp::new();
    let _ = app.update(Message::NewDocument);
    app.pages = vec![
        folha(0, &[(1, BOTAO_NA, "-S1"), (2, COMUTADOR_NA, "-S2")]),
        folha(1, &[(1, BOTAO_NA, "-S9")]),
    ];
    app.active_page_index = 0;
    app.doc = app.pages[0].doc.clone();
    app
}

fn comandos(app: &CadeSimuApp) -> Vec<(usize, String)> {
    app.sim_command_pages()
        .into_iter()
        .filter_map(|p| sheet_commands(app, p))
        .flat_map(|s| {
            s.controls
                .iter()
                .map(|i| (s.page, i.tag.clone()))
                .collect::<Vec<_>>()
        })
        .collect()
}

fn premido(app: &CadeSimuApp, page: usize, id: i32) -> bool {
    app.page_doc(page).unwrap().sim.get(id).manual_latched
}

#[test]
fn os_comandos_sao_os_mesmos_em_qualquer_folha() {
    let mut app = app();
    let _ = app.update(Message::SimStartStop);
    let esperado = vec![
        (0, "-S1".to_string()),
        (0, "-S2".to_string()),
        (1, "-S9".to_string()),
    ];
    assert_eq!(comandos(&app), esperado);
    let _ = app.update(Message::NextFolio);
    assert_eq!(app.active_page_index, 1);
    assert!(app.sim_running);
    assert_eq!(comandos(&app), esperado);
}

#[test]
fn aciona_a_folha_certa_sem_sair_da_aberta() {
    let mut app = app();
    let _ = app.update(Message::SimStartStop);
    let _ = app.update(Message::NextFolio);

    let _ = app.update(Message::SimPressOnPage { page: 0, id: 1 });
    assert!(premido(&app, 0, 1));
    assert!(!premido(&app, 1, 1), "o id repetido noutra folha não conta");
    assert!(app.status_msg.contains("-S1"));
    let _ = app.update(Message::SimReleaseOnPage { page: 0, id: 1 });
    assert!(!premido(&app, 0, 1));

    // O interruptor fica ligado, também depois de voltar à folha dele.
    let _ = app.update(Message::SimPressOnPage { page: 0, id: 2 });
    let _ = app.update(Message::SimReleaseOnPage { page: 0, id: 2 });
    let _ = app.update(Message::SimTick);
    let _ = app.update(Message::PrevFolio);
    assert_eq!(app.active_page_index, 0);
    assert!(app.doc.sim.get(2).manual_latched);
}

#[test]
fn simulacao_de_uma_folha_mostra_so_os_dela() {
    let mut app = app();
    let _ = app.update(Message::SetSimAllPages(false));
    let _ = app.update(Message::SimStartStop);
    let _ = app.update(Message::NextFolio);
    assert_eq!(comandos(&app), vec![(1, "-S9".to_string())]);
}
