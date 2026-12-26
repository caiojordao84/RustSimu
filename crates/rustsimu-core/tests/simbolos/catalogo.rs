//! O catálogo de peças e o dicionário de conceitos: nada falta nem se repete.

use std::collections::HashSet;

use crate::comum::pin;
use rustsimu_core::model::{Potential, SchematicDocument, SchematicItem, SUB_GRID_UNITS};
use rustsimu_core::sim::step_simulation;
use rustsimu_core::symbols::canonical::*;
use rustsimu_core::symbols::dictionary::ConceptDictionary;
use rustsimu_core::symbols::{find_symbol, symbol_catalog};

#[test]
fn solenoide_9003_no_dicionario_e_na_simulacao() {
    let dict = ConceptDictionary::build_builtin();
    let concept = dict
        .get_by_id("el.coil.solenoid")
        .expect("conceito de eletrovalvula");
    assert_eq!(concept.cade_tipo, Some(9003));
    assert!(dict.get_by_cade_tipo(9003).is_some());
    assert!(find_symbol(9003).is_some());

    let mut doc = SchematicDocument::default();
    let src_l = SchematicItem::new_symbol(1, 3000, 30, 30, "");
    let src_n = SchematicItem::new_symbol(2, 3001, 30, 90, "");
    let sol = SchematicItem::new_symbol(3, 9003, 30, 48, "-Y1");
    let p_a1 = pin(9003, 30, 48, 0);
    let p_a2 = pin(9003, 30, 48, 1);

    doc.items.extend([
        src_l,
        src_n,
        sol,
        SchematicItem::new_wire(4, 4000, 30, 30, p_a1.0, p_a1.1),
        SchematicItem::new_wire(5, 4009, 30, 90, p_a2.0, p_a2.1),
    ]);

    step_simulation(&mut doc, 40);
    assert!(
        doc.sim.get(3).active,
        "Bobina solenoide 9003 deve energizar"
    );
    assert_eq!(doc.sim.get(3).potential, Potential::L1);
}

#[test]
fn comando_e_protecao_na_grelha_e_no_dicionario() {
    let catalog = symbol_catalog();
    assert!(
        catalog.len() >= 126,
        "Catalogo deve conter no minimo os 126 simbolos da Fase 0 + Fase 1"
    );

    let sub = SUB_GRID_UNITS as i32;
    for sym in catalog {
        for p in &sym.pins {
            assert_eq!(
                p.conn_pos.0.rem_euclid(sub),
                0,
                "Pino '{}' de tipo {} X={} fora do sub-grid {}",
                p.default_label,
                sym.tipo,
                p.conn_pos.0,
                sub
            );
            assert_eq!(
                p.conn_pos.1.rem_euclid(sub),
                0,
                "Pino '{}' de tipo {} Y={} fora do sub-grid {}",
                p.default_label,
                sym.tipo,
                p.conn_pos.1,
                sub
            );
        }
    }

    let dict = ConceptDictionary::build_builtin();
    let mut ids = HashSet::new();
    for c in dict.concepts() {
        assert!(
            ids.insert(c.concept_id.clone()),
            "concept_id duplicado no dicionario: {}",
            c.concept_id
        );
    }

    for sym in catalog {
        assert!(
            dict.get_by_cade_tipo(sym.tipo).is_some(),
            "Tipo nativo {} ({}) sem mapeamento no ConceptDictionary",
            sym.tipo,
            sym.name
        );
    }
}

#[test]
fn motores_e_variadores_na_grelha_e_no_dicionario() {
    let catalog = symbol_catalog();
    assert!(
        catalog.len() >= 166,
        "Catalogo deve conter no minimo 71 (Fase 0) + 55 (Fase 1) + 40 (Fase 2) = 166 simbolos"
    );

    let sub = SUB_GRID_UNITS as i32;
    for sym in catalog {
        for p in &sym.pins {
            assert_eq!(
                p.conn_pos.0.rem_euclid(sub),
                0,
                "Pino '{}' de tipo {} X={} fora do sub-grid {}",
                p.default_label,
                sym.tipo,
                p.conn_pos.0,
                sub
            );
            assert_eq!(
                p.conn_pos.1.rem_euclid(sub),
                0,
                "Pino '{}' de tipo {} Y={} fora do sub-grid {}",
                p.default_label,
                sym.tipo,
                p.conn_pos.1,
                sub
            );
        }
    }

    let dict = ConceptDictionary::build_builtin();
    let mut ids = HashSet::new();
    for c in dict.concepts() {
        assert!(
            ids.insert(c.concept_id.clone()),
            "concept_id duplicado: {}",
            c.concept_id
        );
    }
    for sym in catalog {
        assert!(
            dict.get_by_cade_tipo(sym.tipo).is_some(),
            "Tipo nativo {} ({}) sem mapeamento no ConceptDictionary",
            sym.tipo,
            sym.name
        );
    }
}

#[test]
fn detetores_e_atuadores_na_grelha_e_no_dicionario() {
    let catalog = symbol_catalog();
    assert!(
        catalog.len() >= 193,
        "Catalogo completo deve conter ao menos 193 simbolos"
    );

    let sub = SUB_GRID_UNITS as i32;
    let dict = ConceptDictionary::build_builtin();

    let phase3_tipos = [
        7500, 7520, 7506, 7526, 7512, 7532, 7550, 7551, 7553, 7559, 7570, 7582, 7576, 7588, 7594,
        7600, 10500, 10501, 10502, 10503, 10504, 10505, 10506, 10507, 10508, 10509, 10550,
    ];

    for tipo in phase3_tipos {
        let s = find_symbol(tipo).unwrap_or_else(|| panic!("Falta tipo {tipo} no catalogo"));
        for p in &s.pins {
            assert_eq!(
                p.conn_pos.0.rem_euclid(sub),
                0,
                "Pino '{}' de tipo {} X={} fora do sub-grid {}",
                p.default_label,
                tipo,
                p.conn_pos.0,
                sub
            );
            assert_eq!(
                p.conn_pos.1.rem_euclid(sub),
                0,
                "Pino '{}' de tipo {} Y={} fora do sub-grid {}",
                p.default_label,
                tipo,
                p.conn_pos.1,
                sub
            );
        }
        let concept = dict
            .get_by_cade_tipo(tipo)
            .unwrap_or_else(|| panic!("Tipo {tipo} sem conceito no dicionario"));
        assert_eq!(concept.cade_tipo, Some(tipo));
    }
}

#[test]
fn botoes_e_interruptores_tem_os_dois_estados() {
    let expected_types = [
        8000, 8001, 8002, 8003, // Botões pulsadores
        8004, 8005, 8006, 8007, // Cogumelos pulsadores
        8008, 8009, 8010, 8011, // Chaves / Interruptores retentivos (8008 = DJ)
        8012, 8013, 8014, 8015, // Fim de Curso pulsadores
        8016, 8017, 8018, 8019, // Relé Térmico auxiliares
        8020, 8021, 8022, // Chaves Seletoras I-0-II, I-II-III, Inversora
        8023, // Botão Pulsador 2D
        8030, 8031, 8032, 8033,
        8034, // Botões de Parada de Emergência Retentivos com travas
    ];

    for &tipo in &expected_types {
        let sym =
            find_symbol(tipo).unwrap_or_else(|| panic!("Tipo {} deve existir no catálogo", tipo));
        assert!(
            !sym.idle_cmds.is_empty(),
            "Tipo {} deve ter comandos idle",
            tipo
        );
        assert!(
            !sym.active_cmds.is_empty(),
            "Tipo {} deve ter comandos active",
            tipo
        );
        if tipo != 8023 {
            assert!(
                !sym.pins.is_empty(),
                "Tipo {} deve ter pinos declarados",
                tipo
            );
        }
    }
}

#[test]
fn dicionario_encontra_pecas_e_desenhos() {
    let dict = global_dictionary().expect("Dicionário canônico global deve ser carregado");

    // 1. Lookup por ID 5-hex
    let motor = dict
        .get_by_id("00001")
        .expect("Elemento 00001 deve existir");
    assert_eq!(motor.id, "00001");
    assert_eq!(
        motor.kind,
        rustsimu_core::symbols::canonical::CanonicalKind::Motor
    );
    assert_eq!(motor.family, "cade_native");
    let rest = "simbolos/IEC/1000-motor-assincrono-trifasico.svg";
    let running = "simbolos/IEC/1000-motor-assincrono-trifasico-1.svg";
    assert_eq!(motor.files, [rest, running]);

    // 2. Lookup por slug legado
    let by_slug = dict
        .get_by_slug("1000_motor_assíncrono_trifásico")
        .expect("Lookup por slug legado deve funcionar");
    assert_eq!(by_slug.id, "00001");

    // 3. Resolução de caminhos SVG para os estados
    let path_repouso = dict
        .resolve_svg_path("00001", Some('0'))
        .expect("SVG de repouso deve existir");
    assert!(path_repouso.exists());
    assert!(path_repouso.ends_with(rest));

    let path_ativo = dict
        .resolve_svg_path("00001", Some('1'))
        .expect("SVG de estado ativo deve existir");
    assert!(path_ativo.exists());
    assert!(path_ativo.ends_with(running));

    // 4. Os dois estados leem-se pelo caminho, e o de repouso também pelo ID canônico
    for key in [
        "00001",
        &path_repouso.to_string_lossy(),
        &path_ativo.to_string_lossy(),
    ] {
        let parsed = rustsimu_core::symbols::svg_symbol::get_parsed_svg(key).expect(key);
        assert!(!parsed.shapes.is_empty(), "{key}");
    }

    // 5. O ID canônico manda sobre o resto
    let mut item = SchematicItem::new_symbol(10, 1000, 10, 20, "-M1");
    assert_eq!(item.symbol_id_or_slug(), None);
    item.symbol_id = Some("00001".into());
    assert_eq!(item.symbol_id_or_slug(), Some("00001"));

    // 6. Busca textual
    let results = dict.search("trifásico");
    assert!(
        !results.is_empty(),
        "Busca textual por 'trifásico' deve retornar elementos"
    );
    assert!(results.iter().any(|e| e.id == "00001"));
}

#[test]
fn pecas_sem_bornes_sao_blocos() {
    let dict = global_dictionary().expect("Dicionário canônico global deve existir");

    use rustsimu_core::symbols::canonical::CanonicalKind;

    // 1. Peça sem bornes é classificada como bloco
    let block_el = dict.get_by_id("00028").expect("Botão de painel 00028");
    assert_eq!(block_el.kind, CanonicalKind::Block);
    assert!(block_el.terminals.is_empty());
    assert!(!block_el.is_wireable());

    // 2. Elementos funcionais de esquema são wireable
    let motor_el = dict.get_by_id("00001").expect("Motor 00001 deve existir");
    assert_eq!(motor_el.kind, CanonicalKind::Motor);
    assert!(!motor_el.terminals.is_empty());
    assert!(motor_el.is_wireable());

    // 3. Fora a família nativa, o catálogo só tem peças que se podem ligar
    for family in ["electric", "pneumatic", "hydraulic"] {
        let found = dict.filter_elements("", Some(family), None);
        assert!(!found.is_empty(), "Família {family} vazia");
        assert!(found.iter().all(|e| e.is_wireable()));
    }
    for family in ["energy", "import", "logic"] {
        assert!(dict.filter_elements("", Some(family), None).is_empty());
    }
}

/// Os símbolos do catálogo grande entram com um módulo (6) entre polos.
#[test]
fn os_bornes_de_um_motor_do_catalogo_ficam_a_um_modulo() {
    let motor =
        rustsimu_core::symbols::svg_symbol::get_parsed_svg("00292").expect("motor de 6 bornes");
    assert!(!motor.is_cade_svg && !motor.is_qet_native);
    for (px, u) in [(-48.0, -6.0), (0.0, 0.0), (48.0, 6.0)] {
        assert!((motor.map_point(px, -100.0, 1.0).0 - u).abs() < 1e-4);
    }
}

#[test]
fn procura_esconde_os_elementos_do_qet_que_ja_sao_nossos() {
    assert!(rustsimu_core::symbols::dictionary::qet_slug_has_native(
        "push-button"
    ));
    assert!(rustsimu_core::symbols::dictionary::qet_slug_has_native(
        "coil"
    ));
    assert!(!rustsimu_core::symbols::dictionary::qet_slug_has_native(
        "um-elemento-que-nao-existe"
    ));
}
