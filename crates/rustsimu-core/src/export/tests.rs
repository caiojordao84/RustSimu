use super::svg::write_primitives;
use super::*;
use crate::files::starter::build_dol_starter_preset;

/// Só o desenho, sem a moldura nem a legenda.
fn bare() -> ExportOptions {
    ExportOptions {
        include_cajetin: false,
        ..Default::default()
    }
}

#[test]
fn test_export_to_svg_contains_valid_xml_and_elements() {
    let doc = build_dol_starter_preset();
    let svg = export_to_svg(&doc, None, ExportOptions::default());

    assert!(svg.starts_with("<?xml version=\"1.0\""));
    assert!(svg.contains("<svg"));
    assert!(svg.ends_with("</svg>\n"));
    // Cajetín estruturado ativado
    assert!(svg.contains(">Entidade<"));
    assert!(svg.contains("Partida Direta Trifasica"));
    // Wires e componentes
    assert!(svg.contains("<line"));
    assert!(svg.contains("-Q1"));
    // Grupo de cantos arredondados
    assert!(svg.contains("<g stroke-linecap=\"round\" stroke-linejoin=\"round\">"));
    // Bornes desligados por padrão
    assert!(!svg.contains("#d32f2f"));
}

#[test]
fn test_export_to_svg_without_cajetin() {
    let doc = build_dol_starter_preset();
    let svg = export_to_svg(&doc, None, bare());

    assert!(svg.starts_with("<?xml version=\"1.0\""));
    assert!(!svg.contains("Entidade:"));
    assert!(!svg.contains("Partida Direta Trifasica"));
    // Mas contém os componentes do circuito
    assert!(svg.contains("-Q1"));
}

#[test]
fn exportar_com_simulacao_mostra_tensao_e_pecas_acionadas() {
    let mut doc = build_dol_starter_preset();
    let tag_id = |doc: &SchematicDocument, tag: &str| {
        doc.items
            .iter()
            .find(|i| i.tag.trim() == tag)
            .map(|i| i.id)
            .unwrap()
    };
    let (q1, s1) = (tag_id(&doc, "-Q1"), tag_id(&doc, "-S1"));
    crate::sim::step_simulation(&mut doc, 0);
    crate::sim::press_component_on_sim(&mut doc, q1);
    crate::sim::press_component_on_sim(&mut doc, s1);
    crate::sim::step_simulation(&mut doc, 40);
    crate::sim::release_component_on_sim(&mut doc, s1);
    crate::sim::step_simulation(&mut doc, 40);

    let quiet = export_to_svg(&doc, None, ExportOptions::default());
    let live = export_to_svg(
        &doc,
        None,
        ExportOptions {
            simulation: true,
            ..Default::default()
        },
    );
    assert_ne!(quiet, live, "a simulação muda o desenho");
    let l1 = crate::project::wires::hex(crate::project::wires::DEFAULT_WIRE_COLORS.l1);
    assert!(
        live.contains(&format!("stroke=\"{l1}\"")),
        "fio L1 com tensão"
    );
    assert!(live.contains("#16a34a"), "peça acionada a verde");
    assert!(!quiet.contains("#16a34a"));
}

#[test]
fn os_fios_levam_a_cor_do_condutor() {
    let mut doc = build_dol_starter_preset();
    let colors = crate::project::wires::DEFAULT_WIRE_COLORS;
    let draw = |doc: &SchematicDocument, wires, simulation| {
        let options = ExportOptions {
            wires,
            simulation,
            ..Default::default()
        };
        export_to_svg(doc, None, options)
    };
    let on = |sheet| WireInk::Conductors { colors, sheet };
    let svg = draw(&doc, on(0xFFFFFF), false);
    for rgb in [
        colors.l1,
        colors.l2,
        colors.l3,
        colors.n,
        colors.pe,
        colors.pe_stripe,
    ] {
        let stroke = format!("stroke=\"{}\"", crate::project::wires::hex(rgb));
        assert!(svg.contains(&stroke), "falta {stroke}");
    }
    assert_eq!(
        svg.matches("<line class=\"fio\"").count(),
        doc.items.iter().filter(|i| i.is_wire()).count()
            + svg.matches("stroke-dasharray=\"8 8\"").count(),
        "cada fio uma vez, sem contorno numa folha branca"
    );
    assert!(
        draw(&doc, on(0x1C1D21), false).contains("#CBD5E1"),
        "o preto do L2 ganha contorno numa folha escura"
    );

    // Desligadas: nem o tipo nem a cor própria aparecem.
    let wire = doc.items.iter_mut().find(|i| i.is_wire()).unwrap();
    wire.color = 0x12AB34;
    assert!(draw(&doc, on(0xFFFFFF), false).contains("#12AB34"));
    let plain = draw(&doc, WireInk::Plain, false);
    assert!(!plain.contains("fio") && !plain.to_uppercase().contains("#12AB34"));

    // Na simulação, sem tensão os fios ficam esbatidos.
    crate::sim::step_simulation(&mut doc, 0);
    assert!(draw(&doc, on(0xFFFFFF), true).contains("opacity=\"0.45\""));
}

#[test]
fn test_export_to_svg_with_terminals_and_monochrome() {
    let doc = build_dol_starter_preset();
    let options = ExportOptions {
        language: Default::default(),
        include_cajetin: true,
        show_terminals: true,
        monochrome: true,
        simulation: false,
        wires: WireInk::ByType,
    };
    let svg = export_to_svg(&doc, None, options);

    // Com bornes ativados
    assert!(svg.contains("<circle"));
    // Modo monocromático
    assert!(!svg.contains("#8c2e1f")); // Tags em preto, sem marrom
}

#[test]
fn test_export_selection_to_svg() {
    let doc = build_dol_starter_preset();
    let item_q1 = doc
        .items
        .iter()
        .find(|i| i.tag == "-Q1")
        .expect("Item -Q1 deve existir no preset");
    let svg = export_to_svg(&doc, Some(&[item_q1.id]), bare());

    assert!(svg.contains("-Q1"));
    assert!(!svg.contains("Entidade:"));
}

#[test]
fn test_export_to_png_produces_valid_png_bytes() {
    let doc = build_dol_starter_preset();
    let png = export_to_png(&doc, None, ExportOptions::default(), 1.0).expect("Render PNG");

    assert!(png.len() > 100);
    // Assinatura mágica do PNG: 0x89 0x50 0x4E 0x47 0x0D 0x0A 0x1A 0x0A
    assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n");
}

#[test]
fn test_export_to_pdf_vector_single_and_multipage() {
    let doc1 = build_dol_starter_preset();
    let pdf_single = export_doc_to_pdf(&doc1, None, ExportOptions::default()).expect("PDF single");

    assert!(pdf_single.starts_with(b"%PDF-"));
    assert!(pdf_single.ends_with(b"%%EOF\n") || pdf_single.ends_with(b"%%EOF"));

    // Multipage
    let page1 = ProjectPage::new(1, "Potência".to_string(), doc1.clone());
    let page2 = ProjectPage::new(2, "Comando".to_string(), doc1);
    let pdf_multi = export_project_to_pdf_with(&[page1, page2], &[], ExportOptions::default())
        .expect("PDF multi");

    assert!(pdf_multi.starts_with(b"%PDF-"));
    assert!(pdf_multi
        .windows(b"/Count 2".len())
        .any(|w| w == b"/Count 2"));
}

#[test]
fn test_export_to_cad_cajetin_toggle() {
    let doc = build_dol_starter_preset();
    let cad_with = export_to_cad(&doc, true);
    let cad_without = export_to_cad(&doc, false);

    let parsed_with =
        crate::files::cad::parse_cad_str(&crate::base::cp1252::decode_cad_bytes(&cad_with))
            .expect("Parse com cajetin");
    let parsed_without =
        crate::files::cad::parse_cad_str(&crate::base::cp1252::decode_cad_bytes(&cad_without))
            .expect("Parse sem cajetin");

    assert_eq!(parsed_with.title_block.title, "Partida Direta Trifasica");
    assert_eq!(parsed_without.title_block.title, "");
}

#[test]
fn test_export_vector_primitives_arc_and_ellipse() {
    // Comandos ARCO do botão cogumelo, desenhados sem passar pelo SVG da peça.
    let mut arc = String::new();
    let cmds = crate::symbols::find_symbol(8004).unwrap().idle_cmds;
    write_primitives(&mut arc, (50, 50), 0, cmds, "#111827", 8.0);
    assert!(arc.contains("<path d=\"M ") && arc.contains(" A "));

    // Comandos ELIP do interruptor, também sem passar pelo SVG da peça.
    let mut svg = String::new();
    let cmds = crate::symbols::find_symbol(2007).unwrap().idle_cmds;
    write_primitives(&mut svg, (20, 20), 0, cmds, "#111827", 8.0);
    // Deve conter ellipse com rx e ry reais e NÃO circle
    assert!(svg.contains("<ellipse "));
    assert!(svg.contains("rx=\""));
    assert!(svg.contains("ry=\""));
}

#[test]
fn test_export_to_jpg_and_bmp_produce_valid_raster_bytes() {
    let doc = build_dol_starter_preset();
    let jpg = export_to_jpg(&doc, None, ExportOptions::default(), 0.5).expect("Render JPG");
    // Assinatura SOI do JPEG: FF D8 FF
    assert!(jpg.len() > 200);
    assert_eq!(&jpg[0..3], &[0xFF, 0xD8, 0xFF]);

    let bmp = export_to_bmp(&doc, None, ExportOptions::default(), 0.5).expect("Render BMP");
    // Assinatura mágica BMP: 'BM'
    assert!(bmp.len() > 200);
    assert_eq!(&bmp[0..2], b"BM");
}

#[test]
fn test_export_to_dxf_contains_entities_and_layers() {
    let doc = build_dol_starter_preset();
    let dxf_bytes = export_to_dxf(&doc, None, ExportOptions::default());
    let dxf = String::from_utf8(dxf_bytes).expect("DXF ASCII válido");
    assert!(dxf.contains("AC1009"));
    assert!(dxf.contains("ENTITIES"));
    assert!(dxf.contains("LINE"));
    assert!(dxf.contains("-KM1"));
    assert!(dxf.contains("EOF"));
}

#[test]
fn test_export_graphic_primitives_svg_and_dxf() {
    use crate::model::{SchematicDocument, SchematicItem};

    let mut doc = SchematicDocument::default();
    let mut t_inline = SchematicItem::new_symbol(1, 8, 20, 20, "");
    t_inline.trailing_str = "LinhaLivre".to_string();
    doc.items.push(t_inline);

    let mut t_box = SchematicItem::new_symbol(2, 8, 20, 35, "");
    t_box.subvariant = 1;
    t_box.x2 = 80;
    t_box.y2 = 55;
    t_box.trailing_str = "CampoCaixa".to_string();
    doc.items.push(t_box);

    let mut circle = SchematicItem::new_symbol(3, 3, 100, 40, "");
    circle.x2 = 120;
    circle.y2 = 60;
    doc.items.push(circle);

    let mut arc = SchematicItem::new_symbol(4, 10, 140, 40, "");
    arc.x2 = 160;
    arc.y2 = 60;
    arc.aux_coords[0] = 0;
    arc.aux_coords[1] = 120;
    doc.items.push(arc);

    let svg = export_to_svg(&doc, None, bare());
    assert!(svg.contains("LinhaLivre"));
    assert!(svg.contains("CampoCaixa"));
    assert!(svg.contains("<circle "));
    assert!(svg.contains("<path d=\"M "));

    let dxf = String::from_utf8(export_to_dxf(&doc, None, bare())).expect("DXF texto");
    assert!(dxf.contains("LinhaLivre"));
    assert!(dxf.contains("CampoCaixa"));
    assert!(dxf.contains("CIRCLE"));
    assert!(dxf.contains("ARC"));
}

#[test]
fn test_export_styled_and_rotated_text_svg_dxf() {
    use crate::model::{SchematicDocument, SchematicItem};

    let mut doc = SchematicDocument::default();
    let mut title = SchematicItem::new_graphic(1, 8, 30, 40, 90, 60);
    title.subvariant = 1;
    title.trailing_str = "Comando\nPrincipal".to_string();
    title.extra_int1 = -32; // 6.4 u
    title.set_text_bold(true);
    title.orientation = 1; // 90 deg CW
    title.color = 0x2563EB;
    title.sync_text_bounds();
    doc.items.push(title);

    let svg = export_to_svg(&doc, None, bare());
    assert!(svg.contains("Comando"));
    assert!(svg.contains("Principal"));
    assert!(svg.contains("<tspan"));
    assert!(svg.contains("font-weight=\"700\""));
    assert!(svg.contains("rotate(90 "));
    assert!(svg.contains("#2563eb"));

    let dxf = String::from_utf8(export_to_dxf(&doc, None, bare())).expect("DXF texto");
    assert!(dxf.contains("Comando"));
    assert!(dxf.contains("Principal"));
    assert!(dxf.contains("50\n270.0"));

    let pdf =
        export_doc_to_pdf(&doc, None, ExportOptions::default()).expect("PDF com texto rotacionado");
    assert!(pdf.starts_with(b"%PDF-"));
}

#[test]
fn test_export_styled_graphic_vectors_svg_dxf_pdf() {
    use crate::model::{SchematicDocument, SchematicItem};

    let mut doc = SchematicDocument::default();

    let mut line = SchematicItem::new_graphic(1, 1, 40, 40, 160, 40);
    line.extra_int1 = 1; // Tracejado
    line.extra_int2 = 20; // 2.0 px
    doc.items.push(line);

    let mut rect = SchematicItem::new_graphic(2, 2, 50, 60, 170, 130);
    rect.subvariant = 1; // Arredondado
    rect.show_value = 1; // Preenchimento translúcido
    rect.extra_int1 = 2; // Pontilhado
    rect.extra_int2 = 25; // 2.5 px
    doc.items.push(rect);

    let mut ellipse = SchematicItem::new_graphic(3, 3, 200, 60, 300, 120);
    ellipse.show_value = 1;
    ellipse.extra_int1 = 3; // Traço-Ponto
    ellipse.extra_int2 = 15; // 1.5 px
    doc.items.push(ellipse);

    let mut arc = SchematicItem::new_graphic(4, 10, 280, 150, 220, 210);
    arc.aux_coords[0] = 270;
    arc.aux_coords[1] = 180;
    arc.orientation = 1;
    arc.extra_int1 = 1;
    arc.extra_int2 = 20;
    doc.items.push(arc);

    let svg = export_to_svg(&doc, None, bare());
    assert!(svg.contains(r#"stroke-dasharray="6,4""#));
    assert!(svg.contains(r#"stroke-dasharray="2,3""#));
    assert!(svg.contains(r#"stroke-dasharray="8,3,2,3""#));
    assert!(svg.contains(r#"stroke-width="2.00""#));
    assert!(svg.contains(r#"stroke-width="2.50""#));
    assert!(svg.contains(r#"fill-opacity="0.12""#));
    assert!(svg.contains(r#"rx="#));
    assert!(svg.contains("<ellipse"));
    assert!(svg.contains("<path d=\"M"));

    let dxf = String::from_utf8(export_to_dxf(&doc, None, bare())).expect("DXF vetores");
    assert!(dxf.contains("LTYPE"));
    assert!(dxf.contains("DASHED"));
    assert!(dxf.contains("DOTTED"));
    assert!(dxf.contains("DASHDOT"));
    assert!(dxf.contains("0\nARC\n"));

    let pdf = export_doc_to_pdf(&doc, None, ExportOptions::default())
        .expect("PDF com vetores estilizados");
    assert!(pdf.starts_with(b"%PDF-"));
}
