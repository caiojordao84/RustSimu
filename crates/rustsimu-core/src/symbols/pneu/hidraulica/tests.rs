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
    assert_eq!(dados_motor("16 cm3 45 bar"), Some((16, 4500)));
    assert_eq!(dados_motor("Motor da esteira"), None);
    assert_eq!(
        dados_do_acumulador("Hydac SBL 0,7 l 40 bar"),
        Some((700, 4000))
    );
    assert_eq!(dados_do_acumulador("2l"), Some((2000, 3000)));
    assert_eq!(dados_do_acumulador("São José ção 2 l"), Some((2000, 3000)));
    assert_eq!(dados_do_acumulador("Acumulador principal"), None);
    assert_eq!(dados_do_acumulador(""), None);
}

#[test]
fn medidas_do_cilindro() {
    let d = dados_cilindro("63/36x400 80 bar").unwrap();
    assert_eq!(
        (d.embolo_mm, d.haste_mm, d.curso_mm, d.carga_kpa),
        (63, 36, 400, 8000)
    );
    // Haste maior do que o êmbolo não existe: o valor não diz nenhumas medidas.
    assert_eq!(dados_cilindro("25/40x200"), None);
    assert_eq!(dados_cilindro(""), None);
    let so_a_carga = DadosCilindro {
        carga_kpa: 5000,
        ..DadosCilindro::default()
    };
    assert_eq!(dados_cilindro("50 bar"), Some(so_a_carga));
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
    }
}
