//! O que o painel de propriedades muda numa peça.
//!
//! As interfaces mostram os campos à sua maneira; a regra de cada alteração (que borne
//! guarda o tempo, que tipo tem uma bobina temporizada, que números leva um contacto)
//! está só aqui.

use crate::model::{GraphicLineStyle, PneuFlowUnit, PneuPressureUnit, SchematicItem, TextSide};
use crate::project::cables::CableChange;
use crate::project::numbering::WireChange;
use crate::sim::timers::{self, TimerScaleMultiplier};
use crate::symbols::config::{
    apply_native_actuator_config, parse_native_actuator_config, CoilPattern,
};
use crate::symbols::params::{
    self, control, lamps, passives, ruler, semiconductors, supply::PRESSURE, Kind,
};
use crate::symbols::pneu::valvula::ConfigValvula;
use crate::symbols::{detect_contact_kind, symbol_of};
use crate::text::i18n::AppLanguage;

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
    ActuatorTag(ActuatorTag, String),
    /// Soma às velocidades de avanço e de recuo, em percentagem.
    ActuatorSpeed(i32, i32),
    LampColor(i32),
    /// Cor própria do fio (`0xRRGGBB`); 0 volta à do condutor.
    WireColor(u32),
    /// Muda todos os troços do fio ([`crate::project::numbering::change`]).
    Wire(WireChange),
    /// Muda o cabo em todos os traços dele ([`crate::project::cables::change`]).
    Cable(CableChange),
    /// Desenha a peça com um símbolo de uma biblioteca (`biblioteca/símbolo`), ou com o nosso
    /// ([`crate::library::libraries::redraw`]).
    Symbol(Option<String>),
    PressureUnit(PneuPressureUnit),
    Pressure(String),
    PressureAdjust(f32),
    FlowUnit(PneuFlowUnit),
    Flow(String),
    FlowAdjust(f32),
    /// Um ajuste declarado da peça ([`crate::symbols::params`]), pela chave.
    Param(&'static str, String),
    /// Uma faixa de uma resistência, e a cor dela: ver [`crate::symbols::bands`].
    Band(usize, usize),
    /// Uma falha declarada, ligada ou desligada.
    Fault(&'static str, bool),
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
    TextSide(TextSide),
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
    /// Retângulo, círculo e imagem: à frente do esquema.
    Front(bool),
    /// Imagem: não se deforma ao esticar.
    KeepRatio(bool),
    /// Arco: ângulo inicial em graus, como se escreveu.
    ArcStart(String),
    /// Arco: varredura em graus, como se escreveu.
    ArcSweep(String),
    /// Tabela de peças: as do projeto ou só as da folha.
    TableScope(crate::sheet::parts_table::Scope),
    TableOrder(crate::sheet::parts_table::Order),
    /// Uma linha por aparelho, sem juntar os iguais.
    TableEach(bool),
    /// Tabela de peças: colunas em que se divide; 0 é o que couber na folha.
    TableColumns(i32),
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
    match change {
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
            let kind = symbol_of(item).and_then(|s| detect_contact_kind(item.tipo, &s.pins));
            let names = kind.map(|kind| kind.generate_pins(digit));
            for (pin, name) in item.pins.iter_mut().zip(names.into_iter().flatten()) {
                *pin = name;
            }
        }
        Change::Coil(pattern) => set_coil(item, pattern),
        Change::TimerBase(_)
        | Change::TimerScale(_)
        | Change::TimerSeconds(_)
        | Change::TimerAdjust(_)
        | Change::TimerOffBase(_)
        | Change::TimerOffScale(_)
        | Change::TimerOffAdjust(_) => change_timer(item, change),
        Change::Detector(mode) if matches!(item.tipo, 7500..=7590) && item.tipo != 7551 => {
            item.extra_int1 = mode.clamp(0, 2);
            item.value = match mode {
                1 => "NPN",
                2 => "2F",
                _ => "PNP",
            }
            .to_string();
        }
        Change::ActuatorTag(..) | Change::ActuatorSpeed(..) => {
            change_actuator(item, change);
        }
        Change::LampColor(rgb) | Change::Color(rgb) => item.color = rgb,
        Change::WireColor(rgb) if item.is_wire() => item.color = rgb as i32,
        Change::Wire(change) => {
            let ids = [item.id];
            crate::project::numbering::change(std::slice::from_mut(item), &ids, &change);
        }
        Change::Cable(change) if item.is_cable() => crate::project::cables::set(item, &change),
        Change::PressureUnit(_)
        | Change::Pressure(_)
        | Change::PressureAdjust(_)
        | Change::FlowUnit(_)
        | Change::Flow(_)
        | Change::FlowAdjust(_) => change_air_supply(item, change),
        Change::Param(key, text) => {
            crate::symbols::params::set(item, key, &text);
            if key == passives::BANDS {
                crate::symbols::bands::settle(item);
            }
            // Sem sensor, a linha da régua fica livre para outro.
            if let Some(k) = (ruler::NAME.iter()).position(|n| *n == key && text.trim().is_empty())
            {
                for other in [ruler::START[k], ruler::END[k]] {
                    crate::symbols::params::set(item, other, "");
                }
            }
            // Sem sensor, a linha da régua fica livre para outro.
            if let Some(k) = (ruler::NAME.iter()).position(|n| *n == key && text.trim().is_empty())
            {
                for other in [ruler::START[k], ruler::END[k]] {
                    crate::symbols::params::set(item, other, "");
                }
            }
            // A curva de um fusível, o tipo de um díodo e a cor de um LED trazem os valores típicos.
            for (other, value) in passives::typical(key, &text) {
                crate::symbols::params::set(item, other, &value);
            }
            let part = item.tipo.to_string();
            let chosen = lamps::typical(&part, key).or_else(|| control::typical(&part, key));
            if let Some((by, value)) = chosen {
                crate::symbols::params::set(item, by, value);
            }
            for (other, value) in semiconductors::typical(&part, key, &text) {
                crate::symbols::params::set(item, other, &value.to_string());
            }
        }
        Change::Band(band, colour) => {
            if let Some(new) = crate::symbols::bands::with(item, band, colour) {
                *item = new;
            }
        }
        Change::Fault(key, on) => crate::symbols::params::set_fault(item, key, on),
        Change::Valve(code) => set_valve(item, code),
        // Mexe também nos fios: faz-se no documento.
        Change::Cable(_) | Change::Symbol(_) => {}
        // Não são desta peça.
        Change::Detector(_) | Change::WireColor(_) => {}
        Change::Text(_)
        | Change::TextSize(_)
        | Change::TextSizeAdjust(_)
        | Change::TextBold(_)
        | Change::TextMode(_)
        | Change::TextOrientation(_)
        | Change::TextSide(_)
        | Change::Front(_)
        | Change::KeepRatio(_)
        | Change::TableScope(_)
        | Change::TableOrder(_)
        | Change::TableEach(_)
        | Change::TableColumns(_)
        | Change::LineStyle(_)
        | Change::StrokeWidth(_)
        | Change::StrokeAdjust(_)
        | Change::Fill(_)
        | Change::Rounded(_)
        | Change::ArcStart(_)
        | Change::ArcSweep(_)
        | Change::ArcSweepDegrees(_) => change_drawing(item, change),
    }
}

/// O que não é uma peça: textos, tabelas, figuras e imagens. O que não lhes diz respeito não muda
/// nada.
fn change_drawing(item: &mut SchematicItem, change: Change) {
    match change {
        Change::Text(_)
        | Change::TextBold(_)
        | Change::TextMode(_)
        | Change::TextOrientation(_)
            if item.tipo == 8 =>
        {
            change_text(item, change);
        }
        Change::TextSize(_) | Change::TextSizeAdjust(_)
            if item.tipo == 8 || item.is_parts_table() =>
        {
            change_text(item, change);
        }
        Change::TableScope(scope) if item.is_parts_table() => scope.set(item),
        Change::TableOrder(order) if item.is_parts_table() => order.set(item),
        Change::TableEach(each) if item.is_parts_table() => {
            crate::sheet::parts_table::set_one_per_device(item, each);
        }
        Change::TableColumns(n) if item.is_parts_table() => {
            item.extra_int2 = n.clamp(0, crate::sheet::parts_table::MAX_COLUMNS);
        }
        Change::TextSide(side) if item.tipo == 8 => item.set_text_side(side),
        Change::Front(front) if item.has_layer() => item.set_in_front(front),
        Change::KeepRatio(keep) if item.is_image() => item.set_keeps_ratio(keep),
        Change::LineStyle(_)
        | Change::StrokeWidth(_)
        | Change::StrokeAdjust(_)
        | Change::Fill(_)
        | Change::Rounded(_)
            if item.is_vector_graphic() =>
        {
            change_figure(item, change);
        }
        Change::ArcStart(_) | Change::ArcSweep(_) | Change::ArcSweepDegrees(_)
            if item.is_vector_graphic() && item.tipo == 10 =>
        {
            change_arc(item, change);
        }
        _ => {}
    }
}

fn change_timer(item: &mut SchematicItem, change: Change) {
    match change {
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
        _ => {}
    }
}

/// A menor pressão que a peça aceita: só uma fonte pode aspirar.
pub fn least(item: &SchematicItem, unit: PneuPressureUnit) -> f32 {
    let source = params::of(item).and_then(|p| p.param(PRESSURE));
    match source.map(|p| p.kind) {
        Some(Kind::Number { min, .. }) => unit.from_mpa(min as f32),
        _ => 0.0,
    }
}

/// A pressão e a vazão de uma fonte de ar: a unidade e o valor, nos bornes 2 a 5.
fn change_air_supply(item: &mut SchematicItem, change: Change) {
    match change {
        Change::PressureUnit(unit) => {
            let value = unit.from_mpa(item.pneu_pressure_mpa());
            item.pins[1] = unit.as_code().to_string();
            let least = least(item, unit);
            item.pins[2] = unit.format_value(value.clamp(least, unit.max_value()));
        }
        Change::Pressure(text) => {
            if item.pins[1].trim().is_empty() {
                item.pins[1] = item.pneu_pressure_unit().as_code().to_string();
            }
            item.pins[2] = text;
        }
        Change::PressureAdjust(delta) => {
            let unit = item.pneu_pressure_unit();
            let value =
                (item.pneu_pressure_value() + delta).clamp(least(item, unit), unit.max_value());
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
        _ => {}
    }
}

fn change_text(item: &mut SchematicItem, change: Change) {
    match change {
        Change::TextBold(on) => {
            item.set_text_bold(on);
            return;
        }
        Change::Text(text) => item.trailing_str = text,
        Change::TextSize(height) => item.set_text_world_height(text_height(height)),
        Change::TextSizeAdjust(delta) => {
            item.set_text_world_height(text_height(item.text_world_height() + delta));
        }
        Change::TextMode(mode) => item.subvariant = mode.clamp(0, 1),
        Change::TextOrientation(quarter) => item.orientation = quarter.rem_euclid(4),
        _ => return,
    }
    item.sync_text_bounds();
}

fn change_figure(item: &mut SchematicItem, change: Change) {
    match change {
        Change::LineStyle(style) => item.set_graphic_line_style(style),
        Change::StrokeWidth(width) => item.set_graphic_stroke_width(width),
        Change::StrokeAdjust(delta) => {
            let width = item.graphic_stroke_width() + delta;
            item.set_graphic_stroke_width(width);
        }
        // Sem preenchimento volta também a figura vazada: a do balde ficava cheia.
        Change::Fill(on) if matches!(item.tipo, 2..=5) => {
            item.set_graphic_fill(on);
            item.tipo = match item.tipo {
                4 if !on => 2,
                5 if !on => 3,
                tipo => tipo,
            };
        }
        Change::Rounded(on) if matches!(item.tipo, 2 | 4) => item.subvariant = i32::from(on),
        _ => {}
    }
}

fn change_arc(item: &mut SchematicItem, change: Change) {
    let (mut start, mut sweep) = arc_angles(item);
    match change {
        Change::ArcStart(text) => match degrees(&text) {
            Some(degrees) => start = degrees,
            None => return,
        },
        Change::ArcSweep(text) => match degrees(&text) {
            Some(degrees) => sweep = degrees,
            None => return,
        },
        Change::ArcSweepDegrees(degrees) => sweep = degrees.clamp(-360, 360),
        _ => return,
    }
    item.aux_coords[0] = start;
    item.aux_coords[1] = sweep;
}

#[cfg(test)]
mod tests;
