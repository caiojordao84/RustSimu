use super::*;
use crate::symbols::svg_symbol::{parse_svg_content, SvgShape};

#[test]
fn os_bornes_sao_os_mesmos_em_todos_os_estados() {
    for (classe, _, vias, _) in PECAS {
        let (_, repouso) = svg(classe, 0.0).unwrap();
        let nomes: Vec<&str> = repouso.iter().map(|b| b.nome.as_str()).collect();
        assert_eq!(nomes, *vias, "{classe}");
        for b in &repouso {
            assert_eq!((b.x % 3, b.y % 3), (0, 0), "{classe} {}", b.nome);
        }
        for pos in [0.0, 0.01, 0.6, 1.0] {
            assert_eq!(svg(classe, pos).unwrap().1, repouso, "{classe} {pos}");
        }
    }
}

/// Com ar o músculo encurta 40 px e a placa vem com ele; os cilindros recuam o mesmo.
#[test]
fn encurta_e_puxa_a_placa() {
    let direita = |classe: &str, pos: f64| -> f32 {
        let formas = parse_svg_content(&svg(classe, pos).unwrap().0)
            .unwrap()
            .shapes;
        let caixas = formas.iter().filter_map(|s| match s {
            SvgShape::Rect { x, w, .. } => Some(x + w),
            _ => None,
        });
        caixas.fold(f32::MIN, f32::max)
    };
    for (classe, fora) in [
        (MUSCULO, 246.0),
        (COM_UM_CILINDRO, 280.0),
        (COM_DOIS_CILINDROS, 280.0),
    ] {
        assert_eq!(direita(classe, 0.0), fora, "{classe}");
        assert_eq!(direita(classe, 1.0), fora - 40.0, "{classe}");
    }
}

#[test]
fn a_seta_da_forca_so_aparece_a_puxar() {
    for classe in CLASSES {
        let com_seta = |pos| svg(classe, pos).unwrap().0.contains("\"Force\"");
        assert_eq!([0.0, 0.5].map(com_seta), [false, true], "{classe}");
    }
}

/// Um músculo de 250 mm encurta até 62,5 mm; com cilindros de 40 mm, até 40.
#[test]
fn o_curso_e_o_menor_dos_dois() {
    let mut item = SchematicItem::new_wire(1, 20000, 0, 0, 0, 0);
    item.symbol_id = Some(COM_UM_CILINDRO.into());
    assert_eq!(curso_mm(&item, COM_UM_CILINDRO), 62.5);
    params::set(&mut item, air::STROKE, "40");
    assert_eq!(curso_mm(&item, COM_UM_CILINDRO), 40.0);
    params::set(&mut item, air::PISTON_POSITION, "10");
    assert_eq!(inicio_pm(&item, COM_UM_CILINDRO), 250);
}
