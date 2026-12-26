use super::*;

#[test]
fn um_desenho_reduzido_fica_com_tracos_que_se_veem() {
    let svg = r#"<path stroke-width="1.50"/><g stroke-width="3" class="fio"/>"#;
    // Já se vê: fica como está.
    assert!(legible(svg, 1.0, 0.6).contains("1.50"));
    let bold = legible(svg, 25.0, 0.6);
    assert!(bold.contains(r#"stroke-width="15.00""#), "{bold}");
    assert!(
        bold.ends_with(r#"stroke-width="30.00" class="fio"/>"#),
        "{bold}"
    );
}

/// O desenho que anda com o rato fica por cima do que o bloco vai ser.
#[test]
fn o_desenho_do_bloco_diz_a_area_que_ocupa() {
    for circuit in gallery() {
        for dark in [false, true] {
            let look = Look {
                dark,
                ..Look::default()
            };
            let (svg, [x, y, w, h]) = export_piece(&circuit.doc, look).unwrap();
            let (x0, y0, x1, y1) = circuit.bounds();
            let name = &circuit.card.name;
            assert!(x <= x0 as f32 && y <= y0 as f32, "{name}");
            assert!(x + w >= x1 as f32 && y + h >= y1 as f32, "{name}");
            // Sem o papel, vê-se a folha por baixo.
            let pixmap = render_svg_to_fit(&svg, w, h).unwrap();
            assert_eq!(pixmap.pixels()[0].alpha(), 0, "{name}");
        }
    }
}
