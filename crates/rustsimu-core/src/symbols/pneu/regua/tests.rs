use super::*;
use crate::symbols::pneu::hidraulica::{CILINDRO_DUPLO, CILINDRO_SIMPLES};
use crate::symbols::pneu::symbols::{chave_animada, chave_parada};
use crate::symbols::pneu::{atuadores_oleo, palette, valvulas_fixas};
use crate::symbols::svg_symbol::{get_parsed_svg, SvgShape};

fn peca(classe: &str) -> SchematicItem {
    let mut item = SchematicItem::new_symbol(1, 20000, 0, 0, "1A1");
    item.symbol_id = Some(classe.into());
    item.qet_type = Some(classe.into());
    item
}

fn regua(marcas: &[Marca]) -> SchematicItem {
    let mut item = peca(REGUA);
    poe_marcas(&mut item, marcas);
    item
}

fn formas(chave: &str) -> Vec<SvgShape> {
    let desenho = get_parsed_svg(chave).unwrap_or_else(|| panic!("{chave} sem desenho"));
    desenho.shapes.clone()
}

/// Se há uma parte alta do cilindro (o êmbolo, a ponta da haste) com a borda em `x`.
fn ha_parte_em(classe: &str, pos: u64, x: f32) -> bool {
    let chave = chave_animada(classe, pos).expect(classe);
    formas(&chave).iter().any(|f| match f {
        SvgShape::Rect { x: a, h, .. } => (a - x).abs() < 0.1 && *h >= 24.0,
        _ => false,
    })
}

/// A escala começa a 20 px da âncora da régua e mede 80: em qualquer cilindro, é por aí que anda o
/// meio do êmbolo ou a ponta da haste.
#[test]
fn a_escala_fica_por_cima_do_que_anda() {
    palette::ensure_svg_registrados();
    let simuladores = ["HCAR", "HCARL"];
    assert!(simuladores.iter().all(|c| atuadores_oleo::e_simulador(c)));
    let classes = (cilindro::CLASSES.iter())
        .chain(cilindro::CLASSES_DE_OLEO)
        .chain(&[CILINDRO_DUPLO, CILINDRO_SIMPLES])
        .chain(&simuladores);
    for classe in classes {
        let item = peca(classe);
        let lugares = LUGARES.map(|l| (l, ancora(&item, l)));
        assert!(lugares.iter().any(|l| l.1.is_some()), "{classe} sem lugar");
        for (lugar, at) in lugares {
            let Some((x, _)) = at else { continue };
            // O êmbolo tem 16 px, e a escala é do meio dele.
            let borda = if lugar == ruler::BODY { 12.0 } else { 20.0 };
            for (pos, anda) in [(0, 0.0), (500, 40.0), (1000, 80.0)] {
                assert!(
                    ha_parte_em(classe, pos, x as f32 * 8.0 + borda + anda),
                    "{classe} {lugar} a {pos}: a escala não está por cima"
                );
            }
        }
    }
}

/// O fim de baixo da régua fica por cima do corpo e da TAG do cilindro.
#[test]
fn a_regua_nao_tapa_o_cilindro() {
    palette::ensure_svg_registrados();
    let baixo = |chave: &str| {
        let (_, y, _, h) = get_parsed_svg(chave).unwrap().view_box;
        y + h
    };
    let da_regua = baixo(&desenho_da_folha(&regua(&[]), REGUA));
    for classe in cilindro::CLASSES.iter().chain(cilindro::CLASSES_DE_OLEO) {
        let item = peca(classe);
        let (_, y) = LUGARES.iter().find_map(|l| ancora(&item, l)).unwrap();
        let topo = get_parsed_svg(&chave_parada(&item, classe))
            .unwrap()
            .view_box
            .1;
        let regua = y as f32 * 8.0 + da_regua;
        // O desenho do cilindro traz 16 px de margem.
        assert!(regua <= topo + 16.0, "{classe}: {regua} em {topo}");
    }
}

#[test]
fn as_marcas_vao_e_voltam_das_propriedades() {
    let marcas = [
        Marca::em("1S1", 0.0),
        Marca {
            nome: "1S2".into(),
            de_mm: 70.5,
            ate_mm: 100.0,
        },
    ];
    let mut item = regua(&marcas);
    assert_eq!(super::marcas(&item), marcas);
    // Mudar o início de um ponto leva o ponto.
    params::set(&mut item, ruler::START[0], "30");
    assert_eq!(super::marcas(&item)[0], Marca::em("1S1", 30.0));
    poe_marcas(&mut item, &marcas[1..]);
    assert_eq!(super::marcas(&item), marcas[1..]);
    // Um fim antes do início não conta.
    params::set(&mut item, ruler::END[0], "10");
    assert_eq!(super::marcas(&item), [Marca::em("1S2", 70.5)]);
}

/// 0,5 % do curso para cada lado, sem sair dele.
#[test]
fn uma_marca_num_ponto_tem_largura() {
    let zona = |de_mm, ate_mm| {
        let nome = String::new();
        Marca {
            nome,
            de_mm,
            ate_mm,
        }
        .zona_pm(200.0)
    };
    assert_eq!(zona(0.0, 0.0), [0, 5]);
    assert_eq!(zona(100.0, 100.0), [495, 505]);
    assert_eq!(zona(70.0, 100.0), [345, 505]);
    assert_eq!(zona(200.0, 200.0), [995, 1000]);
    // Para lá do fim do curso é o fim.
    assert_eq!(zona(300.0, 400.0), [995, 1000]);
}

/// As marcas ligadas ficam a vermelho, com o nome, e o triângulo está onde o cilindro está.
#[test]
fn a_simular_ve_se_a_marca_ligada_e_a_posicao() {
    let item = regua(&[Marca::em("1S1", 0.0), Marca::em("A&B<", 200.0)]);
    let parado = valvulas_fixas::desenho_da_peca(&item, REGUA);
    let vermelhos = |chave: &str| {
        let desenho = get_parsed_svg(chave).unwrap();
        let com_traco: Vec<_> = desenho.shapes_with_pens().collect();
        (com_traco.iter())
            .filter(|(_, pen)| pen.alert)
            .filter_map(|(f, _)| match f {
                SvgShape::Text { text, .. } => Some(text.clone()),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    assert!(vermelhos(&parado).is_empty());
    let a_mexer = chave_animada(&parado, junta(0b10, 1000)).unwrap();
    assert_eq!(vermelhos(&a_mexer), ["A&B<"]);
    let ponta = formas(&a_mexer).iter().find_map(|f| match f {
        SvgShape::Polygon { points, .. } => Some(points[0]),
        _ => None,
    });
    assert_eq!(ponta, Some((100.0, 8.0)));
}

/// Os nomes nunca se tapam, mesmo com os oito sensores juntos.
#[test]
fn os_nomes_vizinhos_afastam_se() {
    let marcas: Vec<Marca> = (0..8)
        .map(|k| Marca::em(&format!("1S{}", k + 1), 90.0 + f64::from(k)))
        .collect();
    let item = regua(&marcas);
    let mut nomes: Vec<(f32, f32)> = formas(&desenho_da_folha(&item, REGUA))
        .iter()
        .filter_map(|f| match f {
            SvgShape::Text { x, text, size, .. } if text.starts_with("1S") => Some((
                *x,
                text.len() as f32 * size * crate::base::scene::CHAR_WIDTH,
            )),
            _ => None,
        })
        .collect();
    nomes.sort_by(|a, b| a.0.total_cmp(&b.0));
    assert_eq!(nomes.len(), 8);
    for par in nomes.windows(2) {
        assert!(par[0].0 + par[0].1 < par[1].0, "{par:?}");
    }
}
