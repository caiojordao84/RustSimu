use super::*;
use crate::symbols::pneu::hidraulica::{CILINDRO_DUPLO, CILINDRO_SIMPLES};
use crate::symbols::svg_symbol::{parse_svg_content, SvgFill, SvgShape};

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
fn o_oleo_mantem_o_curso_dos_desenhos_originais() {
    for classe in [CILINDRO_SIMPLES, CILINDRO_DUPLO] {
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

/// Os cilindros de ar têm o mesmo corpo, com o êmbolo a andar os mesmos 80 px. No que avança por
/// mola a origem é a via 2, 120 px para a direita.
#[test]
fn o_embolo_de_ar_anda_o_mesmo_que_o_de_oleo() {
    for classe in CLASSES.iter().filter(|c| **c != VARIAS_POSICOES) {
        let desvio = if *classe == AVANCO_POR_MOLA {
            -120.0
        } else {
            0.0
        };
        for (pos, embolo) in [(0.0, 32.5), (0.5, 72.5), (1.0, 112.5)] {
            let c = caixas(classe, pos);
            for parte in [(0.5 + desvio, 152.0), (embolo + desvio, 16.0)] {
                assert!(c.contains(&parte), "{classe} {pos}: falta {parte:?}");
            }
        }
    }
}

/// Nas várias posições o êmbolo de trás anda metade, e encosta-se ao da haste a meio curso.
#[test]
fn o_embolo_de_tras_para_a_meio() {
    let embolos = |pos| {
        let mut x: Vec<f32> = caixas(VARIAS_POSICOES, pos)
            .into_iter()
            .filter(|c| c.1 == 16.0)
            .map(|c| c.0 - 20.5)
            .collect();
        x.truncate(2);
        x
    };
    assert_eq!(embolos(0.0), [12.0, 108.0]);
    assert_eq!(embolos(0.5), [52.0, 148.0]);
    assert_eq!(embolos(1.0), [52.0, 188.0]);
}

#[test]
fn a_mola_vai_sempre_do_embolo_ao_fundo() {
    for pos in [0.0, 0.3, 1.0] {
        let (svg, _) = svg_cilindro(CILINDRO_SIMPLES, pos).unwrap();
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
    // No ar, à frente ou atrás do êmbolo.
    for (classe, pos, pontas) in [
        (SIMPLES, 0.0, [28.0, 124.0]),
        (SIMPLES, 1.0, [108.0, 124.0]),
        (AVANCO_POR_MOLA, 1.0, [-132.0, -28.0]),
        (AVANCO_POR_MOLA, 0.0, [-132.0, -108.0]),
    ] {
        let (svg, _) = svg_cilindro(classe, pos).unwrap();
        let de = svg.find("<g id=\"Spring\">").expect(classe);
        let camada = svg[de..].split("</g>").next().unwrap();
        let xs = |marca: &str| -> Vec<f64> {
            let depois = camada.split(marca).skip(1);
            let numero = |s: &str| s.split('"').next().unwrap().parse().unwrap();
            depois.map(numero).collect()
        };
        assert_eq!(xs(" x1=\"")[0], pontas[0], "{classe} {pos}");
        assert_eq!(*xs(" x2=\"").last().unwrap(), pontas[1], "{classe} {pos}");
    }
    for classe in [DUPLO, CILINDRO_DUPLO] {
        assert!(!svg_cilindro(classe, 0.0).unwrap().0.contains("Spring"));
    }
}

/// Cada via tem o nome escrito e o triângulo do seu fluido: vazio no ar, cheio no óleo.
#[test]
fn cada_via_tem_o_nome_e_o_triangulo_do_seu_fluido() {
    for (classe, vias) in [
        (SIMPLES, &["1"][..]),
        (AVANCO_POR_MOLA, &["2"]),
        (DUPLO, &["1", "2"]),
        (VARIAS_POSICOES, &["1", "2", "3"]),
        (CILINDRO_SIMPLES, &["A"]),
        (CILINDRO_DUPLO, &["A", "B"]),
    ] {
        let (svg, bornes) = svg_cilindro(classe, 0.0).unwrap();
        let nomes: Vec<&str> = bornes.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, vias, "{classe}");
        assert_eq!(svg.matches("<text").count(), vias.len(), "{classe}");
        for via in vias {
            assert!(svg.contains(&format!(">{via}</text>")), "{classe} {via}");
        }
        let oleo = [CILINDRO_SIMPLES, CILINDRO_DUPLO].contains(&classe);
        // O simples efeito tem mais um triângulo, vazio: o respiro.
        let triangulos = parse_svg_content(&svg).unwrap().shapes;
        let triangulos = triangulos.iter().filter_map(|s| match s {
            SvgShape::Polygon { points, fill } if points.len() == 3 && points[0].1 > -13.0 => {
                Some(*fill == SvgFill::Solid)
            }
            _ => None,
        });
        let (cheios, vazios): (Vec<bool>, Vec<bool>) = triangulos.partition(|cheio| *cheio);
        let esperado = match oleo {
            true => (vias.len(), 2 - vias.len()),
            false => (0, vias.len().max(2)),
        };
        assert_eq!((cheios.len(), vazios.len()), esperado, "{classe}");
    }
}

/// O ar pinta-se só dentro do corpo, fora do êmbolo e das hastes.
#[test]
fn as_camaras_enchem_o_interior() {
    let area = |zonas: &[desenho::Zona], via: usize| -> f64 {
        let da_via = zonas.iter().filter(|z| z.0 == via);
        da_via.map(|(_, [_, _, w, h])| w * h).sum()
    };
    let de =
        |classe: &str, pos| desenho::zonas(classe, Construcao::da_classe(classe).unwrap(), pos);
    // Da parede ao êmbolo, por 48 px de altura; do lado da haste faltam os 16 px dela.
    let zonas = de(DUPLO, 0.5);
    assert_eq!(area(&zonas, 0), 64.0 * 48.0);
    assert_eq!(area(&zonas, 1), 56.0 * 32.0);
    // Passante: a haste falta dos dois lados. Sem haste, em nenhum.
    let zonas = de(HASTE_PASSANTE, 0.5);
    assert_eq!(area(&zonas, 0), 64.0 * 32.0);
    let zonas = de(SEM_HASTE, 0.5);
    assert_eq!(area(&zonas, 1), 56.0 * 48.0);
    // Duas câmaras de cada lado, com 24 px de altura e 10 de haste.
    let zonas = de(HASTES_GEMEAS, 0.5);
    assert_eq!(area(&zonas, 0), 2.0 * 64.0 * 24.0);
    assert_eq!(area(&zonas, 1), 2.0 * 56.0 * 14.0);
    for (_, [x, _, w, _]) in de(DUPLO, 0.0).into_iter().chain(de(DUPLO, 1.0)) {
        assert!(x >= -12.0 && x + w <= 124.0);
    }
}

#[test]
fn bornes_na_grelha() {
    let bornes = |c, pos| -> Vec<(String, i32, i32)> {
        let t = svg_cilindro(c, pos).unwrap().1;
        t.into_iter().map(|t| (t.nome, t.x, t.y)).collect()
    };
    let um = |nome: &str, x| (nome.to_string(), x, 0);
    for &classe in CLASSES {
        let esperado = match classe {
            SIMPLES => vec![um("1", 0)],
            AVANCO_POR_MOLA => vec![um("2", 0)],
            VARIAS_POSICOES => vec![um("1", 0), um("2", 12), um("3", 27)],
            _ => vec![um("1", 0), um("2", 15)],
        };
        for pos in [0.0, 0.4, 1.0] {
            assert_eq!(bornes(classe, pos), esperado, "{classe} {pos}");
        }
    }
}

/// Cada combinação do configurável é um desenho, igual ao da peça que já é assim.
#[test]
fn o_configuravel_desenha_o_que_se_escolhe() {
    use crate::symbols::params::{actuators as p, set};
    let mut item = SchematicItem::new_wire(1, 20000, 0, 0, 0, 0);
    item.symbol_id = Some(CONFIGURAVEL.into());
    for (escolhas, igual) in [
        (["double", "one", "adjustable"], DUPLO),
        (["spring_return", "one", "none"], SIMPLES),
        (["spring_extend", "one", "adjustable"], AVANCO_POR_MOLA),
        (["double", "through", "adjustable"], HASTE_PASSANTE),
        (["double", "twin", "none"], HASTES_GEMEAS),
        (["double", "twin_through", "none"], HASTES_GEMEAS_PASSANTES),
        (["double", "magnetic", "none"], SEM_HASTE_MAGNETICO),
        (["double", "mechanical", "none"], SEM_HASTE),
        (["double", "mechanical", "adjustable"], SEM_HASTE_AMORTECIDO),
    ] {
        for (chave, valor) in [p::ACTION, p::ROD, p::CUSHION].into_iter().zip(escolhas) {
            set(&mut item, chave, valor);
        }
        let chave = desenho(&item, CONFIGURAVEL);
        assert_eq!(Construcao::da_classe(&chave), Construcao::da_classe(igual));
        if igual == AVANCO_POR_MOLA {
            // O que só avança por mola tem a origem na via 2, 120 px para a direita.
            let dela = caixas(igual, 0.3).into_iter().map(|(x, w)| (x + 120.0, w));
            assert_eq!(caixas(&chave, 0.3), dela.collect::<Vec<_>>());
            continue;
        }
        assert_eq!(
            svg_cilindro(&chave, 0.3),
            svg_cilindro(igual, 0.3),
            "{igual}"
        );
    }
    let todos: std::collections::HashSet<String> = desenhos_do_configuravel()
        .map(|c| svg_cilindro(&c, 0.0).expect(&c).0)
        .collect();
    // O amortecimento fixo e o regulável diferem na seta, e os de óleo nos triângulos das vias.
    assert_eq!(todos.len(), 2 * 54);
}

/// Com a simulação parada, a haste desenha-se onde vai começar; nos projetos antigos, avançada ou
/// recolhida, como diziam.
#[test]
fn parado_mostra_a_posicao_inicial() {
    use crate::symbols::params::{air, set};
    use crate::symbols::pneu::{chave_parada, palette::ensure_svg_registrados};
    ensure_svg_registrados();
    let mut item = SchematicItem::new_wire(1, 20000, 0, 0, 0, 0);
    item.symbol_id = Some(DUPLO.into());
    let mostra = |item: &SchematicItem| (inicio_pm(item), chave_parada(item, DUPLO));
    assert_eq!(mostra(&item), (0, "PAL2".into()));
    set(&mut item, air::STROKE, "450");
    set(&mut item, air::PISTON_POSITION, "225");
    assert_eq!(mostra(&item), (500, "PAL2_p500".into()));
    // Mais do que o curso é o fim do curso.
    set(&mut item, air::PISTON_POSITION, "900");
    assert_eq!(mostra(&item).0, 1000);
    item.params.clear();
    item.symbol_state = Some('1');
    assert_eq!(mostra(&item).0, 1000);
}

/// Mudar a construção de um configurável já ligado não lhe tira os tubos.
#[test]
fn as_vias_do_configuravel_ficam_no_sitio() {
    for a in 0..3 {
        for h in 0..6 {
            let classe = match format!("PALC-{a}{h}0").as_str() {
                "PALC-000" => CONFIGURAVEL.to_string(),
                outra => outra.to_string(),
            };
            let (_, vias) = svg_cilindro(&classe, 0.0).expect(&classe);
            for via in vias {
                let x = if via.nome == "1" { 0.0 } else { 15.0 };
                assert!((f64::from(via.x) - x).abs() < 0.01, "{classe} {}", via.nome);
            }
        }
    }
}
