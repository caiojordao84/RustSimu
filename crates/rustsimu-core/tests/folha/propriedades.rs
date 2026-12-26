//! O que o painel de propriedades muda numa peça, com as regras das normas: bornes (IEC 60947),
//! bobinas e temporizados, sinaleiros, réguas de bornes (IEC 81346), textos e formas.

use crate::comum::load_document;
use rustsimu_core::editing::properties::{apply, arc_angles, Change};
use rustsimu_core::model::{apply_fill_bucket_to_item, SchematicDocument, SchematicItem, *};
use rustsimu_core::project::xref::TerminalStripKind;
use rustsimu_core::symbols::config::CoilPattern;
use rustsimu_core::symbols::*;

fn part(id: i32, tipo: i32, tag: &str) -> SchematicItem {
    let mut item = find_symbol(tipo)
        .expect("peça")
        .instantiate(id, 100, 100, 0);
    item.tag = tag.into();
    item
}

fn change(item: &mut SchematicItem, change: Change) -> &SchematicItem {
    apply(item, change);
    item
}

#[test]
fn tag_funcao_e_valor() {
    let mut motor = part(1, 1000, "-M1");
    assert_eq!(
        change(&mut motor, Change::Tag("-M_BOMBA".into())).tag,
        "-M_BOMBA"
    );
    assert_eq!(change(&mut motor, Change::ShowTag(false)).show_tag, 0);
    assert_eq!(change(&mut motor, Change::ShowTag(true)).show_tag, 1);
    change(&mut motor, Change::Function("Bomba de recalque 5CV".into()));
    assert_eq!(motor.function.as_deref(), Some("Bomba de recalque 5CV"));
    assert_eq!(change(&mut motor, Change::ShowFunction(true)).show_value, 1);
    // Uma função vazia é o mesmo que não ter função.
    assert_eq!(change(&mut motor, Change::Value("5kW".into())).value, "5kW");
    assert_eq!(
        change(&mut motor, Change::Function(String::new())).function,
        None
    );
}

#[test]
fn numeracao_normalizada_dos_bornes() {
    let mut km = part(1, 2001, "-KM1");
    assert!(is_power_apparatus(&km));
    for (preset, pins) in [
        ("power_3p", &["1", "3", "5", "2", "4", "6"][..]),
        ("power_3p_phases", &["L1", "L2", "L3", "T1", "T2", "T3"]),
        ("aux_no", &["13", "14"]),
        ("aux_nc", &["21", "22"]),
        ("thermal", &["95", "96", "97", "98"]),
        ("coil", &["A1", "A2"]),
        ("lamp", &["X1", "X2"]),
    ] {
        change(&mut km, Change::IecPins(preset));
        assert_eq!(km.pins[..pins.len()], *pins, "{preset}");
    }
}

#[test]
fn a_sequencia_dos_contactos_segue_a_funcao() {
    assert_eq!(ContactKind::NO.generate_pins(1), ["13", "14"]);
    assert_eq!(ContactKind::NO.generate_pins(2), ["23", "24"]);
    assert_eq!(ContactKind::NC.generate_pins(1), ["11", "12"]);
    assert_eq!(ContactKind::NC.generate_pins(2), ["21", "22"]);

    let mut open = part(1, 8000, "-S1");
    assert_eq!(open.pins[..2], ["13", "14"]);
    for (n, pins) in [
        (2, ["23", "24"]),
        (3, ["33", "34"]),
        (4, ["43", "44"]),
        (1, ["13", "14"]),
    ] {
        assert_eq!(change(&mut open, Change::Sequence(n)).pins[..2], pins);
    }
    let mut closed = part(2, 8001, "-S1");
    assert_eq!(
        change(&mut closed, Change::Sequence(2)).pins[..2],
        ["21", "22"]
    );
    // O que se escreve à mão fica como está.
    change(&mut closed, Change::Pin(0, "COM".into()));
    change(&mut closed, Change::Pin(1, "NO".into()));
    assert_eq!(closed.pins[..2], ["COM", "NO"]);

    // Uma bobina não tem sequência.
    let coil = find_symbol(9000).unwrap();
    assert!(detect_contact_kind(9000, &coil.pins).is_none());
}

#[test]
fn a_sequencia_livre_de_uma_tag() {
    let mut na = part(1, 7000, "-KM1");
    change(&mut na, Change::Sequence(1));
    let mut nf = part(2, 7001, "-KM1");
    change(&mut nf, Change::Sequence(1));
    let mut items = vec![na, nf];
    let free = |items: &[SchematicItem], skip| {
        let busy = find_occupied_sequences_for_tag(items, "-KM1", skip);
        (1..=9).find(|n| !busy.contains(n))
    };
    assert_eq!(free(&items, Some(2)), Some(2));
    change(&mut items[1], Change::Sequence(2));
    assert_eq!(items[1].pins[..2], ["21", "22"]);
    assert_eq!(free(&items, None), Some(3));
}

#[test]
fn uma_bobina_muda_de_funcionamento() {
    let mut coil = part(1, 9000, "-KM1");
    assert!(is_coil_or_timer_apparatus(&coil));
    assert_eq!(CoilPattern::from_item(&coil), CoilPattern::Standard);
    for (pattern, tipo, subvariant) in [
        (CoilPattern::OnDelay, 9004, 0),
        (CoilPattern::OffDelay, 9005, 0),
        (CoilPattern::Cyclic, 9005, 2),
        (CoilPattern::Latching, 9000, 1),
        (CoilPattern::Standard, 9000, 0),
    ] {
        change(&mut coil, Change::Coil(pattern));
        assert_eq!(CoilPattern::from_item(&coil), pattern);
        assert_eq!(coil.subvariant, subvariant, "{pattern:?}");
        if pattern != CoilPattern::Cyclic {
            assert_eq!(coil.tipo, tipo, "{pattern:?}");
        }
        assert_eq!(coil.pins[..2], ["A1", "A2"]);
    }
}

#[test]
fn o_tempo_de_um_temporizado() {
    use rustsimu_core::sim::TimerScaleMultiplier as Scale;
    let mut kt = part(1, 9000, "-KT1");
    change(&mut kt, Change::Coil(CoilPattern::OnDelay));
    assert_eq!(kt.value, "3");
    assert_eq!(kt.timer_scale_multiplier(), Scale::X1);
    assert_eq!(kt.timer_effective_seconds(), 3.0);
    for (step, total) in [(1.0, 4.0), (5.0, 9.0), (-0.5, 8.5)] {
        change(&mut kt, Change::TimerAdjust(step));
        assert_eq!(kt.timer_effective_seconds(), total);
    }
    change(&mut kt, Change::TimerScale(Scale::X10));
    assert_eq!(kt.timer_effective_seconds(), 85.0);
    change(&mut kt, Change::TimerScale(Scale::X0_1));
    assert!((kt.timer_effective_seconds() - 0.85).abs() < 1e-4);
    // Um tempo inteiro escolhe também a escala.
    for (seconds, scale) in [(5.0, Scale::X1), (0.5, Scale::X0_1), (60.0, Scale::X60)] {
        change(&mut kt, Change::TimerSeconds(seconds));
        assert_eq!(kt.timer_effective_seconds(), seconds);
        assert_eq!(kt.timer_scale_multiplier(), scale);
    }
    // Cíclico: ligado e desligado, cada um com o seu tempo.
    change(&mut kt, Change::Coil(CoilPattern::Cyclic));
    change(&mut kt, Change::TimerBase("2".into()));
    change(&mut kt, Change::TimerScale(Scale::X1));
    change(&mut kt, Change::TimerOffBase("1".into()));
    change(&mut kt, Change::TimerOffScale(Scale::X1));
    change(&mut kt, Change::TimerOffAdjust(1.0));
    assert_eq!(kt.timer_effective_seconds(), 2.0);
    assert_eq!(kt.timer_off_effective_seconds(), 2.0);
}

#[test]
fn sinaleiros_e_contactos_nao_se_confundem() {
    for tipo in [7000, 7001] {
        assert!(!part(1, tipo, "-KM1").is_lamp_or_signaling(), "{tipo}");
    }
    let mut lamp = part(1, 9008, "-H1");
    assert!(lamp.is_lamp_or_signaling());
    assert_eq!(lamp.color, 1, "verde de partida");
    for color in [2, 3, 4, 0, 5, 1] {
        assert_eq!(change(&mut lamp, Change::LampColor(color)).color, color);
    }
}

#[test]
fn a_tag_de_uma_regua_diz_para_que_serve() {
    use TerminalStripKind as Kind;
    let mut term = part(1, 7001, "-X1");
    assert!(is_terminal_item(&term));
    for (tag, kind) in [
        ("-XP", Kind::Power),
        ("-XC", Kind::Control),
        ("-XT", Kind::Measurement),
        ("-X1", Kind::General),
    ] {
        change(&mut term, Change::Tag(tag.into()));
        assert_eq!(TerminalStripKind::from_tag(&term.tag), kind, "{tag}");
    }
}

#[test]
fn texto_com_varias_linhas_ida_e_volta_ao_qet() {
    use rustsimu_core::files::qet::{
        diagram_to_document, document_to_diagram, load_qet_from_str, serialize_qet_xml, QetProject,
    };
    let mut item = SchematicItem::new_graphic(1, 8, 40, 40, 110, 65);
    for c in [
        Change::Text("Quadro Geral\n440V 60Hz".into()),
        Change::TextMode(1),
        Change::TextSize(4.8),
        Change::TextBold(true),
        Change::TextOrientation(1),
        Change::Color(0x2563EB),
    ] {
        apply(&mut item, c);
    }
    assert_eq!((item.tipo, item.subvariant, item.orientation), (8, 1, 1));
    assert_eq!(item.trailing_str, "Quadro Geral\n440V 60Hz");
    assert!((item.text_world_height() - 4.8).abs() < 0.05);
    assert_eq!((item.extra_int1, item.show_value), (-24, 700));
    assert_eq!((item.text_is_bold(), item.color), (true, 0x2563EB));
    for c in [
        Change::TextSize(6.4),
        Change::TextSizeAdjust(0.4),
        Change::TextOrientation(3),
        Change::TextMode(0),
    ] {
        apply(&mut item, c);
    }
    assert!((item.text_world_height() - 6.8).abs() < 0.05);
    assert_eq!((item.subvariant, item.orientation), (0, 3));

    let mut doc = SchematicDocument::default();
    doc.items.push(item);
    let qet = QetProject {
        title: "Teste Texto".into(),
        version: "0.90".into(),
        diagrams: vec![document_to_diagram(&doc, "Teste Texto", 1, "folio1")],
        ..Default::default()
    };
    let read = load_qet_from_str(&serialize_qet_xml(&qet)).expect("lê o que escreveu");
    let back = diagram_to_document(&read, 0);
    let text = (back.items.iter())
        .find(|i| i.tipo == 8 && i.trailing_str.contains("Quadro Geral"))
        .expect("o texto volta");
    assert!(text.text_is_bold());
    assert_eq!(text.orientation, 3);
    assert!(text.text_world_height() > 5.0);
}

#[test]
fn traco_preenchimento_e_angulos_das_formas() {
    let mut rect = SchematicItem::new_graphic(1, 2, 100, 100, 180, 160);
    for c in [
        Change::LineStyle(GraphicLineStyle::Dash),
        Change::StrokeWidth(2.0),
        Change::StrokeAdjust(0.5),
        Change::Fill(true),
        Change::Rounded(true),
        Change::ArcStart("45".into()),
    ] {
        apply(&mut rect, c);
    }
    assert_eq!(rect.graphic_line_style(), GraphicLineStyle::Dash);
    assert!((rect.graphic_stroke_width() - 2.5).abs() < 0.01);
    assert!(rect.graphic_has_fill() && rect.graphic_rounded_corners());
    assert_eq!(rect.aux_coords[0], 0, "os ângulos são só dos arcos");
    let mut arc = SchematicItem::new_graphic(2, 10, 230, 30, 260, 60);
    change(&mut arc, Change::ArcStart("45".into()));
    change(&mut arc, Change::ArcSweep("135".into()));
    assert_eq!(arc_angles(&arc), (45, 135));
}

/// Os exemplos guardam o que se desenhou no CADe_SIMU: textos, tracejados e cantos.
#[test]
fn os_textos_e_as_formas_dos_exemplos() {
    let load = |name: &str| {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../Projetos");
        load_document(&dir.join(name)).expect(name)
    };
    let dol = load("Partida Direta.json");
    let texts: Vec<_> = dol.items.iter().filter(|i| i.tipo == 8).collect();
    assert!(!texts.is_empty());
    for t in texts {
        assert!((2.0..=16.0).contains(&t.text_world_height()));
        let (x1, y1, x2, y2) = rustsimu_core::symbols::identity::item_bounds(t);
        assert!(x2 > x1 && y2 > y1);
    }
    let rounded = |i: &SchematicItem| i.tipo == 2 && i.graphic_rounded_corners();
    assert!(dol.items.iter().any(rounded));
    let dashed =
        |i: &SchematicItem| i.tipo == 1 && i.graphic_line_style() == GraphicLineStyle::Dash;
    let reversing = load("Inversão de rotação motor trifásico.json");
    assert!(reversing.items.iter().any(dashed));
}

/// O balde pinta retângulos e elipses, e deixa a linha como está.
#[test]
fn o_balde_enche_as_formas_fechadas() {
    let mut line = SchematicItem::new_graphic(903, 1, 10, 10, 40, 10);
    assert!(!apply_fill_bucket_to_item(&mut line, 0x00E5_3935));
    assert_eq!(line.tipo, 1);
    for (open, filled) in [(2, 4), (3, 5)] {
        let mut shape = SchematicItem::new_graphic(901, open, 30, 30, 60, 54);
        assert!(apply_fill_bucket_to_item(&mut shape, 0x0016_A34A));
        assert_eq!((shape.tipo, shape.color), (filled, 0x0016_A34A));
        assert!(shape.graphic_has_fill());
        // Outra cor por cima da primeira.
        assert!(apply_fill_bucket_to_item(&mut shape, 0x0025_63EB));
        assert_eq!((shape.tipo, shape.color), (filled, 0x0025_63EB));
    }
}
