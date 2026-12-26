use super::*;
use crate::model::SchematicDocument;

/// Folhas "nome@local/função".
fn pages(all: &[&str]) -> Vec<ProjectPage> {
    let mut pages: Vec<ProjectPage> = (all.iter())
        .map(|text| {
            let (name, group) = text.split_once('@').unwrap_or((text, ""));
            let (location, function) = group.split_once('/').unwrap_or((group, ""));
            let mut page = ProjectPage::new(0, name, SchematicDocument::default());
            Group::new(location, function).write(&mut page);
            page
        })
        .collect();
    pages::renumber(&mut pages);
    pages
}

fn show(pages: &[ProjectPage]) -> Vec<String> {
    assert!(pages.iter().enumerate().all(|(i, p)| p.id == i + 1));
    let text = |p: &ProjectPage| {
        let g = Group::of(p);
        format!("{}@{}/{}", p.name, g.location, g.function)
    };
    pages.iter().map(text).collect()
}

fn tree(pages: &[ProjectPage], closed: &[Heading]) -> Vec<String> {
    let closed = closed.iter().cloned().collect();
    (rows(pages, &closed).iter())
        .map(|row| match row {
            Row::Heading {
                heading,
                depth,
                count,
                open,
            } => format!(
                "{}{} {} ({count})",
                "  ".repeat(*depth),
                if *open { "-" } else { "+" },
                heading.name()
            ),
            Row::Sheet { page, depth } => {
                format!("{}{}", "  ".repeat(*depth), pages[*page].name)
            }
        })
        .collect()
}

fn to(location: &'static str, function: &'static str) -> impl Fn(Group) -> Group {
    move |_| Group::new(location, function)
}

#[test]
fn a_arvore_vai_por_local_e_por_funcao() {
    let p = pages(&["Capa", "a@Q/Pot", "b@Q/Cmd", "c@Q/Cmd", "d@M", "e@/Texto"]);
    let all = [
        "Capa",
        "- Texto (1)",
        "  e",
        "- Q (3)",
        "  - Pot (1)",
        "    a",
        "  - Cmd (2)",
        "    b",
        "    c",
        "- M (1)",
        "  d",
    ];
    assert_eq!(tree(&p, &[]), all);
    let q = Heading::Location("Q".into());
    let cmd = Heading::Function(Group::new("Q", "Cmd"));
    let less = ["- Q (3)", "  - Pot (1)", "    a", "  + Cmd (2)", "- M (1)"];
    assert_eq!(tree(&p, std::slice::from_ref(&cmd))[3..8], less);
    assert_eq!(
        tree(&p, std::slice::from_ref(&q))[3..],
        ["+ Q (3)", "- M (1)", "  d"]
    );
    assert_eq!(above(&p[2]), [q, cmd]);
    // Sem locais nem funções é a lista de sempre.
    assert_eq!(tree(&pages(&["1", "2"]), &[]), ["1", "2"]);
}

#[test]
fn agrupar_junta_as_folhas_sem_trocar_a_ordem_dos_grupos() {
    let mut p = pages(&["1", "2", "3", "4"]);
    // "Esta e as seguintes": ficam onde estão.
    assert_eq!(following(&p, 1), [1, 2, 3]);
    assert_eq!(regroup(&mut p, 0, &[1, 2, 3], to("Q", "Pot")), Some(0));
    assert_eq!(show(&p), ["1@/", "2@Q/Pot", "3@Q/Pot", "4@Q/Pot"]);
    assert_eq!(regroup(&mut p, 0, &[3], to("Q", "Cmd")), Some(0));
    // Uma função nova a meio vai para a seguir ao grupo da folha de antes.
    assert_eq!(regroup(&mut p, 1, &[1], to("M", "Ar")), Some(1));
    assert_eq!(show(&p), ["1@/", "2@M/Ar", "3@Q/Pot", "4@Q/Cmd"]);
    // Juntar-se a um grupo que já existe, mesmo escrito de outra forma. À vista fica a mesma.
    assert_eq!(regroup(&mut p, 1, &[1], to(" q ", "CMD")), Some(2));
    assert_eq!(show(&p), ["1@/", "3@Q/Pot", "2@Q/Cmd", "4@Q/Cmd"]);
    assert_eq!(
        regroup(&mut p, 1, &[2], to("Q", "Cmd")),
        None,
        "igual não conta"
    );
    assert_eq!(splits(&p), 0);
}

#[test]
fn mudar_o_nome_de_um_local_pode_junta_lo_a_outro() {
    let mut p = pages(&["a@Q/Pot", "b@Q/Cmd", "c@M/Pot", "d@M/Ar"]);
    let m = sheets_of(&p, &Heading::Location("M".into()));
    let rename = |g: Group| Group::new("Q", &g.function);
    assert_eq!(regroup(&mut p, 3, &m, rename), Some(3));
    assert_eq!(show(&p), ["a@Q/Pot", "c@Q/Pot", "b@Q/Cmd", "d@Q/Ar"]);
    // Só as maiúsculas também se mudam.
    let q = sheets_of(&p, &Heading::Location("Q".into()));
    regroup(&mut p, 0, &q, |g| Group::new("q", &g.function)).unwrap();
    assert!(p.iter().all(|p| Group::of(p).location == "q"));
    assert_eq!(suggestions(&p).1, ["Pot", "Cmd", "Ar"]);
}

#[test]
fn mover_uma_folha_para_outro_grupo_muda_lhe_o_grupo() {
    let start = ["a@Q/Pot", "b@Q/Pot", "c@Q/Cmd", "d@M/Ar", "e@M/Ar"];
    let mut p = pages(&start);
    assert_eq!(move_to(&mut p, 0, 0, 1), Some(1));
    assert_eq!(show(&p)[..2], ["b@Q/Pot", "a@Q/Pot"], "no seu grupo, fica");
    let mut p = pages(&start);
    move_to(&mut p, 0, 0, 3).unwrap();
    assert_eq!(show(&p)[2..], ["d@M/Ar", "a@M/Ar", "e@M/Ar"]);
    let mut p = pages(&start);
    move_to(&mut p, 0, 4, 0).unwrap();
    assert_eq!(show(&p)[..2], ["e@Q/Pot", "a@Q/Pot"]);
    // A única folha de um grupo leva-o consigo, se não partir outro.
    let mut p = pages(&start);
    move_to(&mut p, 0, 2, 0).unwrap();
    assert_eq!(show(&p)[..2], ["c@Q/Cmd", "a@Q/Pot"]);
    assert_eq!(splits(&p), 0);
}

#[test]
fn largar_na_arvore_poe_no_grupo_da_linha_de_cima() {
    let start = ["Capa", "a@Q/Pot", "b@Q/Pot", "c@Q/Cmd", "d@M"];
    // 0 Capa, 1 Q, 2 Pot, 3 a, 4 b, 5 Cmd, 6 c, 7 M, 8 d
    let drop = |from: usize, at: usize| {
        let mut p = pages(&start);
        let all = rows(&p, &HashSet::new());
        let active = drop_at(&mut p, from, from, &all, at);
        assert_eq!(splits(&p), 0);
        active.map(|i| (i, show(&p)[i].clone()))
    };
    let at = |i: usize, text: &str| Some((i, text.to_string()));
    assert_eq!(drop(3, 4), at(2, "c@Q/Pot"));
    assert_eq!(drop(1, 6), at(2, "a@Q/Cmd"));
    assert_eq!(drop(0, 9), at(4, "Capa@M/"));
    assert_eq!(drop(4, 0), at(0, "d@/"));
    assert_eq!(drop(4, 2), at(1, "d@Q/"), "por baixo do local, sem função");
    assert_eq!(drop(2, 5), None, "no mesmo sítio");
    assert_eq!(drop(3, 5), at(3, "c@Q/Pot"), "muda só de grupo");
    // Num título fechado, a folha vai para o fim dele.
    let mut p = pages(&start);
    let closed = HashSet::from([Heading::Location("Q".into())]);
    let all = rows(&p, &closed);
    drop_at(&mut p, 0, 4, &all, 2).unwrap();
    assert_eq!(show(&p)[4], "d@Q/");
}

#[test]
fn os_grupos_sobem_e_descem() {
    let mut p = pages(&["a@Q/Pot", "b@Q/Cmd", "c@M"]);
    let cmd = Heading::Function(Group::new("Q", "Cmd"));
    assert_eq!(shift(&mut p, 0, &cmd, true), Some(1));
    assert_eq!(show(&p), ["b@Q/Cmd", "a@Q/Pot", "c@M/"]);
    assert_eq!(shift(&mut p, 0, &cmd, true), None);
    let q = Heading::Location("Q".into());
    assert_eq!(shift(&mut p, 2, &q, false), Some(0));
    assert_eq!(show(&p), ["c@M/", "b@Q/Cmd", "a@Q/Pot"]);
    assert_eq!(shift(&mut p, 2, &q, false), None);
}
#[test]
fn a_legenda_mostra_o_local_e_a_funcao() {
    use crate::base::scene::{Frame, Shape, Size};
    use crate::export::{export_to_svg, ExportOptions};
    use crate::model::{CajetinStyle, SchematicDocument};
    use crate::sheet::sheet_view::SheetView;

    let colors = crate::project::wires::WireColors::default();
    let mut doc = SchematicDocument::default();
    for style in [CajetinStyle::Cajetin1, CajetinStyle::Cajetin2] {
        doc.settings.set_cajetin_style(style);
        for (group, shown) in [
            (Group::default(), false),
            (Group::new("Quadro", "Ar"), true),
        ] {
            doc.title_block.location = group.location;
            doc.title_block.function = group.function;
            let chosen = HashSet::new();
            let mut frame = Frame::new(Size::new(1600.0, 1000.0));
            let view = SheetView {
                show_cajetin: true,
                ..SheetView::new(&doc, &chosen, &colors)
            };
            view.draw(&mut frame);
            let screen = frame.shapes.iter().any(|s| match s {
                Shape::Text(t) => t.content.contains("Quadro"),
                _ => false,
            });
            let options = ExportOptions {
                include_cajetin: true,
                ..Default::default()
            };
            let paper = export_to_svg(&doc, None, options);
            assert_eq!(screen, shown, "{style:?}");
            assert_eq!(paper.contains("Quadro · Ar"), shown, "{style:?}");
        }
    }
}
