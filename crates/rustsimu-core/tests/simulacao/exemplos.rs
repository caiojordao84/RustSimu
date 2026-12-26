//! Os exemplos trabalham como devem, acabados de abrir e depois de gravados noutro formato.

use crate::comum::{load_document, Pasta};
use crate::roteiros::{
    simulate_enchimento_de_tanque_fluido, simulate_estrela_triangulo_com_inversao,
    simulate_estrela_triangulo_com_inversao_automatico, simulate_estrela_triangulo_sem_inversao,
    simulate_exemplo_desconexao, simulate_inversao_rotacao_motor_trifasico,
    simulate_ligacao_tres_motores, simulate_partida_direta, simulate_partida_motores_escalonada,
};
use rustsimu_core::files::cad::{parse_cad_str, serialize_cad_str};
use rustsimu_core::files::io::*;
use rustsimu_core::files::qet::{export_doc_to_qet, load_qet_file, QetProject};
use rustsimu_core::model::*;
use rustsimu_core::sim::rules::{is_item_manual, is_item_momentary};
use rustsimu_core::symbols::dictionary::global_concept_dictionary;
use rustsimu_core::symbols::{classify_item_role, ApparatusRole};
use std::path::Path;

fn verify_doc_equivalence(a: &SchematicDocument, b: &SchematicDocument, ctx: &str) {
    assert_eq!(a.items.len(), b.items.len(), "{ctx}: items.len mismatch");
    assert_eq!(
        a.title_block.title, b.title_block.title,
        "{ctx}: title mismatch"
    );
    for (ia, ib) in a.items.iter().zip(b.items.iter()) {
        assert_eq!(ia.tipo, ib.tipo, "{ctx}: tipo mismatch");
        assert_eq!(ia.tag, ib.tag, "{ctx}: tag mismatch");
        assert_eq!(ia.value, ib.value, "{ctx}: value mismatch");
        assert_eq!(ia.pins, ib.pins, "{ctx}: pins mismatch");
        assert_eq!(
            (ia.x1, ia.y1, ia.x2, ia.y2),
            (ib.x1, ib.y1, ib.x2, ib.y2),
            "{ctx}: coords mismatch"
        );
        assert_eq!(
            ia.orientation, ib.orientation,
            "{ctx}: orientation mismatch"
        );
        assert_eq!(
            ia.trailing_str, ib.trailing_str,
            "{ctx}: trailing_str mismatch"
        );
    }
}

#[test]
fn os_exemplos_trabalham_igual_em_json_e_toml() {
    use std::path::Path;

    let manifest = Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."));
    let projetos_dir = if manifest.join("Projetos").is_dir() {
        manifest.join("Projetos")
    } else {
        manifest.parent().unwrap().join("Projetos")
    };

    #[allow(clippy::type_complexity)]
    let test_cases: Vec<(&str, fn(SchematicDocument, &str))> = vec![
        (
            "EnchimentodeTanqueFluido",
            simulate_enchimento_de_tanque_fluido,
        ),
        (
            "Inversão de rotação motor trifásico",
            simulate_inversao_rotacao_motor_trifasico,
        ),
        (
            "Estrela triângulo sem inversão de rotação",
            simulate_estrela_triangulo_sem_inversao,
        ),
        (
            "Estrela triângulo com inversão de rotação",
            simulate_estrela_triangulo_com_inversao,
        ),
        (
            "Estrela triângulo com inversão de rotação automático",
            simulate_estrela_triangulo_com_inversao_automatico,
        ),
        ("Ligação três motores", simulate_ligacao_tres_motores),
        ("Partida Direta", simulate_partida_direta),
        ("Exemplo Desconexão", simulate_exemplo_desconexao),
        (
            "Partida de Motores Escalonada",
            simulate_partida_motores_escalonada,
        ),
    ];

    let out_dir = Pasta::nova();
    for (stem, sim_fn) in test_cases {
        let cad_path = projetos_dir.join(format!("{stem}.cad"));
        let json_path = out_dir.join(format!("{stem}.json"));
        let toml_path = out_dir.join(format!("{stem}.toml"));

        // 1) Abre o projeto .cad original
        let doc_cad = load_document(&cad_path)
            .unwrap_or_else(|e| panic!("Erro ao abrir {:?}: {}", cad_path, e));
        assert!(
            !doc_cad.items.is_empty(),
            "Projeto {stem}.cad não deve estar vazio"
        );

        // 2) Salva como .json e .toml numa pasta temporária
        save_document(&json_path, &doc_cad)
            .unwrap_or_else(|e| panic!("Erro ao salvar {:?}: {}", json_path, e));
        save_document(&toml_path, &doc_cad)
            .unwrap_or_else(|e| panic!("Erro ao salvar {:?}: {}", toml_path, e));

        // 3) Reabre os arquivos .json e .toml (e testa roundtrip .cad em memória)
        let doc_json = load_document(&json_path)
            .unwrap_or_else(|e| panic!("Erro ao reabrir {:?}: {}", json_path, e));
        let doc_toml = load_document(&toml_path)
            .unwrap_or_else(|e| panic!("Erro ao reabrir {:?}: {}", toml_path, e));
        let cad_roundtrip = parse_cad_str(&serialize_cad_str(&doc_cad))
            .unwrap_or_else(|e| panic!("Erro no roundtrip .cad de {stem}: {}", e));

        // 4) Verifica equivalência estrutural completa
        verify_doc_equivalence(&doc_cad, &doc_json, &format!("{stem} (.cad vs .json)"));
        verify_doc_equivalence(&doc_cad, &doc_toml, &format!("{stem} (.cad vs .toml)"));
        verify_doc_equivalence(
            &doc_cad,
            &cad_roundtrip,
            &format!("{stem} (.cad vs .cad roundtrip)"),
        );

        // 5) Executa a simulação elétrica completa no .cad, no .json reaberto e no .toml reaberto
        sim_fn(doc_cad, &format!("{stem}.cad"));
        sim_fn(doc_json, &format!("{stem}.json"));
        sim_fn(doc_toml, &format!("{stem}.toml"));

        println!(
            "[OK] Projeto '{}' aberto (.cad), salvo e reaberto (.json e .toml) e simulado nas 3 versões com sucesso!",
            stem
        );
    }
}

/// Um botão de outro programa vale como o nosso: na simulação, nas referências e no `.cad`.
#[test]
fn um_botao_de_um_qet_vale_como_o_nosso() {
    let mut qet_pb = SchematicItem::new_symbol(1, 20000, 10, 10, "-S1");
    qet_pb.pins[0] = "13".to_string();
    qet_pb.pins[1] = "14".to_string();
    qet_pb.trailing_str =
        "qet:10_allpole/380_signaling_operating/20_push_buttons/push-button.elmt".to_string();
    let res = global_concept_dictionary()
        .resolve_item(&qet_pb)
        .expect("Botão QET externo deve resolver no dicionário canônico");
    assert_eq!(res.concept.concept_id, "el.act.pb.no");
    assert_eq!(res.concept.cade_tipo, Some(8000));
    assert_eq!(classify_item_role(&qet_pb), ApparatusRole::SwitchOrButton);
    assert!(is_item_manual(&qet_pb));
    assert!(is_item_momentary(&qet_pb));

    let mut mini_doc = SchematicDocument::default();
    mini_doc.items.push(qet_pb);
    let cad_str = serialize_cad_str(&mini_doc);
    let parsed_cad = parse_cad_str(&cad_str).expect("Deve parsear .cad exportado de item QET");
    assert_eq!(parsed_cad.items.len(), 1);
    assert_eq!(parsed_cad.items[0].tipo, 8000);
    assert_eq!(
        parsed_cad.items[0].concept_id.as_deref(),
        Some("el.act.pb.no")
    );
}

/// Cada condutor da folha liga bornes que existem, de elementos que existem.
fn confere_condutores(stem: &str, projeto: &QetProject) {
    let diag = &projeto.diagrams[0];
    for cond in &diag.conductors {
        let pontas = [
            ("1", &cond.element1, &cond.terminal1),
            ("2", &cond.element2, &cond.terminal2),
        ];
        for (n, uuid, borne) in pontas {
            assert!(
                uuid.starts_with('{') && uuid.ends_with('}'),
                "UUID element{n} inválido em {stem}.qet: {uuid}"
            );
            let elemento = diag
                .elements
                .iter()
                .find(|e| e.uuid == *uuid)
                .unwrap_or_else(|| {
                    panic!("Condutor referencia element{n} inexistente {uuid} em {stem}.qet")
                });
            let tipo = &elemento.element_type;
            let definicao = projeto
                .element_definitions
                .get(tipo)
                .unwrap_or_else(|| panic!("Definição embarcada ausente para {tipo} em {stem}.qet"));
            assert!(
                definicao.terminals.iter().any(|t| t.uuid == *borne),
                "Condutor referencia terminal{n} inexistente {borne} na definição {tipo} em {stem}.qet"
            );
        }
    }
}

/// As peças e os fios que contam: sem desenhos, sem nós e sem a peça vazia do CADe_SIMU.
fn componentes(doc: &SchematicDocument) -> Vec<&SchematicItem> {
    doc.items
        .iter()
        .filter(|i| {
            !i.is_wire()
                && !i.is_junction()
                && !i.is_graphic()
                && !(i.tipo == 20000 && i.tag == "XXX" && i.trailing_str.is_empty())
        })
        .collect()
}

/// As peças voltam iguais do `.qet`, e com o mesmo número de fios.
fn confere_pecas(stem: &str, doc_cad: &SchematicDocument, doc_qet: &SchematicDocument) {
    let (comps_cad, comps_qet) = (componentes(doc_cad), componentes(doc_qet));
    assert_eq!(
        comps_cad.len(),
        comps_qet.len(),
        "{stem}: quantidade de componentes elétricos diverge no .qet"
    );
    for (ca, cb) in comps_cad.iter().zip(comps_qet.iter()) {
        assert_eq!(ca.tipo, cb.tipo, "{stem}: tipo diverge");
        assert_eq!(ca.tag, cb.tag, "{stem}: tag diverge");
        assert_eq!(ca.value, cb.value, "{stem}: value diverge");
        assert_eq!(ca.pins, cb.pins, "{stem}: pins diverge");
        assert_eq!(
            (ca.x1, ca.y1),
            (cb.x1, cb.y1),
            "{stem}: coordenadas do componente {} divergem",
            ca.tag
        );
        assert_eq!(
            ca.orientation, cb.orientation,
            "{stem}: orientação de {} diverge",
            ca.tag
        );
        assert_eq!(
            ca.concept_id, cb.concept_id,
            "{stem}: concept_id de {} diverge",
            ca.tag
        );
    }

    let fios = |doc: &SchematicDocument| {
        let com_tamanho = |i: &&SchematicItem| i.is_wire() && (i.x1 != i.x2 || i.y1 != i.y2);
        doc.items.iter().filter(com_tamanho).count()
    };
    assert_eq!(
        fios(doc_cad),
        fios(doc_qet),
        "{stem}: quantidade de condutores válidos diverge no .qet"
    );
}

#[test]
fn os_exemplos_trabalham_igual_depois_de_passar_por_qet() {
    // Exporta todos os projetos da pasta Projetos/ como .qet,
    // valida a coleção embarcada e os condutores, reabre o .qet e executa a simulação completa
    let core = Path::new(env!("CARGO_MANIFEST_DIR"));
    let projetos_dir = core.join("../../Projetos");

    #[allow(clippy::type_complexity)]
    let test_cases: Vec<(&str, Option<fn(SchematicDocument, &str)>)> = vec![
        (
            "EnchimentodeTanqueFluido",
            Some(simulate_enchimento_de_tanque_fluido),
        ),
        (
            "Inversão de rotação motor trifásico",
            Some(simulate_inversao_rotacao_motor_trifasico),
        ),
        (
            "Estrela triângulo sem inversão de rotação",
            Some(simulate_estrela_triangulo_sem_inversao),
        ),
        (
            "Estrela triângulo com inversão de rotação",
            Some(simulate_estrela_triangulo_com_inversao),
        ),
        (
            "Estrela triângulo com inversão de rotação automático",
            Some(simulate_estrela_triangulo_com_inversao_automatico),
        ),
        ("Ligação três motores", Some(simulate_ligacao_tres_motores)),
        ("Partida Direta", Some(simulate_partida_direta)),
        ("Exemplo Desconexão", Some(simulate_exemplo_desconexao)),
        (
            "Partida de Motores Escalonada",
            Some(simulate_partida_motores_escalonada),
        ),
        // Só abre e fecha: tem peças soltas de propósito.
        ("teste", None),
    ];

    let out_dir = Pasta::nova();
    for (stem, maybe_sim_fn) in test_cases {
        let dir = match maybe_sim_fn {
            Some(_) => projetos_dir.clone(),
            None => core.join("tests/fixtures/projetos"),
        };
        let cad_path = dir.join(format!("{stem}.cad"));
        let qet_path = out_dir.join(format!("{stem}.qet"));

        let doc_cad = load_document(&cad_path)
            .unwrap_or_else(|e| panic!("Erro ao abrir {:?}: {}", cad_path, e));
        assert!(
            !doc_cad.items.is_empty(),
            "Projeto {stem}.cad não deve estar vazio"
        );

        // Todos os componentes elétricos do .cad devem ter concept_id atribuído pelo parser
        for item in componentes(&doc_cad) {
            assert!(
                item.concept_id.is_some(),
                "Item id={} tipo={} em {}.cad deveria ter concept_id",
                item.id,
                item.tipo,
                stem
            );
        }

        // Salva numa pasta temporária: os testes não mexem nos projetos do utilizador
        export_doc_to_qet(&doc_cad, &qet_path)
            .unwrap_or_else(|e| panic!("Erro ao exportar {:?}: {}", qet_path, e));

        let qet_xml = std::fs::read_to_string(&qet_path)
            .unwrap_or_else(|e| panic!("Erro ao ler {:?}: {}", qet_path, e));
        assert!(
            qet_xml.contains("<collection>") && qet_xml.contains("<category name=\"import\">"),
            "Arquivo {:?} deve conter coleção QET embarcada",
            qet_path
        );

        // Verifica integridade estrutural do diagrama QET (todos os condutores apontam para elementos e terminais existentes)
        let qet_proj = load_qet_file(&qet_path)
            .unwrap_or_else(|e| panic!("Erro ao parsear XML QET {:?}: {}", qet_path, e));
        assert_eq!(qet_proj.diagrams.len(), 1);
        let diag = &qet_proj.diagrams[0];
        assert!(
            !diag.elements.is_empty(),
            "Diagrama QET de {stem} deve conter elementos"
        );
        assert!(
            !diag.conductors.is_empty(),
            "Diagrama QET de {stem} deve conter condutores"
        );

        confere_condutores(stem, &qet_proj);

        // Reabre o .qet como SchematicDocument e verifica equivalência topológica/semântica e simulação
        let doc_qet = load_document(&qet_path)
            .unwrap_or_else(|e| panic!("Erro ao reabrir {:?}: {}", qet_path, e));

        confere_pecas(stem, &doc_cad, &doc_qet);

        // Roundtrip .qet -> .cad -> SchematicDocument
        let doc_cad_from_qet = parse_cad_str(&serialize_cad_str(&doc_qet))
            .unwrap_or_else(|e| panic!("Erro no roundtrip .qet -> .cad de {stem}: {}", e));
        verify_doc_equivalence(
            &doc_qet,
            &doc_cad_from_qet,
            &format!("{stem} (.qet vs .qet -> .cad)"),
        );

        if let Some(sim_fn) = maybe_sim_fn {
            sim_fn(doc_qet, &format!("{stem}.qet"));
            sim_fn(doc_cad_from_qet, &format!("{stem}.qet->.cad"));
        }
    }
}
