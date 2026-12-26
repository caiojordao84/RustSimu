//! O projeto inteiro: o que se grava volta igual, e um ficheiro estragado diz porquê.

use crate::comum::{load_document, sheet, Pasta};
use rustsimu_core::files::io::{load_project, save_document, save_project};
use rustsimu_core::model::{ProjectPage, SchematicDocument, SchematicItem};
use rustsimu_core::symbols::find_symbol;

fn two_sheets() -> Vec<ProjectPage> {
    let power = sheet("Potência Trifásica", &[(1, 1000, ""), (2, 6003, "-Q1")]);
    let command = sheet("Comando 24V", &[(3, 7000, "-KM1"), (4, 2000, "-S1")]);
    vec![
        ProjectPage::new(1, "Potência", power),
        ProjectPage::new(2, "Comando", command),
    ]
}

#[test]
fn as_folhas_voltam_iguais_em_cada_formato() {
    let dir = Pasta::nova();
    for ext in ["toml", "json", "qet"] {
        let path = dir.join(format!("p.{ext}"));
        save_project(&path, &two_sheets(), 1).expect(ext);
        let back = load_project(&path).expect(ext);
        let names: Vec<_> = back.pages.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(names, ["Potência", "Comando"], "{ext}");
        for (page, sent) in back.pages.iter().zip(two_sheets()) {
            assert_eq!(page.doc.items.len(), sent.doc.items.len(), "{ext}");
            assert_eq!(page.doc.title_block.title, sent.doc.title_block.title);
        }
    }
}

/// Uma peça sem equivalente nativo gravava o ficheiro com outra escala.
#[test]
fn um_qet_regravado_mantem_as_posicoes() {
    let dir = Pasta::nova();
    let path = dir.join("p.qet");
    let mut doc = SchematicDocument::default();
    let contactor = find_symbol(2001).unwrap().instantiate(1, 60, 60, 0);
    let mut corner = SchematicItem::new_symbol(50, 20000, 120, 60, "-X1");
    corner.qet_type = Some("corner".into());
    doc.items.extend([contactor, corner]);
    let places = |doc: &SchematicDocument| {
        let mut v: Vec<_> = doc.items.iter().map(|i| (i.tipo, i.x1, i.y1)).collect();
        v.sort_unstable();
        v
    };
    let expected = places(&doc);
    save_document(&path, &doc).unwrap();
    for _ in 0..2 {
        let back = load_document(&path).unwrap();
        assert_eq!(places(&back), expected);
        save_document(&path, &back).unwrap();
    }
}

#[test]
fn versao_do_projeto_e_erros_ao_abrir() {
    use rustsimu_core::model::{ProjectDocument, ProjectPage, SchematicDocument};

    // 1. Testa que ProjectDocument inclui versão padrão 1
    let proj = ProjectDocument::new(
        vec![ProjectPage::new(1, "Folha 1", SchematicDocument::default())],
        0,
    );
    assert_eq!(proj.version, 1);

    let json = serde_json::to_string(&proj).unwrap();
    assert!(
        json.contains("\"version\":1"),
        "JSON serializado deve conter o campo 'version': 1"
    );

    // 2. Testa desserialização de JSON antigo sem campo version (deve assumir version = 1 por padrão)
    let legacy_json = r#"{"pages":[{"id":1,"name":"Teste","doc":{"title_block":{"title":"","subtitle":"","drawn_by":"","drawn_date":"","scale":"","folio":"","organization":""},"settings":{"width":1040,"height":720,"grid_density":"Standard"},"items":[]}}],"active_page_index":0}"#;
    let parsed: ProjectDocument = serde_json::from_str(legacy_json).unwrap();
    assert_eq!(parsed.version, 1);

    // 3. Testa relatório de erro no load_project para JSON com campo de projeto inválido
    let dir = Pasta::nova();
    let bad_json_path = dir.join("bad.json");
    // pages como string em vez de array
    std::fs::write(&bad_json_path, r#"{"pages": "invalido"}"#).unwrap();

    let err = rustsimu_core::files::io::load_project(&bad_json_path)
        .unwrap_err()
        .to_string();
    assert!(
        err.contains("Erro ao ler projeto JSON"),
        "Deve acusar erro específico de projeto JSON em vez de fallback silencioso: {err}"
    );

    // 4. Testa rejeição de projeto com versão futura (version > CURRENT_PROJECT_VERSION)
    let future_json_path = dir.join("future.json");
    std::fs::write(
        &future_json_path,
        r#"{"version": 99, "pages": [], "active_page_index": 0}"#,
    )
    .unwrap();
    let err_future = rustsimu_core::files::io::load_project(&future_json_path)
        .unwrap_err()
        .to_string();
    assert!(
        err_future.contains("não suportada por esta versão do RustSimu"),
        "Deve rejeitar versão futura de projeto: {err_future}"
    );
}

#[test]
fn os_grupos_ficam_guardados() {
    let mut doc = SchematicDocument::default();
    let mut it1 = SchematicItem::new_symbol(1, 9000, 30, 30, "-KM1");
    let mut it2 = SchematicItem::new_symbol(2, 9000, 60, 30, "-KM2");
    let it3 = SchematicItem::new_symbol(3, 9000, 90, 30, "-KM3");

    // it1 e it2 pertencem ao grupo 42; it3 não tem grupo
    it1.group_id = Some(42);
    it2.group_id = Some(42);

    doc.items.push(it1);
    doc.items.push(it2);
    doc.items.push(it3);

    // Teste Roundtrip JSON
    let json_str = serde_json::to_string_pretty(&doc).expect("Serialização JSON falhou");
    assert!(json_str.contains("\"group_id\": 42"));

    let doc_json: SchematicDocument =
        serde_json::from_str(&json_str).expect("Deserialização JSON falhou");
    assert_eq!(doc_json.items[0].group_id, Some(42));
    assert_eq!(doc_json.items[1].group_id, Some(42));
    assert_eq!(doc_json.items[2].group_id, None);

    // Teste Roundtrip TOML
    let toml_str = toml::to_string_pretty(&doc).expect("Serialização TOML falhou");
    assert!(toml_str.contains("group_id = 42"));

    let doc_toml: SchematicDocument =
        toml::from_str(&toml_str).expect("Deserialização TOML falhou");
    assert_eq!(doc_toml.items[0].group_id, Some(42));
    assert_eq!(doc_toml.items[1].group_id, Some(42));
    assert_eq!(doc_toml.items[2].group_id, None);
}
