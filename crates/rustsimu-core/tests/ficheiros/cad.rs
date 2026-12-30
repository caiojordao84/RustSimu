//! O `.cad` do CADe_SIMU: abrir, gravar e o que se perde.

use std::path::Path;

use crate::comum::{load_document, parse_cad_bytes, pin, sem_moldura, sym};
use rustsimu_core::editing::place_by_id;
use rustsimu_core::export::export_to_svg;
use rustsimu_core::files::cad::{parse_cad_str, serialize_cad_bytes, serialize_cad_str};
use rustsimu_core::files::conversion::for_cad_export_in;
use rustsimu_core::files::io::migrate_legacy_rustsimu_items;
use rustsimu_core::files::starter::build_dol_starter_preset;
use rustsimu_core::model::symbol::SymbolCategory;
use rustsimu_core::model::{SchematicDocument, SchematicItem, TitleBlock, SUB_GRID_UNITS};
use rustsimu_core::sheet::title_block::own_number;
use rustsimu_core::sim::graph::item_pin_points;
use rustsimu_core::sim::step_simulation;
use rustsimu_core::symbols::config::{
    apply_native_actuator_config, parse_native_actuator_config, NativeActuatorConfig,
    NativeValveType,
};
use rustsimu_core::symbols::grid_norm::{
    normalize_image_bounds_to_grid, normalize_imported_cad_to_grid, GRID_STEP, SUB_GRID_STEP,
};
use rustsimu_core::symbols::{find_symbol, symbol_catalog};

#[test]
fn partida_direta_vai_e_volta_em_cad() {
    let original = build_dol_starter_preset();
    let cad_text = serialize_cad_str(&original);
    assert!(cad_text.starts_with("CADe_SIMU*"));
    assert!(cad_text.contains("$$$"));
    assert!(cad_text.ends_with("***$$$&&&***$$$&&&"));

    let parsed = parse_cad_str(&cad_text).expect("Falha ao fazer parse do .cad gerado");
    assert_eq!(parsed.items.len(), original.items.len());
    assert_eq!(parsed.items[0].tipo, 3005);
    assert_eq!(parsed.items[1].tag, "-Q1");
    assert_eq!(parsed.items[4].tipo, 1000);
    assert_eq!(parsed.items[4].pins[0], "U1");
    assert_eq!(parsed.title_block.title, "Partida Direta Trifasica");
}

#[test]
fn interruptor_dj_do_projeto_de_ensaio() {
    let cad_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/tests/fixtures/projetos/teste.cad"
    );
    let content = std::fs::read_to_string(cad_path).expect(cad_path);
    let doc = rustsimu_core::files::cad::parse_cad_str(&content)
        .expect("teste.cad deve carregar com sucesso");

    // Verifica que o elemento 139 existe no arquivo e foi decodificado como 8008 (Interruptor NA / DJ)
    let item_dj = doc
        .items
        .iter()
        .find(|i| i.id == 139)
        .expect("Item #139 (DJ) deve estar presente no teste.cad");
    assert_eq!(
        item_dj.tipo, 8008,
        "Item #139 deve ser tipo 8008 (Contacto interruptor NA - DJ)"
    );
    assert_eq!(item_dj.tag.trim(), "DJ", "Tag do elemento #139 deve ser DJ");
    assert_eq!(item_dj.pins[0].trim(), "13", "Pino 0 deve ser 13");
    assert_eq!(item_dj.pins[1].trim(), "14", "Pino 1 deve ser 14");

    // Verifica que o símbolo existe no catálogo do programa com primitivas vetoriais completas
    let sym = find_symbol(8008).expect("Símbolo 8008 deve existir no catálogo de símbolos");
    assert_eq!(
        sym.category,
        rustsimu_core::model::symbol::SymbolCategory::PushbuttonsActuators
    );
    assert!(
        sym.name.contains("Interruptor") || sym.name.contains("Chave"),
        "8008 deve ser Interruptor / Chave"
    );
    assert!(
        !sym.idle_cmds.is_empty(),
        "Comandos idle não podem ser vazios"
    );
    assert!(
        !sym.active_cmds.is_empty(),
        "Comandos active não podem ser vazios"
    );
    // Verifica que contém o comando do traço degrau de retenção do interruptor (LINE,-030,+020,-030,+040)
    assert!(
        sym.idle_cmds
            .iter()
            .any(|cmd| cmd.contains("-030,+020,-030,+040")),
        "Deve conter degrau retentivo do interruptor"
    );
    assert_eq!(sym.pins.len(), 2, "Interruptor NA tem 2 pinos");
}

#[test]
fn textos_em_cp1252_de_projetos_antigos() {
    use std::path::Path;

    let manifest = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let projetos_dir = if manifest.join("Projetos").is_dir() {
        manifest.join("Projetos")
    } else {
        manifest.parent().unwrap().join("Projetos")
    };

    // 1. Carrega 'Partida Direta.cad' legado e valida texto tipo == 8 com acento CP-1252 (É = 0xC9)
    let doc_partida = load_document(&projetos_dir.join("Partida Direta.cad"))
        .expect("Deve carregar 'Partida Direta.cad'");
    let text_item = doc_partida
        .items
        .iter()
        .find(|i| i.tipo == 8 && i.trailing_str.contains("BLOG ENSINANDO"))
        .expect("Elemento de texto tipo == 8 com 'BLOG ENSINANDO ELÉTRICA' deve existir");
    assert_eq!(
        text_item.trailing_str, "BLOG ENSINANDO ELÉTRICA",
        "Texto CP-1252 deve ser decodificado com acento correto (ELÉTRICA com 'É', não C1 control code)"
    );

    // 2. Carrega 'Ligação três motores.cad' legado e valida acentuação no cajetín
    let doc_ligacao = load_document(&projetos_dir.join("Ligação três motores.cad"))
        .expect("Deve carregar 'Ligação três motores.cad'");
    assert_eq!(
        doc_ligacao.title_block.title, "Ligação seq. 3 motores",
        "O título do cajetín deve preservar ç, ã corretamente decodificados de CP-1252: '{}'",
        doc_ligacao.title_block.title
    );

    // 3. Roundtrip completo com caracteres da faixa 0x80..=0x9F em itens tipo == 8
    let mut doc_custom = SchematicDocument::default();
    let mut custom_text = SchematicItem::new_symbol(1, 8, 50, 50, "");
    custom_text.trailing_str = "Comando – Painel “A” • 380V ± 5% • 10µF • €150 • TM™".to_string();
    doc_custom.items.push(custom_text);
    doc_custom.title_block.title = "Esquema Especial – Teste".to_string();

    let cad_bytes = serialize_cad_bytes(&doc_custom);

    // Valida que os bytes foram gravados como bytes únicos CP-1252:
    // '–' (en dash) deve ser byte 0x96
    assert!(
        cad_bytes.contains(&0x96),
        "Byte 0x96 (en dash) deve estar presente no arquivo .cad gerado"
    );
    // '“' (left quote) deve ser byte 0x93
    assert!(
        cad_bytes.contains(&0x93),
        "Byte 0x93 (left quote) deve estar presente no arquivo .cad gerado"
    );
    // '”' (right quote) deve ser byte 0x94
    assert!(
        cad_bytes.contains(&0x94),
        "Byte 0x94 (right quote) deve estar presente no arquivo .cad gerado"
    );
    // '•' (bullet) deve ser byte 0x95
    assert!(
        cad_bytes.contains(&0x95),
        "Byte 0x95 (bullet) deve estar presente no arquivo .cad gerado"
    );
    // '€' (euro) deve ser byte 0x80
    assert!(
        cad_bytes.contains(&0x80),
        "Byte 0x80 (euro) deve estar presente no arquivo .cad gerado"
    );
    // '™' (trademark) deve ser byte 0x99
    assert!(
        cad_bytes.contains(&0x99),
        "Byte 0x99 (trademark) deve estar presente no arquivo .cad gerado"
    );

    // Reabre através de parse_cad_bytes
    let reloaded = parse_cad_bytes(&cad_bytes).expect("Deve reabrir bytes .cad sem erro");
    assert_eq!(reloaded.items.len(), 1);
    assert_eq!(reloaded.items[0].tipo, 8);
    assert_eq!(
        reloaded.items[0].trailing_str,
        "Comando – Painel “A” • 380V ± 5% • 10µF • €150 • TM™"
    );
    assert!(reloaded
        .title_block
        .title
        .contains("Esquema Especial – Teste"));
}

#[test]
fn formas_e_pecas_de_versoes_antigas_mudam_de_tipo() {
    let filled_rect = SchematicItem::new_graphic(1, 4, 12, 12, 48, 36);
    let filled_ellipse = SchematicItem::new_graphic(2, 5, 60, 12, 96, 36);
    let mut img = SchematicItem::new_graphic(3, 9, 108, 12, 156, 48);
    img.trailing_str = "painel.bmp".to_string();
    let mut arc = SchematicItem::new_graphic(4, 10, 168, 12, 204, 48);
    arc.aux_coords = [0, 90, 0, 0];

    for item in [&filled_rect, &filled_ellipse, &img, &arc] {
        assert!(item.is_graphic_object());
    }
    assert!(filled_rect.graphic_has_fill());
    assert!(filled_ellipse.graphic_has_fill());
    assert!(filled_rect.is_vector_graphic());
    assert!(arc.is_vector_graphic());
    assert!(!img.is_vector_graphic());

    let doc = SchematicDocument {
        items: vec![filled_rect, filled_ellipse, img, arc],
        ..Default::default()
    };
    let svg = export_to_svg(&doc, None, sem_moldura());
    assert!(svg.contains("<rect "));
    assert!(svg.contains("<ellipse "));
    assert!(svg.contains("<path d=\"M "));
    assert!(svg.contains("painel.bmp"));

    let mut legacy = vec![
        SchematicItem::new_symbol(10, 9014, 30, 30, "-Y1"),
        {
            let mut old_img = SchematicItem::new_graphic(11, 5, 10, 10, 40, 40);
            old_img.trailing_str = "foto.png".to_string();
            old_img
        },
        {
            let mut old_arc = SchematicItem::new_graphic(12, 4, 50, 10, 80, 40);
            old_arc.aux_coords = [0, 180, 0, 0];
            old_arc
        },
    ];
    migrate_legacy_rustsimu_items(&mut legacy);
    assert_eq!(legacy[0].tipo, 9003);
    assert_eq!(legacy[1].tipo, 9);
    assert_eq!(legacy[2].tipo, 10);
}

#[test]
fn acertar_a_grelha_ao_abrir_nao_desliga_nada() {
    // Circuito com coordenadas fora da sub-grade (x=31, y=25) mas com fios ligados aos pinos originais
    let p_a1 = pin(9008, 31, 49, 0);
    let p_a2 = pin(9008, 31, 49, 1);

    let mut doc = SchematicDocument::default();
    doc.items
        .push(SchematicItem::new_symbol(1, 3000, 31, 25, ""));
    doc.items
        .push(SchematicItem::new_symbol(2, 9008, 31, 49, "-H1"));
    doc.items
        .push(SchematicItem::new_symbol(3, 3001, 31, 91, ""));
    doc.items
        .push(SchematicItem::new_wire(4, 4000, 31, 25, p_a1.0, p_a1.1));
    doc.items
        .push(SchematicItem::new_wire(5, 4009, p_a2.0, p_a2.1, 31, 91));

    let report = normalize_imported_cad_to_grid(&mut doc);
    assert!(report.items_adjusted >= 3);

    for item in &doc.items {
        assert_eq!(item.x1 % SUB_GRID_STEP, 0);
        assert_eq!(item.y1 % SUB_GRID_STEP, 0);
        if item.is_wire() {
            assert_eq!(item.x2 % SUB_GRID_STEP, 0);
            assert_eq!(item.y2 % SUB_GRID_STEP, 0);
        }
    }

    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(2).active,
        "Conectividade eletrica deve permanecer intacta apos normalizacao para a sub-grade"
    );

    let (nx, ny, nw, nh) = normalize_image_bounds_to_grid(11, 14, 7, 50);
    assert_eq!(nx % SUB_GRID_STEP, 0);
    assert_eq!(ny % SUB_GRID_STEP, 0);
    assert_eq!(nw % GRID_STEP, 0);
    assert_eq!(nh % GRID_STEP, 0);
    assert!(nw >= GRID_STEP * 2 && nh >= GRID_STEP * 2);

    let mut raw_doc = SchematicDocument::default();
    raw_doc
        .items
        .push(SchematicItem::new_symbol(1, 3000, 31, 25, ""));
    raw_doc
        .items
        .push(SchematicItem::new_symbol(2, 9008, 31, 49, "-H1"));
    raw_doc
        .items
        .push(SchematicItem::new_symbol(3, 3001, 31, 91, ""));
    raw_doc
        .items
        .push(SchematicItem::new_wire(4, 4000, 31, 25, p_a1.0, p_a1.1));
    raw_doc
        .items
        .push(SchematicItem::new_wire(5, 4009, p_a2.0, p_a2.1, 31, 91));

    let bytes = serialize_cad_bytes(&raw_doc);
    let mut parsed = parse_cad_bytes(&bytes).expect("parse_cad_bytes deve importar .cad");
    assert_eq!(parsed.items.len(), 5);
    for item in &parsed.items {
        assert_eq!(item.x1 % SUB_GRID_STEP, 0);
        assert_eq!(item.y1 % SUB_GRID_STEP, 0);
    }
    step_simulation(&mut parsed, 40);
    assert!(
        parsed.sim.get(2).active,
        "Circuito .cad importado fora da grade deve simular ativo apos auto-normalizacao"
    );
}

#[test]
fn atuadores_nativos_vao_e_voltam_em_cad() {
    let mut doc = SchematicDocument::default();
    let mut det = sym(1, 7500, 17, 25, "-B1");
    det.x2 = 22;
    det.y2 = 34;

    let mut cyl = sym(2, 10502, 59, 41, "-A1");
    cyl.x2 = 88;
    cyl.y2 = 64;
    let cfg = NativeActuatorConfig {
        valve_type: NativeValveType::Valve53Closed,
        advance_speed_pct: 75,
        retract_speed_pct: 40,
        coil_advance_tag: "-Y1".to_string(),
        coil_retract_tag: "-Y2".to_string(),
        fc_retracted_tag: "-S1".to_string(),
        fc_extended_tag: "-S2".to_string(),
        fc_mid_tag: "-B3".to_string(),
        mid_pos_pct: 60,
    };
    apply_native_actuator_config(&mut cyl, &cfg);

    let mut lin = sym(3, 10550, 120, 72, "-M1");
    let cfg_lin = NativeActuatorConfig {
        valve_type: NativeValveType::Direct,
        advance_speed_pct: 90,
        retract_speed_pct: 80,
        coil_advance_tag: String::new(),
        coil_retract_tag: String::new(),
        fc_retracted_tag: "-FC0".to_string(),
        fc_extended_tag: "-FC1".to_string(),
        fc_mid_tag: String::new(),
        mid_pos_pct: 50,
    };
    apply_native_actuator_config(&mut lin, &cfg_lin);

    doc.items.extend([det, cyl, lin]);

    // Grid normalization G-01 / G-03
    let rep = normalize_imported_cad_to_grid(&mut doc);
    assert!(rep.items_adjusted >= 2);
    for item in &doc.items {
        assert_eq!(item.x1.rem_euclid(SUB_GRID_UNITS as i32), 0);
        assert_eq!(item.y1.rem_euclid(SUB_GRID_UNITS as i32), 0);
        if item.x2 != item.x1 || item.y2 != item.y1 {
            assert_eq!((item.x2 - item.x1).rem_euclid(GRID_STEP), 0);
            assert_eq!((item.y2 - item.y1).rem_euclid(GRID_STEP), 0);
        }
    }

    // Round-trip .cad estendido (9 pinos + ints estendidos + trailing_str)
    let bytes = serialize_cad_bytes(&doc);
    let text = String::from_utf8(bytes).expect("utf8");
    let parsed = parse_cad_str(&text).expect("parse .cad");
    assert_eq!(parsed.items.len(), 3);

    let parsed_cyl = parsed.items.iter().find(|i| i.id == 2).expect("cyl 10502");
    let parsed_cfg = parse_native_actuator_config(parsed_cyl);
    assert_eq!(parsed_cfg, cfg);

    let parsed_lin = parsed.items.iter().find(|i| i.id == 3).expect("lin 10550");
    let parsed_lin_cfg = parse_native_actuator_config(parsed_lin);
    assert_eq!(parsed_lin_cfg.advance_speed_pct, 90);
    assert_eq!(parsed_lin_cfg.retract_speed_pct, 80);
    assert_eq!(parsed_lin_cfg.fc_retracted_tag, "-FC0");
    assert_eq!(parsed_lin_cfg.fc_extended_tag, "-FC1");
}

#[test]
fn todos_os_cad_abrem_simulam_e_gravam() {
    // 1. Verificar todas as categorias esquemáticas no catálogo
    let catalog = symbol_catalog();
    for cat in SymbolCategory::ALL {
        let count = catalog.iter().filter(|s| s.category == cat).count();
        assert!(count > 0, "Categoria {:?} sem símbolos no catálogo", cat);
    }

    // 2. Abrir, redimensionar ao grid [G-01]/[G-05], simular e gravar round-trip .cad
    // em todos os exemplos e nos projetos de ensaio
    let core = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut cad_files: Vec<_> = ["../../Projetos", "tests/fixtures/projetos"]
        .iter()
        .flat_map(|dir| std::fs::read_dir(core.join(dir)).expect(dir))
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
fn exportar_para_cad_diz_o_que_se_perde() {
    let example = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Projetos/Partida Direta.json");
    let doc = load_document(&example).unwrap();
    assert!(for_cad_export_in(Default::default(), &doc, 1, false).is_clean());

    let mut doc = SchematicDocument::default();
    assert!(place_by_id(&mut doc, "PAL1", (60, 60), 0).is_some());
    let report = for_cad_export_in(Default::default(), &doc, 1, false);
    assert_eq!(report.dropped.len(), 1, "{report:?}");
}

/// As conexões de 0 V e de 24 V passam a ser os polos que o `.cad` conhece, no mesmo sítio.
#[test]
fn as_conexoes_de_0_e_24_v_vao_para_o_cad_como_polos() {
    use rustsimu_core::symbols::params::set;
    let mut doc = SchematicDocument::default();
    for (id, tipo, volts) in [(1, 3033, "0"), (2, 3034, "24"), (3, 3034, "12")] {
        let mut item = sym(id, tipo, 60 * id, 60, "V");
        item.orientation = 2;
        set(&mut item, "volts", volts);
        doc.items.push(item);
    }
    let back = parse_cad_str(&serialize_cad_str(&doc)).unwrap();
    let kinds: Vec<i32> = back.items.iter().map(|i| i.tipo).collect();
    assert_eq!(kinds, [3009, 3008, 3034]);
    for (before, after) in doc.items.iter().zip(&back.items) {
        assert_eq!(item_pin_points(before), item_pin_points(after));
    }
}

#[test]
fn o_cad_guarda_a_largura_primeiro_e_volta_igual() {
    let path = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))
        .join("Projetos/Partida Direta.cad");
    let bytes = std::fs::read(&path).unwrap();
    let doc = parse_cad_bytes(&bytes).expect("abre o .cad");
    assert_eq!(
        (doc.settings.custom_width_mm, doc.settings.custom_height_mm),
        (279, 210)
    );
    // Os números da folha saem na mesma ordem em que entraram.
    let again = parse_cad_bytes(serialize_cad_str(&doc).as_bytes()).unwrap();
    assert_eq!(again.settings, doc.settings);
}

/// A legenda de um `.cad` do CADe_SIMU, da pasta dos exemplos.
fn legenda_de(name: &str) -> (SchematicDocument, TitleBlock) {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Projetos");
    let doc = load_document(&path.join(name)).expect(name);
    let block = doc.title_block.clone();
    (doc, block)
}

#[test]
fn a_legenda_do_cad_vem_com_cada_campo_no_seu_lugar() {
    // O CADe_SIMU enche a data cortada com asteriscos, que não separam campos.
    for (name, date, title, by) in [
        ("Partida Direta.cad", "21-Mar-2018", "", ""),
        ("Partida de Motores Escalonada.cad", "21-mar-2018", "", ""),
        ("EnchimentodeTanqueFluido.cad", "20-Apr-2016", "", ""),
        (
            "Estrela triângulo com inversão de rotação.cad",
            "-Mar-2016",
            "",
            "",
        ),
        (
            "Estrela triângulo com inversão de rotação automático.cad",
            "-2016",
            "Est. Triang. Rev. Autom.",
            "Rodrigo B.",
        ),
        (
            "Ligação três motores.cad",
            "ay-2016",
            "Ligação seq. 3 motores",
            "",
        ),
    ] {
        let (doc, block) = legenda_de(name);
        assert_eq!(block.drawn_date, date, "{name}");
        assert_eq!(block.title, title, "{name}");
        assert_eq!(block.drawn_by, by, "{name}");
        // Uma folha em uma: conta-a o programa. O nome do ficheiro também é ele que o sabe.
        assert_eq!(own_number(&doc), None, "{name}");
        for empty in [&block.subtitle, &block.signature, &block.file_ref] {
            assert_eq!(empty, "", "{name}");
        }
    }
}

#[test]
fn a_legenda_vai_para_o_cad_nos_campos_do_cade_simu() {
    let mut doc = build_dol_starter_preset();
    doc.title_block = TitleBlock {
        drawn_date: "26/12/2026".into(),
        drawn_by: "Ana".into(),
        title: "Bomba de água".into(),
        subtitle: "Comando".into(),
        signature: "Rev. B".into(),
        file_ref: "Bombagem da estação elevatória 3.cad".into(),
        ..TitleBlock::blank(String::new())
    };
    (doc.place.number, doc.place.total) = (2, 5);
    let text = serialize_cad_str(&doc);
    let blank = " ".repeat(11);
    let expected = format!(
        "&&&*26/12/2026 *Ana        *{blank}*{blank}*{}*{:<25}*26/12/2026 *2          *5          *Bombagem da estação e*1*1*1*1*1*1*1*1*1*1*1*1*1*1***",
        " ".repeat(25),
        "Bomba de água",
    );
    assert!(text.contains(&expected), "{text}");

    let back = parse_cad_str(&text).unwrap().title_block;
    assert_eq!(back.drawn_date, "26/12/2026");
    assert_eq!((&*back.drawn_by, &*back.title), ("Ana", "Bomba de água"));
    assert_eq!((&*back.sheet, &*back.subtitle), ("2 / 5", ""));
    assert_eq!(back.file_ref, "", "um nome cortado é o do próprio ficheiro");

    // Uma data por palavras é uma data, e não o subtítulo da 0.0.2.
    doc.title_block.drawn_date = "Natal".into();
    let back = parse_cad_str(&serialize_cad_str(&doc)).unwrap().title_block;
    assert_eq!((&*back.drawn_date, &*back.sheet), ("Natal", "2 / 5"));

    // Um número escrito à mão não tem total.
    doc.title_block.sheet = "A3".into();
    doc.title_block.file_ref = "Plano 33".into();
    let back = parse_cad_str(&serialize_cad_str(&doc)).unwrap();
    assert_eq!(own_number(&back), Some("A3"));
    assert_eq!(back.title_block.file_ref, "Plano 33");
}

#[test]
fn um_cad_gravado_pela_0_0_2_abre_como_antes() {
    let written = |fields: &str| {
        let text = serialize_cad_str(&build_dol_starter_preset());
        let (items, _) = text.rsplit_once("&&&*31/10/2026").unwrap();
        parse_cad_str(&format!("{items}&&&{fields}*1*1***$$$&&&***$$$&&&"))
            .unwrap()
            .title_block
    };
    let start = "*31/10/2026 *RustSimu   *31/10/2026 *Engenharia *RustSimu                 *Partida Direta Trifasica ";
    let block = written(&format!(
        "{start}*Potencia e *1 / 1      *DOL_3F.cad *Rev. A               "
    ));
    assert_eq!(block.title, "Partida Direta Trifasica");
    assert_eq!((&*block.subtitle, &*block.sheet), ("Potencia e", "1 / 1"));
    assert_eq!(
        (&*block.file_ref, &*block.signature),
        ("DOL_3F.cad", "Rev. A")
    );

    // Sem número, reconhece-se por o subtítulo não ser uma data.
    let block = written(&format!(
        "{start}*Comando    *           *           *                     "
    ));
    assert_eq!(
        (&*block.subtitle, &*block.drawn_date),
        ("Comando", "31/10/2026")
    );

    // Campos sem enchimento, separados só pelos asteriscos.
    let block = written("*1/2/2026*Ana*2/2/2026*Rui*Oficina*Bomba*3/2/2026*2*3*Plano");
    assert_eq!(
        (&*block.entity, &*block.title, &*block.sheet),
        ("Oficina", "Bomba", "2 / 3")
    );
    assert_eq!(
        (&*block.drawn_date, &*block.file_ref),
        ("1/2/2026", "Plano")
    );
}
