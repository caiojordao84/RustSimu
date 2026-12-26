use super::change::{index_at, next_size, parse};
use super::show::number;
use super::*;
use rustsimu_core::model::{ProjectPage, SchematicDocument};

const LANG: AppLanguage = AppLanguage::Pt;

#[test]
fn cada_modelo_aparece_uma_vez_e_o_da_folha_reconhece_se() {
    let mut pages = vec![ProjectPage::new(1, "Folha 1", SchematicDocument::default())];
    let mut shelf = Shelf::default();
    let of_sheet = |shelf: &Shelf, pages: &[ProjectPage]| {
        let all = entries(shelf, pages, LANG);
        let mine: Vec<_> = all.iter().filter(|e| e.is_of(&pages[0].doc)).collect();
        assert_eq!(mine.len(), 1, "{mine:?}");
        (all.len(), mine[0].clone())
    };
    let (count, entry) = of_sheet(&shelf, &pages);
    assert!(matches!(entry, Entry::Style(_)));

    // Um do projeto, que passa a do utilizador quando ele o salva.
    let mine = Arc::new(Template::blank("Oficina".into()));
    assert!(Entry::Own(mine.clone()).give(&mut pages[0].doc));
    assert!(!Entry::Own(mine.clone()).give(&mut pages[0].doc));
    let (more, entry) = of_sheet(&shelf, &pages);
    assert_eq!(more, count + 1);
    assert!(matches!(entry, Entry::Project(_)));
    shelf.save((*mine).clone(), "").unwrap();
    let (more, entry) = of_sheet(&shelf, &pages);
    assert_eq!(more, count + 1);
    assert!(matches!(entry, Entry::Own(_)));

    // Um pronto do programa continua a ser dele.
    let all = entries(&shelf, &pages, LANG);
    let ready = all.iter().find(|e| matches!(e, Entry::Ready(_))).unwrap();
    ready.give(&mut pages[0].doc);
    assert!(matches!(of_sheet(&shelf, &pages).1, Entry::Ready(_)));

    assert!(Entry::None.give(&mut pages[0].doc));
    assert!(matches!(of_sheet(&shelf, &pages).1, Entry::None));
}

#[test]
fn os_numeros_leem_se_com_virgula_ou_ponto() {
    assert_eq!(parse("30,5"), Some(305));
    assert_eq!(parse(" 30.5 "), Some(305));
    assert_eq!(parse("-3"), None);
    assert_eq!(parse("a"), None);
    assert_eq!(number(LANG, 305), "30,5");
    assert_eq!(number(AppLanguage::En, 305), "30.5");
    assert_eq!(number(LANG, 300), "30");
    assert_eq!(number(LANG, 1000), "100");
    assert_eq!((next_size(23, true), next_size(23, false)), (25, 20));
    assert_eq!((next_size(200, true), next_size(12, false)), (200, 12));
}

#[test]
fn a_celula_num_ponto() {
    let edges = [0.0, 10.0, 25.0, 40.0];
    let at = [-5.0, 0.0, 9.9, 10.0, 30.0, 40.0, 99.0].map(|v| index_at(&edges, v));
    assert_eq!(at, [0, 0, 0, 1, 2, 2, 2]);
    assert_eq!(index_at(&[0.0, 10.0], 5.0), 0);
}
