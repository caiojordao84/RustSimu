use cade_simu_rs::app::{ActiveMenu, CadeSimuApp, Message};
use cade_simu_rs::export::{export_to_svg, ExportOptions};
use cade_simu_rs::i18n::{strings, AppLanguage};
use cade_simu_rs::parts::ManualLine;

#[test]
fn submenu_de_idiomas_fica_aberto_ate_a_escolha_e_configuracoes_refletem_a_troca() {
    let (mut app, _) = CadeSimuApp::new();
    let _ = app.update(Message::ToggleMenu(Some(ActiveMenu::Ver)));
    let _ = app.update(Message::ToggleSubmenu("ver_idioma"));
    assert_eq!(app.open_menu, Some(ActiveMenu::Ver));
    assert_eq!(app.open_submenu, Some("ver_idioma"));
    let _ = app.view();
    let _ = app.update(Message::SetLanguage(AppLanguage::Es));
    assert_eq!(app.open_menu, None);
    assert_eq!(app.open_submenu, None);
    assert!(app.status_msg.contains("Idioma seleccionado"));
    let _ = app.update(Message::OpenSettingsModal);
    for (lang, file, save) in [
        (AppLanguage::Pt, "Arquivo", "Salvar"),
        (AppLanguage::PtPt, "Ficheiro", "Guardar"),
        (AppLanguage::Es, "Archivo", "Guardar"),
        (AppLanguage::En, "File", "Save"),
    ] {
        let _ = app.update(Message::SetLanguage(lang));
        assert!(app.show_settings_modal);
        assert_eq!(app.language, lang);
        assert_eq!(strings(app.language).menu_file, file);
        assert_eq!(strings(app.language).save, save);
        let _ = app.view();
    }
}

#[test]
fn mudar_idioma_traduz_lista_e_carimbo_sem_reescrever_o_projeto() {
    let (mut app, _) = CadeSimuApp::new();
    app.doc.title_block.title = "Bomba {} A".to_owned();
    app.parts.manual.push(ManualLine {
        description: "Contato Auxiliar NA (NO)".into(),
        quantity: "3".into(),
        ..Default::default()
    });
    let before = serde_json::to_value(&app.doc).unwrap();
    let original = app.parts_rows();
    let _ = app.update(Message::SetLanguage(AppLanguage::En));
    assert!(!app.is_modified);
    assert_eq!(before, serde_json::to_value(&app.doc).unwrap());
    let rows = app.parts_rows();
    assert_eq!(rows.len(), original.len());
    for r in &rows {
        if r.manual.is_some() {
            assert_eq!(r.description, "Contato Auxiliar NA (NO)");
        } else {
            let prior = original.iter().find(|row| row.key == r.key).unwrap();
            assert_eq!(r.quantity, prior.quantity);
            assert_eq!(r.tags, prior.tags);
        }
    }
    assert!(rows
        .iter()
        .any(|r| r.description.contains("Three-phase contactor")));
    let svg = export_to_svg(
        &app.doc,
        None,
        ExportOptions {
            language: app.language,
            ..Default::default()
        },
    );
    assert!(svg.contains("PROJECT TITLE"));
    assert!(svg.contains("Bomba {} A"));
}

#[test]
fn trocar_idioma_durante_a_simulacao_preserva_os_estados_dos_aparelhos() {
    let (mut app, _) = CadeSimuApp::new();
    let _ = app.update(Message::SetLanguage(AppLanguage::Es));
    let _ = app.update(Message::SelectCollectionSymbol(7001));
    assert!(app.status_msg.starts_with("Contacto auxiliar NC"));
    let _ = app.update(Message::ToggleSimulation);
    assert!(app.status_msg.starts_with("Simulación activa"));
    let states = app
        .doc
        .items
        .iter()
        .map(|item| (item.id, app.doc.sim_state(item.id)))
        .collect::<Vec<_>>();
    let _ = app.update(Message::SetLanguage(AppLanguage::En));
    assert!(app.sim_running && !app.sim_paused);
    assert!(cade_simu_rs::ui::statusbar::tool_hint(&app).contains("F5 to stop"));
    for (id, state) in states {
        assert_eq!(app.doc.sim_state(id), state);
    }
    let _ = app.view();
}

#[test]
fn valida_a_biblioteca_no_idioma_da_interface_e_mantem_os_nomes_do_usuario() {
    let (mut app, _) = CadeSimuApp::new();
    let _ = app.update(Message::SetLanguage(AppLanguage::Es));
    let _ = app.update(Message::LibDeleteLibrary);
    assert_eq!(app.status_msg, "Mantenga al menos una biblioteca activa.");
    let _ = app.update(Message::LibEditNewLibName("Folha".into()));
    let _ = app.update(Message::LibCreateLibrary);
    let _ = app.update(Message::SetLanguage(AppLanguage::En));
    let _ = app.update(Message::LibEditNewLibName("Folha".into()));
    let _ = app.update(Message::LibCreateLibrary);
    assert_eq!(app.status_msg, "A library with that name already exists.");
    assert_eq!(
        app.lib_editor.manager.libraries.last().unwrap().name,
        "Folha"
    );
}

#[test]
fn erro_ao_salvar_aparece_inteiro_no_idioma_escolhido() {
    let (mut app, _) = CadeSimuApp::new();
    let path = std::env::temp_dir()
        .join("rustsimu-pasta-que-nao-existe")
        .join("a.csv");
    let error = app.write_parts_csv(&path).unwrap_err();
    for (lang, start, reason) in [
        (
            AppLanguage::Pt,
            "Falha ao criar o arquivo temporário",
            "não encontrado",
        ),
        (
            AppLanguage::PtPt,
            "Falha ao criar o ficheiro temporário",
            "não encontrado",
        ),
        (
            AppLanguage::Es,
            "No se pudo crear el archivo temporal",
            "no se encontró",
        ),
        (
            AppLanguage::En,
            "Could not create temporary file",
            "not found",
        ),
    ] {
        let text = error.text_in(lang);
        assert!(text.starts_with(start) && text.contains(reason), "{text}");
    }
    // Na janela: o limite vem com o número no idioma escolhido.
    let _ = app.update(Message::SetLanguage(AppLanguage::En));
    app.lib_editor.new_lib_name = " ".into();
    let _ = app.update(Message::LibCreateLibrary);
    assert_eq!(app.status_msg, "Enter a valid library name.");
}

#[test]
fn guardamotor_e_termomagnetico_tem_o_nome_certo_em_todos_os_polos() {
    let motor = [
        "Disjuntor-motor",
        "Disjuntor de motor",
        "Guardamotor",
        "Motor protection circuit breaker",
    ];
    let thermal = [
        "Disjuntor termomagnético",
        "Disjuntor magnetotérmico",
        "Interruptor termomagnético",
        "Thermal-magnetic circuit breaker",
    ];
    for (tipo, names, poles) in [
        (6000, motor, "1P"),
        (6001, motor, "1P+N"),
        (6002, motor, "2P"),
        (6003, motor, "3P"),
        (6004, motor, "4P"),
        (6010, thermal, "1P"),
        (6011, thermal, "1P+N"),
        (6008, thermal, "2P"),
        (6009, thermal, "3P"),
        (6012, thermal, "3P+N"),
    ] {
        let key = cade_simu_rs::symbols::find_symbol(tipo).unwrap().name;
        for (lang, name) in AppLanguage::ALL.into_iter().zip(names) {
            assert_eq!(lang.tr(key), format!("{name} {poles}"), "{tipo}");
        }
        let concept = cade_simu_rs::dictionary::global_concept_dictionary()
            .get_by_cade_tipo(tipo)
            .unwrap();
        assert_eq!(concept.name_pt, key, "{tipo}");
    }
}
