//! As ferramentas da folha (FS593 e FS596 a FS599): o texto, a lista de peças, o retângulo, a
//! elipse e a imagem. O que se escolhe em cada uma vê-se na folha, fica no projeto e sai na
//! exportação.

use super::ensaio::FORMATS;
use crate::comum::bancada::{Bench, LAMP};
use crate::comum::Pasta;
use rustsimu_core::base::scene::{Frame, Horizontal, Shape, Size};
use rustsimu_core::editing::properties::{apply, Change};
use rustsimu_core::editing::transform::{transform_selection, Op};
use rustsimu_core::editing::{hit_test, place_image};
use rustsimu_core::export::{export_to_png, export_to_svg, ExportOptions};
use rustsimu_core::files::io;
use rustsimu_core::model::{SchematicDocument, SchematicItem, SheetImage, TextSide};
use rustsimu_core::sheet::parts_table::{self, Order};
use rustsimu_core::sheet::sheet_view::SheetView;
use rustsimu_core::text::i18n::AppLanguage;

const COIL: i32 = 9000;
const RED: [u8; 3] = [255, 0, 0];
const BLUE: [u8; 3] = [0, 0, 255];

/// 80 × 40 píxeis: a metade da esquerda vermelha, a outra azul.
fn picture() -> SheetImage {
    SheetImage::of("Bancada & Cia.png".into(), png()).unwrap()
}

fn png() -> Vec<u8> {
    let drawn =
        image::RgbImage::from_fn(80, 40, |x, _| image::Rgb(if x < 40 { RED } else { BLUE }));
    let mut png = std::io::Cursor::new(Vec::new());
    drawn.write_to(&mut png, image::ImageFormat::Png).unwrap();
    png.into_inner()
}

/// Uma folha com a imagem de 48 × 24 u centrada em (150, 90).
fn with_image() -> (Bench, i32) {
    let mut b = Bench::new(1);
    let id = place_image(b.doc(0), picture(), (150.0, 90.0));
    (b, id)
}

fn item(b: &mut Bench, id: i32) -> &mut SchematicItem {
    b.doc(0).items.iter_mut().find(|i| i.id == id).unwrap()
}

/// A única figura da folha com o tipo `tipo`.
fn only(b: &Bench, tipo: i32) -> &SchematicItem {
    let mut found = b.pages[0].doc.items.iter().filter(|i| i.tipo == tipo);
    let item = found.next().expect("está na folha");
    assert!(found.next().is_none(), "só uma");
    item
}

fn bare() -> ExportOptions {
    ExportOptions {
        include_cajetin: false,
        ..Default::default()
    }
}

/// A cor da folha exportada em cada ponto.
fn colors<const N: usize>(b: &Bench, at: [(f32, f32); N]) -> [[u8; 3]; N] {
    let doc = &b.pages[0].doc;
    let png = export_to_png(doc, None, bare(), 0.5).unwrap();
    let drawn = image::load_from_memory(&png).unwrap().into_rgb8();
    let (w, _) = rustsimu_core::project::xref::sheet_dimensions(doc);
    let scale = drawn.width() as f32 / w;
    at.map(|(x, y)| drawn.get_pixel((x * scale) as u32, (y * scale) as u32).0)
}

/// As formas que a folha desenha no ecrã.
fn shapes(doc: &SchematicDocument) -> Vec<Shape> {
    let (none, inks) = (Default::default(), Default::default());
    let mut frame = Frame::new(Size::new(1000.0, 700.0));
    SheetView::new(doc, &none, &inks).draw(&mut frame);
    frame.shapes
}

#[test]
fn a_imagem_vai_com_o_projeto_e_roda() {
    // O centro está em (150, 90): os pontos ficam 6 u para cada lado, na direção de cada metade.
    let side = [(144.0, 90.0), (156.0, 90.0)];
    let upright = [(150.0, 84.0), (150.0, 96.0)];
    let turned = [
        (vec![], side, [RED, BLUE]),
        (vec![Op::RotateCw], upright, [RED, BLUE]),
        (vec![Op::RotateCw, Op::RotateCw], side, [BLUE, RED]),
        (vec![Op::RotateCcw], upright, [BLUE, RED]),
        (vec![Op::MirrorH], side, [BLUE, RED]),
        (vec![Op::MirrorV], side, [RED, BLUE]),
        (vec![Op::MirrorH, Op::RotateCw], upright, [BLUE, RED]),
    ];
    for (ops, at, wanted) in turned {
        let (mut b, id) = with_image();
        for op in &ops {
            assert!(transform_selection(b.doc(0), &[id].into(), *op, 3));
        }
        assert_eq!(colors(&b, at), wanted, "{ops:?}");
        let drawn = shapes(&b.pages[0].doc);
        assert!(drawn.iter().any(|s| matches!(s, Shape::Image(..))));
        for format in FORMATS {
            let back = b.reopened(format);
            let (now, then) = (only(&back, 9), only(&b, 9));
            assert_eq!(now.picture, then.picture, "{ops:?} em .{format}");
            assert_eq!(now.trailing_str, "Bancada & Cia.png");
            let place = |i: &SchematicItem| (i.x1, i.y1, i.x2, i.y2, i.orientation);
            assert_eq!(place(now), place(then), "{ops:?} em .{format}");
            assert_eq!(colors(&back, at), wanted, "{ops:?} em .{format}");
        }
    }
}

/// Numa caixa quadrada, a imagem fica no meio dela ou enche-a.
#[test]
fn a_imagem_so_se_deforma_se_se_pedir() {
    let (mut b, id) = with_image();
    let image = item(&mut b, id);
    (image.y1, image.y2) = (66, 114);
    // Junto ao cimo da caixa, do lado vermelho.
    let corner = [(144.0, 70.0)];
    let kept = colors(&b, corner);
    assert_ne!(kept, [RED]);
    apply(item(&mut b, id), Change::KeepRatio(false));
    assert_eq!(colors(&b, corner), [RED]);
    for format in FORMATS {
        let back = b.reopened(format);
        assert_eq!(colors(&back, corner), [RED], "{format}");
        assert!(!only(&back, 9).keeps_ratio(), "{format}");
        assert_eq!(only(&back, 9).picture, only(&b, 9).picture, "{format}");
    }
}

/// Um projeto antigo só tinha o caminho: ao abrir, a imagem entra se o ficheiro lá estiver, e
/// depois já não precisa dele.
#[test]
fn uma_imagem_antiga_entra_no_projeto_ao_abrir() {
    let dir = Pasta::nova();
    let path = dir.join("logo.png");
    std::fs::write(&path, png()).unwrap();
    let mut b = Bench::new(1);
    for (id, name) in [(1, path.display().to_string()), (2, "/não/há.png".into())] {
        let mut old = SchematicItem::new_graphic(id, 9, 30 * id, 30, 30 * id + 24, 42);
        old.trailing_str = name;
        b.doc(0).items.push(old);
    }
    let opened = b.reopened("toml");
    std::fs::remove_file(&path).unwrap();
    let again = opened.reopened("toml");
    let [found, lost] = &again.pages[0].doc.items[..] else {
        panic!("duas imagens");
    };
    assert_eq!(found.trailing_str, "logo.png");
    assert!(found.picture.is_some());
    assert_eq!(
        (lost.picture.is_some(), lost.trailing_str.as_str()),
        (false, "/não/há.png")
    );
}

/// Um `.qet` de fora também traz as imagens dele: 80 × 40 píxeis a metade do tamanho, com o canto
/// antes de encolher em (100, 60).
#[test]
fn a_imagem_de_um_qet_de_fora_entra() {
    let data = picture().file().data.clone();
    let text = format!(
        r#"<project version="0.90" title="fora"><diagram title="1" cols="17" rows="8" colsize="60" rowsize="80" height="660" order="1">
<elements/><conductors/><images><image x="100" y="60" z="1" rotation="0" size="0.5" is_movable="1">{data}</image></images></diagram></project>"#
    );
    let dir = Pasta::nova();
    let path = dir.join("fora.qet");
    std::fs::write(&path, text).unwrap();
    let project = io::load_project(&path).unwrap();
    let b = Bench::of(project.pages);
    let image = only(&b, 9);
    // O centro fica em (140, 80), e a imagem passa a 40 × 20.
    assert_eq!((image.x1, image.y1, image.x2, image.y2), (120, 70, 160, 90));
    let again = b.reopened("qet");
    assert_eq!(only(&again, 9).picture, image.picture);
}

/// O fio na horizontal, por y = 90, com a figura à volta.
fn over_a_wire(tipo: i32) -> (Bench, i32) {
    let mut b = Bench::new(1);
    let doc = b.doc(0);
    doc.items
        .push(SchematicItem::new_wire(1, 4000, 60, 90, 240, 90));
    if tipo == 9 {
        let id = place_image(doc, picture(), (150.0, 90.0));
        return (b, id);
    }
    let mut figure = SchematicItem::new_graphic(2, tipo, 120, 75, 180, 105);
    figure.set_graphic_fill(true);
    figure.color = 0xFF0000;
    doc.items.push(figure);
    (b, 2)
}

/// Atrás do fio ou à frente dele: a ordem em que se desenha, a cor que sai e em que se pega.
#[test]
fn as_figuras_e_a_imagem_ficam_atras_ou_a_frente() {
    for tipo in [2, 3, 4, 5, 9] {
        let (mut b, id) = over_a_wire(tipo);
        let at = [(140.0, 90.0)];
        let behind = colors(&b, at)[0];
        assert_eq!(hit_test(&b.pages[0].doc.items, 140, 90), Some(1), "{tipo}");
        apply(item(&mut b, id), Change::Front(true));
        assert_eq!(hit_test(&b.pages[0].doc.items, 140, 90), Some(id), "{tipo}");
        let front = colors(&b, at)[0];
        assert!(
            front[0] > behind[0],
            "{tipo}: {behind:?} e depois {front:?}"
        );
        if tipo == 9 {
            assert_eq!(front, RED);
            let drawn = shapes(&b.pages[0].doc);
            assert!(matches!(drawn[drawn.len() - 2], Shape::Image(..)), "no fim");
        }
        for format in FORMATS {
            let back = b.reopened(format);
            assert!(only(&back, tipo).in_front(), "{tipo} em .{format}");
            assert_eq!(colors(&back, at)[0], front, "{tipo} em .{format}");
        }
        apply(item(&mut b, id), Change::Front(false));
        assert_eq!(colors(&b, at)[0], behind, "{tipo}: volta atrás");
    }
    // Uma linha não tem essa escolha.
    let mut line = SchematicItem::new_graphic(1, 1, 0, 0, 30, 0);
    apply(&mut line, Change::Front(true));
    assert!(!line.in_front());
}

/// O que se escolhe num retângulo e numa elipse reabre igual.
#[test]
fn as_formas_reabrem_como_estavam() {
    use rustsimu_core::model::GraphicLineStyle::Dash;
    for tipo in [2, 3] {
        let (mut b, id) = over_a_wire(tipo);
        for change in [
            Change::Color(0x0000FF),
            Change::StrokeWidth(3.0),
            Change::LineStyle(Dash),
            Change::Fill(false),
            Change::Front(true),
        ] {
            apply(item(&mut b, id), change);
        }
        for format in FORMATS {
            let back = b.reopened(format);
            let (now, then) = (only(&back, tipo), only(&b, tipo));
            assert_eq!((now.x1, now.y1, now.x2, now.y2), (120, 75, 180, 105));
            assert_eq!(now.graphic_line_style(), Dash, "{tipo} em .{format}");
            assert_eq!(now.graphic_stroke_width(), 3.0, "{tipo} em .{format}");
            assert_eq!(
                (now.color, now.graphic_has_fill(), &now.params),
                (then.color, then.graphic_has_fill(), &then.params),
                "{tipo} em .{format}"
            );
        }
    }
}

/// Os três lados, soltos e numa caixa de 60 u: as linhas prendem-se à esquerda, a meio ou à
/// direita dela, no ecrã, no SVG e no DXF.
#[test]
fn o_texto_alinha_se_dos_tres_lados() {
    for framed in [false, true] {
        for side in TextSide::ALL {
            let mut b = Bench::new(1);
            let mut text = SchematicItem::new_graphic(1, 8, 60, 60, 120, 90);
            text.trailing_str = "Avanço\nRecuo do cilindro".into();
            text.subvariant = i32::from(framed);
            if !framed {
                text.sync_text_bounds();
            }
            let (width, _) = text.text_local_size();
            b.doc(0).items.push(text);
            apply(item(&mut b, 1), Change::TextSide(side));

            let pad = if framed { 1.5 } else { 0.0 };
            let (anchor, x) = match side {
                TextSide::Left => (Horizontal::Left, pad),
                TextSide::Center => (Horizontal::Center, width as f32 / 2.0),
                TextSide::Right => (Horizontal::Right, width as f32 - pad),
            };
            let seen: Vec<(Horizontal, f32)> = (shapes(&b.pages[0].doc).iter())
                .filter_map(|s| match s {
                    Shape::Text(t) if t.content == "Avanço" || t.content.starts_with("Recuo") => {
                        Some((t.horizontal_alignment, t.position.x))
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(seen.len(), 2);
            let zoom =
                SheetView::new(&b.pages[0].doc, &Default::default(), &Default::default()).zoom;
            for (held, at) in seen {
                assert_eq!(held, anchor, "{side:?}");
                assert!((at / zoom - x).abs() < 0.01, "{side:?}: {at} em vez de {x}");
            }

            let svg = export_to_svg(&b.pages[0].doc, None, bare());
            let written = match side {
                TextSide::Left => "",
                TextSide::Center => r#"text-anchor="middle""#,
                TextSide::Right => r#"text-anchor="end""#,
            };
            assert!(svg.contains(written));
            assert_eq!(svg.contains("text-anchor"), side != TextSide::Left);

            for format in FORMATS {
                let back = b.reopened(format);
                let now = only(&back, 8);
                assert_eq!(now.text_side(), side, "{format}");
                assert_eq!(now.subvariant, i32::from(framed), "{format}");
                assert_eq!(now.text_local_size().0, width, "{format}");
                assert_eq!(now.trailing_str, only(&b, 8).trailing_str, "{format}");
            }
        }
    }
}

/// Três bobinas iguais, uma lâmpada e a tabela.
fn with_list() -> Bench {
    let mut b = Bench::new(1);
    for (tipo, tag, x) in [
        (LAMP, "-H1", 60),
        (COIL, "-K10", 90),
        (COIL, "-K2", 120),
        (COIL, "-K1", 150),
    ] {
        b.native(tipo, tag, (x, 60));
    }
    let list = Default::default();
    parts_table::place(AppLanguage::Pt, &mut b.pages, &list, 0, (120.0, 140.0));
    b
}

/// A primeira coluna da tabela, e se ela tem a quantidade.
fn column(b: &mut Bench) -> (Vec<String>, bool) {
    parts_table::refresh(AppLanguage::Pt, &mut b.pages, &Default::default());
    let doc = &b.pages[0].doc;
    let table = doc.tables.get(only(b, 11).id).unwrap();
    let texts = || table.labels.iter().map(|l| l.text.clone());
    let tags = texts().filter(|t| t.starts_with('-')).collect();
    (tags, texts().any(|t| t == "Qtd."))
}

#[test]
fn a_lista_junta_os_iguais_ou_separa_os_e_tem_tres_ordens() {
    let joined = "-K1, -K2, -K10";
    let cases: [(bool, Order, &[&str]); 6] = [
        (false, Order::Tag, &["-H1", joined]),
        // «Contator / relé» antes de «Lâmpada».
        (false, Order::Description, &[joined, "-H1"]),
        (false, Order::Quantity, &[joined, "-H1"]),
        (true, Order::Tag, &["-H1", "-K1", "-K2", "-K10"]),
        (true, Order::Description, &["-K1", "-K2", "-K10", "-H1"]),
        // Uma de cada: fica a ordem das TAGs.
        (true, Order::Quantity, &["-H1", "-K1", "-K2", "-K10"]),
    ];
    for (each, order, wanted) in cases {
        let mut b = with_list();
        let id = only(&b, 11).id;
        apply(item(&mut b, id), Change::TableEach(each));
        apply(item(&mut b, id), Change::TableOrder(order));
        let (tags, counts) = column(&mut b);
        assert_eq!(tags, wanted, "{each} {order:?}");
        assert_eq!(counts, !each, "a quantidade só aparece quando conta");
        for format in FORMATS {
            let mut back = b.reopened(format);
            assert_eq!(column(&mut back).0, wanted, "{each} {order:?} em .{format}");
        }
    }
}

/// O preto do fio, para o ensaio das camadas não passar por não haver fio nenhum.
#[test]
fn o_fio_do_ensaio_ve_se() {
    let (mut b, id) = over_a_wire(2);
    b.doc(0).items.retain(|i| i.id != id);
    let [ink] = colors(&b, [(140.0, 90.0)]);
    let paper = colors(&b, [(140.0, 100.0)])[0];
    assert!(ink[0] < paper[0], "{ink:?} sobre {paper:?}");
}
