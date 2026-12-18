//! Fase 5: lista de peças gerada de todas as folhas, com os dados do utilizador guardados.

use cade_simu_rs::model::{ProjectPage, SchematicDocument, SchematicItem};
use cade_simu_rs::parts::{build_rows, total_cents, Field, ManualLine, PartData, PartsList, Row};
use cade_simu_rs::symbols::find_symbol;
use cade_simu_rs::{io, CadeSimuApp, Message};
use std::path::PathBuf;

fn add(doc: &mut SchematicDocument, tipo: i32, tag: &str, value: &str) {
    let id = doc.next_id();
    let x = 12 * (doc.items.len() as i32 + 1);
    let mut item = find_symbol(tipo)
        .map(|s| s.instantiate(id, x, 60, 0))
        .unwrap_or_else(|| SchematicItem::new_wire(id, tipo, x, 60, x, 60));
    item.tag = tag.into();
    item.value = value.into();
    doc.items.push(item);
}

/// Partida de dois motores: potência na folha 1, comando na folha 2.
fn project() -> Vec<ProjectPage> {
    let mut power = SchematicDocument::default();
    add(&mut power, 3005, "", "");
    add(&mut power, 6003, "-Q1", "");
    for (km, m) in [("-KM1", "-M1"), ("-KM2", "-M2")] {
        add(&mut power, 2001, km, "");
        add(&mut power, 1000, m, "4 kW");
    }
    add(&mut power, 6007, "-F1", "");
    let id = power.next_id();
    power
        .items
        .push(SchematicItem::new_wire(id, 4000, 0, 0, 60, 0));

    let mut command = SchematicDocument::default();
    add(&mut command, 3008, "", "");
    add(&mut command, 3009, "", "");
    add(&mut command, 8017, "-F1", "");
    for km in ["-KM1", "-KM2"] {
        add(&mut command, 9000, km, "");
        add(&mut command, 7000, km, "");
        add(&mut command, 7001, km, "");
    }
    add(&mut command, 8000, "-S1", "");
    add(&mut command, 8000, "-S2", "");
    add(&mut command, 8001, "-S0", "");
    add(&mut command, 9008, "-H1", "");
    vec![
        ProjectPage::new(1, "Potência", power),
        ProjectPage::new(2, "Comando", command),
    ]
}

fn row<'a>(rows: &'a [Row], tag: &str) -> &'a Row {
    rows.iter()
        .find(|r| r.tags.iter().any(|t| t == tag))
        .unwrap_or_else(|| panic!("{tag} fora da lista: {rows:#?}"))
}

fn price(list: &mut PartsList, rows: &[Row], tag: &str, value: &str) {
    list.entry_mut(&row(rows, tag).key).price = value.into();
}

#[test]
fn um_aparelho_por_tag_e_iguais_numa_linha() {
    let rows = build_rows(&project(), &PartsList::default());
    let summary: Vec<(String, u32)> = rows.iter().map(|r| (r.tags_label(), r.quantity)).collect();
    assert_eq!(
        summary,
        [
            ("-F1".to_string(), 1),
            ("-H1".to_string(), 1),
            ("-KM1, -KM2".to_string(), 2),
            ("-M1, -M2".to_string(), 2),
            ("-Q1".to_string(), 1),
            ("-S0".to_string(), 1),
            ("-S1, -S2".to_string(), 2),
        ],
        "{rows:#?}"
    );
    assert_eq!(row(&rows, "-KM1").description, "Contator Trifásico 3P");
    assert_eq!(
        row(&rows, "-M1").description,
        "Motor Assíncrono Trifásico, 4 kW"
    );
    assert!(row(&rows, "-F1").description.contains("Relé Térmico"));
}

#[test]
fn total_confere_em_centimos() {
    let pages = project();
    let mut list = PartsList::default();
    let rows = build_rows(&pages, &list);
    price(&mut list, &rows, "-KM1", "18,90");
    price(&mut list, &rows, "-M1", "1.234,56");
    price(&mut list, &rows, "-S1", "4,1");
    list.manual.push(ManualLine {
        description: "Cabo H07V-K 1,5 mm²".into(),
        quantity: "50".into(),
        data: PartData {
            price: "0,35".into(),
            ..PartData::default()
        },
    });
    let rows = build_rows(&pages, &list);
    assert_eq!(row(&rows, "-KM2").subtotal_cents, Some(3780));
    // 2 × 18,90 + 2 × 1234,56 + 2 × 4,10 + 50 × 0,35
    assert_eq!(total_cents(&rows), 3780 + 246_912 + 820 + 1750);

    // Uma linha posta fora deixa de contar.
    list.entry_mut(&row(&rows, "-M1").key).excluded = true;
    let rows = build_rows(&pages, &list);
    assert_eq!(total_cents(&rows), 3780 + 820 + 1750);
    let csv = cade_simu_rs::parts::to_csv(&rows, &list.currency);
    assert!(!csv.contains("Motor"), "{csv}");
    assert!(csv.contains("Total;63,50"), "{csv}");
}

#[test]
fn dados_seguem_o_tipo_quando_o_esquema_muda() {
    let mut pages = project();
    let mut list = PartsList::default();
    let rows = build_rows(&pages, &list);
    list.entry_mut(&row(&rows, "-KM1").key).model = "LC1D09".into();
    list.entry_mut(&row(&rows, "-M1").key).model = "W22 4 kW".into();

    add(&mut pages[0].doc, 2001, "-KM3", "");
    for item in &mut pages[0].doc.items {
        if item.tag == "-M2" {
            item.value = "7,5 kW".into();
        }
    }
    let rows = build_rows(&pages, &list);
    assert_eq!(row(&rows, "-KM3").quantity, 3);
    assert_eq!(row(&rows, "-KM3").data.model, "LC1D09");
    assert_eq!(row(&rows, "-M1").quantity, 1);
    assert_eq!(row(&rows, "-M1").data.model, "W22 4 kW");
    assert_eq!(row(&rows, "-M2").data.model, "", "outro valor, outra peça");
}

#[test]
fn lista_sobrevive_a_gravar_e_reabrir() {
    let pages = project();
    let mut list = PartsList {
        currency: "R$".into(),
        ..PartsList::default()
    };
    let rows = build_rows(&pages, &list);
    let km = list.entry_mut(&row(&rows, "-KM1").key);
    km.model = "LC1D09 \"<&>\"".into();
    km.brand = "Schneider".into();
    km.price = "18,90".into();
    list.entry_mut(&row(&rows, "-H1").key).excluded = true;
    list.manual.push(ManualLine {
        description: "Calha 40x40".into(),
        quantity: "3".into(),
        data: PartData::default(),
    });

    let dir: PathBuf = std::env::temp_dir().join(format!("rustsimu_lista_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for ext in ["json", "toml", "qet"] {
        let path = dir.join(format!("lista.{ext}"));
        io::save_project_with_parts(&path, &pages, 0, &list).unwrap();
        let back = io::load_project(&path).unwrap();
        assert_eq!(back.parts, list, "{ext}");
        let total = |p: &[ProjectPage], l: &PartsList| total_cents(&build_rows(p, l));
        assert_eq!(
            total(&back.pages, &back.parts),
            total(&pages, &list),
            "{ext}"
        );
    }
    // Sem nada preenchido, os ficheiros não mudam.
    let path = dir.join("vazio.json");
    io::save_project(&path, &pages, 0).unwrap();
    assert!(!std::fs::read_to_string(&path).unwrap().contains("parts"));
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn pecas_de_fluidos_entram_e_tubos_nao() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("Projetos")
        .join("Prensa Eletro-hidráulica.json");
    let pages = io::load_project(&path).unwrap().pages;
    let rows = build_rows(&pages, &PartsList::default());
    for tag in ["-A1", "-P1", "-V1", "-M1", "-KM1", "-Y1", "-B1"] {
        row(&rows, tag);
    }
    assert!(row(&rows, "-P1").description.contains("Bomba"));
    assert!(rows
        .iter()
        .all(|r| !r.description.to_lowercase().contains("tubo")));
}

#[test]
fn aplicacao_edita_exporta_e_imprime_a_lista() {
    let (mut app, _) = CadeSimuApp::new();
    app.pages = project();
    app.active_page_index = 0;
    app.doc = app.pages[0].doc.clone();
    app.is_modified = false;

    let _ = app.update(Message::ShowPartsList);
    assert!(app.show_parts_list);
    let key = row(&app.parts_rows(), "-KM1").key.clone();
    let _ = app.update(Message::PartsEdit(key.clone(), Field::Price, "10".into()));
    let _ = app.update(Message::PartsAddManual);
    let _ = app.update(Message::PartsEditManual(0, Field::Price, "2,5".into()));
    let _ = app.update(Message::PartsEditManual(0, Field::Quantity, "4".into()));
    assert!(app.is_modified);
    assert_eq!(total_cents(&app.parts_rows()), 2000 + 1000);

    // Apagar o preço não deixa lixo no ficheiro.
    let _ = app.update(Message::PartsEdit(key.clone(), Field::Price, String::new()));
    assert!(!app.parts.entries.contains_key(&key));
    let _ = app.update(Message::PartsRemoveManual(0));
    assert!(app.parts.is_empty());

    let _ = app.update(Message::PartsEdit(key, Field::Price, "10".into()));
    let dir = std::env::temp_dir().join(format!("rustsimu_lista_app_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let csv = dir.join("lista.csv");
    app.write_parts_csv(&csv).unwrap();
    let text = std::fs::read_to_string(&csv).unwrap();
    assert!(
        text.contains("-KM1, -KM2;Contator Trifásico 3P;2;;;10,00;20,00"),
        "{text}"
    );

    let pages_in = |pdf: &[u8]| {
        let s = String::from_utf8_lossy(pdf);
        s.matches("/Type /Page\n").count()
            + s.matches("/Type /Page/").count()
            + s.matches("/Type /Page ").count()
    };
    app.print_scope = cade_simu_rs::app::ExportScope::Project;
    let with = app.build_print_pdf_bytes().unwrap();
    app.print_include_parts = false;
    let without = app.build_print_pdf_bytes().unwrap();
    assert_eq!(pages_in(&with), pages_in(&without) + 1);

    let _ = app.update(Message::SelectPage(1));
    assert!(!app.show_parts_list, "escolher uma folha volta ao desenho");
    let _ = std::fs::remove_dir_all(&dir);
}
