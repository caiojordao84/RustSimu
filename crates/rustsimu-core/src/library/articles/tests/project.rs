//! Os artigos nas peças de um projeto e na lista de materiais.

use super::{contactor, folder, page};
use crate::library::articles::*;

#[test]
fn as_pecas_da_biblioteca_passam_por_texto() {
    let mut parts: Vec<LibraryPart> = (crate::symbols::symbol_catalog().iter())
        .map(|s| LibraryPart::Native(s.tipo))
        .collect();
    for domain in 1..3 {
        let fluids = crate::library::fluid_entries(domain);
        for entry in fluids {
            let part = LibraryPart::Fluid(entry.classe.to_string());
            assert!(part.in_domain(domain), "{part:?} não está em {domain}");
            parts.push(part);
        }
    }
    parts.push(LibraryPart::Qet("00020".into()));
    for part in parts {
        assert_eq!(LibraryPart::from_code(&part.code()), Some(part.clone()));
        assert!(!part.name(AppLanguage::En).is_empty(), "{part:?}");
        let on = OnSheet::Part(part);
        let article = Article {
            part: on.code(),
            ..Default::default()
        };
        assert_eq!(article.on_sheet(), on);
    }
    for (code, on) in [
        ("cabo", OnSheet::Cable),
        ("", OnSheet::Nothing),
        ("t1", OnSheet::Nothing),
    ] {
        let article = Article {
            part: code.into(),
            ..Default::default()
        };
        assert_eq!(article.on_sheet(), on, "{code}");
    }
}

#[test]
fn o_artigo_e_do_aparelho_inteiro_e_faz_uma_linha_so() {
    // A bobina numa folha, um contacto noutra, outro contactor igual e um diferente.
    let mut pages = vec![
        page(&[(1, 9000, "-KM1"), (2, 9000, "KM2"), (3, 9000, "-KM3")]),
        page(&[(1, 7000, "KM1")]),
    ];
    let article = contactor();
    let mut list = PartsList::default();
    // Escolhido no contacto, fica também na bobina.
    assert!(assign(&mut pages, 1, 1, Some(&article)));
    assert!(assign(&mut pages, 0, 2, Some(&article)));
    assert!(!assign(&mut pages, 0, 2, Some(&article)), "já lá estava");
    adopt(&mut list, &article);
    assert_eq!(pages[0].doc.items[0].article, pages[1].doc.items[0].article);
    assert_eq!(pages[0].doc.items[0].value, "230 V");
    assert_eq!(
        pages[1].doc.items[0].value, "",
        "o valor é da peça principal"
    );

    let rows = parts::build_rows_in(AppLanguage::Pt, &pages, &list);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].tags, ["-KM1", "KM2"]);
    assert_eq!(
        (&*rows[0].description, rows[0].quantity),
        ("Contactor 9 A", 2)
    );
    assert_eq!(rows[0].subtotal_cents, Some(4900));
    assert_eq!(rows[1].tags, ["-KM3"]);
    // O contacto leva à mesma linha.
    let all = || pages.iter().flat_map(|p| &p.doc.items);
    let key = parts::device_key(&pages[1].doc.items[0], all()).unwrap();
    assert_eq!(key, rows[0].key);

    // Um contacto novo do KM1 ainda não tem artigo, mas é do mesmo aparelho.
    pages[1]
        .doc
        .items
        .extend(page(&[(5, 7001, "-KM1")]).doc.items);
    assert_eq!(
        parts::build_rows_in(AppLanguage::Pt, &pages, &list).len(),
        2
    );

    assert!(assign_row(&mut pages, &key, None));
    let rows = parts::build_rows_in(AppLanguage::Pt, &pages, &list);
    assert!(rows.iter().all(|r| r.data.model.is_empty()));
    assert!(pages
        .iter()
        .flat_map(|p| &p.doc.items)
        .all(|i| i.article.is_none()));
}

#[test]
fn o_preco_mudado_no_projeto_fica_ate_se_atualizar() {
    let mut catalog = Catalog::default();
    let id = catalog.add(contactor());
    let mut list = PartsList::default();
    adopt(&mut list, &contactor());
    let key = parts::article_key(&contactor().code());
    list.entry_mut(&key).price = "20".into();
    list.entry_mut(&key).excluded = true;
    list.manual.push(ManualLine {
        description: "Contactor de reserva".into(),
        quantity: "1".into(),
        data: PartData {
            model: "lc1d09p7".into(),
            brand: "Schneider".into(),
            ..Default::default()
        },
    });
    list.entry_mut("t9000|").model = "Outro".into();
    adopt(&mut list, &contactor());
    assert_eq!(list.entries[&key].price, "20");

    catalog.edit(id, |a| {
        a.price = "26".into();
        a.link.clear();
    });
    assert_eq!(refresh(&mut list, &catalog), 2);
    assert_eq!(list.entries[&key].price, "26");
    assert!(list.entries[&key].excluded);
    assert_eq!(list.entries[&key].link, contactor().link, "vazio não apaga");
    assert_eq!(list.manual[0].data.price, "26");
    assert_eq!(list.manual[0].description, "Contactor 9 A");
    assert_eq!(list.entries["t9000|"].price, "");
    assert_eq!(refresh(&mut list, &catalog), 0);
}

#[test]
fn guardar_no_catalogo_liga_os_aparelhos_da_linha() {
    let mut pages = vec![page(&[
        (1, 9000, "-KM1"),
        (2, 9000, "-KM2"),
        (3, 1000, "-M1"),
    ])];
    pages[0].doc.items[2].value = "1,5 kW".into();
    let mut list = PartsList::default();
    let rows = parts::build_rows_in(AppLanguage::Pt, &pages, &list);
    let mut catalog = Catalog::default();
    assert_eq!(keep(&mut catalog, &mut pages, &mut list, &rows[0]), None);

    list.entry_mut(&rows[0].key).model = "LC1D09P7".into();
    list.entry_mut(&rows[0].key).price = "19".into();
    let rows = parts::build_rows_in(AppLanguage::Pt, &pages, &list);
    let id = keep(&mut catalog, &mut pages, &mut list, &rows[0]).unwrap();
    let article = catalog.get(id).unwrap();
    assert_eq!(article.part, "t9000");
    assert_eq!(article.description, rows[0].description);
    let after = parts::build_rows_in(AppLanguage::Pt, &pages, &list);
    assert_eq!(after.len(), rows.len());
    assert!(crate::model::parts_list::is_article_key(&after[0].key));
    assert_eq!((after[0].quantity, after[0].unit_cents), (2, Some(1900)));
    // Outra vez: é o mesmo artigo.
    assert_eq!(
        keep(&mut catalog, &mut pages, &mut list, &after[0]),
        Some(id)
    );
    assert_eq!(catalog.search("").len(), 1);

    list.entry_mut(&after[1].key).model = "M3AA90".into();
    let rows = parts::build_rows_in(AppLanguage::Pt, &pages, &list);
    let motor = keep(&mut catalog, &mut pages, &mut list, &rows[1]).unwrap();
    assert_eq!(catalog.get(motor).unwrap().value, "1,5 kW");
    assert_eq!(pages[0].doc.items[2].value, "1,5 kW");
}

/// Dois contactores do mesmo modelo com valores diferentes: guardar não mexe na folha.
#[test]
fn guardar_no_catalogo_nao_muda_o_que_esta_escrito_na_folha() {
    let mut pages = vec![page(&[(1, 9000, "-KM1"), (2, 9000, "-KM2")])];
    pages[0].doc.items[0].value = "230 V".into();
    pages[0].doc.items[1].value = "24 V".into();
    let mut list = PartsList::default();
    let mut catalog = Catalog::default();
    for row in parts::build_rows_in(AppLanguage::Pt, &pages, &list) {
        list.entry_mut(&row.key).model = "LC1D09".into();
    }
    for row in parts::build_rows_in(AppLanguage::Pt, &pages, &list) {
        keep(&mut catalog, &mut pages, &mut list, &row).unwrap();
    }
    assert_eq!(catalog.search("").len(), 1);
    let values: Vec<&str> = pages[0].doc.items.iter().map(|i| &*i.value).collect();
    assert_eq!(values, ["230 V", "24 V"]);
    assert_eq!(
        parts::build_rows_in(AppLanguage::Pt, &pages, &list).len(),
        1
    );
}

#[test]
fn uma_peca_colada_noutro_projeto_traz_o_artigo() {
    let mut pages = vec![page(&[(1, 9000, "-KM1")])];
    assign(&mut pages, 0, 1, Some(&contactor()));
    // Sem o catálogo, sabem-se ao menos a marca e a referência.
    let mut list = PartsList::default();
    let rows = parts::build_rows_in(AppLanguage::Pt, &pages, &list);
    assert_eq!(
        (&*rows[0].data.brand, &*rows[0].data.model),
        ("Schneider", "LC1D09P7")
    );
    let mut catalog = Catalog::default();
    assert!(!adopt_missing(&mut list, &pages, &catalog));
    catalog.add(contactor());
    assert!(adopt_missing(&mut list, &pages, &catalog));
    assert!(!adopt_missing(&mut list, &pages, &catalog));
    assert_eq!(
        parts::build_rows_in(AppLanguage::Pt, &pages, &list)[0].unit_cents,
        Some(2450)
    );
}

#[test]
fn o_artigo_de_um_cabo_e_de_todos_os_tracos() {
    let mut pages = vec![page(&[]), page(&[])];
    for (n, p) in pages.iter_mut().enumerate() {
        let mut line = SchematicItem::new_graphic(1, crate::model::CABO, 0, 30, 60, 30);
        line.tag = "-W1".into();
        line.length_cm = (n == 0).then_some(1250);
        p.doc.items.push(line);
    }
    let article = Article {
        reference: "OLFLEX 110 4G1,5".into(),
        brand: "Lapp".into(),
        description: "Cabo de comando".into(),
        price: "1,20".into(),
        unit: "m".into(),
        value: "4G1,5".into(),
        part: OnSheet::Cable.code(),
        ..Default::default()
    };
    assert!(assign(&mut pages, 1, 1, Some(&article)));
    let mut list = PartsList::default();
    adopt(&mut list, &article);
    let rows = parts::build_rows_in(AppLanguage::Pt, &pages, &list);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].description, "Cabo de comando");
    assert_eq!((rows[0].quantity, rows[0].subtotal_cents), (13, Some(1560)));
    assert_eq!(crate::project::cables::collect(&pages)[0].kind, "4G1,5");
    let all = pages.iter().flat_map(|p| &p.doc.items);
    let key = parts::device_key(&pages[0].doc.items[0], all);
    assert_eq!(key.as_deref(), Some(&*rows[0].key));
}

/// O artigo não se perde nos formatos do projeto, nem ao passar por um programa que só guarda o
/// que conhece.
#[test]
fn o_artigo_vai_nos_ficheiros_do_projeto() {
    let dir = folder("projeto");
    let mut pages = vec![page(&[(1, 9000, "-KM1"), (2, 7000, "-KM1")])];
    let mut list = PartsList::default();
    assign(&mut pages, 0, 1, Some(&contactor()));
    adopt(&mut list, &contactor());
    list.manual.push(contactor().manual_line());
    for ext in ["toml", "json", "qet"] {
        let path = dir.join(format!("p.{ext}"));
        crate::files::io::save_project_with_parts(&path, &pages, 0, &list).unwrap();
        let back = crate::files::io::load_project(&path).unwrap();
        assert_eq!(back.parts, list, "{ext}");
        let articles = |p: &[ProjectPage]| -> Vec<Option<String>> {
            p[0].doc.items.iter().map(|i| i.article.clone()).collect()
        };
        assert_eq!(articles(&back.pages), articles(&pages), "{ext}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
