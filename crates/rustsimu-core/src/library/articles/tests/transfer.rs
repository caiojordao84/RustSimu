//! Exportar um catálogo e importá-lo noutro computador.

use super::{contactor, folder, png};
use crate::library::articles::*;

pub(super) fn catalog(name: &str, articles: &[Article]) -> (PathBuf, Catalog) {
    let dir = folder(name);
    let (mut catalog, _) = Catalog::open(dir.clone());
    for article in articles {
        catalog.add(article.clone());
    }
    (dir, catalog)
}

pub(super) fn trunking() -> Article {
    Article {
        description: "Calha 40x60".into(),
        price: "3,75".into(),
        ..Default::default()
    }
}

#[test]
fn o_catalogo_exportado_volta_igual_noutro_aparelho() {
    let (from, mut a) = catalog("exporta", &[contactor(), trunking(), Article::default()]);
    a.set_photo(1, &png(900, 300)).unwrap();
    let file = a.export().unwrap();

    let (to, mut b) = catalog("importa", &[]);
    let incoming = Incoming::read(&file).unwrap();
    let expected = Merged {
        added: 2,
        ..Default::default()
    };
    assert_eq!(b.compare(&incoming), expected);
    assert!(b.is_empty());
    assert_eq!(b.import(&incoming, false), expected);
    b.save().unwrap();
    let (b2, _) = Catalog::open(to.clone());
    let (mine, theirs) = (a.get(1).unwrap(), b2.get(1).unwrap());
    assert_eq!(theirs.data(), mine.data());
    assert_eq!((&theirs.value, &theirs.part), (&mine.value, &mine.part));
    // A fotografia passa sem perder qualidade.
    assert!(b2.photo(theirs).is_some());
    assert_eq!(b2.photo(theirs), a.photo(mine));

    // Importar outra vez não repete nem pergunta nada.
    let mut b = b2;
    assert_eq!(b.import(&incoming, true), Merged::default());
    assert_eq!(b.search("").len(), 2);
    for dir in [from, to] {
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn ao_importar_o_vazio_completa_se_e_o_diferente_escolhe_se() {
    let theirs = Article {
        reference: "lc1 d09p7".into(),
        price: "30".into(),
        link: String::new(),
        ..contactor()
    };
    let (from, mut a) = catalog("outro", &[theirs, trunking()]);
    a.set_photo(1, &png(60, 40)).unwrap();
    let incoming = Incoming::read(&a.export().unwrap()).unwrap();
    let mine = Article {
        unit: String::new(),
        ..contactor()
    };
    for replace in [false, true] {
        let (to, mut b) = catalog("meu", &[mine.clone(), trunking()]);
        let done = b.import(&incoming, replace);
        let expected = Merged {
            updated: 1,
            different: 1,
            ..Default::default()
        };
        assert_eq!(done, expected);
        assert_eq!(b.search("").len(), 2);
        let now = b.get(1).unwrap();
        assert_eq!(now.price, if replace { "30" } else { "24,50" });
        assert_eq!(now.unit, "un");
        assert_eq!(now.reference, "LC1D09P7");
        // O que o outro não tem escrito não apaga o meu.
        assert_eq!(now.link, mine.link);
        assert!(b.photo(now).is_some());
        std::fs::remove_dir_all(to).unwrap();
    }
    std::fs::remove_dir_all(from).unwrap();
}

#[test]
fn uma_fotografia_diferente_tambem_se_escolhe() {
    let (from, mut a) = catalog("foto-deles", &[contactor()]);
    a.set_photo(1, &png(60, 40)).unwrap();
    let incoming = Incoming::read(&a.export().unwrap()).unwrap();
    let (to, mut b) = catalog("foto-minha", &[contactor()]);
    b.set_photo(1, &png(20, 80)).unwrap();
    let mine = b.photo(b.get(1).unwrap());
    assert_eq!(b.compare(&incoming).different, 1);
    b.import(&incoming, false);
    assert_eq!(b.photo(b.get(1).unwrap()), mine);
    b.import(&incoming, true);
    assert_eq!(b.photo(b.get(1).unwrap()), a.photo(a.get(1).unwrap()));
    // Não ficam fotografias esquecidas na pasta.
    assert_eq!(std::fs::read_dir(to.join(PHOTOS)).unwrap().count(), 1);
    // Uma fotografia que se perdeu do disco volta, sem perguntar nada.
    std::fs::remove_dir_all(to.join(PHOTOS)).unwrap();
    assert_eq!(b.compare(&incoming).different, 0);
    assert_eq!(b.import(&incoming, false).updated, 1);
    assert!(b.photo(b.get(1).unwrap()).is_some());
    for dir in [from, to] {
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn artigos_repetidos_continuam_a_ser_os_mesmos() {
    let dearer = Article {
        price: "99".into(),
        ..contactor()
    };
    let (from, a) = catalog("repetidos", &[contactor(), dearer]);
    let incoming = Incoming::read(&a.export().unwrap()).unwrap();
    let (to, mut b) = catalog("repetidos-aqui", &[]);
    assert_eq!(b.import(&incoming, false).added, 2);
    assert_eq!(b.compare(&incoming), Merged::default());
    for dir in [from, to] {
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn milhares_de_artigos_importam_se_depressa() {
    let many: Vec<Article> = (0..3000)
        .map(|n| Article {
            reference: format!("REF-{n}"),
            ..contactor()
        })
        .collect();
    let (from, a) = catalog("muitos", &many);
    let incoming = Incoming::read(&a.export().unwrap()).unwrap();
    let (to, mut b) = catalog("muitos-aqui", &many);
    let start = std::time::Instant::now();
    assert_eq!(b.import(&incoming, true), Merged::default());
    assert!(start.elapsed().as_secs() < 10, "{:?}", start.elapsed());
    for dir in [from, to] {
        std::fs::remove_dir_all(dir).unwrap();
    }
}

#[test]
fn le_um_catalogo_comprimido_outra_vez_e_recusa_o_resto() {
    let (from, mut a) = catalog("com-pasta", &[contactor(), trunking()]);
    a.set_photo(1, &png(60, 40)).unwrap();
    a.set_photo(2, &png(60, 40)).unwrap();
    let mut files = crate::base::archive::unzip(&a.export().unwrap()).unwrap();
    // Dentro de uma pasta, com uma fotografia trocada por texto.
    for (name, _) in &mut files {
        *name = format!("Os meus artigos/{name}");
    }
    let spoiled = files.iter_mut().find(|(n, _)| n.ends_with("2-1.jpg"));
    spoiled.unwrap().1 = b"nada".to_vec();
    let incoming = Incoming::read(&crate::base::archive::zip(&files).unwrap()).unwrap();
    let (to, mut b) = catalog("com-pasta-aqui", &[]);
    let expected = Merged {
        added: 2,
        lost_photos: 1,
        ..Default::default()
    };
    assert_eq!(b.import(&incoming, false), expected);
    assert!(b.photo(b.get(1).unwrap()).is_some());
    assert!(b.get(2).unwrap().photo.is_empty());

    let other = crate::base::archive::zip(&[("projeto.toml".into(), b"a = 1".to_vec())]).unwrap();
    let broken = crate::base::archive::zip(&[(FILE.into(), b"articles = 3".to_vec())]).unwrap();
    for bytes in [&other[..], &broken[..], b"", b"LC1D09P7;24,50"] {
        assert!(Incoming::read(bytes).is_err());
    }
    for dir in [from, to] {
        std::fs::remove_dir_all(dir).unwrap();
    }
}
