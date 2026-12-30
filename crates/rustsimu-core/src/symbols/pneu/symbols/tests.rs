use super::*;
use crate::symbols::svg_symbol::parse_svg_content;

#[test]
fn pic_embutido_e_cilindro_padrao_canvas() {
    crate::symbols::pneu::palette::ensure_svg_registrados();
    assert!(catalogo_pic().len() >= 300);
    let (svg, terms) = svg_v1_classe("PAL1", false).expect("PAL1");
    assert!(svg.contains("data-generator=\"rustsimu-simbolos\""));
    assert!(svg.contains("qet-terminal"));
    assert_eq!(terms.len(), 1);
    let parsed = parse_svg_content(&svg).expect("parse PAL1");
    assert!(parsed.is_cade_svg);
    assert!((parsed.normalized_scale - 0.125).abs() < 0.01);

    let (svg2, t2) = svg_v1_classe("PVWM8", false).expect("PVWM8");
    assert!(svg2.contains("data-generator=\"cade2svg\""));
    assert!(svg2.contains("qet-terminal"));
    assert!(!t2.is_empty());
    // As vias das válvulas ficam a meio módulo (3 u) umas das outras.
    assert!(t2.iter().all(|t| t.x % 3 == 0 && t.y % 3 == 0));
    let parsed2 = parse_svg_content(&svg2).expect("parse PVWM8");
    assert!(parsed2.is_cade_svg);
    assert!(parsed2.shapes.len() > 2);
    // Após escala, a caixa deve caber em dezenas de unidades (não milhares).
    let s = parsed2.scale_factor();
    let w = parsed2.view_box.2 * s;
    let h = parsed2.view_box.3 * s;
    assert!(w > 1.0 && w < 80.0, "largura mundo={w}");
    assert!(h > 1.0 && h < 80.0, "altura mundo={h}");
}

#[test]
fn conversao_adaptador_px_para_world() {
    assert_eq!(px_adaptador_para_world(0), 0);
    assert_eq!(px_adaptador_para_world(48), 6);
    assert_eq!(px_adaptador_para_world(96), 12);
    assert_eq!(px_adaptador_para_world(-48), -6);
}

#[test]
fn todo_record_com_ink_box_gera_svg_parseavel() {
    let cat = catalogo_pic();
    assert_eq!(cat.len(), 347);
    let mut ok = 0usize;
    for rec in cat {
        if rec.w == 0 || rec.h == 0 {
            continue;
        }
        let svg = svg_pic_cade_com_terminais(rec, None, &[]);
        assert!(
            svg.contains("data-generator=\"cade2svg\""),
            "pic {} sem cade2svg",
            rec.nome
        );
        let parsed = parse_svg_content(&svg).unwrap_or_else(|e| panic!("{}: {e}", rec.nome));
        assert!(parsed.is_cade_svg, "{}", rec.nome);
        ok += 1;
    }
    assert!(ok > 300, "esperava >300 pics com tinta, got {ok}");
}
