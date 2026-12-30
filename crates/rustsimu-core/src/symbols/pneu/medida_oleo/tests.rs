use super::*;
use crate::symbols::pneu::svg_editaveis::bornes;
use crate::symbols::svg_symbol::parse_svg_content;
use std::collections::HashSet;

fn desenho(classe: &str, n: u64) -> String {
    estado(classe, n).expect(classe).1()
}

#[test]
fn os_bornes_sao_os_mesmos_em_todos_os_estados() {
    for (classe, _, vias, _) in PECAS {
        let (_, repouso) = svg(classe, 0.0).unwrap();
        let nomes: Vec<&str> = repouso.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, *vias, "{classe}");
        for b in &repouso {
            assert_eq!((b.x % 3, b.y % 3), (0, 0), "{classe} {}", b.nome);
        }
        for pos in [0.5, 1.0] {
            let (desenho, atuado) = svg(classe, pos).unwrap();
            assert_eq!(atuado, repouso, "{classe} {pos}");
            parse_svg_content(&desenho).expect(classe);
        }
    }
    let nomes: Vec<&str> = PECAS.iter().map(|p| p.0).collect();
    assert_eq!(nomes, CLASSES);
}

/// O que cada um escreve: bar com um décimo, e a vazão com sinal ou em litros.
#[test]
fn a_leitura_escreve_se_na_unidade_do_oleo() {
    use crate::symbols::pneu::symbols::estado_do_manometro;
    let bar = |bar: f64| texto_da_leitura(DIFERENCIAL, estado_do_manometro(bar * 100.0));
    assert_eq!(bar(12.5), "12.5");
    assert_eq!(bar(-3.0), "-3.0");
    assert_eq!(bar(-0.001), "0.0");
    let motor = |lpm, volta| texto_da_leitura(DE_VAZAO_COM_MOTOR, leitura_do_motor(lpm, volta));
    assert_eq!(motor(8.0, false), "8.0");
    assert_eq!(motor(-6.2, true), "-6.2");
    // A partir de 10 l/min não leva casa decimal, como no de ar.
    let linha = texto_da_leitura(DE_VAZAO, leitura_de_vazao(18.2, false));
    assert_eq!(linha, "18");
}

/// Parado, a andar, e ao contrário ou a mostrar o total: cada um com o seu desenho.
#[test]
fn cada_estado_tem_o_seu_desenho() {
    for (classe, estados) in [
        (
            DE_VAZAO,
            [leitura_de_vazao(4.0, false), leitura_de_vazao(4.0, true)],
        ),
        (
            DE_VAZAO_COM_MOTOR,
            [leitura_do_motor(4.0, false), leitura_do_motor(-4.0, true)],
        ),
    ] {
        let repouso = svg(classe, 0.0).unwrap();
        let mut vistos = HashSet::from([repouso.0]);
        for n in estados {
            let desenho = desenho(classe, n);
            assert_eq!(bornes(&desenho, &[]), repouso.1);
            vistos.insert(desenho);
        }
        assert_eq!(vistos.len(), 3, "{classe}");
    }
}
