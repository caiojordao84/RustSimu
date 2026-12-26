use super::*;
use crate::model::parts_list::{ManualLine, PartData};

const LANG: AppLanguage = AppLanguage::Pt;
const COIL: i32 = 9000;
const CONTACT: i32 = 7000;
const LAMP: i32 = 9010;

fn page(number: usize, parts: &[(i32, &str)]) -> ProjectPage {
    let mut doc = SchematicDocument::default();
    for (k, (tipo, tag)) in parts.iter().enumerate() {
        let sym = crate::symbols::find_symbol_ref(*tipo).unwrap();
        let mut item = sym.instantiate(k as i32 + 1, 30 * k as i32 + 30, 60, 0);
        item.tag = tag.to_string();
        doc.items.push(item);
    }
    ProjectPage::new(number, format!("Folha {number}"), doc)
}

/// A bobina da -K1 na folha 1, um contacto dela e uma lâmpada na folha 2.
fn project() -> (Vec<ProjectPage>, PartsList) {
    let pages = vec![
        page(1, &[(COIL, "-K1"), (COIL, "-K2")]),
        page(2, &[(CONTACT, "-K1"), (LAMP, "-H1")]),
    ];
    let mut list = PartsList::default();
    list.manual.push(ManualLine {
        description: "Cabo 3*1,5".into(),
        quantity: "12".into(),
        ..Default::default()
    });
    (pages, list)
}

fn table(page: &ProjectPage) -> &Table {
    let item = page.doc.items.iter().find(|i| i.is_parts_table()).unwrap();
    let table = page.doc.tables.get(item.id).unwrap();
    assert_eq!(
        (item.x2 - item.x1, item.y2 - item.y1),
        (table.width, table.height)
    );
    table
}

fn texts(page: &ProjectPage) -> Vec<&str> {
    table(page).labels.iter().map(|l| &*l.text).collect()
}

fn change(page: &mut ProjectPage, change: crate::editing::properties::Change) {
    let mut items = page.doc.items.iter_mut();
    let item = items.find(|i| i.is_parts_table()).unwrap();
    crate::editing::properties::apply(item, change);
}

/// Só o desenho, sem a moldura nem a legenda.
fn bare() -> crate::export::ExportOptions {
    crate::export::ExportOptions {
        include_cajetin: false,
        ..Default::default()
    }
}

#[test]
fn mostra_o_projeto_ou_so_a_folha() {
    use crate::editing::properties::Change;
    let (mut pages, list) = project();
    place(LANG, &mut pages, &list, 1, (150.0, 100.0));
    let all = texts(&pages[1]);
    assert_eq!(all[0], "Lista de peças");
    for text in ["-H1", "-K1, -K2", "Cabo 3*1,5", "12"] {
        assert!(all.contains(&text), "{text} em {all:?}");
    }
    assert!(!all.contains(&"Modelo") && !all.contains(&"Marca"));

    // A -K1 conta na folha da bobina, e a linha escrita à mão só no projeto.
    change(&mut pages[1], Change::TableScope(Scope::Sheet));
    assert!(refresh(LANG, &mut pages, &list));
    let here = texts(&pages[1]);
    assert!(here.contains(&"-H1"), "{here:?}");
    assert!(!here.iter().any(|t| t.contains("-K1") || t.contains("Cabo")));
    place(LANG, &mut pages, &list, 0, (150.0, 100.0));
    change(&mut pages[0], Change::TableScope(Scope::Sheet));
    refresh(LANG, &mut pages, &list);
    assert!(texts(&pages[0]).contains(&"-K1, -K2"));
}

#[test]
fn acompanha_o_esquema_e_a_lista() {
    let (mut pages, mut list) = project();
    place(LANG, &mut pages, &list, 1, (150.0, 100.0));
    assert!(!refresh(LANG, &mut pages, &list), "nada mudou");
    let before = table(&pages[1]).height;

    pages[0].doc.items.retain(|i| i.tag != "-K2");
    pages[1].doc.items.retain(|i| i.tag != "-H1");
    let key = parts::keys_by_tag(&pages).remove("K1").unwrap();
    *list.entry_mut(&key) = PartData {
        brand: "ACME".into(),
        ..Default::default()
    };
    assert!(refresh(LANG, &mut pages, &list));
    let now = texts(&pages[1]);
    assert!(now.contains(&"-K1") && now.contains(&"Marca") && now.contains(&"ACME"));
    assert!(table(&pages[1]).height < before);

    list.entry_mut(&key).excluded = true;
    list.manual.clear();
    refresh(LANG, &mut pages, &list);
    assert!(texts(&pages[1]).contains(&"Sem peças"));

    pages[1].doc.items.retain(|i| !i.is_parts_table());
    assert!(refresh(LANG, &mut pages, &list), "a tabela apagada sai");
}

#[test]
fn divide_se_em_colunas_para_caber_na_folha() {
    use crate::editing::properties::Change;
    // Cada lâmpada com o seu valor, para dar uma linha a cada uma.
    let tags: Vec<String> = (1..=70).map(|n| format!("-H{n}")).collect();
    let parts: Vec<_> = tags.iter().map(|t| (LAMP, t.as_str())).collect();
    let mut pages = vec![page(1, &parts)];
    for item in &mut pages[0].doc.items {
        item.value = item.tag.clone();
    }
    let list = PartsList::default();
    place(LANG, &mut pages, &list, 0, (150.0, 100.0));
    let listed = |page: &ProjectPage| -> Vec<String> {
        let texts = texts(page).into_iter();
        texts
            .filter(|t| t.starts_with("-H"))
            .map(Into::into)
            .collect()
    };
    assert!(table(&pages[0]).heads.len() > 1);
    assert!(table(&pages[0]).height <= room(&pages[0].doc).1);
    let item = pages[0].doc.items.last().unwrap();
    let doc = &pages[0].doc;
    let (w, h) = crate::model::page::sheet_dimensions_cad(doc);
    assert!(item.x1 >= MARGIN && item.x2 as f32 <= w - 6.0);
    let clear = item.y1 >= MARGIN && (item.y2 as f32) < h - 28.0;
    assert!(clear, "tapa o carimbo");
    assert_eq!(listed(&pages[0]), tags);
    // Com muitas TAG por linha, alarga-se antes de passar da largura da folha.
    for item in &mut pages[0].doc.items {
        let n = item.id as usize;
        item.value = (n / 3).to_string();
        if !item.is_parts_table() {
            item.tag = format!("-ESTACAO{n:02}");
        }
    }
    refresh(LANG, &mut pages, &list);
    let (w, h) = (table(&pages[0]).width, table(&pages[0]).height);
    let most = room(&pages[0].doc);
    assert!(w <= most.0 && h <= most.1, "{w}x{h} em {most:?}");
    for item in &mut pages[0].doc.items {
        if !item.is_parts_table() {
            item.tag = format!("-H{}", item.id);
            item.value = item.tag.clone();
        }
    }
    for n in 1..=MAX_COLUMNS {
        change(&mut pages[0], Change::TableColumns(n));
        refresh(LANG, &mut pages, &list);
        assert_eq!(table(&pages[0]).heads.len(), n as usize);
        assert_eq!(listed(&pages[0]), tags);
    }
    assert_eq!(split(&[], 3, 100).len(), 1, "o cabeçalho fica");
    assert_eq!(split(&[5, 5, 50, 5], 2, 100), [0..2, 2..4]);
}

#[test]
fn o_ecra_e_a_exportacao_escrevem_o_mesmo_no_mesmo_sitio() {
    use crate::base::scene::{Frame, Shape, Size};
    let (mut pages, list) = project();
    place(LANG, &mut pages, &list, 1, (150.0, 100.0));
    let doc = &pages[1].doc;
    let item = doc.items.iter().find(|i| i.is_parts_table()).unwrap();
    let (chosen, colors) = (Default::default(), Default::default());
    let view = crate::sheet::sheet_view::SheetView {
        zoom: crate::model::page::SVG_SCALE,
        pan: crate::base::scene::Vector::new(0.0, 0.0),
        ..crate::sheet::sheet_view::SheetView::new(doc, &chosen, &colors)
    };
    let mut frame = Frame::new(Size::new(3000.0, 2000.0));
    view.draw_item(&mut frame, item);
    let svg = crate::export::export_to_svg(doc, Some(&[item.id]), bare());
    let mut count = 0;
    for shape in &frame.shapes {
        if let Shape::Text(t) = shape {
            let (x, y) = (t.position.x, t.position.y + t.size * 0.78);
            let same = format!("x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"{:.1}\"", t.size);
            let line = svg.lines().find(|l| l.contains(&same));
            let line = line.unwrap_or_else(|| panic!("{} em {same}", t.content));
            assert!(line.contains(&format!(">{}</text>", t.content)));
            count += 1;
        }
    }
    assert_eq!(count, table(&pages[1]).labels.len());
    assert_eq!(svg.matches("<text").count(), count);
    let dxf = crate::export::export_to_dxf(doc, None, bare());
    assert!(String::from_utf8_lossy(&dxf).contains("Cabo 3*1,5"));
}

#[test]
fn guarda_se_e_reabre_em_todos_os_formatos() {
    use crate::editing::properties::Change;
    let (mut pages, list) = project();
    place(LANG, &mut pages, &list, 1, (150.0, 100.0));
    change(&mut pages[1], Change::TableScope(Scope::Sheet));
    change(&mut pages[1], Change::TableColumns(2));
    change(&mut pages[1], Change::TextSize(3.2));
    refresh(LANG, &mut pages, &list);
    let find = |pages: &[ProjectPage]| -> SchematicItem {
        let mut items = pages[1].doc.items.iter().filter(|i| i.is_parts_table());
        items.next().unwrap().clone()
    };
    let saved = find(&pages);
    let dir = std::env::temp_dir().join(format!("tabela-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for ext in ["toml", "json", "qet"] {
        let path = dir.join(format!("projeto.{ext}"));
        crate::files::io::save_project_with_parts(&path, &pages, 0, &list).unwrap();
        let mut again = crate::files::io::load_project(&path).unwrap();
        refresh(LANG, &mut again.pages, &again.parts);
        let item = find(&again.pages);
        let kept = |i: &SchematicItem| {
            (
                (i.x1, i.y1, i.x2, i.y2),
                Scope::of(i),
                columns(i),
                i.text_world_height(),
            )
        };
        assert_eq!(kept(&item), kept(&saved), "{ext}");
        assert_eq!(table(&again.pages[1]), table(&pages[1]), "{ext}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn no_cad_passa_a_linhas_e_textos() {
    let (mut pages, list) = project();
    place(LANG, &mut pages, &list, 1, (150.0, 100.0));
    let doc = &pages[1].doc;
    let bytes = crate::export::export_to_cad(doc, true);
    let read =
        crate::files::cad::parse_cad_str(&crate::base::cp1252::decode_cad_bytes(&bytes)).unwrap();
    let count = |tipo: i32| read.items.iter().filter(|i| i.tipo == tipo).count();
    let table = table(&pages[1]);
    assert_eq!(count(crate::model::TABELA_DE_PECAS), 0);
    assert_eq!(count(1), table.rules.len());
    assert_eq!(count(8), table.labels.len());
    assert!(read.items.iter().any(|i| i.trailing_str == "Cabo 3×1,5"));
    assert!(read.items.iter().any(|i| i.tag == "-H1"));
    let ids: std::collections::HashSet<i32> = read.items.iter().map(|i| i.id).collect();
    assert_eq!(ids.len(), read.items.len());
    let report = crate::files::conversion::for_cad_export_in(Default::default(), doc, 1, false);
    assert_eq!(report.notes.len(), 1);
}

#[test]
fn rodar_nao_vira_a_tabela() {
    use crate::editing::transform::{transform_selection, Op};
    let (mut pages, list) = project();
    let id = place(LANG, &mut pages, &list, 1, (150.0, 100.0));
    let size = (table(&pages[1]).width, table(&pages[1]).height);
    let doc = &mut pages[1].doc;
    let before = doc.clone();
    assert!(!transform_selection(doc, &[id].into(), Op::RotateCw, 3));
    assert_eq!(*doc, before);
    for op in [Op::RotateCw, Op::RotateCcw, Op::MirrorH, Op::MirrorV] {
        assert!(transform_selection(doc, &[id, 1, 2].into(), op, 3));
        let item = doc.items.iter().find(|i| i.id == id).unwrap();
        assert_eq!((item.x2 - item.x1, item.y2 - item.y1), size);
    }
}
