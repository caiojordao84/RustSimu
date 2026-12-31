//! As vias e os estados dos desenhos das peças proporcionais.

use super::*;
use crate::symbols::svg_symbol::parse_svg_content;

#[test]
fn os_bornes_sao_os_mesmos_em_todos_os_estados() {
    for (classe, _, vias, _) in PECAS {
        let (_, repouso) = svg(classe, 0.0).unwrap();
        let nomes: Vec<&str> = repouso.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, *vias, "{classe}");
        for b in &repouso {
            assert_eq!((b.x % 3, b.y % 3), (0, 0), "{classe} {}", b.nome);
        }
        for ficheiro in ficheiros(classe).unwrap() {
            let linhas = |s: &str| s.lines().count();
            assert_eq!(linhas(ficheiro), linhas(ficheiros(classe).unwrap()[0]));
            let nomes = super::super::svg_editaveis::nomes_eletricos(classe);
            let bornes = super::super::svg_editaveis::bornes(ficheiro, nomes);
            assert_eq!(bornes, repouso, "{classe}");
            parse_svg_content(ficheiro).expect(classe);
        }
    }
}

#[test]
fn o_estado_volta_igual_do_numero() {
    for marca in [-1.0, -0.35, 0.0, 0.05, 1.0] {
        for outra in [-0.5, 0.0, 1.0] {
            let mostra = Mostra {
                marca,
                outra,
                casa: 2,
            };
            assert_eq!(Mostra::do_numero(mostra.num_numero()), mostra);
        }
    }
    // Fora do centro, por pouco que seja, vê-se fora do centro.
    let mostra = Mostra {
        marca: -0.004,
        ..Mostra::default()
    };
    assert!(Mostra::do_numero(mostra.num_numero()).marca < 0.0);
    assert_eq!(Mostra::default().num_numero(), 0);
}

/// A marca é o último círculo do grupo da régua.
fn marca(classe: &str, mostra: Mostra) -> f64 {
    let desenho = composto(classe, mostra).unwrap();
    let regua = desenho.split("<g id=\"Ruler\">").nth(1).unwrap();
    let marca = regua.split("<circle cx=\"").nth(1).unwrap();
    marca.split('"').next().unwrap().parse().unwrap()
}

#[test]
fn a_marca_corre_a_regua_toda() {
    // A régua de cada peça vai de −60 a −24 px; o centro das de dois sentidos está a −42.
    for classe in DE_AR.iter().chain(DE_OLEO).filter(|c| **c != BLOCO) {
        let em = |marca_| {
            let mostra = Mostra {
                marca: marca_,
                ..Mostra::default()
            };
            marca(classe, mostra)
        };
        let (zero, um) = (em(0.0), em(1.0));
        assert!((em(0.5) - (zero + um) / 2.0).abs() < 0.01, "{classe}");
        if e_de_dois_sentidos(classe) {
            assert!((em(-1.0) - (2.0 * zero - um)).abs() < 0.01, "{classe}");
            assert!(
                (em(-0.5) - (1.5 * zero - um / 2.0)).abs() < 0.01,
                "{classe}"
            );
        }
    }
}
