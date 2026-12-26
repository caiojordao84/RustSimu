use super::*;
use crate::model::SchematicDocument;
use crate::project::wires::Conductor::{L1, L2, L3, N, PE};
use crate::sheet::parts_table;
use crate::text::i18n::AppLanguage;

const LANG: AppLanguage = AppLanguage::Pt;
const FASE: i32 = 4000;
const TERRA: i32 = 4010;

/// Uma folha com fios verticais nas colunas `xs`, de y = 30 a y = 90.
fn sheet(number: usize, xs: &[(i32, i32)]) -> ProjectPage {
    let mut doc = SchematicDocument::default();
    for (n, &(x, tipo)) in xs.iter().enumerate() {
        let id = n as i32 + 1;
        doc.items
            .push(SchematicItem::new_wire(id, tipo, x, 30, x, 90));
    }
    ProjectPage::new(number, format!("Folha {number}"), doc)
}

fn cable(page: &mut ProjectPage, name: &str, from: (i32, i32), to: (i32, i32)) -> i32 {
    let id = page.doc.next_id();
    let mut item = SchematicItem::new_graphic(id, crate::model::CABO, from.0, from.1, to.0, to.1);
    item.tag = name.into();
    page.doc.items.push(item);
    id
}

fn marks(cable: &Cable) -> Vec<&str> {
    cable.cores.iter().map(|c| c.mark.as_str()).collect()
}

fn motor() -> Vec<ProjectPage> {
    let wires = [(60, FASE), (66, FASE), (72, FASE), (78, TERRA)];
    vec![sheet(1, &wires), sheet(2, &[(60, FASE), (66, FASE)])]
}

#[test]
fn cada_fio_cruzado_e_um_condutor_da_esquerda_para_a_direita() {
    let mut pages = motor();
    // Da direita para a esquerda dá a mesma ordem; o fio de x = 60 fica de fora.
    let id = cable(&mut pages[0], "-W1", (90, 60), (63, 60));
    let all = collect(&pages);
    assert_eq!(all.len(), 1);
    assert_eq!(marks(&all[0]), ["1", "2", "GNYE"]);
    let at: Vec<_> = all[0].cores.iter().map(|c| (c.wire, c.at)).collect();
    assert_eq!(at, [(2, (66, 60)), (3, (72, 60)), (4, (78, 60))]);
    assert_eq!(all[0].lines, [(0, id)]);
}

#[test]
fn um_traco_na_diagonal_ou_so_a_tocar_tambem_cruza() {
    let mut pages = motor();
    cable(&mut pages[0], "-W1", (54, 54), (66, 66));
    cable(&mut pages[0], "-W2", (48, 60), (57, 60));
    // Paralelo aos fios, por cima de um deles.
    cable(&mut pages[0], "-W3", (72, 40), (72, 80));
    let all = collect(&pages);
    assert_eq!(all[0].cores.len(), 2);
    assert_eq!(all[0].cores[0].at, (60, 60));
    assert!(all[1].cores.is_empty() && all[2].cores.is_empty());
}

#[test]
fn o_mesmo_nome_noutra_folha_continua_o_cabo() {
    let mut pages = motor();
    let first = cable(&mut pages[0], "-W1", (54, 60), (69, 60));
    // Outra vez pelos mesmos fios: não são mais condutores.
    cable(&mut pages[0], "W1", (54, 75), (69, 75));
    cable(&mut pages[1], "-w1", (54, 60), (69, 60));
    let all = collect(&pages);
    assert_eq!(all.len(), 1);
    assert_eq!(marks(&all[0]), ["1", "2", "3", "4"]);
    assert_eq!(all[0].cores[3].page, 1);
    assert_eq!(all[0].lines.len(), 3);

    change(&mut pages, 0, first, &CableChange::Kind("LiYY 4x1".into()));
    change(&mut pages, 0, first, &CableChange::Length(Some(1250)));
    change(
        &mut pages,
        0,
        first,
        &CableChange::Marking(Marking::Control),
    );
    let last = pages[1].doc.items.last().unwrap();
    assert_eq!(
        (last.value.as_str(), last.length_cm),
        ("LiYY 4x1", Some(1250))
    );
    assert_eq!(marks(&collect(&pages)[0]), ["WH", "BN", "GN", "YE"]);

    // O nome muda só no traço escolhido, e nunca fica vazio.
    change(&mut pages, 0, first, &CableChange::Name(" ".into()));
    assert_eq!(collect(&pages).len(), 1);
    change(&mut pages, 0, first, &CableChange::Name("-W9".into()));
    let names: Vec<String> = collect(&pages).into_iter().map(|c| c.name).collect();
    assert_eq!(names, ["W1", "-W9"]);
}

#[test]
fn as_cores_seguem_as_normas() {
    let of = |m: Marking, roles: &[Conductor]| {
        m.marks(&roles.iter().copied().map(Some).collect::<Vec<_>>())
    };
    let power = |roles: &[Conductor]| of(Marking::Power, roles);
    assert_eq!(power(&[L1, N, PE]), ["BN", "BU", "GNYE"]);
    assert_eq!(power(&[L1, L2, PE]), ["BN", "BU", "GNYE"]);
    assert_eq!(power(&[L1, L2, L3, PE]), ["BN", "BK", "GY", "GNYE"]);
    assert_eq!(
        power(&[L1, L2, L3, N, PE]),
        ["BN", "BK", "GY", "BU", "GNYE"]
    );
    assert_eq!(power(&[L1; 5]), ["BN", "BK", "GY", "BU", "5"]);
    assert_eq!(of(Marking::Control, &[L1, PE, L2]), ["WH", "GNYE", "BN"]);
    assert_eq!(of(Marking::Control, &[L1; 45])[43..], ["RDBK", "45"]);
    // Todas as marcas de cor têm cor, e um número não.
    for mark in CONTROL.iter().chain(&["GNYE"]) {
        let (_, stripe) = mark_colors(mark).unwrap();
        assert_eq!(stripe.is_some(), mark.len() == 4, "{mark}");
    }
    assert_eq!([mark_colors("1"), mark_colors("12")], [None, None]);
}

#[test]
fn um_cabo_novo_fica_com_o_primeiro_nome_livre() {
    let mut pages = motor();
    cable(&mut pages[0], "-W1", (54, 60), (69, 60));
    cable(&mut pages[1], "W3", (54, 60), (69, 60));
    assert!(!name_new(&mut pages));
    cable(&mut pages[0], "", (54, 45), (69, 45));
    cable(&mut pages[0], "", (54, 48), (69, 48));
    assert!(name_new(&mut pages));
    let names: Vec<String> = collect(&pages).into_iter().map(|c| c.name).collect();
    assert_eq!(names, ["-W1", "-W2", "W3", "-W4"]);
}

#[test]
fn a_folha_mostra_o_nome_e_cada_condutor() {
    let mut pages = motor();
    let id = cable(&mut pages[0], "-W1", (54, 60), (84, 60));
    change(
        &mut pages,
        0,
        id,
        &CableChange::Kind("H07RV-F 4G2,5".into()),
    );
    change(&mut pages, 0, id, &CableChange::Length(Some(1250)));
    assert!(parts_table::refresh(LANG, &mut pages, &Default::default()));
    assert!(!parts_table::refresh(LANG, &mut pages, &Default::default()));
    let drawing = pages[0].doc.tables.get(id).unwrap();
    let texts: Vec<&str> = drawing.labels.iter().map(|l| l.text.as_str()).collect();
    assert_eq!(
        texts,
        ["-W1", "H07RV-F 4G2,5", "12,5 m", "1", "2", "3", "GNYE"]
    );
    assert_eq!(drawing.rules.len(), 5);
    // O nome fica antes da ponta onde o traço começa.
    assert!(drawing.labels[..3].iter().all(|l| l.right && l.x < 0.0));

    // Ao contrário, do outro lado; encostado à borda, onde couber.
    for (from, to, right) in [
        ((84, 60), (54, 60), false),
        ((12, 60), (84, 60), false),
        ((84, 60), (12, 60), false),
    ] {
        let item = pages[0].doc.items.last_mut().unwrap();
        ((item.x1, item.y1), (item.x2, item.y2)) = (from, to);
        parts_table::refresh(LANG, &mut pages, &Default::default());
        let name = &pages[0].doc.tables.get(id).unwrap().labels[0];
        assert_eq!(name.right, right, "{from:?}");
        assert!(from.0 as f32 + name.x > 84.0, "{from:?}");
    }
}

#[test]
fn nos_outros_formatos_o_cabo_e_linhas_e_textos() {
    let mut pages = motor();
    let id = cable(&mut pages[0], "-W1", (54, 60), (84, 60));
    change(
        &mut pages,
        0,
        id,
        &CableChange::Kind("H07RV-F 4G2,5".into()),
    );
    parts_table::refresh(LANG, &mut pages, &Default::default());
    let doc = &pages[0].doc;
    let flat = parts_table::flattened(doc).unwrap();
    assert!(!flat.iter().any(SchematicItem::is_cable));
    assert_eq!(flat.iter().filter(|i| i.is_conductor()).count(), 4);
    assert!(flat.iter().any(|i| i.trailing_str == "H07RV-F 4G2,5"));
    let cad = String::from_utf8_lossy(&crate::files::cad::serialize_cad_bytes(doc)).into_owned();
    assert!(cad.contains("H07RV-F 4G2,5"));
    let svg = crate::export::export_to_svg(doc, None, crate::export::ExportOptions::default());
    for text in [">-W1<", ">H07RV-F 4G2,5<", ">GNYE<"] {
        assert!(svg.contains(text), "{text}");
    }
    // Exportar só o cabo não corta o nome dele.
    let cable = doc.items.last().unwrap();
    let [x0, _, x1, _] = crate::sheet::sheet_view::drawn_extent(doc, &[cable], false).unwrap();
    assert!(x0 < 40.0 && x1 >= 84.0, "{x0} {x1}");
    // O ecrã desenha o mesmo.
    use crate::base::scene;
    use crate::sheet::sheet_view;
    let (chosen, colors) = (HashSet::new(), Default::default());
    let view = sheet_view::SheetView::new(doc, &chosen, &colors);
    let mut frame = scene::Frame::new(scene::Size::new(1200.0, 900.0));
    view.draw(&mut frame);
    let drawn = |text: &str| {
        let is = |s: &scene::Shape| matches!(s, scene::Shape::Text(t) if t.content == text);
        frame.shapes.iter().any(is)
    };
    assert!(drawn("-W1") && drawn("H07RV-F 4G2,5") && drawn("GNYE"));
    let dxf = crate::export::export_to_dxf(doc, None, crate::export::ExportOptions::default());
    assert!(String::from_utf8_lossy(&dxf).contains("GNYE"));
}

#[test]
fn a_lista_de_pecas_conta_os_metros() {
    use crate::model::parts_list::PartsList;
    use crate::project::parts::{build_rows_in, device_key, listed_devices};
    let mut pages = motor();
    let names = [(40, "-W1"), (50, "-W2"), (60, "-W3")];
    let ids = names.map(|(y, name)| cable(&mut pages[0], name, (54, y), (84, y)));
    cable(&mut pages[1], "-W1", (54, 60), (69, 60));
    let rows = |pages: &[ProjectPage], list: &PartsList| build_rows_in(LANG, pages, list);
    let list = PartsList::default();
    let row = &rows(&pages, &list)[0];
    assert_eq!((row.description.as_str(), row.quantity), ("Cabo", 3));

    for id in ids {
        change(&mut pages, 0, id, &CableChange::Kind("LiYY 4x1".into()));
    }
    change(&mut pages, 0, ids[0], &CableChange::Length(Some(1250)));
    change(&mut pages, 0, ids[1], &CableChange::Length(Some(300)));
    let row = &rows(&pages, &list)[0];
    assert_eq!(row.tags_label(), "-W1, -W2, -W3");
    let text = "Cabo, LiYY 4x1 (metros, sem o comprimento de -W3)";
    assert_eq!((row.description.as_str(), row.quantity), (text, 16));

    // O preço é por metro, e escreve-se em qualquer traço do cabo.
    let mut list = PartsList::default();
    let items = || pages.iter().flat_map(|p| p.doc.items.iter());
    let other = pages[1].doc.items.last().unwrap();
    let key = device_key(other, items()).unwrap();
    assert_eq!(key, row.key);
    list.entry_mut(&key).price = "2,50".into();
    change(&mut pages, 0, ids[2], &CableChange::Length(Some(450)));
    let row = &rows(&pages, &list)[0];
    assert_eq!(row.description, "Cabo, LiYY 4x1 (metros)");
    assert_eq!((row.quantity, row.subtotal_cents), (20, Some(5000)));
    let devices = listed_devices(LANG, &pages, &list);
    assert_eq!(devices.len(), 3);
    assert_eq!(devices[0].description, "Cabo, LiYY 4x1, 12,5 m");
    assert_eq!(devices[0].places.len(), 2);
}

#[test]
fn os_ficheiros_guardam_o_cabo() {
    let mut pages = motor();
    let id = cable(&mut pages[0], "-W1", (54, 60), (84, 60));
    change(
        &mut pages,
        0,
        id,
        &CableChange::Kind("H07RV-F 4G2,5".into()),
    );
    change(&mut pages, 0, id, &CableChange::Length(Some(1250)));
    change(&mut pages, 0, id, &CableChange::Marking(Marking::Power));
    parts_table::refresh(LANG, &mut pages, &Default::default());
    let before = collect(&pages);
    assert_eq!(marks(&before[0]), ["BN", "BK", "GY", "GNYE"]);
    let dir = std::env::temp_dir().join(format!("rustsimu-cabos-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    for ext in ["toml", "json", "qet"] {
        let path = dir.join(format!("cabo.{ext}"));
        crate::files::io::save_project(&path, &pages, 0).unwrap();
        let read = crate::files::io::load_project(&path).unwrap();
        let after = collect(&read.pages);
        assert_eq!(after.len(), 1, "{ext}");
        let of = |c: &Cable| (c.name.clone(), c.kind.clone(), c.length_cm, c.marking);
        assert_eq!(of(&after[0]), of(&before[0]), "{ext}");
        assert_eq!(marks(&after[0]), marks(&before[0]), "{ext}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
