use super::*;

#[test]
fn o_desenho_segue_o_curso_da_simulacao() {
    let mut st = ItemSimState::default();
    assert_eq!(chave(10502, false, &st).unwrap(), "ATUADOR:10502:0:0");
    st.actuator_pos_permille = 517;
    assert_eq!(chave(10502, true, &st).unwrap(), "ATUADOR:10502:500:0");
    assert_ne!(
        svg_da_chave("ATUADOR:10502:0:0"),
        svg_da_chave("ATUADOR:10502:500:0")
    );
    // No atuador linear elétrico, o sentido é o do comando, mesmo já parado no fim do curso.
    st.valve_spool = 1;
    assert_eq!(chave(10550, true, &st).unwrap(), "ATUADOR:10550:500:1");
    st.motor_dir = -1;
    assert_eq!(chave(10509, true, &st).unwrap(), "ATUADOR:10509:520:-1");
    assert!(chave(10507, true, &st).is_none());
}

#[test]
fn no_atuador_linear_so_o_triangulo_do_comando_ativo_fica_cheio() {
    use crate::symbols::svg_symbol::{parse_svg_content, SvgFill, SvgShape};
    for (sentido, esperado) in [(0, [false, false]), (1, [true, false]), (-1, [false, true])] {
        let svg = svg_da_chave(&format!("ATUADOR:10550:500:{sentido}")).unwrap();
        let formas = parse_svg_content(&svg).unwrap().shapes;
        let cheios: Vec<bool> = formas
            .iter()
            .filter_map(|s| match s {
                SvgShape::Polygon { fill, .. } => Some(*fill == SvgFill::Solid),
                _ => None,
            })
            .collect();
        assert_eq!(cheios, esperado, "{sentido}");
        // A ponteira está a meio do curso: 28 + 40 + 128 px.
        assert!(formas
            .iter()
            .any(|s| matches!(s, SvgShape::Rect { x, .. } if *x == 196.0)));
    }
}

#[test]
fn os_bornes_do_desenho_sao_os_da_peca() {
    for tipo in [
        10500, 10501, 10502, 10503, 10504, 10505, 10506, 10508, 10509, 10550,
    ] {
        let sym = crate::symbols::find_symbol_ref(tipo).unwrap();
        let (repouso, ativo) = chaves_fixas(tipo).unwrap();
        for chave in [repouso, ativo] {
            let svg = svg_da_chave(chave).unwrap();
            let parsed = crate::symbols::svg_symbol::parse_svg_content(&svg).unwrap();
            let bornes: Vec<(f32, f32)> = parsed
                .shapes
                .iter()
                .filter_map(|s| match s {
                    crate::symbols::svg_symbol::SvgShape::Circle {
                        cx,
                        cy,
                        is_terminal: true,
                        ..
                    } => Some((*cx / 8.0, *cy / 8.0)),
                    _ => None,
                })
                .collect();
            let pinos: Vec<(f32, f32)> = sym
                .pins
                .iter()
                .map(|p| (p.conn_pos.0 as f32, p.conn_pos.1 as f32))
                .collect();
            assert_eq!(bornes, pinos, "{chave}");
        }
    }
}
