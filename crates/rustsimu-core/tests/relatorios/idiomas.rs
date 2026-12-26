//! O que sai do programa muda de língua, e o projeto não.

use rustsimu_core::export::{export_to_svg, ExportOptions};
use rustsimu_core::model::parts_list::{ManualLine, PartsList};
use rustsimu_core::model::ProjectPage;
use rustsimu_core::project::parts::build_rows_in;
use rustsimu_core::text::i18n::AppLanguage;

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
        let key = rustsimu_core::symbols::find_symbol(tipo).unwrap().name;
        for (lang, name) in AppLanguage::ALL.into_iter().zip(names) {
            assert_eq!(lang.tr(key), format!("{name} {poles}"), "{tipo}");
        }
        let concept = rustsimu_core::symbols::dictionary::global_concept_dictionary()
            .get_by_cade_tipo(tipo)
            .unwrap();
        assert_eq!(concept.name_pt, key, "{tipo}");
    }
}

/// Mudar de língua traduz o que o programa escreve, e deixa o que o utilizador escreveu.
#[test]
fn a_lista_e_o_carimbo_mudam_de_lingua_e_o_projeto_nao() {
    let mut doc = rustsimu_core::files::starter::build_dol_starter_preset();
    doc.title_block.title = "Bomba {} A".into();
    let pages = [ProjectPage::new(1, "Folha 1", doc)];
    let mut list = PartsList::default();
    list.manual.push(ManualLine {
        description: "Contato Auxiliar NA (NO)".into(),
        quantity: "3".into(),
        ..Default::default()
    });
    let ours = build_rows_in(AppLanguage::Pt, &pages, &list);
    let theirs = build_rows_in(AppLanguage::En, &pages, &list);
    assert_eq!(ours.len(), theirs.len());
    for row in &theirs {
        if row.manual.is_some() {
            assert_eq!(row.description, "Contato Auxiliar NA (NO)");
        } else {
            let same = ours.iter().find(|r| r.key == row.key).expect("mesma chave");
            assert_eq!((&row.quantity, &row.tags), (&same.quantity, &same.tags));
        }
    }
    let translated =
        |r: &rustsimu_core::project::parts::Row| r.description.contains("Three-phase contactor");
    assert!(theirs.iter().any(translated));
    let options = ExportOptions {
        language: AppLanguage::En,
        ..Default::default()
    };
    let svg = export_to_svg(&pages[0].doc, None, options);
    assert!(svg.contains(">Title<") && svg.contains("Bomba {} A"));
}

#[test]
fn um_erro_ao_gravar_aparece_inteiro_em_cada_lingua() {
    let path = std::env::temp_dir().join("rustsimu-pasta-que-nao-existe/a.csv");
    let error = rustsimu_core::base::paths::atomic_write(&path, "a;b").unwrap_err();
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
}

#[test]
fn as_palavras_dos_menus_em_cada_lingua() {
    for (lang, words) in [
        (AppLanguage::Pt, ["Arquivo", "Salvar"]),
        (AppLanguage::PtPt, ["Ficheiro", "Guardar"]),
        (AppLanguage::Es, ["Archivo", "Guardar"]),
        (AppLanguage::En, ["File", "Save"]),
    ] {
        assert_eq!(["Arquivo", "Salvar"].map(|word| lang.tr(word)), words);
    }
}
