#[test]
fn modo_tamanho_e_orientacao_do_texto() {
    let mut t = SchematicItem::new_symbol(1, 8, 0, 0, "");
    t.trailing_str = "Motor".into();
    apply(&mut t, Change::TextSize(3.2));
    apply(&mut t, Change::TextSizeAdjust(TEXT_SIZE_STEP));
    assert!((t.text_world_height() - 3.6).abs() < 0.05);
    apply(&mut t, Change::TextSizeAdjust(-100.0));
    assert!((t.text_world_height() - 2.0).abs() < 0.05);
    apply(&mut t, Change::TextOrientation(5));
    assert_eq!(t.orientation, 1);
    apply(&mut t, Change::TextMode(1));
    assert_eq!(t.subvariant, 1);
    let mut other = SchematicItem::new_symbol(2, 1, 0, 0, "-K1");
    apply(&mut other, Change::TextOrientation(2));
    assert_eq!(other.orientation, 0, "só nos textos");
}

use super::*;

#[test]
fn leitura_da_fonte_de_ar_nas_outras_unidades() {
    let lang = AppLanguage::default();
    assert_eq!(
        pressure_readout(lang, 0.6),
        "Efetiva: 0.60 MPa (6.0 bar / 88.2 PSI)"
    );
    let lmin = PneuFlowUnit::UsGalMin.to_lpm(264.2);
    assert_eq!(flow_readout(lang, lmin), "Vazão efetiva: 1000 L/min");
}

#[test]
fn cor_traco_preenchimento_e_arco_das_formas() {
    let mut rect = item(4);
    apply(&mut rect, Change::Color(0x00E5_3935));
    apply(&mut rect, Change::LineStyle(GraphicLineStyle::Dash));
    apply(&mut rect, Change::StrokeWidth(2.0));
    apply(&mut rect, Change::StrokeAdjust(0.5));
    apply(&mut rect, Change::Rounded(true));
    assert_eq!(rect.color, 0x00E5_3935);
    assert_eq!(rect.graphic_line_style(), GraphicLineStyle::Dash);
    assert!((rect.graphic_stroke_width() - 2.5).abs() < 0.01);
    assert!(rect.graphic_rounded_corners());
    // O retângulo do balde (tipo 4) fica mesmo vazio.
    apply(&mut rect, Change::Fill(false));
    assert_eq!(rect.tipo, 2);
    assert!(!rect.graphic_has_fill());
    apply(&mut rect, Change::Fill(true));
    assert!(rect.graphic_has_fill());

    let mut arc = item(10);
    assert_eq!(arc_angles(&arc), (0, 180));
    apply(&mut arc, Change::ArcStart("45".into()));
    assert_eq!(arc_angles(&arc), (45, 180));
    apply(&mut arc, Change::ArcSweep("x".into()));
    assert_eq!(arc_angles(&arc), (45, 180));
    apply(&mut arc, Change::ArcSweepDegrees(-180));
    assert_eq!(arc_angles(&arc), (45, -180));
    apply(&mut arc, Change::ArcSweep("999".into()));
    assert_eq!(arc_angles(&arc), (45, 360));

    // Numa peça só a cor muda.
    let mut part = item(30);
    apply(&mut part, Change::Rounded(true));
    apply(&mut part, Change::StrokeWidth(3.0));
    assert_eq!((part.subvariant, part.extra_int2), (0, 0));
}

fn item(tipo: i32) -> SchematicItem {
    SchematicItem::new_symbol(1, tipo, 0, 0, "-K1")
}

#[test]
fn uma_bobina_passa_a_temporizada_e_volta() {
    let mut coil = item(9000);
    coil.value.clear();
    apply(&mut coil, Change::Coil(CoilPattern::OnDelay));
    assert_eq!((coil.tipo, coil.value.as_str()), (9004, "3"));
    assert_eq!(CoilPattern::from_item(&coil), CoilPattern::OnDelay);

    apply(&mut coil, Change::TimerBase("1,5".into()));
    assert_eq!(coil.pins[3], "1.5", "a vírgula também serve");
    apply(&mut coil, Change::TimerScale(TimerScaleMultiplier::X10));
    assert_eq!(coil.pins[3], "15");
    apply(&mut coil, Change::TimerSeconds(120.0));
    assert_eq!((coil.pins[2].as_str(), coil.value.as_str()), ("2", "120"));
    apply(&mut coil, Change::TimerAdjust(-500.0));
    assert_eq!(coil.value, "0.01", "nunca zero");

    apply(&mut coil, Change::Coil(CoilPattern::Standard));
    assert_eq!((coil.tipo, coil.subvariant), (9000, 0));
}

#[test]
fn bornes_normalizados_e_sequencia() {
    let mut motor = item(1000);
    apply(&mut motor, Change::IecPins("motor_3p"));
    assert_eq!(motor.pins[..4], ["U1", "V1", "W1", "PE"]);
    let mut contact = item(7000);
    apply(&mut contact, Change::Sequence(4));
    assert!(contact.pins[0].starts_with('4'), "{:?}", contact.pins);
}

#[test]
fn o_que_nao_e_da_peca_nao_muda_nada() {
    let mut motor = item(1000);
    let before = motor.clone();
    for change in [
        Change::Detector(1),
        Change::ActuatorSpeed(10, 0),
        Change::WireColor(0xFF0000),
        Change::Text("x".into()),
        Change::Valve("isto não é uma válvula".into()),
        Change::Pin(42, "x".into()),
    ] {
        apply(&mut motor, change);
    }
    assert_eq!(motor, before);
}
