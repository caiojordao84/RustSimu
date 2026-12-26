use super::*;

#[test]
fn ajustar_centra_a_folha() {
    let v = View::fit(330.0, 233.0, 800.0, 600.0);
    let (x0, y0) = v.to_world(v.pan_x, v.pan_y);
    assert!(x0.abs() < 1e-3 && y0.abs() < 1e-3);
    let right = v.pan_x + 330.0 * v.zoom;
    assert!((v.pan_x - (800.0 - right)).abs() < 1e-3, "margens iguais");
}

#[test]
fn zoom_mantem_o_ponto_sob_o_cursor() {
    let mut v = View::fit(330.0, 233.0, 800.0, 600.0);
    let before = v.to_world(400.0, 300.0);
    v.zoom_around(v.zoom * 3.0, 400.0, 300.0);
    let after = v.to_world(400.0, 300.0);
    assert!((before.0 - after.0).abs() < 1e-3 && (before.1 - after.1).abs() < 1e-3);
}

#[test]
fn pinca_segue_os_dedos() {
    let start = View::fit(330.0, 233.0, 800.0, 600.0);
    let mut pinch = Pinch::new(start);
    let anchor = start.to_world(300.0, 200.0);
    pinch.update(1.0, 300.0, 200.0);
    let v = pinch.update(2.0, 350.0, 260.0);
    assert!((v.zoom - start.zoom * 2.0).abs() < 1e-4);
    let moved = v.to_world(350.0, 260.0);
    assert!((moved.0 - anchor.0).abs() < 1e-3 && (moved.1 - anchor.1).abs() < 1e-3);
}

#[test]
fn a_area_do_desenho_cabe_e_amplia() {
    let doc = rustsimu_core::files::starter::build_dol_starter_preset();
    let (sw, sh) = sheet_size(&doc);
    let area = drawing_area(&doc).expect("tem peças");
    let v = View::fit_area(area, 390.0, 300.0);
    assert!(v.zoom > View::fit(sw, sh, 390.0, 300.0).zoom, "fica maior");
    let (x, y) = v.to_world(0.0, 0.0);
    let (x2, y2) = v.to_world(390.0, 300.0);
    assert!(x <= area.0 && y <= area.1);
    assert!(x2 >= area.0 + area.2 && y2 >= area.1 + area.3);
    assert_eq!(drawing_area(&SchematicDocument::default()), None);
}

#[test]
fn desenha_a_partida_direta() {
    let doc = rustsimu_core::files::starter::build_dol_starter_preset();
    let svg = export_sheet(
        &doc,
        Look {
            simulation: true, // sem a grelha
            dark: false,
            ..Default::default()
        },
    );
    let (sw, sh) = sheet_size(&doc);
    let v = View::fit(sw, sh, 400.0, 300.0);
    let draw = |threads| {
        let mut r = SheetRenderer::with_threads(threads);
        assert!(r.render(v, 400.0, 300.0, 2.0).is_none(), "ainda sem folha");
        r.set_svg(&svg);
        r.render(v, 400.0, 300.0, 2.0).expect("imagem")
    };
    let whole = draw(1);
    assert_eq!((whole.width, whole.height), (800, 600));
    let center = (300 * 800 + 400) * 4;
    assert_eq!(whole.rgba[center..center + 4], [255; 4], "a folha é branca");
    assert_eq!(whole.rgba[..4], [0; 4], "fora da folha é transparente");

    // Repartir por núcleos não pode deixar costuras visíveis.
    let parts = draw(3);
    let worst = whole
        .rgba
        .iter()
        .zip(&parts.rgba)
        .map(|(a, b)| a.abs_diff(*b))
        .max();
    assert!(worst <= Some(2), "diferença máxima {worst:?}");
}

#[test]
fn a_folha_escura_inverte_o_papel_e_mantem_as_cores() {
    assert_eq!(dark_color([255; 3]), [0x1c, 0x1d, 0x21]);
    assert_eq!(dark_color([0; 3]), [0xd2, 0xcf, 0xc8]);
    let [r, g, b] = dark_color([0xd3, 0x2f, 0x2f]);
    assert!(r > 200 && g == b && g > 0x2f, "vermelho mais claro");

    let svg = darken(
        "<svg width=\"1\"><g fill=\"#fff\" style=\"stroke:black\"/><text x=\"1\">cor #fff</text></svg>",
    );
    assert!(svg.starts_with("<svg fill=\"#d2cfc8\" width"));
    assert!(svg.contains("fill=\"#1c1d21\"") && svg.contains("stroke:#d2cfc8"));
    assert!(svg.contains("cor #fff"), "o texto da folha não muda");

    let doc = rustsimu_core::files::starter::build_dol_starter_preset();
    let dark = Look {
        dark: true,
        ..Default::default()
    };
    let mut r = SheetRenderer::with_threads(1);
    r.set_svg(&export_sheet(&doc, dark));
    let (sw, sh) = sheet_size(&doc);
    let f = r.render(View::fit(sw, sh, 400.0, 300.0), 400.0, 300.0, 1.0);
    let rgba = f.expect("imagem").rgba;
    let white = rgba.chunks(4).filter(|p| p[..3] == [255; 3]).count();
    assert_eq!(white, 0, "não sobra papel branco");
}

#[test]
fn textos_a_parte_dao_a_mesma_imagem() {
    let doc = rustsimu_core::files::starter::build_dol_starter_preset();
    let svg = export_sheet(&doc, Look::default());
    let (shapes, texts) = split_texts(&svg);
    assert!(!shapes.contains("<text") && texts.len() > 50);
    let (sw, sh) = sheet_size(&doc);
    let v = View::fit(sw, sh, 800.0, 600.0);

    let mut split = SheetRenderer::with_threads(1);
    split.set_svg(&svg);
    let mut whole = SheetRenderer::with_threads(1);
    whole.tree = usvg::Tree::from_str(&svg, &whole.options).ok();
    let (a, b) = (
        split.render(v, 800.0, 600.0, 1.0).unwrap(),
        whole.render(v, 800.0, 600.0, 1.0).unwrap(),
    );
    let differ = a.rgba.iter().zip(&b.rgba);
    let worst = differ.map(|(a, b)| a.abs_diff(*b)).max();
    assert!(worst <= Some(2), "diferença máxima {worst:?}");

    // A mesma folha outra vez: os textos vêm todos da memória.
    let before = split.texts.clone();
    split.set_svg(&svg);
    assert!(before
        .iter()
        .zip(&split.texts)
        .all(|(a, b)| Arc::ptr_eq(a, b)));
}
