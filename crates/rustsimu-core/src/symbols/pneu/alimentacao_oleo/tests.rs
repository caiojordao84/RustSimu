use super::*;
use crate::symbols::svg_symbol::parse_svg_content;

#[test]
fn os_bornes_sao_os_mesmos_em_todos_os_estados() {
    for ((classe, _, vias, _), _) in PECAS {
        let (_, repouso) = svg(classe, 0.0).unwrap();
        let nomes: Vec<&str> = repouso.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, *vias, "{classe}");
        for b in &repouso {
            assert_eq!((b.x % 3, b.y % 3), (0, 0), "{classe} {}", b.nome);
        }
        for pos in [0.5, 1.0] {
            let (desenho, bornes) = svg(classe, pos).unwrap();
            assert_eq!(bornes, repouso, "{classe} {pos}");
            parse_svg_content(&desenho).expect(classe);
        }
    }
    assert_eq!(PECAS.len(), CLASSES.len());
}

fn desenho(classe: &str, n: u64) -> String {
    estado(classe, n).expect(classe).1()
}

/// As quatro combinações de uma central ligada são quatro desenhos, todos legíveis.
#[test]
fn a_central_mostra_as_duas_bombas_cada_uma_por_si() {
    for classe in [CENTRAL, CENTRAL_COM_CORTE] {
        let mut vistos = std::collections::HashSet::from([desenho(classe, 0)]);
        for reduzida in [false, true] {
            for a_descarregar in [false, true] {
                let svg = desenho(classe, estado_da_central(reduzida, a_descarregar));
                // A seta da limitadora está em 360 aberta e em 352 fechada.
                let aberta = svg.contains(r#"<line x1="360" y1="119""#);
                assert_eq!(aberta, a_descarregar, "{classe} {reduzida}");
                let encolhida = svg.contains(r#"<rect x="118" y="160""#);
                assert_eq!(encolhida, reduzida, "{classe} {a_descarregar}");
                parse_svg_content(&svg).expect(classe);
                vistos.insert(svg);
            }
        }
        assert_eq!(vistos.len(), 5, "{classe}");
    }
}

/// O pistão está onde o cálculo o põe, e as esferas dizem para onde vai o óleo.
#[test]
fn a_bomba_a_ar_mostra_o_curso_e_as_retencoes() {
    let a_meio = |manda| desenho(BOMBA_A_AR, estado_da_bomba_a_ar(0.5, manda));
    // O êmbolo vai de -104 a -78.
    for svg in [a_meio(false), a_meio(true)] {
        assert!(svg.contains(r#"<rect x="-91" y="40""#), "{svg}");
    }
    assert!(a_meio(true).contains(r#"cy="26.343""#));
    assert!(a_meio(false).contains(r#"cy="30.343""#));
    assert_eq!(
        desenho(BOMBA_A_AR, estado_da_bomba_a_ar(1.0, true))
            .lines()
            .count(),
        desenho(BOMBA_A_AR, 0).lines().count()
    );
}

/// Duas peças da mesma família nunca se desenham iguais.
#[test]
fn cada_peca_tem_o_seu_desenho() {
    let corpo = |classe: &&str| {
        svg(classe, 0.0)
            .unwrap()
            .0
            .lines()
            .skip(3)
            .collect::<String>()
    };
    let todos: std::collections::HashSet<String> = CLASSES.iter().map(corpo).collect();
    assert_eq!(todos.len(), CLASSES.len());
}
