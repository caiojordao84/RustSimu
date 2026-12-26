mod prices;
mod project;
mod transfer;

use super::*;
use crate::model::SchematicDocument;

fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rustsimu-artigos-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn contactor() -> Article {
    Article {
        reference: "LC1D09P7".into(),
        brand: "Schneider".into(),
        description: "Contactor 9 A".into(),
        price: "24,50".into(),
        unit: "un".into(),
        value: "230 V".into(),
        link: "https://www.se.com/pt/pt/product/LC1D09P7/".into(),
        part: "t9000".into(),
        ..Default::default()
    }
}

fn page(tags: &[(i32, i32, &str)]) -> ProjectPage {
    let mut page = ProjectPage::new(1, "Folha", SchematicDocument::default());
    for (id, tipo, tag) in tags {
        let symbol = crate::symbols::find_symbol(*tipo).unwrap();
        let mut item = symbol.instantiate(*id, 30 * id, 30, 0);
        item.tag = (*tag).into();
        item.value.clear();
        page.doc.items.push(item);
    }
    page
}

fn png(w: u32, h: u32) -> Vec<u8> {
    let image = image::RgbaImage::from_fn(w, h, |x, _| {
        image::Rgba([200, 0, 0, if x < w / 2 { 255 } else { 0 }])
    });
    let mut out = std::io::Cursor::new(Vec::new());
    image.write_to(&mut out, image::ImageFormat::Png).unwrap();
    out.into_inner()
}

#[test]
fn guarda_le_e_nao_repete_os_numeros() {
    let dir = folder("ida-e-volta");
    let (mut catalog, error) = Catalog::open(dir.clone());
    assert!(error.is_none() && catalog.is_empty());
    let first = catalog.add(contactor());
    let second = catalog.add(Article {
        reference: "GV2ME08".into(),
        ..Default::default()
    });
    catalog.add(Article::default());
    catalog.remove(second);
    catalog.save().unwrap();

    let (mut read, error) = Catalog::open(dir.clone());
    assert!(error.is_none());
    // O artigo em branco não se guardou.
    assert_eq!(read.search("").len(), 1);
    let expected = Article {
        id: first,
        ..contactor()
    };
    assert_eq!(read.get(first), Some(&expected));
    assert!(read.add(Article::default()) > second);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn um_ficheiro_danificado_fica_de_lado() {
    let dir = folder("danificado");
    std::fs::write(dir.join(FILE), "articles = [[[").unwrap();
    let (mut catalog, error) = Catalog::open(dir.clone());
    assert!(error.is_some() && catalog.is_empty());
    catalog.add(contactor());
    catalog.save().unwrap();
    let aside = std::fs::read_to_string(dir.join("artigos-ilegivel-1.toml")).unwrap();
    assert_eq!(aside, "articles = [[[");
    assert_eq!(Catalog::open(dir.clone()).0.search("").len(), 1);
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn o_que_outra_janela_guardou_aparece_aqui() {
    let dir = folder("duas-janelas");
    let (mut here, _) = Catalog::open(dir.clone());
    let (mut there, _) = Catalog::open(dir.clone());
    there.add(contactor());
    there.save().unwrap();
    assert!(here.reload());
    assert_eq!(here.search("").len(), 1);
    assert!(!here.reload());
    std::fs::remove_dir_all(&dir).unwrap();
}

#[test]
fn procura_por_palavras_em_qualquer_campo() {
    let mut catalog = Catalog::default();
    catalog.add(contactor());
    catalog.add(Article {
        reference: "LC1D9".into(),
        brand: "schneider".into(),
        ..Default::default()
    });
    catalog.add(Article {
        reference: "3RT2015".into(),
        brand: "Siemens".into(),
        description: "Contactor 7 A".into(),
        ..Default::default()
    });
    let names = |query: &str| -> Vec<&str> {
        let found = catalog.search(query).into_iter();
        found.map(|a| &*a.reference).collect()
    };
    assert_eq!(names(""), ["LC1D9", "LC1D09P7", "3RT2015"]);
    assert_eq!(names("contactor siem"), ["3RT2015"]);
    assert_eq!(names("9 a SCHNEIDER"), ["LC1D09P7"]);
    assert!(names("siemens lc1").is_empty());
    // Ao procurar pela referência não contam as maiúsculas nem os espaços.
    assert!(catalog.find(" SCHNEIDER", "lc1 d09 p7").is_some());
    assert!(catalog.find("Siemens", "LC1D09P7").is_none());
    assert!(catalog.find("Schneider", " ").is_none());
}

#[test]
fn so_abre_enderecos_da_internet() {
    let ok = |s: &str| web_address(s).unwrap();
    assert_eq!(ok(" https://a.pt/x?y=1 "), "https://a.pt/x?y=1");
    assert_eq!(ok("HTTP://a.pt"), "HTTP://a.pt");
    assert_eq!(ok("www.a.pt/ficha.pdf"), "https://www.a.pt/ficha.pdf");
    for bad in [
        "",
        "ficha",
        "/etc/passwd",
        "file:///etc/passwd",
        "javascript:alert(1)",
        "mailto:a@b.pt",
        "https://",
        "a.pt b",
        "--help",
    ] {
        assert_eq!(web_address(bad), None, "{bad}");
    }
}

#[test]
fn a_fotografia_fica_pequena_e_sobre_branco() {
    let dir = folder("fotografia");
    let (mut catalog, _) = Catalog::open(dir.clone());
    let id = catalog.add(contactor());
    catalog.set_photo(id, &png(1200, 600)).unwrap();
    let first = catalog.get(id).unwrap().clone();
    let photo = image::load_from_memory(&catalog.photo(&first).unwrap()).unwrap();
    assert_eq!(
        (photo.width(), photo.height()),
        (PHOTO_SIDE, PHOTO_SIDE / 2)
    );
    let [r, g, b] = photo.to_rgb8().get_pixel(PHOTO_SIDE - 5, 5).0;
    assert!(r > 250 && g > 250 && b > 250, "{r} {g} {b}");

    // Trocar muda o nome e apaga a anterior.
    catalog.set_photo(id, &png(40, 40)).unwrap();
    let second = catalog.get(id).unwrap().clone();
    assert_ne!(first.photo, second.photo);
    assert!(catalog.photo(&first).is_none());
    assert!(catalog.set_photo(id, b"isto nao e uma imagem").is_err());
    assert_eq!(catalog.get(id).unwrap().photo, second.photo);

    let rows = parts::build_rows_in(
        AppLanguage::Pt,
        &[],
        &PartsList {
            manual: vec![second.manual_line()],
            ..Default::default()
        },
    );
    assert!(photo_of(&catalog.photos(&rows), &rows[0].data).is_some());
    catalog.remove(id);
    assert_eq!(std::fs::read_dir(dir.join(PHOTOS)).unwrap().count(), 0);

    // Um nome escrito à mão no ficheiro não sai da pasta.
    for name in ["../artigos.toml", "/etc/passwd", "a/b.jpg", ".."] {
        assert_eq!(catalog.photo_path(name), None, "{name}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
