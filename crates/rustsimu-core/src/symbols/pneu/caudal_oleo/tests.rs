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

/// Cada estado vê-se, e duas peças nunca se desenham iguais.
#[test]
fn cada_estado_tem_o_seu_desenho() {
    let corpo = |svg: String| svg.lines().skip(3).collect::<String>();
    let mut todos = HashSet::new();
    let mut quantos = 0;
    for classe in CLASSES {
        let estados = estados(classe).unwrap().len() as u64;
        quantos += estados as usize;
        for n in 0..estados {
            let desenho = desenho(classe, n);
            assert_eq!(bornes(&desenho, &[]), svg(classe, 0.0).unwrap().1);
            todos.insert(corpo(desenho));
        }
    }
    assert_eq!(todos.len(), quantos);
}
