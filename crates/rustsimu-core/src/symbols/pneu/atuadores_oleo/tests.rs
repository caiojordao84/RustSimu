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

/// A haste anda e cada limitadora se abre por si, em qualquer ponto do curso.
#[test]
fn a_haste_e_as_limitadoras_mexem_se_cada_uma_por_si() {
    let mut vistos = HashSet::new();
    for pos in [0, 500, 1000] {
        for abertas in [[false, false], [true, false], [false, true], [true, true]] {
            let n = estado_do_simulador(pos, abertas);
            assert_eq!(curso_do_estado(n), pos);
            let desenho = desenho(SIMULADOR_COM_LIMITADORAS, n);
            assert_eq!(
                bornes(&desenho, &[]),
                svg(SIMULADOR_COM_LIMITADORAS, 0.0).unwrap().1
            );
            parse_svg_content(&desenho).unwrap();
            // O êmbolo do primeiro cilindro, recolhido em 12 px.
            let embolo = format!(r#"x="{}" y="-188" width="16""#, 12 + 80 * pos / 1000);
            assert!(desenho.contains(&embolo), "{n}: {desenho}");
            vistos.insert(desenho);
        }
    }
    assert_eq!(vistos.len(), 12);
}
