use super::*;
use crate::symbols::svg_symbol::{parse_svg_content, SvgShape};

fn caixas(classe: &str, pos: f64) -> Vec<(f32, f32)> {
    let (svg, _) = svg_cilindro(classe, pos).unwrap();
    parse_svg_content(&svg)
        .unwrap()
        .shapes
        .iter()
        .filter_map(|s| match s {
            SvgShape::Rect { x, w, .. } => Some((*x + 20.5, *w)),
            _ => None,
        })
        .collect()
}

/// As posições das extremidades são as dos quatro SVG originais, com a parede do cabeçote.
#[test]
fn repouso_e_atuado_tem_o_curso_dos_desenhos_originais() {
    for classe in [SIMPLES, DUPLO] {
        for (pos, embolo, haste, ponta) in [(0.0, 32.5, 48.5, 160.5), (1.0, 112.5, 128.5, 240.5)] {
            let c = caixas(classe, pos);
            for parte in [
                (8.5, 136.0),
                (0.5, 152.0),
                (embolo, 16.0),
                (haste, 112.0),
                (ponta, 16.0),
            ] {
                assert!(c.contains(&parte), "{classe} {pos}: falta {parte:?}");
            }
        }
    }
}

#[test]
fn a_mola_vai_sempre_do_embolo_ao_fundo() {
    for (classe, pos) in [SIMPLES, crate::symbols::pneu::hidraulica::CILINDRO_SIMPLES]
        .into_iter()
        .flat_map(|c| [0.0, 0.3, 1.0].map(|p| (c, p)))
    {
        let (svg, _) = svg_cilindro(classe, pos).unwrap();
        let mola = parse_svg_content(&svg)
            .unwrap()
            .shapes
            .into_iter()
            .find_map(|s| match s {
                SvgShape::Polyline { points } => Some(points),
                _ => None,
            })
            .expect("mola");
        assert!((mola[0].0 + 20.5 - (48.5 + 80.0 * pos as f32)).abs() < 0.02);
        assert!((mola.last().unwrap().0 + 20.5 - 144.5).abs() < 0.02);
    }
    assert!(!svg_cilindro(DUPLO, 0.0).unwrap().0.contains("Spring"));
}

/// Cada via tem o nome escrito e o triângulo do seu fluido: vazio no ar, cheio no óleo.
#[test]
fn cada_via_tem_o_nome_e_o_triangulo_do_seu_fluido() {
    use crate::symbols::pneu::hidraulica as h;
    for (classe, vias, cheio) in [
        (SIMPLES, &["1"][..], "none"),
        (DUPLO, &["1", "2"], "none"),
        (h::CILINDRO_SIMPLES, &["A"], "#000"),
        (h::CILINDRO_DUPLO, &["A", "B"], "#000"),
    ] {
        let (svg, bornes) = svg_cilindro(classe, 0.0).unwrap();
        let nomes: Vec<&str> = bornes.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, vias, "{classe}");
        assert_eq!(svg.matches("<text").count(), vias.len(), "{classe}");
        for via in vias {
            assert!(svg.contains(&format!(">{via}</text>")), "{classe} {via}");
            let linha = svg.lines().find(|l| l.contains(&format!("\"Port_{via}\"")));
            let fill = format!("fill=\"{cheio}\"");
            assert!(linha.unwrap().contains(&fill), "{classe} {via}");
        }
        assert_eq!(svg.contains("Port_Vent"), vias.len() == 1, "{classe}");
    }
}

/// O ar pinta-se até à parede do cabeçote, não por cima dela.
#[test]
fn a_camara_de_retorno_acaba_na_parede_do_cabecote() {
    let (_, dir, _, _) = INTERIOR;
    let (svg, _) = svg_cilindro(DUPLO, 0.5).unwrap();
    let interior = format!("width=\"{:.2}\"", dir - INTERIOR.0);
    let linha = svg.lines().find(|l| l.contains("Casing_Internal")).unwrap();
    assert!(linha.contains(&interior), "{linha}");
}

#[test]
fn bornes_na_grelha() {
    let bornes = |c| -> Vec<(String, i32, i32)> {
        let t = svg_cilindro(c, 0.0).unwrap().1;
        t.into_iter().map(|t| (t.nome, t.x, t.y)).collect()
    };
    assert_eq!(bornes(SIMPLES), [("1".into(), 0, 0)]);
    assert_eq!(bornes(DUPLO), [("1".into(), 0, 0), ("2".into(), 15, 0)]);
}
