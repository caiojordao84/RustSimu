use super::*;
use crate::model::SchematicDocument;

fn blank(name: String, doc: SchematicDocument) -> ProjectPage {
    ProjectPage::new(0, name, doc)
}

fn pages(n: usize) -> Vec<ProjectPage> {
    let mut pages: Vec<_> = (0..n)
        .map(|i| blank(format!("F{}", i + 1), SchematicDocument::default()))
        .collect();
    renumber(&mut pages);
    pages
}

fn names(pages: &[ProjectPage]) -> Vec<&str> {
    pages.iter().map(|p| p.name.as_str()).collect()
}

#[test]
fn inserir_apagar_e_mover() {
    let mut p = pages(3);
    assert_eq!(insert(&mut p, 1, blank("N".into(), Default::default())), 1);
    assert_eq!(names(&p), ["F1", "N", "F2", "F3"]);
    assert_eq!(p.iter().map(|p| p.id).collect::<Vec<_>>(), [1, 2, 3, 4]);

    // A folha à vista continua a mesma quando se move outra.
    assert_eq!(move_to(&mut p, 3, 0, 3), Some(2));
    assert_eq!(names(&p), ["N", "F2", "F3", "F1"]);
    assert_eq!(move_to(&mut p, 1, 1, 1), None);

    assert_eq!(remove(&mut p, 3, 3), Some(2), "apagar a que está à vista");
    assert_eq!(remove(&mut p, 2, 0), Some(1), "apagar uma antes dela");
    assert_eq!(names(&p), ["F2", "F3"]);
    assert_eq!(remove(&mut p, 0, 1), Some(0));
    assert_eq!(remove(&mut p, 0, 0), None, "a última não se apaga");
}

#[test]
fn as_propriedades_levam_o_modelo_da_legenda_e_os_campos_dele() {
    let mut page = pages(1).remove(0);
    let before = page.clone();
    PageProperties::of(&page).apply(&mut page);
    assert_eq!(page, before, "sem mudar nada, a folha fica igual");

    let mut template = Template::blank("Oficina".into());
    template.cells.push(crate::model::title_block::Cell {
        text: "{Cliente} {titulo}".into(),
        ..Default::default()
    });
    let design = Some(Arc::new(template));
    let mut p = PageProperties::of(&page);
    p.pick_design(p.cajetin, design.clone());
    assert_eq!(p.extra, [("Cliente".to_string(), String::new())]);
    p.extra[0].1 = " Moinho ".into();
    (p.rows, p.columns) = ("99".into(), "x".into());
    p.apply(&mut page);
    assert_eq!(title_block::value(&page.doc, "cliente"), "Moinho");
    assert_eq!(title_block::template_of(&page.doc), design.as_ref());
    let s = &page.doc.settings;
    assert_eq!((s.effective_grid_rows(), s.effective_grid_cols()), (16, 8));

    // Com outro modelo, o que está escrito continua à vista até se apagar.
    let mut p = PageProperties::of(&page);
    p.pick_design(CajetinStyle::Cajetin2, None);
    assert_eq!(p.extra.len(), 1);
    p.extra[0].1.clear();
    p.apply(&mut page);
    assert!(page.doc.title_block.extra.is_empty());
    assert!(page.doc.title_block.design.is_none());
    assert_eq!(PageProperties::of(&page).extra, []);
}

#[test]
fn numero_pedido() {
    assert_eq!(parse_number(" 2 ", 3), Some(2));
    assert_eq!(parse_number("9", 3), Some(3));
    assert_eq!(parse_number("0", 3), Some(1));
    assert_eq!(parse_number("x", 3), None);
}

#[test]
fn propriedades_voltam_iguais() {
    let mut p = pages(1).remove(0);
    let mut props = PageProperties::of(&p);
    props.name = "Comando".into();
    props.title = "Prensa".into();
    props.pick_format(PageFormat::A3Format1);
    assert_eq!(
        (props.width_mm.as_str(), props.height_mm.as_str()),
        ("420", "297")
    );
    props.cajetin = CajetinStyle::Cajetin2;
    // Sem número próprio, o carimbo conta as folhas.
    props.sheet.clear();
    props.apply(&mut p);
    assert_eq!(p.name, "Comando");
    assert_eq!(title_block::sheet_number(&p.doc), "1 / 1");
    let back = PageProperties::of(&p);
    assert_eq!(back.title, "Prensa");
    assert_eq!(back.format, PageFormat::A3Format1);
    assert_eq!(back.cajetin, CajetinStyle::Cajetin2);
}

#[test]
fn grelha_com_limites() {
    let mut s = DocumentSettings::default();
    let rows = s.effective_grid_rows();
    assert_eq!(change_grid(&mut s, Grid::AddRow), GridChange::Now(rows + 1));
    s.grid_cols = 4;
    assert_eq!(change_grid(&mut s, Grid::RemoveColumn), GridChange::Limit);
    assert_eq!(change_grid(&mut s, Grid::AddColumn), GridChange::Now(5));
}

#[test]
fn propriedades_do_projeto_em_todas_as_folhas() {
    let mut pages = vec![
        ProjectPage::new(1, "A", SchematicDocument::default()),
        ProjectPage::new(2, "B", SchematicDocument::default()),
    ];
    let mut info = ProjectInfo::of(&pages, 1);
    assert_eq!(info.revision, "Rev 1.0");
    info.title = "QCG-01".into();
    info.author = "Ana".into();
    assert!(info.apply(&mut pages));
    assert!(!info.apply(&mut pages), "já estava");
    for page in &pages {
        assert_eq!(page.doc.title_block.title, "QCG-01");
        assert_eq!(page.doc.title_block.drawn_by, "Ana");
        assert_eq!(page.doc.title_block.signature, "Rev 1.0");
    }
    assert_eq!(ProjectInfo::of(&pages, 9), info);
}
