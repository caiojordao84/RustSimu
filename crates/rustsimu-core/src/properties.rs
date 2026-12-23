//! O que o painel de propriedades muda numa peça.
//!
//! As interfaces mostram os campos à sua maneira; a regra de cada alteração (que borne
//! guarda o tempo, que tipo tem uma bobina temporizada, que números leva um contacto)
//! está só aqui.

use crate::i18n::AppLanguage;
use crate::io::{apply_native_actuator_config, parse_native_actuator_config, NativeValveType};
use crate::model::{GraphicLineStyle, PneuFlowUnit, PneuPressureUnit, SchematicItem};
use crate::pneu::valvula::ConfigValvula;
use crate::sim::timers::{self, TimerScaleMultiplier};
use crate::symbols::{detect_contact_kind, find_symbol};

/// Funcionamento de uma bobina ou de um relé temporizador (IEC / EN 50012).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CoilPattern {
    Standard, // Instantânea (Contator / Relé auxiliar) - tipo 9000
    OnDelay,  // Temporizador ao Trabalho (TON) - tipo 9004
    OffDelay, // Temporizador ao Repouso (TOF) - tipo 9005
    Cyclic,   // Temporizador Cíclico / Intermitente - subvariant 2
    Latching, // Bobina com Retenção (Biestável / Latch) - subvariant 1
}

impl CoilPattern {
    pub const ALL: [CoilPattern; 5] = [
        CoilPattern::Standard,
        CoilPattern::OnDelay,
        CoilPattern::OffDelay,
        CoilPattern::Cyclic,
        CoilPattern::Latching,
    ];

    pub fn from_item(item: &SchematicItem) -> Self {
        if item.subvariant == 1 {
            CoilPattern::Latching
        } else if item.subvariant == 2 {
            CoilPattern::Cyclic
        } else if item.tipo == 9004 {
            CoilPattern::OnDelay
        } else if item.tipo == 9005 {
            CoilPattern::OffDelay
        } else {
            CoilPattern::Standard
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CoilPattern::Standard => "Padrão Instantânea (Contator)",
            CoilPattern::OnDelay => "Ao Trabalho (TON / On-Delay)",
            CoilPattern::OffDelay => "Ao Repouso (TOF / Off-Delay)",
            CoilPattern::Cyclic => "Cíclico / Pulso Intermitente",
            CoilPattern::Latching => "Retenção / Biestável (Latching)",
        }
    }

    pub fn is_timer(self) -> bool {
        !matches!(self, CoilPattern::Standard | CoilPattern::Latching)
    }
}

impl std::fmt::Display for CoilPattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label())
    }
}

/// TAGs dos aparelhos ligados a um atuador.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActuatorTag {
    CoilAdvance,
    CoilRetract,
    LimitRetracted,
    LimitExtended,
}

/// Uma alteração a uma peça. Os textos chegam tal como foram escritos.
#[derive(Debug, Clone, PartialEq)]
pub enum Change {
    Tag(String),
    Function(String),
    Value(String),
    Pin(usize, String),
    ShowTag(bool),
    ShowFunction(bool),
    /// Numeração normalizada dos bornes: ver [`iec_pins`].
    IecPins(&'static str),
    /// Primeiro algarismo dos bornes de um contacto de comando (1 a 9).
    Sequence(u8),
    Coil(CoilPattern),
    /// Tempo em segundos, antes da escala.
    TimerBase(String),
    TimerScale(TimerScaleMultiplier),
    /// Tempo total em segundos; escolhe também a escala.
    TimerSeconds(f64),
    /// Soma segundos ao tempo total.
    TimerAdjust(f64),
    TimerOffBase(String),
    TimerOffScale(TimerScaleMultiplier),
    TimerOffAdjust(f64),
    /// 0 PNP, 1 NPN, 2 dois fios.
    Detector(i32),
    ActuatorValve(NativeValveType),
    ActuatorTag(ActuatorTag, String),
    /// Soma às velocidades de avanço e de recuo, em percentagem.
    ActuatorSpeed(i32, i32),
    LampColor(i32),
    Pulsing(bool),
    /// Cor própria do fio (`0xRRGGBB`); 0 volta à do condutor.
    WireColor(u32),
    PressureUnit(PneuPressureUnit),
    Pressure(String),
    PressureAdjust(f32),
    FlowUnit(PneuFlowUnit),
    Flow(String),
    FlowAdjust(f32),
    /// Código de uma válvula configurável.
    Valve(String),
    Text(String),
    TextSize(f32),
    /// Soma à altura das letras ([`TEXT_SIZE_STEP`] por toque).
    TextSizeAdjust(f32),
    TextBold(bool),
    /// 0 texto numa linha, 1 caixa de texto (`subvariant`).
    TextMode(i32),
    /// Orientação em quartos de volta: 0 a 3 (0°, 90°, 180°, 270°).
    TextOrientation(i32),
    /// Cor própria de um elemento (`0xRRGGBB`); 0 volta à cor de sempre.
    Color(i32),
    /// Formas: estilo do traço.
    LineStyle(GraphicLineStyle),
    /// Formas: espessura do traço, em píxeis.
    StrokeWidth(f32),
    /// Formas: soma à espessura do traço.
    StrokeAdjust(f32),
    /// Retângulo e círculo: com ou sem preenchimento.
    Fill(bool),
    /// Retângulo: cantos arredondados.
    Rounded(bool),
    /// Arco: ângulo inicial em graus, como se escreveu.
    ArcStart(String),
    /// Arco: varredura em graus, como se escreveu.
    ArcSweep(String),
    /// Arco: varredura em graus (90, 180, 270 ou a atual com o sinal trocado).
    ArcSweepDegrees(i32),
}

/// Cores que se dão a um elemento, como na janela "Cor" do computador: código, nome e
/// para que se costuma usar. O 0 é a cor de sempre.
pub const ELEMENT_COLORS: [(i32, &str, &str); 12] = [
    (0x0000_0000, "Padrão", "Dinâmico"),
    (0x00E5_3935, "Vermelho", "Comando"),
    (0x001E_88E5, "Azul", "Neutro/CC"),
    (0x0000_ACC1, "Ciano", "Instrumento"),
    (0x0043_A047, "Verde", "Terra PE"),
    (0x00FD_D835, "Amarelo", "Alerta"),
    (0x00FB_8C00, "Laranja", "Força"),
    (0x008E_24AA, "Violeta", "Controle"),
    (0x006D_4C41, "Marrom", "Fase L1"),
    (0x0021_2121, "Preto", "Potência"),
    (0x0075_7575, "Cinza", "Fase L2"),
    (0x00FF_FFFF, "Branco", "Sinal"),
];

/// Alturas das letras que se escolhem com um toque (unidades do mundo).
pub const TEXT_SIZES: [f32; 4] = [2.4, 3.2, 4.8, 6.4];
/// Quanto muda a altura das letras em cada `−`/`+`.
pub const TEXT_SIZE_STEP: f32 = 0.4;

/// A altura das letras dentro do que se aceita (2 a 16 unidades).
pub fn text_height(height: f32) -> f32 {
    height.clamp(2.0, 16.0)
}

/// Cor do balde quando ainda não se escolheu nenhuma.
pub const DEFAULT_FILL_COLOR: i32 = 0x0025_63EB;

/// Ângulos do arco: um arco novo, sem ângulos, abre 180 graus a partir do 0.
pub fn arc_angles(item: &SchematicItem) -> (i32, i32) {
    match item.aux_coords {
        [0, 0, ..] => (0, 180),
        [start, sweep, ..] => (start, sweep),
    }
}

fn degrees(text: &str) -> Option<i32> {
    text.trim().parse::<i32>().ok().map(|d| d.clamp(-360, 360))
}

/// A pressão da fonte de ar nas três unidades, já traduzida.
pub fn pressure_readout(lang: AppLanguage, mpa: f32) -> String {
    let bar = PneuPressureUnit::Bar.from_mpa(mpa);
    let psi = PneuPressureUnit::Psi.from_mpa(mpa);
    lang.format(
        "Efetiva: {} MPa ({} bar / {} PSI)",
        &[
            &format_args!("{mpa:.2}"),
            &format_args!("{bar:.1}"),
            &format_args!("{psi:.1}"),
        ],
    )
}

/// A vazão da fonte de ar em litros por minuto, já traduzida.
pub fn flow_readout(lang: AppLanguage, lmin: f32) -> String {
    lang.format("Vazão efetiva: {} L/min", &[&format_args!("{lmin:.0}")])
}

/// Bornes de uma numeração normalizada; os que não vêm na lista ficam como estão.
pub fn iec_pins(preset: &str) -> &'static [&'static str] {
    match preset {
        "power_3p" => &["1", "3", "5", "2", "4", "6"],
        "power_3p_phases" => &["L1", "L2", "L3", "T1", "T2", "T3"],
        "power_1p" => &["1", "2"],
        "power_1p_phases" => &["L1", "T1"],
        "motor_3p" => &["U1", "V1", "W1", "PE"],
        "aux_no" => &["13", "14"],
        "aux_nc" => &["21", "22"],
        "thermal" => &["95", "96", "97", "98"],
        "coil" => &["A1", "A2"],
        "lamp" => &["X1", "X2"],
        _ => &[],
    }
}

pub fn is_actuator(item: &SchematicItem) -> bool {
    matches!(item.tipo, 10500..=10509 | 10550)
}

/// Número escrito com ponto ou com vírgula.
fn number(text: &str) -> Option<f64> {
    text.trim().replace(',', ".").parse().ok()
}

fn set_seconds(item: &mut SchematicItem, seconds: f64) {
    let text = timers::format_timer_seconds(seconds.max(0.01));
    item.pins[3] = text.clone();
    item.value = text;
}

fn set_off_seconds(item: &mut SchematicItem, seconds: f64) {
    item.pins[5] = timers::format_timer_seconds(seconds.max(0.01));
}

fn set_coil(item: &mut SchematicItem, pattern: CoilPattern) {
    let (tipo, subvariant, seconds) = match pattern {
        CoilPattern::Standard => (9000, 0, None),
        CoilPattern::Latching => (9000, 1, None),
        CoilPattern::OnDelay => (9004, 0, Some("3")),
        CoilPattern::OffDelay => (9005, 0, Some("3")),
        CoilPattern::Cyclic => (9004, 2, Some("1")),
    };
    item.tipo = tipo;
    item.subvariant = subvariant;
    let Some(seconds) = seconds else {
        return;
    };
    let default = |pin: &mut String, value: &str| {
        if pin.trim().is_empty() {
            *pin = value.to_string();
        }
    };
    default(&mut item.pins[2], "0"); // x 1 s
    let time = match item.value.trim() {
        "" => seconds,
        _ => &item.value,
    };
    default(&mut item.pins[3], time);
    if pattern == CoilPattern::Cyclic {
        default(&mut item.pins[4], "0"); // desligado, x 1 s
        default(&mut item.pins[5], "1");
    }
    item.value = item.pins[3].clone();
}

fn set_valve(item: &mut SchematicItem, code: String) {
    let Some(cfg) = ConfigValvula::de_codigo(&code) else {
        return;
    };
    item.qet_type = Some(code.clone());
    item.symbol_id = Some(code);
    // Os nomes dos bornes; as casas 7 e 8 guardam os vínculos elétricos.
    let mut names = cfg.bornes().into_iter();
    for pin in item.pins.iter_mut().take(7) {
        *pin = names.next().unwrap_or_default();
    }
}

fn change_actuator(item: &mut SchematicItem, change: Change) {
    if !is_actuator(item) {
        return;
    }
    let mut cfg = parse_native_actuator_config(item);
    let mut code = None;
    match change {
        Change::ActuatorValve(valve) => {
            cfg.valve_type = valve;
            code = Some(valve.as_code().to_string());
        }
        Change::ActuatorTag(which, tag) => {
            *match which {
                ActuatorTag::CoilAdvance => &mut cfg.coil_advance_tag,
                ActuatorTag::CoilRetract => &mut cfg.coil_retract_tag,
                ActuatorTag::LimitRetracted => &mut cfg.fc_retracted_tag,
                ActuatorTag::LimitExtended => &mut cfg.fc_extended_tag,
            } = tag;
        }
        Change::ActuatorSpeed(advance, retract) => {
            let add = |pct: u8, delta: i32| (i32::from(pct) + delta).clamp(10, 100) as u8;
            cfg.advance_speed_pct = add(cfg.advance_speed_pct, advance);
            cfg.retract_speed_pct = add(cfg.retract_speed_pct, retract);
        }
        _ => return,
    }
    apply_native_actuator_config(item, &cfg);
    if let Some(code) = code {
        item.value = code;
    }
}

/// Aplica a alteração. O que não faz sentido nesta peça não muda nada.
pub fn apply(item: &mut SchematicItem, change: Change) {
    match change {
        Change::Tag(tag) => item.tag = tag,
        Change::Function(text) => item.function = (!text.trim().is_empty()).then_some(text),
        Change::Value(value) => item.value = value,
        Change::Pin(i, name) => {
            if let Some(pin) = item.pins.get_mut(i) {
                *pin = name;
            }
        }
        Change::ShowTag(on) => item.show_tag = i32::from(on),
        Change::ShowFunction(on) => item.show_value = i32::from(on),
        Change::IecPins(preset) => {
            for (pin, name) in item.pins.iter_mut().zip(iec_pins(preset)) {
                *pin = name.to_string();
            }
        }
        Change::Sequence(digit) => {
            let kind = find_symbol(item.tipo).and_then(|s| detect_contact_kind(item.tipo, &s.pins));
            if let Some(kind) = kind {
                for (pin, name) in item.pins.iter_mut().zip(kind.generate_pins(digit)) {
                    *pin = name;
                }
            }
        }
        Change::Coil(pattern) => set_coil(item, pattern),
        Change::TimerBase(text) => {
            let scale = timers::timer_scale_multiplier(&item.pins);
            set_seconds(item, number(&text).unwrap_or(1.0) * scale.factor());
        }
        Change::TimerScale(scale) => {
            let base = timers::timer_base_value(&item.pins, &item.value);
            item.pins[2] = scale.code().to_string();
            set_seconds(item, base * scale.factor());
        }
        Change::TimerSeconds(seconds) => {
            let whole = |unit: f64| seconds >= unit && (seconds % unit).abs() < 1e-6;
            let scale = if seconds < 1.0 {
                TimerScaleMultiplier::X0_1
            } else if whole(60.0) {
                TimerScaleMultiplier::X60
            } else if whole(10.0) {
                TimerScaleMultiplier::X10
            } else {
                TimerScaleMultiplier::X1
            };
            item.pins[2] = scale.code().to_string();
            set_seconds(item, seconds);
        }
        Change::TimerAdjust(delta) => {
            let now = timers::timer_preset_ms(&item.pins, &item.value) as f64 / 1000.0;
            set_seconds(item, now + delta);
        }
        Change::TimerOffBase(text) => {
            let scale = timers::timer_off_scale_multiplier(&item.pins);
            set_off_seconds(item, number(&text).unwrap_or(1.0) * scale.factor());
        }
        Change::TimerOffScale(scale) => {
            let base = timers::timer_off_base_value(&item.pins);
            item.pins[4] = scale.code().to_string();
            set_off_seconds(item, base * scale.factor());
        }
        Change::TimerOffAdjust(delta) => {
            let now = timers::timer_off_preset_ms(&item.pins) as f64 / 1000.0;
            set_off_seconds(item, now + delta);
        }
        Change::Detector(mode) => {
            if matches!(item.tipo, 7500..=7590) && item.tipo != 7551 {
                item.extra_int1 = mode.clamp(0, 2);
                item.value = match mode {
                    1 => "NPN",
                    2 => "2F",
                    _ => "PNP",
                }
                .to_string();
            }
        }
        Change::ActuatorValve(_) | Change::ActuatorTag(..) | Change::ActuatorSpeed(..) => {
            change_actuator(item, change);
        }
        Change::LampColor(code) => item.color = code,
        Change::Pulsing(on) => {
            item.extra_int1 = i32::from(on);
            if on && item.value.trim().is_empty() {
                item.value = "0.5".to_string();
            }
        }
        Change::WireColor(rgb) => {
            if item.is_wire() {
                item.color = rgb as i32;
            }
        }
        Change::PressureUnit(unit) => {
            let value = unit.from_mpa(item.pneu_pressure_mpa());
            item.pins[1] = unit.as_code().to_string();
            item.pins[2] = unit.format_value(value.clamp(0.0, unit.max_value()));
        }
        Change::Pressure(text) => {
            if item.pins[1].trim().is_empty() {
                item.pins[1] = item.pneu_pressure_unit().as_code().to_string();
            }
            item.pins[2] = text;
        }
        Change::PressureAdjust(delta) => {
            let unit = item.pneu_pressure_unit();
            let value = (item.pneu_pressure_value() + delta).clamp(0.0, unit.max_value());
            item.pins[1] = unit.as_code().to_string();
            item.pins[2] = unit.format_value(value);
        }
        Change::FlowUnit(unit) => {
            let value = unit.from_lmin(item.pneu_flow_lmin());
            item.pins[3] = unit.as_code().to_string();
            item.pins[4] = unit.format_value(value.clamp(0.0, unit.max_value()));
        }
        Change::Flow(text) => {
            if item.pins[3].trim().is_empty() {
                item.pins[3] = item.pneu_flow_unit().as_code().to_string();
            }
            item.pins[4] = text;
        }
        Change::FlowAdjust(delta) => {
            let unit = item.pneu_flow_unit();
            let value = (item.pneu_flow_value() + delta).clamp(0.0, unit.max_value());
            item.pins[3] = unit.as_code().to_string();
            item.pins[4] = unit.format_value(value);
        }
        Change::Valve(code) => set_valve(item, code),
        Change::Text(_)
        | Change::TextSize(_)
        | Change::TextSizeAdjust(_)
        | Change::TextBold(_)
        | Change::TextMode(_)
        | Change::TextOrientation(_)
            if item.tipo != 8 => {}
        Change::Text(text) => {
            item.trailing_str = text;
            item.sync_text_bounds();
        }
        Change::TextSize(height) => {
            item.set_text_world_height(text_height(height));
            item.sync_text_bounds();
        }
        Change::TextSizeAdjust(delta) => {
            item.set_text_world_height(text_height(item.text_world_height() + delta));
            item.sync_text_bounds();
        }
        Change::TextMode(mode) => {
            item.subvariant = mode.clamp(0, 1);
            item.sync_text_bounds();
        }
        Change::TextOrientation(quarter) => {
            item.orientation = quarter.rem_euclid(4);
            item.sync_text_bounds();
        }
        Change::TextBold(on) => item.set_text_bold(on),
        Change::Color(rgb) => item.color = rgb,
        _ if !item.is_vector_graphic() => {}
        Change::LineStyle(style) => item.set_graphic_line_style(style),
        Change::StrokeWidth(width) => item.set_graphic_stroke_width(width),
        Change::StrokeAdjust(delta) => {
            let width = item.graphic_stroke_width() + delta;
            item.set_graphic_stroke_width(width);
        }
        // Sem preenchimento volta também a figura vazada: a do balde ficava cheia.
        Change::Fill(on) => {
            if matches!(item.tipo, 2..=5) {
                item.set_graphic_fill(on);
                if !on {
                    item.tipo = if item.tipo == 4 { 2 } else { item.tipo };
                    item.tipo = if item.tipo == 5 { 3 } else { item.tipo };
                }
            }
        }
        Change::Rounded(on) => {
            if matches!(item.tipo, 2 | 4) {
                item.subvariant = i32::from(on);
            }
        }
        _ if item.tipo != 10 => {}
        Change::ArcStart(text) => {
            if let Some(start) = degrees(&text) {
                item.aux_coords[1] = arc_angles(item).1;
                item.aux_coords[0] = start;
            }
        }
        Change::ArcSweep(text) => {
            if let Some(sweep) = degrees(&text) {
                item.aux_coords[0] = arc_angles(item).0;
                item.aux_coords[1] = sweep;
            }
        }
        Change::ArcSweepDegrees(sweep) => {
            item.aux_coords[0] = arc_angles(item).0;
            item.aux_coords[1] = sweep.clamp(-360, 360);
        }
    }
}

#[cfg(test)]
mod tests {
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
}
