use super::editor::Editor;
use super::*;
use crate::model::title_block::{stamp, Cell, Logo, Width};
use crate::model::ProjectDocument;
use crate::model::ProjectPage;

const LANG: AppLanguage = AppLanguage::Pt;
const SHEET: (f32, f32) = (330.0, 233.0);

fn long_sheet() -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    let block = &mut doc.title_block;
    block.title = "Linha de estampagem LE01 com alimentador, prensa e tapete de saída".into();
    block.subtitle = "Comando, potência, ar comprimido e hidráulica".into();
    block.entity = "Metalúrgica do Vale do Tejo, Lda.".into();
    block.drawn_by = "Departamento de engenharia elétrica".into();
    block.file_ref = "linha-de-estampagem-le01-revisao-final.toml".into();
    block.location = "Quadro geral de baixa tensão".into();
    block.function = "Alimentação da prensa".into();
    block.signature = "Aprovado por três pessoas diferentes".into();
    block.sheet = "Folha 12 do volume 3".into();
    doc
}

/// Cada texto cabe na célula onde está, com todos os modelos.
#[test]
fn nenhum_texto_sai_da_celula_dele() {
    let doc = long_sheet();
    for template in gallery() {
        let block = layout(&template, &doc, SHEET, LANG);
        let xs = template.column_edges(block.area[2]);
        let ys = template.row_edges();
        assert!(block.labels.len() > 5, "{}", template.name);
        for label in &block.labels {
            let (x0, x1) = (
                label.left() - block.area[0],
                label.left() + label.width() - block.area[0],
            );
            let (y0, y1) = (
                label.y - 0.36 * label.size - block.area[1],
                label.y + 0.36 * label.size - block.area[1],
            );
            let inside = template.cells.iter().any(|c| {
                xs[c.col] <= x0 + 0.01
                    && x1 <= xs[c.col + c.cols] + 0.01
                    && ys[c.row] <= y0 + 0.01
                    && y1 <= ys[c.row + c.rows] + 0.01
            });
            assert!(inside, "{}: {label:?}", template.name);
        }
    }
}

/// As letras são uma parte fixa da caixa: a qualquer escala o desenho é o mesmo, só maior.
#[test]
fn as_letras_acompanham_as_caixas_no_ecra() {
    use crate::base::scene::{Frame, Shape, Size};
    let doc = long_sheet();
    let block = of(&doc, crate::project::xref::sheet_dimensions(&doc), LANG).unwrap();
    let selected = std::collections::HashSet::new();
    let colors = crate::project::wires::WireColors::default();
    for zoom in [0.2, 0.5, 1.0, 3.0, 12.0, 40.0] {
        let mut frame = Frame::new(Size::new(800.0, 600.0));
        let view = crate::sheet::sheet_view::SheetView {
            zoom,
            ..crate::sheet::sheet_view::SheetView::new(&doc, &selected, &colors)
        };
        view.draw_sheet_and_cajetin(&mut frame);
        for label in &block.labels {
            let found = frame.shapes.iter().find_map(|s| match s {
                Shape::Text(t) if t.content == label.text => Some(t.size),
                _ => None,
            });
            let size = found.unwrap_or_else(|| panic!("falta {:?}", label.text));
            assert!((size / zoom - label.size).abs() < 0.001, "{zoom}: {size}");
        }
    }
}

#[test]
fn a_folha_conta_se_sozinha() {
    let page = |name: &str| ProjectPage::new(1, name, SchematicDocument::default());
    let mut pages = vec![page("Potência"), page("Comando"), page("Ar")];
    stamp(&mut pages, Some("linha.toml"));
    let shown: Vec<String> = pages.iter().map(|p| sheet_number(&p.doc)).collect();
    assert_eq!(shown, ["1 / 3", "2 / 3", "3 / 3"]);
    assert_eq!(value(&pages[1].doc, "nome"), "Comando");

    // Tirada uma, as outras acertam-se.
    pages.remove(0);
    stamp(&mut pages, None);
    assert_eq!(sheet_number(&pages[1].doc), "2 / 2");

    // Um número escrito à mão fica; um "3 / 7" é do programa.
    pages[0].doc.title_block.sheet = "A-04".into();
    pages[1].doc.title_block.sheet = "3 / 7".into();
    assert_eq!(sheet_number(&pages[0].doc), "A-04");
    assert_eq!(sheet_number(&pages[1].doc), "2 / 2");
    assert_eq!(own_number(&pages[1].doc), None);

    // O ficheiro é o do projeto, se a folha não disser outro.
    pages[0].doc.title_block.file_ref.clear();
    assert_eq!(value(&pages[0].doc, "arquivo"), "linha.toml");

    let read: ProjectDocument =
        serde_json::from_str(&serde_json::to_string(&ProjectDocument::new(pages, 0)).unwrap())
            .unwrap();
    assert_eq!(sheet_number(&read.pages[1].doc), "2 / 2");
}

#[test]
fn campos_vazios_nao_deixam_tracos_soltos() {
    let mut doc = SchematicDocument::default();
    doc.title_block.title = "Título".into();
    doc.title_block.subtitle.clear();
    assert_eq!(expand(&doc, "{titulo} — {subtitulo}"), "Título");
    assert_eq!(expand(&doc, "{local} · {funcao}"), "");
    doc.title_block.function = "Comando".into();
    assert_eq!(expand(&doc, "{local} · {funcao}"), "Comando");
    // Sem campos, o texto fica como está; uma chaveta solta também.
    assert_eq!(expand(&doc, "Rev. {a - b"), "Rev. {a - b");
    doc.title_block
        .extra
        .insert("Cliente".into(), "Vale".into());
    assert_eq!(expand(&doc, "{cliente}: {encomenda}"), "Vale");
}

#[test]
fn os_campos_leem_se_na_lingua_do_utilizador() {
    let text = "{titulo} / {folha} {Cliente}";
    let shown = shown(AppLanguage::En, text);
    assert_eq!(shown, "{Title} / {Sheet} {Cliente}");
    assert_eq!(stored(&shown), text);
    assert_eq!(stored("{Título}"), "{titulo}");
    // Dois campos nunca têm o mesmo nome.
    for lang in AppLanguage::ALL {
        for (key, _) in FIELDS {
            let one = format!("{{{key}}}");
            assert_eq!(stored(&super::shown(lang, &one)), one, "{lang:?}");
        }
    }
}

#[test]
fn o_modelo_vai_com_o_projeto() {
    let mut full = builtin(CajetinStyle::Cajetin2)
        .unwrap()
        .localized(LANG, "Oficina".into());
    full.logos.push(sample_logo());
    full.cells[0].logo = full.logos[0].name.clone();
    let full = Arc::new(full);
    let other = Arc::new(Template {
        rows: vec![80, 80],
        ..(*full).clone()
    });
    let mut pages: Vec<ProjectPage> = (1..=4)
        .map(|n| ProjectPage::new(n, format!("F{n}"), SchematicDocument::default()))
        .collect();
    set(
        &mut pages[0].doc,
        CajetinStyle::Cajetin1,
        Some(full.clone()),
    );
    set(
        &mut pages[1].doc,
        CajetinStyle::Cajetin1,
        Some(other.clone()),
    );
    set(&mut pages[2].doc, CajetinStyle::None, Some(other));
    pages[3]
        .doc
        .title_block
        .extra
        .insert("Cliente".into(), "Vale".into());
    let project = ProjectDocument::new(pages, 0);
    let names: Vec<_> = project
        .title_blocks
        .iter()
        .map(|t| t.name.as_str())
        .collect();
    assert_eq!(names, ["Oficina", "Oficina (2)"]);

    let json = serde_json::to_string(&project).unwrap();
    let text = toml::to_string(&project).unwrap();
    for read in [
        serde_json::from_str::<ProjectDocument>(&json).unwrap(),
        toml::from_str(&text).unwrap(),
    ] {
        assert_eq!(read, project);
        assert_eq!(template_of(&read.pages[0].doc).unwrap(), &full);
        assert_eq!(template_of(&read.pages[1].doc).unwrap().rows, [80, 80]);
        // Escolher um modelo mostra a legenda, mesmo numa folha que não a tinha.
        assert_eq!(template_of(&read.pages[2].doc).unwrap().rows, [80, 80]);
        assert_eq!(read.pages[3].doc.title_block.extra["Cliente"], "Vale");
        let block = of(&read.pages[0].doc, SHEET, LANG).unwrap();
        assert_eq!(block.plates.len(), 1);
    }
    // Sem o modelo no ficheiro, a folha mostra o do programa.
    let lost = json.replace("\"title_blocks\"", "\"outra_coisa\"");
    let read: ProjectDocument = serde_json::from_str(&lost).unwrap();
    assert!(template_of(&read.pages[0].doc).unwrap().ours);
}

fn sample_logo() -> Logo {
    let svg = r##"<svg xmlns="http://www.w3.org/2000/svg" width="40" height="20"><rect width="40" height="20" fill="#d00"/></svg>"##;
    Logo::of("marca.svg".into(), svg.as_bytes().to_vec()).unwrap()
}

#[test]
fn o_logotipo_fica_dentro_da_celula_com_a_proporcao_dele() {
    let logo = sample_logo();
    let picture = logo.picture().unwrap();
    assert_eq!((picture.width, picture.height), (900, 450));
    assert_eq!(&picture.rgba[..4], [0xdd, 0, 0, 255]);
    let mut editor = Editor::new(Template::blank("L".into()));
    editor.select(0, 0, false);
    editor.select(1, 0, true);
    editor.merge();
    editor.add_logo(logo.clone());
    editor.add_logo(logo);
    assert_eq!(editor.template().logos.len(), 1);
    let doc = SchematicDocument::default();
    let block = layout(editor.template(), &doc, SHEET, LANG);
    let [x, y, w, h] = block.plates[0].area;
    assert!((w / h - 2.0).abs() < 0.01);
    assert!(x > block.area[0] && x + w < block.area[0] + block.area[2] / 4.0);
    assert!(y > block.area[1] && y + h < block.area[1] + block.area[3]);
    let svg = crate::export::export_to_svg(
        &{
            let mut doc = doc;
            set(
                &mut doc,
                CajetinStyle::Cajetin1,
                Some(Arc::new(editor.template().clone())),
            );
            doc
        },
        None,
        crate::export::ExportOptions::default(),
    );
    assert!(svg.contains("<image ") && svg.contains("data:image/svg+xml;base64,"));
    assert!(Logo::of("x.png".into(), b"nada disto".to_vec()).is_err());
}

#[test]
fn um_modelo_estragado_nao_serve() {
    let mut t = Template::blank("X".into());
    assert!(t.is_sound());
    let cell = |row, col, rows, cols| Cell {
        row,
        col,
        rows,
        cols,
        ..Default::default()
    };
    t.cells = vec![cell(0, 0, 2, 2), cell(1, 1, 1, 1)];
    assert!(!t.is_sound(), "sobrepostas");
    t.cells = vec![cell(0, 3, 1, 2)];
    assert!(!t.is_sound(), "fora da tabela");
    t.cells = vec![cell(usize::MAX, 0, 2, 1)];
    assert!(!t.is_sound());
    t.cells.clear();
    t.rows.clear();
    assert!(!t.is_sound(), "sem linhas");
    for t in gallery() {
        assert!(t.is_sound(), "{}", t.name);
    }
}

#[test]
fn as_colunas_ocupam_sempre_a_largura_toda() {
    let mut t = Template::blank("X".into());
    for columns in [
        vec![Width::Mm(300), Width::Rest(1000)],
        vec![Width::Mm(300), Width::Mm(300)],
        vec![Width::Share(900), Width::Share(900), Width::Rest(500)],
        vec![Width::Mm(9000), Width::Rest(300), Width::Rest(700)],
    ] {
        t.columns = columns;
        for total in [90.0, 318.0, 1100.0] {
            let edges = t.column_edges(total);
            assert!((edges.last().unwrap() - total).abs() < 0.01);
            assert!(edges.windows(2).all(|w| w[1] > w[0]), "{edges:?}");
        }
    }
    assert_eq!(String::from(Width::Mm(305)), "30.5mm");
    for w in [
        Width::Mm(300),
        Width::Mm(305),
        Width::Share(125),
        Width::Rest(1000),
    ] {
        assert_eq!(Width::try_from(String::from(w)), Ok(w));
    }
    assert!(Width::try_from("trinta".to_string()).is_err());
}

// --- O editor ------------------------------------------------------------------------------------

fn texts(editor: &Editor) -> Vec<(String, String)> {
    let named = |c: &Cell| (editor::cell_name(c.row, c.col), c.text.clone());
    editor.template().cells.iter().map(named).collect()
}

#[test]
fn linhas_e_colunas_levam_as_celulas_com_elas() {
    let mut e = Editor::new(Template::blank("X".into()));
    e.select(1, 2, false);
    e.set_text("fim");
    e.select(0, 0, false);
    e.select(1, 1, true);
    e.merge();
    e.set_text("bloco");
    assert_eq!(e.selection().rows, 2);

    // Uma coluna no meio do bloco alarga-o, e a de fora afasta-se.
    e.select(0, 2, false);
    e.insert_column(false);
    assert_eq!(e.template().columns.len(), 5);
    assert_eq!(
        texts(&e),
        [("A1".into(), "bloco".into()), ("D2".into(), "fim".into())]
    );
    e.undo();
    e.select(0, 0, false);
    assert_eq!(e.selection().cols, 2, "o bloco escolhe-se inteiro");
    e.insert_row(true);
    assert_eq!(e.template().rows.len(), 3);
    assert_eq!(e.selection().row, 2);
    e.undo();

    // Tirar a primeira coluna encolhe o bloco.
    e.split();
    e.select(0, 0, false);
    e.select(0, 1, true);
    e.merge();
    e.select(1, 0, false);
    e.delete_columns();
    assert_eq!(e.template().block_at(0, 0), (0, 0, 1, 1));
    assert_eq!(
        texts(&e),
        [("A1".into(), "bloco".into()), ("B2".into(), "fim".into())]
    );
    assert!(e.template().is_sound());

    // Nunca se tira tudo.
    e.select_all();
    e.delete_rows();
    e.delete_columns();
    assert_eq!(
        (e.template().rows.len(), e.template().columns.len()),
        (2, 3)
    );
}

#[test]
fn desfazer_junta_as_letras_de_um_campo() {
    let start = Template::blank("X".into());
    let mut e = Editor::new(start.clone());
    for text in ["F", "Fo", "Folha"] {
        e.set_text(text);
    }
    e.select(0, 1, false);
    e.set_text("B");
    e.undo();
    assert_eq!(texts(&e), [("A1".into(), "Folha".into())]);
    e.undo();
    assert_eq!(e.template(), &start);
    assert!(!e.is_changed() && !e.can_undo());
    e.redo();
    e.redo();
    assert_eq!(texts(&e).len(), 2);
    assert!(e.is_changed());
    e.set_bold(true);
    assert!(!e.can_redo());
}

#[test]
fn copiar_e_colar() {
    let mut e = Editor::new(Template::blank("X".into()));
    e.set_text("a");
    e.set_bold(true);
    e.copy();
    e.select(1, 1, false);
    e.select(1, 3, true);
    e.paste();
    assert_eq!(texts(&e).len(), 4);
    assert!(e.template().cell_at(1, 3).unwrap().bold);
    // Um bloco com células unidas; o que não cabe fica de fora.
    e.select(0, 0, false);
    e.select(0, 1, true);
    e.merge();
    e.copy();
    e.select(1, 3, false);
    e.paste();
    assert!(e.template().is_sound());
    e.select(1, 0, false);
    e.paste();
    assert_eq!(e.template().block_at(1, 1), (1, 0, 1, 2));
    e.cut();
    assert!(e.template().cell_at(1, 0).unwrap().is_blank());
}

#[test]
fn arrastar_um_limite_so_muda_as_duas_colunas() {
    for columns in [
        vec![Width::Rest(250); 4],
        vec![Width::Share(250); 4],
        vec![
            Width::Mm(300),
            Width::Rest(1000),
            Width::Mm(500),
            Width::Share(200),
        ],
        vec![
            Width::Rest(500),
            Width::Mm(500),
            Width::Rest(500),
            Width::Share(200),
        ],
    ] {
        for col in 0..3 {
            let mut e = Editor::new(Template {
                columns: columns.clone(),
                ..Template::blank("X".into())
            });
            let before = e.template().column_edges(318.0);
            let x = before[col + 1] - 9.0;
            e.drag_column(col, x + 4.0, 318.0);
            e.drag_column(col, x, 318.0);
            let after = e.template().column_edges(318.0);
            for (i, (a, b)) in before.iter().zip(&after).enumerate() {
                let want = if i == col + 1 { x } else { *a };
                assert!(
                    (want - b).abs() < 0.4,
                    "{columns:?} {col}: {before:?} {after:?}"
                );
            }
            e.undo();
            assert_eq!(e.template().columns, columns, "um passo só");
        }
    }
    let mut e = Editor::new(Template::blank("X".into()));
    e.drag_row(0, 20.0);
    assert_eq!(e.template().rows, [180, 100]);
    e.drag_row(0, -50.0);
    assert_eq!(e.template().rows, [15, 100]);
}

#[test]
fn as_setas_andam_e_alargam_a_selecao() {
    let mut e = Editor::new(Template::blank("X".into()));
    e.step(0, 1, false);
    e.step(1, 0, true);
    e.step(0, 1, true);
    let s = e.selection();
    assert_eq!((s.row, s.col, s.rows, s.cols), (0, 1, 2, 2));
    e.step(0, -1, true);
    assert_eq!(e.selection().cols, 1);
    e.step(0, -1, true);
    assert_eq!((e.selection().col, e.selection().cols), (0, 2));
    e.step(-1, 0, false);
    assert_eq!((e.selection().row, e.selection().rows), (0, 1));
    e.select_column(3, false);
    assert_eq!((e.selection().rows, e.selection().cols), (2, 1));
    e.select_row(1, false);
    assert_eq!((e.selection().row, e.selection().cols), (1, 4));
}

// --- Ficheiros -----------------------------------------------------------------------------------

#[test]
fn um_titleblock_vai_e_volta() {
    let mut e = Editor::new(
        builtin(CajetinStyle::Cajetin2)
            .unwrap()
            .localized(LANG, "A".into()),
    );
    e.add_logo(sample_logo());
    e.select(0, 1, false);
    e.select(1, 1, true);
    e.merge();
    e.set_text("{autor} & {Cliente}\nlinha 2");
    let text = to_titleblock(e.template());
    let back = from_titleblock(&text).unwrap();
    assert_eq!(back.columns, e.template().columns);
    assert_eq!(back.logos, e.template().logos);
    assert_eq!(back.block_at(1, 1), (0, 1, 2, 1));
    assert_eq!(
        back.cell_at(0, 1).unwrap().text,
        "{autor} & {Cliente}\nlinha 2"
    );
    assert_eq!(back.cell_at(0, 0).unwrap().logo, "marca.svg");
    assert_eq!(back.cell_at(0, 5).unwrap().text, "{folha}");
    for (a, b) in back.rows.iter().zip(&e.template().rows) {
        assert!((a - b).abs() <= 2);
    }
    assert!(from_titleblock("<project/>").is_none());
}

#[test]
fn os_modelos_do_utilizador_ficam_na_pasta() {
    let dir = std::env::temp_dir().join(format!("rustsimu-legendas-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let mut shelf = Shelf::open(dir.clone());
    assert_eq!(shelf.iter().count(), 0);
    let made = shelf
        .save(Template::blank("Oficina: A/B".into()), "")
        .unwrap();
    assert_eq!(shelf.free_name("Oficina: A/B"), "Oficina: A/B (2)");
    // Mudar o nome não deixa o antigo para trás.
    let renamed = Template {
        name: "Outra".into(),
        ..(*made).clone()
    };
    shelf.save(renamed.clone(), "Oficina: A/B").unwrap();
    let again = Shelf::open(dir.clone());
    let names: Vec<_> = again.iter().map(|t| t.name.clone()).collect();
    assert_eq!(names, ["Outra"]);

    // Um ficheiro de fora, nos dois formatos.
    let out = dir.join("fora");
    std::fs::create_dir_all(&out).unwrap();
    for file in ["m.titleblock", "m.toml"] {
        let path = out.join(file);
        shelf::write(&path, &renamed).unwrap();
        let read = shelf.import(&path).unwrap();
        assert!(read.is_sound());
    }
    std::fs::write(out.join("mau.toml"), "columns = 3").unwrap();
    assert!(shelf.import(&out.join("mau.toml")).is_err());
    shelf.delete("Outra").unwrap();
    assert!(shelf.get("Outra").is_none());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn mudar_de_unidade_nao_muda_a_largura() {
    let mut e = Editor::new(gallery::compact().localized(LANG, "A".into()));
    let total = 115.0;
    let before = e.template().column_edges(total);
    for to in [Width::Share(0), Width::Rest(0), Width::Mm(0)] {
        e.select_column(0, false);
        e.select_column(1, true);
        e.convert_columns(to, total);
        for (a, b) in e.template().column_edges(total).iter().zip(&before) {
            assert!((a - b).abs() < 0.2, "{to:?}: {a} e {b}");
        }
    }
    // Uma só, com outra a ficar com o resto.
    e.select_column(0, false);
    e.convert_columns(Width::Rest(0), total);
    e.select_column(1, false);
    e.convert_columns(Width::Rest(0), total);
    let edges = e.template().column_edges(total);
    assert!((edges[1] - before[1]).abs() < 0.2 && (edges[2] - before[2]).abs() < 0.2);
}

#[test]
fn um_campo_por_preencher_mostra_o_nome_ao_desenhar() {
    let mut doc = SchematicDocument {
        title_block: crate::model::TitleBlock::blank("25/12/2026".into()),
        ..Default::default()
    };
    doc.title_block.title = "Prensa".into();
    let mut template = gallery::compact().localized(LANG, "A".into());
    template.cells[0].text = "{Cliente}".into();
    let sample = sample(&doc, &template, LANG);
    assert_eq!(value(&sample, "titulo"), "Prensa");
    assert_eq!(value(&sample, "autor"), "{Autor}");
    assert_eq!(expand(&sample, "{cliente}"), "{Cliente}");
    // O que se guarda na folha não muda.
    assert_eq!(value(&doc, "autor"), "");
}

#[test]
fn escolher_uma_coluna_nao_leva_as_do_lado() {
    // Na compacta, o título atravessa as três colunas.
    let mut e = Editor::new(gallery::compact().localized(LANG, "A".into()));
    e.select_column(0, false);
    assert_eq!((e.selection().col, e.selection().cols), (0, 1));
    e.set_column_width(Width::Mm(300));
    let widths = [300, 405, 225].map(Width::Mm);
    assert_eq!(e.template().columns, widths);
    // A letra muda em todas as células em que ela toca, a unida incluída.
    e.set_size(40);
    let size = |e: &Editor, row, col| e.template().cell_at(row, col).unwrap().size;
    assert_eq!([size(&e, 0, 0), size(&e, 1, 2), size(&e, 2, 0)], [40; 3]);
    assert_eq!(size(&e, 0, 1), crate::model::title_block::TEXT_SIZE);
    assert_eq!(e.template().block_at(1, 0), (1, 0, 1, 3));
    // Arrastar o limite também não escolhe as outras.
    e.drag_column(1, 80.0, 115.0);
    assert_eq!((e.selection().col, e.selection().cols), (1, 1));
    // Unir leva-a inteira, para não a partir.
    e.select_column(0, false);
    e.merge();
    assert_eq!(e.template().block_at(0, 0), (0, 0, 3, 3));
    assert!(e.template().is_sound());
}

#[test]
fn o_toque_na_legenda_encontra_a() {
    let mut doc = SchematicDocument::default();
    let (w, h) = crate::project::xref::sheet_dimensions(&doc);
    assert!(is_at(&doc, w - FRAME - 2.0, h - FRAME - 2.0));
    assert!(!is_at(&doc, w - 1.0, h - 1.0) && !is_at(&doc, 40.0, 40.0));
    set(&mut doc, CajetinStyle::None, None);
    assert!(!is_at(&doc, w - FRAME - 2.0, h - FRAME - 2.0));
}
