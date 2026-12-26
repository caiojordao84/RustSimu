use super::*;

#[test]
fn valores_tecnicos_aceitam_as_unidades_habituais() {
    assert_eq!(pressao_kpa("50 bar"), Some(5000));
    assert_eq!(pressao_kpa("5,5 MPa"), Some(5500));
    assert_eq!(pressao_kpa("63"), Some(6300));
    assert_eq!(pressao_kpa("abc"), None);
    assert_eq!(caudal("2,5 l/min"), Some(250));
    assert_eq!(caudal("Bosch 10 l/min 50 bar"), Some(1000));
    assert_eq!(caudal("12"), Some(1200));
    assert_eq!(dados_motor("16 cm3 45 bar"), (16, 4500));
    assert_eq!(dados_acumulador("Hydac SBL 0,7 l 40 bar"), (700, 4000));
    assert_eq!(dados_acumulador("2l"), (2000, 3000));
    assert_eq!(dados_acumulador("São José ção 2 l"), (2000, 3000));
    assert_eq!(dados_acumulador(""), (1000, 3000));
}

#[test]
fn medidas_do_cilindro() {
    let d = dados_cilindro("63/36x400 80 bar");
    assert_eq!(
        (d.embolo_mm, d.haste_mm, d.curso_mm, d.carga_kpa),
        (63, 36, 400, 8000)
    );
    // Haste maior do que o êmbolo não existe: ficam as medidas iniciais.
    assert_eq!(dados_cilindro("25/40x200"), DadosCilindro::default());
    assert_eq!(dados_cilindro(""), DadosCilindro::default());
}

#[test]
fn todas_as_pecas_tem_simbolo_com_os_bornes_declarados() {
    for p in PECAS {
        for pos in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let (svg, bornes) = svg_hidraulico(p.classe, pos).expect(p.classe);
            let nomes: Vec<&str> = bornes.iter().map(|b| b.nome.as_str()).collect();
            assert_eq!(nomes, p.bornes, "{}", p.classe);
            crate::symbols::svg_symbol::parse_svg_content(&svg).expect(p.classe);
        }
        if !p.valor_inicial.is_empty() {
            assert!(descricao_valor_in(Default::default(), p.classe, p.valor_inicial).is_some());
        }
    }
}
