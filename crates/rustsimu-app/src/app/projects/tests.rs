use super::*;

#[test]
fn cada_exemplo_aparece_uma_vez_e_no_formato_que_guarda_mais() {
    let dir = std::env::temp_dir().join(format!("rustsimu_exemplos_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for name in ["b.cad", "a.qet", "a.cad", "a.toml", "a.json", "leia.txt"] {
        std::fs::write(dir.join(name), "").unwrap();
    }
    let found = examples(&dir);
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(found, [dir.join("a.toml"), dir.join("b.cad")]);
}

#[test]
fn guarda_e_lista_so_projetos() {
    let base = std::env::temp_dir().join(format!("rustsimu-projetos-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let dir = base.join("projetos");
    assert!(list(&dir).is_empty(), "a pasta ainda não existe");
    for (name, text) in [("a.JSON", "1"), ("b.cad", "2"), ("foto.jpg", "3")] {
        std::fs::write(base.join(name), text).unwrap();
        keep(&base.join(name), &dir, true).unwrap();
    }
    let mut names: Vec<_> = list(&dir)
        .iter()
        .map(|p| p.file_name().unwrap().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["a.JSON", "b.cad"]);

    // O mesmo nome outra vez: fica a versão nova.
    std::fs::write(base.join("b.cad"), "novo").unwrap();
    let kept = keep(&base.join("b.cad"), &dir, true).unwrap();
    assert_eq!(std::fs::read_to_string(kept).unwrap(), "novo");

    // No navegador, o que lá está pode ter mudado desde então: ficam os dois.
    let receive = |text: &str| {
        std::fs::write(base.join("b.cad"), text).unwrap();
        keep(&base.join("b.cad"), &dir, false).unwrap()
    };
    assert_eq!(receive("novo"), dir.join("b.cad"), "é o mesmo");
    assert_eq!(receive("outro"), dir.join("b (2).cad"));
    assert_eq!(receive("terceiro"), dir.join("b (3).cad"));
    let first = std::fs::read_to_string(dir.join("b.cad")).unwrap();
    assert_eq!(first, "novo");
    std::fs::write(base.join("b.cad"), "novo").unwrap();
    assert_eq!(same(&base.join("b.cad"), &dir), Some(dir.join("b.cad")));
    assert_eq!(same(&dir.join("b.cad"), &dir), None);
    std::fs::write(base.join("b.cad"), "outro").unwrap();
    assert_eq!(same(&base.join("b.cad"), &dir), None);

    // Um projeto novo nunca tapa outro nem sai da pasta.
    let first = new_file(&dir, " a/../b ");
    assert_eq!(first, dir.join("a-..-b.toml"));
    std::fs::write(&first, "1").unwrap();
    assert_eq!(new_file(&dir, "a/../b"), dir.join("a-..-b (2).toml"));
    assert_eq!(new_file(&dir, "  "), dir.join("projeto.toml"));
    std::fs::remove_dir_all(&base).unwrap();
}

/// O formato base leva tudo: folhas, tubos, válvulas e a lista de peças.
#[test]
fn o_toml_nao_perde_nada() {
    let source = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../Projetos/Prensa Eletro-hidráulica.json"
    );
    let mut project = rustsimu_core::files::io::load_project(Path::new(source)).unwrap();
    project.parts.entry_mut("chave").brand = "WEG".into();
    let dir = std::env::temp_dir().join(format!("rustsimu-toml-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = new_file(&dir, "prensa");
    rustsimu_core::files::io::save_project_with_parts(&path, &project.pages, 0, &project.parts)
        .unwrap();
    let back = rustsimu_core::files::io::load_project(&path).unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert_eq!(back.parts, project.parts);
    assert_eq!(back.pages.len(), project.pages.len());
    for (a, b) in back.pages.iter().zip(&project.pages) {
        assert_eq!(a.name, b.name);
        assert_eq!(a.doc.items, b.doc.items);
    }
}
