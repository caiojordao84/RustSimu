use super::*;

/// As cores pelo nome.
fn named(names: &str) -> Vec<usize> {
    let find = |name| COLOURS.iter().position(|c| c.name == name).expect(name);
    names.split(' ').map(find).collect()
}

fn mark(ohms: f64, tolerance: f64, drift: Option<f64>) -> Marked {
    Marked {
        ohms,
        tolerance,
        drift,
    }
}

/// C09: ler e escrever, nos dois sentidos.
#[test]
fn c09_codigo_de_cores_nos_dois_sentidos() {
    for (names, value) in [
        ("Amarelo Violeta Vermelho Dourado", mark(4700.0, 5.0, None)),
        (
            "Marrom Preto Preto Vermelho Marrom",
            mark(10_000.0, 1.0, None),
        ),
        (
            "Marrom Preto Preto Vermelho Marrom Marrom",
            mark(10_000.0, 1.0, Some(100.0)),
        ),
        (
            "Vermelho Vermelho Prateado Prateado",
            mark(0.22, 10.0, None),
        ),
        ("Laranja Laranja Rosa Dourado", mark(0.033, 5.0, None)),
        ("Marrom Preto Branco Vermelho", mark(1e10, 2.0, None)),
        (
            "Branco Branco Branco Dourado Cinza Cinza",
            mark(99.9, 0.01, Some(1.0)),
        ),
    ] {
        let bands = named(names);
        assert_eq!(read(&bands), Some(value), "{names}");
        let written = write(value, bands.len()).unwrap();
        assert!(written.exact, "{names}");
        let back: Vec<_> = written.colours.into_iter().flatten().collect();
        assert_eq!(back, bands, "{names}");
    }
}

/// Todas as combinações de quatro faixas: as que existem leem-se e escrevem-se iguais.
#[test]
fn todas_as_combinacoes_de_quatro_faixas() {
    let n = COLOURS.len();
    let mut valid = 0;
    for all in 0..n.pow(4) {
        let bands = [all % n, all / n % n, all / n.pow(2) % n, all / n.pow(3)];
        let Some(value) = read(&bands) else {
            continue;
        };
        valid += 1;
        let written = write(value, 4).unwrap();
        assert!(written.exact);
        assert_eq!(written.colours, bands.map(Some));
    }
    // 9 primeiros algarismos, 10 segundos, 13 multiplicadores e 10 tolerâncias.
    assert_eq!(valid, 9 * 10 * 13 * 10);
}

#[test]
fn c09_combinacoes_impossiveis_recusam_se() {
    for names in [
        // Começa por zero.
        "Preto Violeta Vermelho Dourado",
        // O dourado não é um algarismo.
        "Dourado Violeta Vermelho Dourado",
        "Amarelo Prateado Vermelho Dourado",
        // O branco e o preto não são tolerâncias.
        "Amarelo Violeta Vermelho Branco",
        "Amarelo Violeta Vermelho Preto",
        // Não há coeficiente dourado.
        "Marrom Preto Preto Vermelho Marrom Dourado",
        // Três faixas, ou sete.
        "Amarelo Violeta Vermelho",
        "Marrom Preto Preto Vermelho Marrom Marrom Marrom",
    ] {
        assert_eq!(read(&named(names)), None, "{names}");
    }
    assert_eq!(read(&[1, 0, 2, 99]), None);
    assert_eq!(read(&[]), None);
}

#[test]
fn um_valor_sem_codigo_mostra_o_mais_proximo() {
    let written = write(mark(4720.0, 5.0, None), 4).unwrap();
    assert!(!written.exact);
    let back: Vec<_> = written.colours.into_iter().flatten().collect();
    assert_eq!(back, named("Amarelo Violeta Vermelho Dourado"));
    // Com três algarismos já se escreve.
    assert!(write(mark(4720.0, 5.0, None), 5).unwrap().exact);
    // 99,9 com dois algarismos sobe para 100.
    let up = write(mark(99.9, 5.0, None), 4).unwrap();
    assert_eq!(
        up.colours[..3],
        named("Marrom Preto Marrom")
            .iter()
            .map(|&c| Some(c))
            .collect::<Vec<_>>()
    );
    // Não há cor para 3 %.
    let odd = write(mark(4700.0, 3.0, None), 4).unwrap();
    assert!(!odd.exact);
    assert_eq!(odd.colours[3], None);
    assert_eq!(write(mark(1e-6, 5.0, None), 4), None);
}

#[test]
fn mudar_uma_faixa_muda_a_peca() {
    let mut item = SchematicItem::new_symbol(1, 1050, 0, 0, "-R1");
    item.value = "4,7 kΩ".into();
    let read = |item: &SchematicItem| {
        let of = |key| number(item, key).unwrap();
        (of("ohms"), of(keys::TOLERANCE), of(keys::DRIFT))
    };
    let red = named("Vermelho")[0];
    let gold = named("Dourado")[0];
    assert_eq!(read(&with(&item, 0, red).unwrap()), (2700.0, 5.0, 0.0));
    assert_eq!(read(&with(&item, 2, gold).unwrap()), (4.7, 5.0, 0.0));
    assert_eq!(read(&with(&item, 3, red).unwrap()), (4700.0, 2.0, 0.0));
    // O primeiro algarismo não é zero nem dourado.
    assert_eq!(options(&item, 0), (1..=9).collect::<Vec<_>>());
    assert_eq!(options(&item, 1), (0..=9).collect::<Vec<_>>());
    // 47 × 10⁷ Ω já não cabe na peça.
    assert!(!options(&item, 2).contains(&7));
    params::set(&mut item, keys::BANDS, "6");
    settle(&mut item);
    assert_eq!(read(&item), (4700.0, 5.0, 100.0));
    assert!(of(&item).unwrap().exact);
    assert_eq!(options(&item, 5).len(), 9);
}
