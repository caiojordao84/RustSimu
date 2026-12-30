use super::*;
use crate::model::SchematicItem;
use crate::symbols::svg_symbol::parse_svg_content;

#[test]
fn os_bornes_sao_os_mesmos_em_todos_os_estados() {
    for &classe in CLASSES {
        let (_, repouso) = svg(classe, 0.0).expect(classe);
        for b in &repouso {
            assert_eq!((b.x % 3, b.y % 3), (0, 0), "{classe} {}", b.nome);
        }
        for pos in [0.0, 0.3, 0.5, 1.0] {
            assert_eq!(svg(classe, pos).unwrap().1, repouso, "{classe} {pos}");
        }
        for n in [0, 1, 2, 11, 500, 1000, permil_dos_canais([1000, 0])] {
            let (chave, desenho) = estado(classe, n).unwrap();
            parse_svg_content(&desenho()).expect(&chave);
        }
    }
    for (classe, _, vias, _) in PECAS {
        let (_, bornes) = svg(classe, 0.0).unwrap();
        let nomes: Vec<&str> = bornes.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, *vias, "{classe}");
    }
}

#[test]
fn a_gaveta_acaba_no_desenho_atuado() {
    for &classe in CLASSES.iter().filter(|c| com_gaveta(c)) {
        let desenhos = estados(classe).unwrap();
        let em = |n| estado(classe, n).unwrap().1();
        assert_eq!(em(0).trim_end(), desenhos[0].trim_end(), "{classe}");
        assert_eq!(em(1000).lines().count(), desenhos[1].lines().count());
        for (feito, aprovado) in em(1000).lines().zip(desenhos[1].lines()) {
            if !aprovado.contains("<title>") {
                assert_eq!(numeros(feito), numeros(aprovado), "{classe}");
            }
        }
        assert_ne!(em(500), em(0), "{classe} a meio");
        assert_ne!(em(500), em(1000), "{classe} a meio");
    }
}

fn numeros(linha: &str) -> Vec<f64> {
    let partes = linha.split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '-')));
    partes.filter_map(|p| p.parse().ok()).collect()
}

/// Do primeiro para o segundo passo só anda a marca, uma casa; nos outros anda o mesmo.
#[test]
fn a_marca_do_sequenciador_anda_uma_casa_por_passo() {
    let passo = |n: u64| estado(SEQUENCIADOR, n).unwrap().1();
    let andou = |a: &str, b: &str| -> Vec<f64> {
        let pares = a.lines().zip(b.lines()).filter(|(a, b)| a != b);
        let pares = pares.flat_map(|(a, b)| numeros(a).into_iter().zip(numeros(b)));
        pares.map(|(a, b)| b - a).filter(|d| *d != 0.0).collect()
    };
    let primeiro = andou(&passo(0), &passo(1));
    assert!(primeiro.iter().all(|d| *d == 48.0), "{primeiro:?}");
    assert!(!primeiro.is_empty());
    for n in 1..11 {
        assert_eq!(andou(&passo(n), &passo(n + 1)), primeiro, "passo {n}");
    }
}

#[test]
fn cada_gaveta_dos_blocos_de_seguranca_anda_por_si() {
    for classe in [SEGURANCA_5_2, SEGURANCA_3_2] {
        let em = |canais| estado(classe, permil_dos_canais(canais)).unwrap().1();
        let mudam = |canais| -> Vec<usize> {
            let (parado, agora) = (em([0, 0]), em(canais));
            let linhas = parado.lines().zip(agora.lines()).enumerate();
            linhas
                .filter(|(_, (a, b))| a != b)
                .map(|(n, _)| n)
                .collect()
        };
        let (a, b, ambas) = (mudam([1000, 0]), mudam([0, 1000]), mudam([1000, 1000]));
        assert!(!a.is_empty() && !b.is_empty(), "{classe}");
        assert!(a.iter().all(|n| !b.contains(n)), "{classe}: linhas comuns");
        assert_eq!(a.len() + b.len(), ambas.len(), "{classe}");
    }
}

#[test]
fn parado_o_modulo_de_passo_mostra_a_posicao_com_que_comeca() {
    let mut item = SchematicItem::new_wire(1, 20000, 0, 0, 0, 0);
    let parado = |item: &SchematicItem, classe: &str| {
        let classe = classe.to_string();
        estado_parado(item, &classe)
    };
    for (classe, sai) in [(PASSO_A, None), (PASSO_B, Some(1))] {
        item.symbol_id = Some(classe.into());
        assert_eq!(parado(&item, classe), sai, "{classe}");
    }
    item.symbol_id = Some(PASSO_A.into());
    params::set(&mut item, blocks::INITIAL_POSITION, blocks::RIGHT);
    assert_eq!(parado(&item, PASSO_A), Some(1));
    params::set(&mut item, params::valves::HELD_POSITION, "1");
    assert_eq!(parado(&item, PASSO_A), None, "a posição mantida manda");
}
