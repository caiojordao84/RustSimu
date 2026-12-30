//! Os números dos bornes, a etiqueta e o valor de uma peça não ficam por cima do desenho, seja qual
//! for a rotação ou o espelho. Mede-se no que a folha escreve: traços e textos.

use std::collections::HashSet;

use rustsimu_core::base::scene::{
    Frame, Horizontal, PathStep, Point, Shape, Size, Text, Vector, Vertical,
};
use rustsimu_core::editing::place_by_id;
use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::project::wires::WireColors;
use rustsimu_core::sheet::sheet_view::SheetView;
use rustsimu_core::symbols::symbol_catalog;

const ZOOM: f32 = 4.0;

/// Um texto que toca no desenho, num condutor que chega à peça ou noutro texto.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct Clash {
    text: String,
    with: String,
}

/// Retângulo que as letras ocupam, em pixels.
fn ink(t: &Text) -> [f32; 4] {
    let w = t.content.chars().count() as f32 * t.size * 0.6;
    let x = match t.horizontal_alignment {
        Horizontal::Left => t.position.x,
        Horizontal::Center => t.position.x - w / 2.0,
        Horizontal::Right => t.position.x - w,
    };
    let y = match t.vertical_alignment {
        Vertical::Top => t.position.y + 0.6 * t.size,
        Vertical::Center => t.position.y,
        Vertical::Bottom => t.position.y - 0.6 * t.size,
    };
    [x, y - 0.36 * t.size, x + w, y + 0.36 * t.size]
}

/// Pontos de um caminho, a meio pixel uns dos outros.
fn points(steps: &[PathStep]) -> Vec<Point> {
    let mut out = Vec::new();
    let (mut at, mut first) = (Point::ORIGIN, Point::ORIGIN);
    let line = |out: &mut Vec<Point>, a: Point, b: Point| {
        let n = ((b.x - a.x).hypot(b.y - a.y) * 2.0).ceil().max(1.0) as usize;
        out.extend((0..=n).map(|i| {
            let k = i as f32 / n as f32;
            Point::new(a.x + (b.x - a.x) * k, a.y + (b.y - a.y) * k)
        }));
    };
    for s in steps {
        match *s {
            PathStep::MoveTo(p) => (at, first) = (p, p),
            PathStep::LineTo(p) => {
                line(&mut out, at, p);
                at = p;
            }
            PathStep::Arc {
                center,
                radius,
                start,
                end,
            } => {
                let n = ((end - start).abs() * radius * 2.0).ceil().max(1.0) as usize;
                out.extend((0..=n).map(|i| {
                    let a = start + (end - start) * i as f32 / n as f32;
                    Point::new(center.x + radius * a.cos(), center.y + radius * a.sin())
                }));
                at = *out.last().unwrap();
            }
            PathStep::Close => line(&mut out, at, first),
        }
    }
    out
}

/// O que toca em quê numa folha. `wires` troca o desenho por um condutor em cada borne da primeira
/// peça.
fn clashes(doc: &SchematicDocument, running: bool, wires: bool) -> Vec<Clash> {
    let (chosen, colors) = (HashSet::new(), WireColors::default());
    let view = SheetView {
        zoom: ZOOM,
        pan: Vector::new(0.0, 0.0),
        sim_running: running,
        ..SheetView::new(doc, &chosen, &colors)
    };
    let mut frame = Frame::new(Size::new(2000.0, 2000.0));
    for item in &doc.items {
        view.draw_item(&mut frame, item);
    }
    let (mut lines, mut texts, mut depth) = (Vec::new(), Vec::new(), 0);
    for s in &frame.shapes {
        match s {
            Shape::Save => depth += 1,
            Shape::Restore => depth -= 1,
            Shape::Stroke(p, _) => lines.extend(points(&p.steps)),
            // As letras do próprio símbolo (`M 3~`) rodam com ele e fazem parte do desenho.
            Shape::Text(t) if depth == 0 && !t.content.is_empty() => texts.push(t),
            _ => {}
        }
    }
    if wires {
        lines = wire_points(&doc.items[0], &lines);
    }
    let mut out = Vec::new();
    for (i, t) in texts.iter().enumerate() {
        let [x0, y0, x1, y1] = ink(t);
        let hits = lines
            .iter()
            .filter(|p| p.x > x0 && p.x < x1 && p.y > y0 && p.y < y1)
            .count();
        // Meia dúzia de pontos é só o círculo do borne a roçar na letra.
        if hits > 8 {
            out.push(Clash {
                text: t.content.clone(),
                with: "desenho".into(),
            });
        }
        for o in &texts[..i] {
            let [a0, b0, a1, b1] = ink(o);
            if x0.max(a0) < x1.min(a1) - 0.5 && y0.max(b0) < y1.min(b1) - 0.5 {
                out.push(Clash {
                    text: t.content.clone(),
                    with: o.content.clone(),
                });
            }
        }
    }
    out
}

/// Condutores que saem a direito de cada borne, para o lado mais perto da borda do desenho.
fn wire_points(item: &SchematicItem, drawing: &[Point]) -> Vec<Point> {
    let edge = |f: fn(&Point) -> f32| {
        let v = || drawing.iter().map(f);
        (v().fold(f32::MAX, f32::min), v().fold(f32::MIN, f32::max))
    };
    let ((x0, x1), (y0, y1)) = (edge(|p| p.x), edge(|p| p.y));
    // Num canto do desenho o condutor segue o eixo da peça: vertical em pé, horizontal deitada.
    let lying = matches!(item.orientation, 1 | 3 | 6 | 7);
    let mut out = Vec::new();
    for (x, y) in rustsimu_core::sim::graph::item_pin_points(item) {
        let (x, y) = (x as f32 * ZOOM, y as f32 * ZOOM);
        let (h, v) = ((x - x0).min(x1 - x), (y - y0).min(y1 - y));
        let to = if (lying && h <= v + 1.0) || (!lying && h < v - 1.0) {
            Point::new(if x - x0 < x1 - x { x - 60.0 } else { x + 60.0 }, y)
        } else {
            Point::new(x, if y - y0 < y1 - y { y - 60.0 } else { y + 60.0 })
        };
        out.extend(points(&[
            PathStep::MoveTo(Point::new(x, y)),
            PathStep::LineTo(to),
        ]));
    }
    out
}

fn alone(mut item: SchematicItem, orientation: i32) -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    doc.items.clear();
    item.orientation = orientation;
    item.show_value = 1;
    doc.items.push(item);
    doc
}

/// Todas as peças nativas e as de fluidos, com uma etiqueta comprida.
fn parts() -> Vec<SchematicItem> {
    let mut all: Vec<SchematicItem> = symbol_catalog()
        .iter()
        .map(|s| {
            let mut i = s.instantiate(1, 100, 100, 0);
            i.tag = format!("{}123", s.default_tag);
            i
        })
        .collect();
    let native = all.len();
    for e in rustsimu_core::symbols::pneu::palette::entradas_v1() {
        let mut doc = SchematicDocument::default();
        doc.items.clear();
        if place_by_id(&mut doc, e.classe, (100, 100), 0).is_some() {
            all.push(doc.items.remove(0));
        }
    }
    assert!(all.len() > native + 30, "peças de fluidos");
    all
}

fn state(doc: &mut SchematicDocument) {
    let st = doc.sim.get_mut(1);
    st.active = true;
    st.motor_dir = 1;
    st.sensor_triggered = true;
}

/// Do encaixe do veio sai outra máquina ou uma ligação: a etiqueta e a rotação não podem ficar ali.
#[test]
fn os_textos_fogem_do_lado_do_veio() {
    use rustsimu_core::model::transform_offset;
    use rustsimu_core::sheet::labels::{status, tag, PIN_TEXT};
    use rustsimu_core::symbols::{shaft_ports, SHAFT_LINK};
    let mut seen = 0;
    for part in symbol_catalog().iter().filter(|s| s.tipo != SHAFT_LINK) {
        let mut item = part.instantiate(1, 100, 100, 0);
        item.tag = "-M12".into();
        let &[port] = shaft_ports(&item) else {
            continue;
        };
        seen += 1;
        // Nos motores o veio sai para a esquerda, e na bancada para a direita.
        let out = if port == (0, 0) { 1 } else { -1 };
        for o in 1..8 {
            item.orientation = o;
            let (px, py) = transform_offset(port.0, port.1, o);
            let (dx, dy) = transform_offset(out, 0, o);
            for (place, text) in [
                (tag(&item, &item.tag), "-M12"),
                (status(&item, (0.0, 0.0), "2000 1/min"), "2000 1/min"),
            ] {
                let chars = text.chars().count();
                let (x, y) = place.top_left(chars, PIN_TEXT);
                let right = x + chars as f32 * PIN_TEXT * 0.62;
                let hit = (0..12).any(|k| {
                    let at = (100 + px + k * dx, 100 + py + k * dy);
                    let (ax, ay) = (at.0 as f32, at.1 as f32);
                    ax > x && ax < right && ay > y && ay < y + PIN_TEXT
                });
                assert!(!hit, "{} rodada {o}: «{text}» no veio", part.tipo);
            }
        }
    }
    assert_eq!(seen, 7);
}

#[test]
fn rodar_uma_peca_nao_poe_textos_por_cima_do_desenho() {
    let mut bad = Vec::new();
    for item in parts() {
        for running in [false, true] {
            let mut doc = alone(item.clone(), 0);
            if running {
                state(&mut doc);
            }
            let upright: HashSet<Clash> = clashes(&doc, running, false).into_iter().collect();
            for o in 1..8 {
                doc.items[0].orientation = o;
                for c in clashes(&doc, running, false) {
                    // O que já se toca com a peça em pé é do desenho, não da rotação; a etiqueta
                    // não se desculpa com isso.
                    if !upright.contains(&c) || c.text.contains(&item.tag) {
                        bad.push(format!(
                            "{} {:?} rodada {o}: {c:?}",
                            item.tipo, item.qet_type
                        ));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn em_pe_a_etiqueta_nao_toca_no_desenho_nem_o_pe_no_circulo_da_terra() {
    let mut bad = Vec::new();
    for part in parts() {
        for digits in ["1", "12", "123", "1234"] {
            let mut item = part.clone();
            if item.tipo != 20000 {
                item.tag = item.tag.replace("123", digits);
            }
            for running in [false, true] {
                let mut doc = alone(item.clone(), 0);
                if running {
                    state(&mut doc);
                }
                for c in clashes(&doc, running, false) {
                    if [&c.text, &c.with].contains(&&item.tag) || c.text == "PE" {
                        bad.push(format!("{} {:?}: {c:?}", item.tipo, item.qet_type));
                    }
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn em_pe_os_nomes_dos_bornes_encostados_ao_corpo_leem_se() {
    for item in parts() {
        // Os nomes elétricos dos atuadores e do vacuostato, e o `M` do motor do atuador linear.
        let names: &[&str] = match item.tipo {
            10500..=10509 => &["Y1+", "Y1-", "Y2+", "Y2-"],
            10550 => &["AV", "RET", "COM", "M"],
            7576 | 7588 => &["+", "-", "Q", "PNP", "PNP!"],
            _ => continue,
        };
        for (running, wires) in [(false, false), (true, false), (false, true)] {
            let mut doc = alone(item.clone(), 0);
            if running {
                state(&mut doc);
            }
            let bad: Vec<_> = clashes(&doc, running, wires)
                .into_iter()
                .filter(|c| names.contains(&&*c.text) || names.contains(&&*c.with))
                .collect();
            assert!(bad.is_empty(), "{}: {bad:?}", item.tipo);
        }
    }
}

#[test]
fn so_a_etiqueta_que_nao_cabe_sai_do_seu_sitio() {
    use rustsimu_core::sheet::tag::tag_position;
    let at = |tipo, tag: &str| {
        let mut i = rustsimu_core::symbols::find_symbol(tipo)
            .unwrap()
            .instantiate(1, 100, 100, 0);
        i.tag = tag.into();
        tag_position(&i)
    };
    for (tipo, tag) in [(6003, "-Q1"), (5003, "-F1"), (7001, "-KM1"), (3014, "-G1")] {
        assert_eq!(at(tipo, tag), (92.0, 103.0), "{tipo}");
    }
    let (x, y) = at(7001, "-KM12");
    assert!(x < 92.0 && y == 103.0, "{x} {y}");
}

#[test]
fn a_etiqueta_do_intertravamento_cabe_entre_os_dois_contactores() {
    // Dois contactores 3P a 24 u um do outro e o intertravamento ao meio.
    let mut doc = SchematicDocument::default();
    doc.items.clear();
    for (id, tipo, x, tag) in [
        (1, 2001, 100, "-KM1"),
        (2, 2009, 124, "-KM1/-KM2"),
        (3, 2001, 136, "-KM2"),
    ] {
        let mut i = rustsimu_core::symbols::find_symbol(tipo)
            .unwrap()
            .instantiate(id, x, 100, 0);
        i.tag = tag.into();
        i.show_tag = 1;
        doc.items.push(i);
    }
    for running in [false, true] {
        assert_eq!(clashes(&doc, running, false), []);
    }
}

#[test]
fn a_etiqueta_e_o_valor_de_uma_peca_rodada_deixam_passar_os_condutores() {
    let mut bad = Vec::new();
    for item in parts() {
        let value = rustsimu_core::sheet::tag::value_label(&item).2;
        for o in 1..8 {
            for c in clashes(&alone(item.clone(), o), false, true) {
                if c.with == "desenho" && (c.text == item.tag || c.text == value) {
                    bad.push(format!("{} rodada {o}: {c:?}", item.tipo));
                }
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn as_letras_do_simbolo_nunca_ficam_de_pernas_para_o_ar() {
    use rustsimu_core::model::transform_offset_f32;
    use rustsimu_core::sheet::labels::symbol_text;
    for o in 0..8 {
        let (at, angle) = symbol_text((0.0, 0.0), -7.8, 10.0, 2, 0.0, o);
        // O centro das letras roda com o desenho.
        let centre = transform_offset_f32(6.2, -3.6, o);
        assert!((at.0 - centre.0).abs() < 0.01 && (at.1 - centre.1).abs() < 0.01);
        let lying = matches!(o, 1 | 3 | 6 | 7);
        assert_eq!(angle, if lying { -90.0 } else { 0.0 }, "{o}");
    }
}

#[test]
fn o_m_do_atuador_linear_fica_no_centro_do_motor() {
    let item = rustsimu_core::symbols::find_symbol(10550)
        .unwrap()
        .instantiate(1, 100, 100, 0);
    let doc = alone(item, 0);
    let (chosen, colors) = (HashSet::new(), WireColors::default());
    let view = SheetView {
        zoom: ZOOM,
        pan: Vector::new(0.0, 0.0),
        ..SheetView::new(&doc, &chosen, &colors)
    };
    let mut frame = Frame::new(Size::new(2000.0, 2000.0));
    view.draw_item(&mut frame, &doc.items[0]);
    let m = frame.shapes.iter().find_map(|s| match s {
        Shape::Text(t) if t.content == "M" => Some(t),
        _ => None,
    });
    let [_, y0, _, y1] = ink(m.expect("M"));
    // O motor está 4 u abaixo da âncora.
    let motor = view.world_to_screen(100.0 - 5.5, 104.0);
    assert!(
        ((y0 + y1) / 2.0 - motor.y).abs() < 0.5,
        "{y0} {y1} {motor:?}"
    );
}

#[test]
fn a_exportacao_poe_os_textos_como_a_folha() {
    use rustsimu_core::export::{export_to_svg, ExportOptions};
    let item = rustsimu_core::symbols::find_symbol(7002)
        .unwrap()
        .instantiate(1, 100, 100, 0);
    let svg = |o| {
        export_to_svg(
            &alone(item.clone(), o),
            Some(&[1]),
            ExportOptions::default(),
        )
    };
    // Em pé os textos começam no seu canto; numa meia volta acabam junto do condutor.
    assert_eq!(svg(0).matches("text-anchor").count(), 0);
    assert_eq!(svg(2).matches(r#"text-anchor="end""#).count(), 5);
}

#[test]
fn os_nomes_das_fases_ficam_todos_a_mesma_distancia_do_borne() {
    for s in symbol_catalog().iter() {
        if !matches!(s.tipo, 3000..=3011) {
            continue;
        }
        for p in &s.pins {
            let d = (p.label_pos.0 - p.conn_pos.0, p.label_pos.1 - p.conn_pos.1);
            assert_eq!(d, (-1, -6), "{} {}", s.tipo, p.default_label);
        }
    }
}

/// `DIRETA (CW)` lê-se junto do motor, sem tocar no desenho nem nos nomes dos bornes de baixo.
#[test]
fn o_estado_do_motor_fica_junto_da_carcaca_e_fora_do_desenho() {
    for tipo in (1000..=1008).chain([1010]) {
        let mut item = rustsimu_core::symbols::find_symbol(tipo)
            .unwrap()
            .instantiate(1, 100, 100, 0);
        item.tag = "-M1".into();
        let mut doc = alone(item, 0);
        let st = doc.sim.get_mut(1);
        st.active = true;
        st.motor_dir = 1;
        st.motor_mode = rustsimu_core::model::MotorMode::Direct;
        let c = clashes(&doc, true, false);
        let hit = |c: &Clash| c.text.contains("(CW)") || c.with.contains("(CW)");
        assert!(!c.iter().any(hit), "{tipo}: {c:?}");
        let (_, y) = rustsimu_core::sheet::tag::motor_status_pos(&doc.items[0]);
        let bottom = rustsimu_core::symbols::find_symbol(tipo)
            .and_then(|s| s.svg_paths())
            .and_then(|(idle, _)| rustsimu_core::symbols::svg_symbol::get_parsed_svg(idle))
            .map(|p| (p.view_box.1 + p.view_box.3) * p.scale_factor())
            .unwrap();
        assert!(y - 100.0 < bottom + 2.0, "{tipo}: {y} longe de {bottom}");
    }
}

/// Exportar uma seleção ou a região desenhada recorta a folha: nada do desenho fica de fora.
#[test]
fn a_exportacao_recortada_nao_corta_pecas_nem_textos() {
    use rustsimu_core::export::{export_to_svg, ExportOptions};
    // Uma vez só: carregar os tipos de letra é o que mais demora.
    let fonts = rustsimu_core::base::letters::create_usvg_options();
    let mut bad = Vec::new();
    for item in parts() {
        for simulation in [false, true] {
            let mut doc = alone(item.clone(), 0);
            if simulation {
                // Um passo faz a rede de ar e óleo, de que o desenho das válvulas depende.
                rustsimu_core::sim::step_simulation(&mut doc, 40);
                state(&mut doc);
                let st = doc.sim.get_mut(1);
                // Haste e carreto no fim do curso, nas peças elétricas e nas de fluidos.
                st.actuator_pos_permille = 1000;
                st.timer_elapsed_ms = 1000;
            }
            let opts = ExportOptions {
                simulation,
                ..Default::default()
            };
            let svg = export_to_svg(&doc, Some(&[1]), opts);
            let tree = resvg::usvg::Tree::from_str(&svg, &fonts).unwrap();
            let size = tree.size().to_int_size();
            let (w, h) = (size.width(), size.height());
            let mut img = resvg::tiny_skia::Pixmap::new(w, h).unwrap();
            img.fill(resvg::tiny_skia::Color::WHITE);
            resvg::render(&tree, Default::default(), &mut img.as_mut());
            let white = |x, y| {
                let p = img.pixel(x, y).unwrap();
                p.red().min(p.green()).min(p.blue()) > 250
            };
            if !(0..w).all(|x| white(x, 0) && white(x, h - 1))
                || !(0..h).all(|y| white(0, y) && white(w - 1, y))
            {
                bad.push(format!("{} {:?} {simulation}", item.tipo, item.qet_type));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
#[ignore = "gera SVG para rever à vista"]
fn prova_dos_textos() {
    use rustsimu_core::export::{export_to_svg, ExportOptions};
    let dir = std::path::PathBuf::from(std::env::var("RUSTSIMU_PROVA").expect("RUSTSIMU_PROVA"));
    for (nome, tipos) in [
        (
            "comando",
            vec!["7002", "8002", "9004", "3005", "4017", "8020"],
        ),
        (
            "potencia",
            vec!["6003", "6007", "1001", "1070", "1054", "3014"],
        ),
        (
            "campo",
            vec!["7506", "7576", "10502", "10507", "10550", "1011"],
        ),
        (
            "fluidos",
            vec!["PSW1", "HMOTO", "HCILD", "HREGU", "HTANQ", "PVWM8"],
        ),
    ] {
        let mut doc = SchematicDocument::default();
        doc.items.clear();
        for (l, t) in tipos.iter().enumerate() {
            for o in 0..8 {
                let (x, y) = (40 + o * 50, 40 + l as i32 * 45);
                let id = doc.next_id();
                if let Ok(t) = t.parse::<i32>() {
                    let s = rustsimu_core::symbols::find_symbol(t).unwrap();
                    let mut i = s.instantiate(id, x, y, o);
                    i.tag = format!("{}1", s.default_tag);
                    i.show_value = 1;
                    doc.items.push(i);
                } else {
                    place_by_id(&mut doc, t, (x, y), o).unwrap();
                }
            }
        }
        let ids: Vec<i32> = doc.items.iter().map(|i| i.id).collect();
        let opts = ExportOptions {
            show_terminals: true,
            ..Default::default()
        };
        std::fs::write(
            dir.join(format!("{nome}.svg")),
            export_to_svg(&doc, Some(&ids), opts),
        )
        .unwrap();
    }
}
