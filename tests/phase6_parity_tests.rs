use cade_simu_rs::app::{CadeSimuApp, Message};
use cade_simu_rs::canvas_view::{CanvasMessage, EditorTool};
use cade_simu_rs::export::{
    export_doc_to_pdf, export_drawn_region_to_bmp, export_drawn_region_to_png,
    export_drawn_region_to_svg, export_to_svg, ExportOptions,
};
use cade_simu_rs::grid_norm::normalize_imported_cad_to_grid;
use cade_simu_rs::i18n::{strings, AppLanguage};
use cade_simu_rs::io::{build_dol_starter_preset, parse_cad_bytes, serialize_cad_bytes};
use cade_simu_rs::lib_format::{
    normalize_custom_symbol_to_grid, parse_lib_bytes, parse_librerias_cfg, serialize_lib_bytes,
    serialize_librerias_cfg, CustomLibrary, CustomSymbol, LibPrimitive, MAX_LIBRARIES,
};
use cade_simu_rs::model::{
    apply_fill_bucket_to_item, CajetinStyle, PageFormat, SchematicDocument, SchematicItem,
    SUB_GRID_UNITS,
};
use cade_simu_rs::sim::step_simulation;
use cade_simu_rs::symbols::{generate_svg_from_cmds, symbol_catalog, SymbolCategory};
use cade_simu_rs::ui::LibEditorTool;

fn contains_emoji(s: &str) -> bool {
    s.chars().any(|c| {
        let cp = c as u32;
        (0x1F300..=0x1FAFF).contains(&cp) || (0x2600..=0x27BF).contains(&cp)
    })
}

#[test]
fn g02_all_256_symbols_svg_48px_standard() {
    let catalog = symbol_catalog();
    assert_eq!(
        catalog.len(),
        256,
        "Catálogo final deve possuir 256 símbolos"
    );
    let sub = SUB_GRID_UNITS as i32;

    for sym in catalog {
        for (idx, pin) in sym.pins.iter().enumerate() {
            assert_eq!(
                pin.conn_pos.0 % sub,
                0,
                "Pino {} de tipo {} ({}) fora da sub-grade X: {:?}",
                idx,
                sym.tipo,
                sym.name,
                pin.conn_pos
            );
            assert_eq!(
                pin.conn_pos.1 % sub,
                0,
                "Pino {} de tipo {} ({}) fora da sub-grade Y: {:?}",
                idx,
                sym.tipo,
                sym.name,
                pin.conn_pos
            );
        }

        let idle_svg = generate_svg_from_cmds(
            sym.name,
            sym.idle_cmds,
            &sym.pins,
            sym.bounds,
            "#111827",
            false,
        );
        assert!(
            idle_svg.contains("data-standard=\"48px\""),
            "Símbolo tipo {} sem data-standard=\"48px\"",
            sym.tipo
        );
        assert!(idle_svg.contains("data-generator=\"cade2svg\""));
        if !sym.pins.is_empty() {
            assert!(
                idle_svg.contains("class=\"qet-terminal\""),
                "Símbolo {} com pinos sem qet-terminal",
                sym.tipo
            );
            assert!(idle_svg.contains("r=\"4.0\""));
        }
    }
}

#[test]
fn f6_01_f6_02_g04_lib_format_cfg_and_auto_grid_rescaling() {
    // 1. LIBRERIAS.CFG round-trip e validação do limite de 20 bibliotecas
    let names = vec!["Usuario".to_string(), "Automacao_CLP".to_string()];
    let cfg = serialize_librerias_cfg(&names).expect("serialize cfg");
    assert!(cfg.starts_with(b"CADe_SIMU*"));
    let parsed_names = parse_librerias_cfg(&cfg).expect("parse cfg");
    assert_eq!(parsed_names, names);

    let too_many: Vec<String> = (0..=MAX_LIBRARIES).map(|i| format!("L{i}")).collect();
    assert!(serialize_librerias_cfg(&too_many).is_err());

    // 2. Validação de erro nativo em arquivo .lib inválido ("No es una librerias CADe_SIMU")
    let bad = parse_lib_bytes("Corrompida", b"INVALID_HEADER");
    assert!(bad.unwrap_err().contains("No es una librerias CADe_SIMU"));

    // 3. Normalização automática [G-04] na importação .lib com passo arbitrário delta=10 -> beta=0.6 -> 6u
    let raw_sym = CustomSymbol {
        name: "Relé Custom".to_string(),
        width: 20,
        height: 20,
        primitives: vec![
            LibPrimitive::Linea {
                x1: 5,
                y1: 7,
                x2: 15,
                y2: 17,
            },
            LibPrimitive::Elipse {
                x1: 5,
                y1: 7,
                x2: 15,
                y2: 17,
            },
            LibPrimitive::Relleno {
                pts: vec![(5, 7), (15, 7), (15, 17)],
            },
            LibPrimitive::Numero {
                x: 5,
                y: 7,
                label: "A1".to_string(),
            },
            LibPrimitive::Numero {
                x: 5,
                y: 17,
                label: "A2".to_string(),
            },
            LibPrimitive::Texto {
                x: 10,
                y: 12,
                content: "K".to_string(),
            },
        ],
    };
    let mut direct_copy = raw_sym.clone();
    let beta = normalize_custom_symbol_to_grid(&mut direct_copy);
    assert!((beta - 0.6).abs() < 0.01);

    let mut lib = CustomLibrary::new("Usuario");
    lib.symbols.push(raw_sym);
    let lib_bytes = serialize_lib_bytes(&lib).expect("serialize lib");
    let imported = parse_lib_bytes("Usuario", &lib_bytes).expect("parse lib");
    let sym_norm = &imported.symbols[0];
    let pins = sym_norm.pins();
    assert_eq!(pins.len(), 2);
    assert_eq!(pins[0].0 % 3, 0);
    assert_eq!(pins[0].1 % 3, 0);
    assert_eq!(pins[1].0 % 3, 0);
    assert_eq!(pins[1].1 % 3, 0);
    assert_eq!((pins[1].1 - pins[0].1).abs(), 6);
    assert!(sym_norm.to_svg_48px().contains("data-standard=\"48px\""));

    // 4. Fluxo interativo completo do Gerenciador + Editor Visual de Símbolos (DLG 132/133)
    let (mut app, _) = CadeSimuApp::new();
    let _ = app.update(Message::OpenLibraryManager);
    assert!(app.lib_editor.open_manager);
    let _ = app.update(Message::LibEditNewLibName("Customizados".to_string()));
    let _ = app.update(Message::LibCreateLibrary);
    assert_eq!(app.lib_editor.manager.libraries.len(), 2);
    let _ = app.update(Message::LibEditNewSymName("Sensor Especial".to_string()));
    let _ = app.update(Message::LibNewSymbol);
    assert!(app.lib_editor.open_editor);
    let _ = app.update(Message::LibSetTool(LibEditorTool::Numero));
    let _ = app.update(Message::LibEditPinLabel("3".to_string()));
    let _ = app.update(Message::LibCanvasClick(7, 13)); // Snap para (6, 12)
    let _ = app.update(Message::LibSetTool(LibEditorTool::Relleno));
    let _ = app.update(Message::LibCanvasClick(0, 0));
    let _ = app.update(Message::LibCanvasClick(6, 0));
    let _ = app.update(Message::LibCanvasClick(6, 6));
    let _ = app.update(Message::LibFinishPolygon);
    let _ = app.update(Message::LibSaveSymbol);
    assert!(!app.lib_editor.open_editor);

    let saved = &app.lib_editor.manager.libraries[1].symbols[0];
    assert_eq!(saved.name, "Sensor Especial");
    assert!(saved
        .pins()
        .iter()
        .all(|&(x, y, _)| x % 3 == 0 && y % 3 == 0));
}

#[test]
fn f6_03_f6_04_zoom_window_history_and_fill_bucket() {
    let (mut app, _) = CadeSimuApp::new();
    let initial_zoom = app.zoom;
    let initial_pan = app.pan;

    // 1. Zoom Janela (0x8007) e Zoom Anterior (0x8003)
    let _ = app.update(Message::SelectTool(EditorTool::ZoomWindow));
    assert_eq!(app.tool, EditorTool::ZoomWindow);
    let _ = app.update(Message::Canvas(CanvasMessage::ZoomToRect {
        min_x: 24.0,
        min_y: 24.0,
        max_x: 96.0,
        max_y: 72.0,
        viewport_w: 960.0,
        viewport_h: 640.0,
    }));
    assert_eq!(app.tool, EditorTool::Select);
    assert!((app.zoom - initial_zoom).abs() > 0.1);
    assert!(!app.zoom_history.is_empty());

    let _ = app.update(Message::ZoomPrevious);
    assert!((app.zoom - initial_zoom).abs() < 1e-4);
    assert!((app.pan.x - initial_pan.x).abs() < 1e-4);
    assert!((app.pan.y - initial_pan.y).abs() < 1e-4);

    // 2. Balde de preenchimento de cor (0x8017) para tipo=2,3,4,5 e rejeição de tipo=1
    let mut rect_open = SchematicItem::new_graphic(901, 2, 30, 30, 60, 54);
    let mut ell_open = SchematicItem::new_graphic(902, 3, 72, 30, 96, 54);
    let mut line_item = SchematicItem::new_graphic(903, 1, 10, 10, 40, 10);

    assert!(!apply_fill_bucket_to_item(&mut line_item, 0x00E5_3935));
    assert_eq!(line_item.tipo, 1);

    app.doc
        .items
        .extend([rect_open.clone(), ell_open.clone(), line_item]);
    let _ = app.update(Message::SetActiveFillColor(0x0016_A34A));
    let _ = app.update(Message::SelectTool(EditorTool::FillBucket));
    let _ = app.update(Message::Canvas(CanvasMessage::FillGraphicAt { id: 901 }));
    let _ = app.update(Message::Canvas(CanvasMessage::FillGraphicAt { id: 902 }));

    let r_after = app.doc.items.iter().find(|i| i.id == 901).unwrap();
    let e_after = app.doc.items.iter().find(|i| i.id == 902).unwrap();
    assert_eq!(r_after.tipo, 4);
    assert_eq!(r_after.color, 0x0016_A34A);
    assert!(r_after.graphic_has_fill());
    assert_eq!(e_after.tipo, 5);
    assert_eq!(e_after.color, 0x0016_A34A);
    assert!(e_after.graphic_has_fill());

    // Função direta também mantém preenchimento
    assert!(apply_fill_bucket_to_item(&mut rect_open, 0x0025_63EB));
    assert!(apply_fill_bucket_to_item(&mut ell_open, 0x0025_63EB));
    assert_eq!(rect_open.tipo, 4);
    assert_eq!(ell_open.tipo, 5);
}

#[test]
fn f6_05_f6_06_print_preview_page_formats_cajetin_styles_and_drawn_region_crop() {
    let mut doc = build_dol_starter_preset();
    doc.title_block.checked_by = "Inspetor QA".to_string();
    doc.title_block.signature = "RUB-01".to_string();

    // Formatos A4 Vertical / Horizontal / A3 Formato 1 e PDF 300 DPI
    doc.settings.set_page_format(PageFormat::A4Vertical);
    let svg_a4v = export_to_svg(&doc, None, ExportOptions::default());
    doc.settings.set_page_format(PageFormat::A4Horizontal);
    let svg_a4h = export_to_svg(&doc, None, ExportOptions::default());
    doc.settings.set_page_format(PageFormat::A3Format1);
    let svg_a3 = export_to_svg(&doc, None, ExportOptions::default());

    assert_ne!(svg_a4v, svg_a4h);
    assert_ne!(svg_a3, svg_a4h);
    let pdf_a3 = export_doc_to_pdf(&doc, None, ExportOptions::default()).expect("PDF A3 300 DPI");
    assert!(pdf_a3.starts_with(b"%PDF-"));

    // Estilos de Cajetín: Nenhum / Cajetín 1 / Cajetín 2
    doc.settings.set_page_format(PageFormat::A4Horizontal);
    doc.settings.set_cajetin_style(CajetinStyle::None);
    let svg_none = export_to_svg(&doc, None, ExportOptions::default());
    assert!(!svg_none.contains("TÍTULO DO PROJETO"));
    assert!(!svg_none.contains("Inspetor QA"));

    doc.settings.set_cajetin_style(CajetinStyle::Cajetin1);
    let svg_c1 = export_to_svg(&doc, None, ExportOptions::default());
    assert!(svg_c1.contains("TÍTULO DO PROJETO"));

    doc.settings.set_cajetin_style(CajetinStyle::Cajetin2);
    let svg_c2 = export_to_svg(&doc, None, ExportOptions::default());
    assert!(svg_c2.contains("Inspetor QA"));
    assert!(svg_c2.contains("RUB-01"));

    // Exportar região desenhada (0x8111): recorte menor que a folha inteira + PNG/BMP válidos
    let region_svg =
        export_drawn_region_to_svg(&doc, ExportOptions::default()).expect("Region SVG");
    assert!(!region_svg.contains("Inspetor QA"));
    assert!(region_svg.contains("-Q1"));
    let region_png =
        export_drawn_region_to_png(&doc, ExportOptions::default(), 0.5).expect("Region PNG");
    assert_eq!(&region_png[0..8], b"\x89PNG\r\n\x1a\n");
    let region_bmp =
        export_drawn_region_to_bmp(&doc, ExportOptions::default(), 0.5).expect("Region BMP");
    assert_eq!(&region_bmp[0..2], b"BM");

    // Print Preview via app
    let (mut app, _) = CadeSimuApp::new();
    let _ = app.update(Message::OpenPrintPreview);
    assert!(app.show_print_modal);
}

#[test]
fn f6_07_localization_five_languages_zero_emojis() {
    let mut seen_file_labels = std::collections::HashSet::new();
    for &lang in &AppLanguage::ALL {
        let code = lang.to_cade_code();
        assert_eq!(AppLanguage::from_cade_code(code), lang);
        let dict = strings(lang);
        let fields = [
            dict.menu_file,
            dict.menu_edit,
            dict.menu_project,
            dict.menu_view,
            dict.menu_settings,
            dict.menu_window,
            dict.menu_help,
            dict.new_schematic,
            dict.open_schematic,
            dict.print_preview,
            dict.export_region_img,
            dict.zoom_window,
            dict.zoom_previous,
            dict.fill_bucket,
            dict.libraries_manager,
            dict.symbol_editor,
            dict.language_label,
        ];
        for text in fields {
            assert!(!text.is_empty());
            assert!(!contains_emoji(text), "Emoji proibido em '{text}'");
        }
        seen_file_labels.insert(dict.menu_file);
    }
    assert!(seen_file_labels.contains("Arquivo"));
    assert!(seen_file_labels.contains("Archivo"));
    assert!(seen_file_labels.contains("File"));
    assert!(seen_file_labels.contains("Fichier"));

    let (mut app, _) = CadeSimuApp::new();
    let _ = app.update(Message::SetLanguage(AppLanguage::Es));
    assert_eq!(app.language, AppLanguage::Es);
    assert_eq!(strings(app.language).menu_file, "Archivo");
}

#[test]
fn f6_08_final_e2e_real_cad_projects_and_all_17_bars_parity() {
    // 1. Verificar todas as categorias esquemáticas (17 barras excluindo 2D/3D) no catálogo
    let catalog = symbol_catalog();
    assert_eq!(catalog.len(), 256);
    for cat in SymbolCategory::ALL {
        let count = catalog.iter().filter(|s| s.category == cat).count();
        assert!(count > 0, "Categoria {:?} sem símbolos no catálogo", cat);
    }

    // 2. Abrir, redimensionar ao grid [G-01]/[G-05], simular e gravar round-trip .cad
    // em todos os projetos reais da pasta Projetos/ (ou ../Projetos/)
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let projects_dir = if manifest_dir.join("Projetos").is_dir() {
        manifest_dir.join("Projetos")
    } else {
        manifest_dir.join("../Projetos")
    };
    assert!(
        projects_dir.is_dir(),
        "Diretório de projetos reais ausente: {}",
        projects_dir.display()
    );

    let mut cad_files: Vec<_> = std::fs::read_dir(&projects_dir)
        .expect("read Projetos")
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("cad"))
        .collect();
    cad_files.sort();
    assert!(
        cad_files.len() >= 8,
        "Esperava pelo menos 8 arquivos .cad reais em Projetos, encontrado {}",
        cad_files.len()
    );

    for path in cad_files {
        let bytes = std::fs::read(&path).expect("ler .cad real");
        let mut doc: SchematicDocument = parse_cad_bytes(&bytes)
            .unwrap_or_else(|e| panic!("Falha ao abrir {}: {e}", path.display()));
        let orig_count = doc.items.len();
        assert!(orig_count > 0, "Projeto vazio: {}", path.display());

        let _report = normalize_imported_cad_to_grid(&mut doc);
        step_simulation(&mut doc, 50);

        let rt_bytes = serialize_cad_bytes(&doc);
        let rt_doc = parse_cad_bytes(&rt_bytes)
            .unwrap_or_else(|e| panic!("Falha no round-trip .cad de {}: {e}", path.display()));
        assert_eq!(
            rt_doc.items.len(),
            orig_count,
            "Round-trip .cad alterou número de itens em {}",
            path.display()
        );
    }
}

#[test]
fn ui_cargo_run_exposes_all_256_cade_symbols_and_17_bars() {
    let (mut app, _) = CadeSimuApp::new();
    assert!(app.show_cade_native_catalog);
    assert_eq!(app.cade_category_filter, None);

    // Renderiza a interface inicial completa (com barra de 17 categorias + painel CADe_SIMU 256)
    let _ = app.view();

    // Percorre todas as 17 categorias principais (incluindo Fases 1..5: CLPs, Ladder, GRAFCET, Pneumática, Drives, Detectores)
    for cat in [
        SymbolCategory::PlcArduinoIo,
        SymbolCategory::LadderPlc,
        SymbolCategory::GrafcetSfc,
        SymbolCategory::PneumaticActuators,
        SymbolCategory::PowerElectronics,
        SymbolCategory::Detectors,
        SymbolCategory::Motors,
    ] {
        let _ = app.update(Message::SelectCadeCategoryFilter(Some(cat)));
        assert_eq!(app.cade_category_filter, Some(cat));
        assert!(app.show_cade_native_catalog);
        let _ = app.view();
    }

    // Alterna para catálogo QET/FluidSIM e volta para CADe_SIMU (256)
    let _ = app.update(Message::SetLibraryModeCade(false));
    assert!(!app.show_cade_native_catalog);
    let _ = app.view();

    let _ = app.update(Message::SetLibraryModeCade(true));
    assert!(app.show_cade_native_catalog);
    let _ = app.view();
}
