use super::*;

#[test]
fn os_bornes_sao_os_mesmos_em_todos_os_estados() {
    for classe in CLASSES.iter().chain([&UNIDADE]) {
        let (_, repouso) = svg(classe, 0.0).unwrap();
        for pos in [0.0, 0.5, 1.0] {
            let (desenho, bornes) = svg(classe, pos).unwrap();
            assert_eq!(bornes, repouso, "{classe} {pos}");
            crate::symbols::svg_symbol::parse_svg_content(&desenho).expect(classe);
        }
        for n in 0..3 {
            if let Some((chave, desenho)) = estado(classe, n) {
                crate::symbols::svg_symbol::parse_svg_content(&desenho()).expect(&chave);
            }
        }
    }
    for (classe, _, vias, _) in PECAS {
        let (_, bornes) = svg(classe, 0.0).unwrap();
        let nomes: Vec<&str> = bornes.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, *vias, "{classe}");
    }
}

#[test]
fn a_gaveta_da_valvula_de_partida_desce_com_a_alavanca() {
    let repouso = svg(VALVULA_DE_PARTIDA, 0.0).unwrap().0;
    let meio = svg(VALVULA_DE_PARTIDA, 0.5).unwrap().0;
    let ligada = svg(VALVULA_DE_PARTIDA, 1.0).unwrap().0;
    assert!(repouso.contains(r#"<rect x="156" y="-12" width="48" height="48"/>"#));
    assert!(meio.contains(r#"<rect x="156" y="12" width="48" height="48"/>"#));
    assert!(ligada.contains(r#"<rect x="156" y="36" width="48" height="48"/>"#));
    // A seta de 1 para 2 fica ao nível das vias.
    assert!(ligada.contains(r#"<line x1="160" y1="0" x2="188" y2="0"/>"#));
    assert!(ligada.contains(r#"points="200,0 188,4 188,-4""#));
    assert!(ligada.contains(r#"<circle cx="167" cy="-20" r="3"/>"#));
    // O corpo fica.
    let corpo = r#"<rect x="8" y="-88" width="224" height="184""#;
    assert!(repouso.contains(corpo) && ligada.contains(corpo));
}

#[test]
fn so_abrem_os_engates_com_tubo() {
    let abertas = |n: u64| {
        let (_, desenho) = estado(DISTRIBUIDOR, n).unwrap();
        desenho().matches("24.343\" r=").count()
    };
    assert_eq!([0, 0b10_0011, 0xff].map(abertas), [0, 3, 8]);
}
