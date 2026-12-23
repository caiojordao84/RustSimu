//! O painel de propriedades: o que mostra de cada peça e o que muda ao tocar-lhe.
//!
//! As linhas são dados simples; o Slint só as desenha. As regras de cada alteração são
//! as do núcleo (`rustsimu_core::properties`), as mesmas do programa do computador.

use rustsimu_core::i18n::AppLanguage;
use rustsimu_core::io::{parse_native_actuator_config, NativeValveType};
use rustsimu_core::model::{GraphicLineStyle, PneuFlowUnit, PneuPressureUnit, SchematicItem};
use rustsimu_core::parts::{self, Field};
use rustsimu_core::pneu;
use rustsimu_core::pneu::valvula::{
    casas_disponiveis, nome_da_casa, ConfigValvula, Eletro, Lado, LadoId, Manual, Mecanico, Meio,
    VIAS,
};
use rustsimu_core::properties::{self, is_actuator, ActuatorTag, Change, CoilPattern};
use rustsimu_core::sim::actuators::DetectorWiringMode;
use rustsimu_core::sim::fluids;
use rustsimu_core::sim::timers::{self, format_timer_seconds, TimerScaleMultiplier};
use rustsimu_core::symbols::{self, find_symbol};
use rustsimu_core::{canonical, wires, xref};

use crate::editor::Editor;

/// Campo de texto do painel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Input {
    Tag,
    Function,
    Value,
    Pin(usize),
    TimerBase,
    TimerOff,
    Actuator(ActuatorTag),
    Pressure,
    Flow,
    Text,
    ValveName,
    ValveFlow,
    ArcStart,
    ArcSweep,
    /// Coluna da lista de peças; vale para todas as peças iguais.
    Part(Field),
}

/// O que um toque no painel faz.
#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    Change(Change),
    /// Mostra outra peça, noutra folha se for preciso.
    Go(usize, i32),
    /// Renumera 1..N a régua com esta TAG, ou todas.
    Renumber(Option<String>),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Choice {
    pub text: String,
    pub on: bool,
    /// Amostra de cor, em vez de texto.
    pub color: Option<u32>,
    pub change: Change,
}

#[derive(Debug, Clone, PartialEq)]
pub struct TextField {
    pub label: String,
    pub value: String,
    pub hint: String,
    pub input: Input,
    /// O nome fica ao lado do campo, e não por cima.
    pub beside: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Row {
    Heading(String),
    Divider,
    Note(String),
    Text(TextField),
    /// Dois campos curtos lado a lado.
    Pair(TextField, TextField),
    Check {
        label: String,
        on: bool,
        change: Change,
    },
    Choices {
        label: String,
        choices: Vec<Choice>,
    },
    /// Os botões − e + de um valor, com ele no meio.
    Stepper {
        value: String,
        choices: Vec<Choice>,
    },
    /// Botões que fazem alguma coisa ao projeto, e não só à peça.
    Actions {
        label: String,
        actions: Vec<(String, Act)>,
    },
    /// Uma ligação ou um contacto; tocar leva até lá.
    Link {
        text: String,
        detail: String,
        page: usize,
        id: i32,
    },
}

/// Traduz e tira os dois pontos: aqui o nome fica por cima do campo.
fn tr(lang: AppLanguage, key: &'static str) -> String {
    lang.tr(key).trim_end_matches(':').to_string()
}

fn text_field(label: String, value: &str, hint: &str, input: Input) -> TextField {
    TextField {
        label,
        value: value.to_string(),
        hint: hint.to_string(),
        input,
        beside: false,
    }
}

fn field(label: String, value: &str, hint: &str, input: Input) -> Row {
    Row::Text(text_field(label, value, hint, input))
}

fn beside(label: String, value: &str, hint: &str, input: Input) -> Row {
    Row::Text(TextField {
        beside: true,
        ..text_field(label, value, hint, input)
    })
}

fn choice(text: impl Into<String>, on: bool, change: Change) -> Choice {
    Choice {
        text: text.into(),
        on,
        color: None,
        change,
    }
}

fn swatch(rgb: u32, name: &str, on: bool, change: Change) -> Choice {
    Choice {
        color: Some(rgb),
        ..choice(name, on, change)
    }
}

/// Nome da peça, para o topo do painel.
pub fn title(lang: AppLanguage, item: &SchematicItem) -> String {
    let shape = match item.tipo {
        1 => Some("Linha Gráfica"),
        2 | 4 => Some("Retângulo"),
        3 | 5 => Some("Círculo / Elipse"),
        9 => Some("Imagem"),
        10 => Some("Arco"),
        _ => None,
    };
    if let Some(name) = shape {
        lang.tr(name).to_string()
    } else if item.tipo == 8 {
        lang.tr("Texto").to_string()
    } else if item.is_oil_tube() {
        lang.tr("Tubo de óleo").to_string()
    } else if item.is_tube() {
        lang.tr("Tubo de ar").to_string()
    } else if item.is_wire() {
        lang.tr("Fio").to_string()
    } else {
        lang.part_name(item)
    }
}

/// Número da peça e onde está, como na régua da folha.
pub fn place(e: &Editor, item: &SchematicItem) -> String {
    let at = xref::format_grid_ref_doc(e.active, item.x1 as f32, item.y1 as f32, e.doc());
    format!("#{} · {at}", item.id)
}

/// Há alguma coisa para mostrar deste elemento?
pub fn has_properties(item: &SchematicItem) -> bool {
    !item.is_junction()
}

/// Linhas do separador "Propriedades".
pub fn rows(lang: AppLanguage, e: &Editor, item: &SchematicItem) -> Vec<Row> {
    let mut rows = Vec::new();
    if item.tipo == 8 {
        text_rows(lang, item, &mut rows);
        color_rows(lang, item, &mut rows);
    } else if item.is_graphic() {
        shape_rows(lang, item, &mut rows);
    } else if item.is_wire() {
        wire_rows(lang, e, item, &mut rows);
    } else {
        name_rows(lang, item, &mut rows);
        special_rows(lang, item, &mut rows);
        pin_rows(lang, e, item, &mut rows);
        parts_rows(lang, e, item, &mut rows);
    }
    rows
}

fn text_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let modes = ["Texto em uma linha", "Caixa de texto"];
    rows.push(Row::Choices {
        label: tr(lang, "Modo:"),
        choices: (0..2)
            .map(|m| {
                choice(
                    lang.tr(modes[m]),
                    item.subvariant == m as i32,
                    Change::TextMode(m as i32),
                )
            })
            .collect(),
    });
    let label = lang.tr("Texto").to_string();
    rows.push(field(label, &item.trailing_str, "", Input::Text));
    let now = item.text_world_height();
    let names = ["P", "M", "G", "GG"];
    rows.push(Row::Choices {
        label: tr(lang, "Tamanho:"),
        choices: names
            .iter()
            .zip(properties::TEXT_SIZES)
            .map(|(name, h)| choice(lang.tr(name), (now - h).abs() < 0.3, Change::TextSize(h)))
            .collect(),
    });
    rows.push(adjust(
        format!("{now:.1} u"),
        properties::TEXT_SIZE_STEP,
        "u",
        Change::TextSizeAdjust,
    ));
    let quarter = item.orientation.rem_euclid(4);
    rows.push(Row::Choices {
        label: tr(lang, "Orientação:"),
        choices: (0..4)
            .map(|q| {
                choice(
                    format!("{}°", q * 90),
                    quarter == q,
                    Change::TextOrientation(q),
                )
            })
            .collect(),
    });
    let bold = item.text_is_bold();
    rows.push(Row::Check {
        label: lang.tr("Negrito").to_string(),
        on: bold,
        change: Change::TextBold(!bold),
    });
}

/// Cor própria do elemento; a escolhida passa também a ser a do balde.
fn color_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let choices = properties::ELEMENT_COLORS.iter().map(|&(code, name, _)| {
        let on = item.color == code;
        match code {
            0 => choice(lang.tr(name), on, Change::Color(0)),
            _ => swatch(code as u32, lang.tr(name), on, Change::Color(code)),
        }
    });
    rows.push(Row::Choices {
        label: tr(lang, "Cor:"),
        choices: choices.collect(),
    });
}

/// Linha, retângulo, círculo, arco e imagem.
fn shape_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    if item.tipo == 9 {
        let path = std::path::Path::new(&item.trailing_str);
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        rows.push(Row::Note(format!(
            "{} {name}",
            lang.tr("Arquivo da Imagem:")
        )));
        return;
    }
    color_rows(lang, item, rows);
    let style = item.graphic_line_style();
    rows.push(Row::Choices {
        label: tr(lang, "Estilo do Traço:"),
        choices: GraphicLineStyle::ALL
            .map(|s| choice(lang.tr(s.label()), s == style, Change::LineStyle(s)))
            .into(),
    });
    let width = item.graphic_stroke_width();
    let mut widths: Vec<Choice> = [1.0, 1.5, 2.0, 3.0]
        .map(|w| {
            choice(
                format!("{w:.1}"),
                (width - w).abs() < 0.15,
                Change::StrokeWidth(w),
            )
        })
        .into();
    widths.push(choice("−", false, Change::StrokeAdjust(-0.5)));
    widths.push(choice("+", false, Change::StrokeAdjust(0.5)));
    rows.push(Row::Choices {
        label: format!("{} {width:.1} px", lang.tr("Espessura:")),
        choices: widths,
    });
    if matches!(item.tipo, 2..=5) {
        let on = item.graphic_has_fill();
        rows.push(Row::Check {
            label: lang.tr("Preenchimento").to_string(),
            on,
            change: Change::Fill(!on),
        });
    }
    if matches!(item.tipo, 2 | 4) {
        let on = item.graphic_rounded_corners();
        rows.push(Row::Check {
            label: lang.tr("Cantos arredondados").to_string(),
            on,
            change: Change::Rounded(!on),
        });
    }
    if item.tipo == 10 {
        let (start, sweep) = properties::arc_angles(item);
        rows.push(Row::Divider);
        rows.push(Row::Pair(
            text_field(
                tr(lang, "Ângulo Inicial (graus):"),
                &start.to_string(),
                "0",
                Input::ArcStart,
            ),
            text_field(
                tr(lang, "Varredura (graus):"),
                &sweep.to_string(),
                "180",
                Input::ArcSweep,
            ),
        ));
        let mut presets: Vec<Choice> = [90, 180, 270]
            .map(|d| choice(format!("{d}°"), sweep == d, Change::ArcSweepDegrees(d)))
            .into();
        presets.push(choice(
            lang.tr("Inverter"),
            false,
            Change::ArcSweepDegrees(-sweep),
        ));
        rows.push(Row::Choices {
            label: String::new(),
            choices: presets,
        });
    }
}

fn wire_rows(lang: AppLanguage, e: &Editor, item: &SchematicItem, rows: &mut Vec<Row>) {
    let label = tr(lang, "Numeração / Anilha:");
    rows.push(field(label, &item.tag, lang.tr("Ex: 1, L1, N"), Input::Tag));
    rows.push(show(lang, item.show_tag == 1, Change::ShowTag));
    if item.is_tube() {
        return;
    }
    let role = wires::role_of(item, &wires::roles(&e.doc().items));
    rows.push(Row::Divider);
    if let Some(role) = role {
        rows.push(Row::Note(
            lang.format("Condutor: {}", &[&lang.tr(role.label())]),
        ));
    }
    let custom = item.color as u32;
    let mut choices = vec![choice(
        lang.tr("Do condutor"),
        custom == 0,
        Change::WireColor(0),
    )];
    choices.extend(wires::SWATCHES.iter().map(|(rgb, name)| {
        let on = custom != 0 && custom == *rgb;
        swatch(*rgb, lang.tr(name), on, Change::WireColor(*rgb))
    }));
    rows.push(Row::Choices {
        label: lang.tr("Cor deste fio").to_string(),
        choices,
    });
}

fn show(lang: AppLanguage, on: bool, change: fn(bool) -> Change) -> Row {
    Row::Check {
        label: lang.tr("Exibir no esquema").to_string(),
        on,
        change: change(!on),
    }
}

fn name_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let hint = lang.tr("Nome / Tag (ex: -KM1, -Q1)");
    rows.push(field(tr(lang, "Nome:"), &item.tag, hint, Input::Tag));
    rows.push(show(lang, item.show_tag == 1, Change::ShowTag));
    // Nas peças de fluidos o valor é um dado técnico, com campo próprio.
    let technical = fluids::fluidsim_class_of(item)
        .is_some_and(|class| pneu::descricao_valor_in(lang, &class, "").is_some());
    let fallback = if technical { "" } else { &item.value };
    let function = item.function.as_deref().unwrap_or(fallback);
    let hint = lang.tr("Função descritiva (ex: Alimentação Motor Principal)");
    rows.push(field(tr(lang, "Função:"), function, hint, Input::Function));
    rows.push(show(lang, item.show_value == 1, Change::ShowFunction));
}

/// Os parâmetros próprios de cada género de peça.
fn special_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    if symbols::is_coil_or_timer_apparatus(item) {
        coil_rows(lang, item, rows);
    } else if matches!(item.tipo, 7500..=7600) {
        detector_rows(lang, item, rows);
    } else if is_actuator(item) {
        actuator_rows(lang, item, rows);
    } else if item.is_pneumatic_air_source() {
        source_rows(lang, item, rows);
    } else if fluid_rows(lang, item, rows) {
    } else if item.is_lamp_or_signaling() {
        lamp_rows(lang, item, rows);
    } else if !symbols::is_terminal_item(item) {
        let label = tr(lang, "Valor Técnico / Referência:");
        rows.push(field(label, &item.value, lang.tr("Valor"), Input::Value));
    }
}

fn coil_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let pattern = CoilPattern::from_item(item);
    rows.push(Row::Divider);
    rows.push(Row::Choices {
        label: lang.tr("Tipo de bobina (IEC / EN 50012)").to_string(),
        choices: CoilPattern::ALL
            .map(|p| choice(lang.tr(p.label()), p == pattern, Change::Coil(p)))
            .into(),
    });
    if !pattern.is_timer() {
        return;
    }
    let cyclic = pattern == CoilPattern::Cyclic;
    let scales = |now: TimerScaleMultiplier, change: fn(TimerScaleMultiplier) -> Change| {
        TimerScaleMultiplier::ALL
            .map(|m| choice(lang.tr(m.label()), m == now, change(m)))
            .to_vec()
    };
    let label = if cyclic {
        "Tempo Ligado (T_ON):"
    } else {
        "Tempo Base:"
    };
    let base = format_timer_seconds(item.timer_base_value());
    rows.push(field(tr(lang, label), &base, "3", Input::TimerBase));
    rows.push(steps(
        lang,
        &[-5.0, -1.0, -0.5, 0.5, 1.0, 5.0],
        Change::TimerAdjust,
    ));
    rows.push(Row::Choices {
        label: tr(lang, "Escala Multiplicadora:"),
        choices: scales(item.timer_scale_multiplier(), Change::TimerScale),
    });
    let total = item.timer_effective_seconds();
    let effective = if cyclic {
        "T_ON Efetivo:"
    } else {
        "Tempo Efetivo:"
    };
    rows.push(Row::Choices {
        label: format!(
            "{}: {} s ({} ms)",
            tr(lang, effective),
            format_timer_seconds(total),
            (total * 1000.0).round()
        ),
        choices: [0.5, 1.0, 2.0, 3.0, 5.0, 10.0, 30.0, 60.0]
            .map(|s| {
                let text = format!("{} s", format_timer_seconds(s));
                choice(text, (s - total).abs() < 1e-6, Change::TimerSeconds(s))
            })
            .into(),
    });
    if cyclic {
        let off = format_timer_seconds(item.timer_off_base_value());
        let label = tr(lang, "Tempo Desligado (T_OFF):");
        rows.push(field(label, &off, "1", Input::TimerOff));
        rows.push(steps(lang, &[-1.0, -0.5, 0.5, 1.0], Change::TimerOffAdjust));
        rows.push(Row::Choices {
            label: tr(lang, "Escala Multiplicadora:"),
            choices: scales(item.timer_off_scale_multiplier(), Change::TimerOffScale),
        });
        let off = item.timer_off_effective_seconds();
        let (period, freq, duty) = timers::cycle_summary(total, off);
        let cycle = lang.format(
            "Ciclo T={} s · f={} Hz · D={}%",
            &[
                &format_args!("{period:.1}"),
                &format_args!("{freq:.2}"),
                &format_args!("{duty:.0}"),
            ],
        );
        rows.push(Row::Note(format!(
            "{}: {} s ({} ms)\n{cycle}",
            tr(lang, "T_OFF Efetivo:"),
            format_timer_seconds(off),
            (off * 1000.0).round()
        )));
    }
}

/// Botões que somam ou tiram segundos ao tempo.
fn steps(lang: AppLanguage, seconds: &[f64], change: fn(f64) -> Change) -> Row {
    Row::Choices {
        label: tr(lang, "Passo:"),
        choices: seconds
            .iter()
            .map(|&s| {
                let sign = if s < 0.0 { "−" } else { "+" };
                let text = format!("{sign}{} s", format_timer_seconds(s.abs()));
                choice(text, false, change(s))
            })
            .collect(),
    }
}

fn detector_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    rows.push(Row::Divider);
    let note = match item.tipo {
        7594 | 7600 => Some("Saída fixa: 2 Fios (contato série 1-2)"),
        7551 => Some("Barreira Óptica: Emissor TX (+/-)"),
        _ => None,
    };
    if let Some(note) = note {
        rows.push(Row::Note(lang.tr(note).to_string()));
        return;
    }
    let mode = DetectorWiringMode::from_item(item);
    let modes = [
        ("PNP (3 fios +)", DetectorWiringMode::Pnp, 0),
        ("NPN (3 fios -)", DetectorWiringMode::Npn, 1),
        ("2 Fios", DetectorWiringMode::TwoWire, 2),
    ];
    rows.push(Row::Choices {
        label: lang.tr("Sensor industrial").to_string(),
        choices: modes
            .map(|(name, m, id)| choice(lang.tr(name), m == mode, Change::Detector(id)))
            .into(),
    });
}

fn actuator_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let cfg = parse_native_actuator_config(item);
    rows.push(Row::Divider);
    if item.tipo == 10550 {
        let title = lang.tr("Atuador linear elétrico");
        rows.push(Row::Heading(title.to_string()));
    } else {
        let valves = [
            NativeValveType::Valve32,
            NativeValveType::Valve42,
            NativeValveType::Valve52Mono,
            NativeValveType::Valve52Bi,
            NativeValveType::Valve53Closed,
            NativeValveType::Valve53Exhaust,
            NativeValveType::Direct,
        ];
        rows.push(Row::Choices {
            label: lang.format("Válvula: {}", &[&lang.tr(cfg.valve_type.label())]),
            choices: valves
                .map(|v| choice(v.as_code(), v == cfg.valve_type, Change::ActuatorValve(v)))
                .into(),
        });
    }
    let steps = |change: fn(i32) -> Change| {
        vec![
            choice("−10", false, change(-10)),
            choice("+10", false, change(10)),
        ]
    };
    rows.push(Row::Choices {
        label: lang.format("Vel. Avanço: {}%", &[&cfg.advance_speed_pct]),
        choices: steps(|d| Change::ActuatorSpeed(d, 0)),
    });
    rows.push(Row::Choices {
        label: lang.format("Recuo: {}%", &[&cfg.retract_speed_pct]),
        choices: steps(|d| Change::ActuatorSpeed(0, d)),
    });
    for (label, value, hint, tag) in [
        (
            "Sol. Y1:",
            &cfg.coil_advance_tag,
            "-Y1",
            ActuatorTag::CoilAdvance,
        ),
        (
            "Sol. Y2",
            &cfg.coil_retract_tag,
            "-Y2",
            ActuatorTag::CoilRetract,
        ),
        (
            "FC Recuado:",
            &cfg.fc_retracted_tag,
            "-S1",
            ActuatorTag::LimitRetracted,
        ),
        (
            "Avançado:",
            &cfg.fc_extended_tag,
            "-S2",
            ActuatorTag::LimitExtended,
        ),
    ] {
        rows.push(beside(tr(lang, label), value, hint, Input::Actuator(tag)));
    }
}

fn source_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let or = |text: &str, default: String| match text.trim() {
        "" => default,
        _ => text.to_string(),
    };
    rows.push(Row::Divider);
    let title = tr(lang, "Fonte de Ar Comprimido (ISO 1219):");
    rows.push(Row::Heading(title));

    let unit = item.pneu_pressure_unit();
    let value = or(&item.pins[2], unit.format_value(unit.default_value()));
    let max = format!("{:.0}", unit.max_value());
    let label = lang.format("Pressão de trabalho (0–{} {})", &[&max, &unit.as_code()]);
    rows.push(field(label, &value, "", Input::Pressure));
    rows.push(adjust(
        String::new(),
        unit.step(),
        unit.as_code(),
        Change::PressureAdjust,
    ));
    rows.push(Row::Choices {
        label: String::new(),
        choices: PneuPressureUnit::ALL
            .map(|u| choice(u.as_code(), u == unit, Change::PressureUnit(u)))
            .into(),
    });
    let mpa = item.pneu_pressure_mpa();
    rows.push(Row::Note(properties::pressure_readout(lang, mpa)));

    let unit = item.pneu_flow_unit();
    let value = or(&item.pins[4], unit.format_value(unit.default_value()));
    let max = format!("{:.0}", unit.max_value());
    let label = lang.format("Vazão máxima (0–{} {})", &[&max, &unit.as_code()]);
    rows.push(field(label, &value, "", Input::Flow));
    rows.push(adjust(
        String::new(),
        unit.step(),
        unit.as_code(),
        Change::FlowAdjust,
    ));
    rows.push(Row::Choices {
        label: String::new(),
        choices: PneuFlowUnit::ALL
            .map(|u| choice(u.as_code(), u == unit, Change::FlowUnit(u)))
            .into(),
    });
    let lmin = item.pneu_flow_lmin();
    rows.push(Row::Note(properties::flow_readout(lang, lmin)));
}

/// Os botões − e + de um valor, com o passo da unidade.
fn adjust(value: String, step: f32, unit: &str, change: fn(f32) -> Change) -> Row {
    let text = |sign: &str| format!("{sign}{} {unit}", format_timer_seconds(f64::from(step)));
    Row::Stepper {
        value,
        choices: vec![
            choice(text("−"), false, change(-step)),
            choice(text("+"), false, change(step)),
        ],
    }
}

fn lamp_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    // Código da cor, amostra e nome.
    const LAMPS: [(i32, u32, &str); 6] = [
        (1, 0x16A34A, "Verde"),
        (2, 0xE5484D, "Vermelho"),
        (3, 0xE0A23F, "Amarelo"),
        (4, 0x2563EB, "Azul"),
        (0, 0xF1F5F9, "Branco"),
        (5, 0xE07A3F, "Laranja"),
    ];
    rows.push(Row::Divider);
    rows.push(Row::Choices {
        label: tr(lang, "Sinalizador Luminoso (IEC / EN 60073):"),
        choices: LAMPS
            .map(|(code, rgb, name)| {
                let on = item.color == code;
                swatch(rgb, lang.tr(name), on, Change::LampColor(code))
            })
            .into(),
    });
    let pulsing = item.extra_int1 == 1;
    rows.push(Row::Check {
        label: lang.tr("Sinalizador Pulsante (Intermitente)").to_string(),
        on: pulsing,
        change: Change::Pulsing(!pulsing),
    });
    if pulsing {
        let label = tr(lang, "Tempo de Pulso (s):");
        rows.push(field(label, &item.value, "0.5", Input::Value));
    }
}

/// Dados de uma peça de ar ou de óleo; `false` se não é das que os têm.
fn fluid_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) -> bool {
    if pneu::qet_hidraulico::simbolo_do_item(item).is_some_and(|symbol| symbol.is_err()) {
        let note = lang.tr("Apenas desenho. Este símbolo não participa da simulação.");
        rows.push(Row::Note(note.to_string()));
        return true;
    }
    let Some(class) = fluids::fluidsim_class_of(item) else {
        return false;
    };
    let value = pneu::descricao_valor_in(lang, &class, &item.value);
    let links = pneu::vinculos_da_classe(&class);
    let valve = item.symbol_id_or_slug().and_then(ConfigValvula::de_codigo);
    if value.is_none() && links.is_none() && valve.is_none() {
        return false;
    }
    rows.push(Row::Divider);
    if let Some((label, reading)) = value {
        let hint = pneu::valor_inicial(&class);
        rows.push(field(tr(lang, label), &item.value, hint, Input::Value));
        rows.push(Row::Note(lang.format("Simula com: {}", &[&reading])));
    }
    if let Some((first, second)) = links {
        for (slot, label) in [(7, Some(first)), (8, second)] {
            if let Some(label) = label {
                let label = tr(lang, label);
                rows.push(field(label, &item.pins[slot], "TAG", Input::Pin(slot)));
            }
        }
        let note = "Informe a TAG do aparelho elétrico. Ele pode estar em outra folha.";
        rows.push(Row::Note(lang.tr(note).to_string()));
    }
    if let Some(cfg) = valve {
        valve_rows(lang, &cfg, rows);
    }
    true
}

/// A válvula configurável: corpo, posições e acionamento de cada lado.
fn valve_rows(lang: AppLanguage, cfg: &ConfigValvula, rows: &mut Vec<Row>) {
    let with = |edit: &dyn Fn(&mut ConfigValvula)| {
        let mut c = cfg.clone();
        edit(&mut c);
        Change::Valve(c.codigo())
    };
    rows.push(Row::Divider);
    let title = lang.tr("Válvula configurável");
    rows.push(Row::Heading(title.to_string()));
    let name = cfg.descricao.clone().unwrap_or_default();
    let hint = cfg.descricao_gerada_in(lang);
    let label = lang.tr("Descrição").to_string();
    rows.push(field(label, &name, &hint, Input::ValveName));
    rows.push(Row::Choices {
        label: lang.tr("Fluido").to_string(),
        choices: [("Ar", Meio::Ar), ("Óleo", Meio::Oleo)]
            .map(|(name, m)| choice(lang.tr(name), cfg.meio == m, with(&|c| c.meio = m)))
            .into(),
    });
    let ways = VIAS.iter().map(|v| {
        let change = Change::Valve(cfg.with_ways(*v).codigo());
        choice(v.to_string(), *v == cfg.vias, change)
    });
    rows.push(Row::Choices {
        label: lang.tr("Vias").to_string(),
        choices: ways.collect(),
    });
    rows.push(Row::Choices {
        label: lang.tr("Posições").to_string(),
        choices: [2, 3, 4]
            .map(|n| {
                let change = Change::Valve(cfg.with_positions(n).codigo());
                choice(n.to_string(), n == cfg.casas.len(), change)
            })
            .into(),
    });
    let cells = casas_disponiveis(cfg.vias);
    for (i, now) in cfg.casas.iter().enumerate() {
        let options = cells.iter().map(|(_, links)| {
            let name = nome_da_casa(cfg.vias, links);
            let change = with(&|c| c.casas[i] = links.clone());
            choice(lang.tr(&name), links == now, change)
        });
        rows.push(Row::Choices {
            label: format!("{} {}", lang.tr("Posição"), i + 1),
            choices: options.collect(),
        });
    }
    let initial = (0..cfg.casas.len()).map(|i| {
        let change = with(&|c| c.inicial = i);
        choice((i + 1).to_string(), cfg.inicial == i, change)
    });
    rows.push(Row::Choices {
        label: lang.tr("Inicial").to_string(),
        choices: initial.collect(),
    });
    side_rows(lang, "Esquerdo", &cfg.esquerdo, rows, &|edit| {
        with(&|c| edit(&mut c.esquerdo))
    });
    side_rows(lang, "Direito", &cfg.direito, rows, &|edit| {
        with(&|c| edit(&mut c.direito))
    });
    let sides = [
        ("Nenhum", None),
        ("Esquerdo", Some(LadoId::Esquerdo)),
        ("Direito", Some(LadoId::Direito)),
    ];
    rows.push(Row::Choices {
        label: lang.tr("Sinal dominante").to_string(),
        choices: sides
            .map(|(name, side)| {
                let change = with(&|c| c.dominante = side);
                choice(lang.tr(name), cfg.dominante == side, change)
            })
            .into(),
    });
    let flow = cfg.caudal_lpm.to_string();
    let label = lang.tr("Vazão nominal (L/min)").to_string();
    rows.push(field(label, &flow, "360", Input::ValveFlow));
}

/// Faz a alteração de um lado da válvula.
type SideEdit<'a> = &'a dyn Fn(&dyn Fn(&mut Lado)) -> Change;

fn side_rows(
    lang: AppLanguage,
    name: &'static str,
    side: &Lado,
    rows: &mut Vec<Row>,
    with: SideEdit,
) {
    let title = format!("{} · {}", lang.tr("Acionamento"), lang.tr(name));
    rows.push(Row::Heading(title));
    let mut check = |key: &'static str, on: bool, change: Change| {
        let label = lang.tr(key).to_string();
        rows.push(Row::Check { label, on, change });
    };
    let on = side.mola;
    check("Retorno por mola", on, with(&|s| s.mola = !on));
    let on = side.pilotada;
    let change = with(&|s| {
        s.pilotada = !on;
        s.pilotada_externa = false;
    });
    check("Pilotada", on, change);
    if on {
        let on = side.pilotada_externa;
        let change = with(&|s| s.pilotada_externa = !on);
        check("Alimentação externa", on, change);
    }
    let on = side.mola_pneumatica;
    let change = with(&|s| {
        s.mola_pneumatica = !on;
        s.mola_pneumatica_externa = false;
    });
    check("Mola pneumática", on, change);
    if on {
        let on = side.mola_pneumatica_externa;
        let change = with(&|s| s.mola_pneumatica_externa = !on);
        check("Alimentação externa", on, change);
    }
    macro_rules! commands {
        ($label:literal, $kind:ident, $slot:ident) => {{
            let none = std::iter::once(None);
            let all = none.chain($kind::TODOS.iter().copied().map(Some));
            let choices = all.map(|value| {
                let name = lang.tr(value.map($kind::nome).unwrap_or("—"));
                choice(name, side.$slot == value, with(&|s| s.$slot = value))
            });
            rows.push(Row::Choices {
                label: lang.tr($label).to_string(),
                choices: choices.collect(),
            });
        }};
    }
    commands!("Manual", Manual, manual);
    commands!("Mecânico", Mecanico, mecanico);
    commands!("Elétrico", Eletro, eletro);
}

/// Bornes da peça: os nomes de origem, por ordem.
fn pin_names(item: &SchematicItem) -> Vec<String> {
    if let Some(symbol) = find_symbol(item.tipo) {
        let pins = symbol.pins.iter().take(symbol.named_pins());
        return pins.map(|p| p.default_label.to_string()).collect();
    }
    let element = item
        .symbol_id_or_slug()
        .and_then(|id| canonical::global_dictionary()?.get(id));
    let terminals = element.map(|e| e.terminals.iter().take(9));
    terminals.map_or(Vec::new(), |t| t.map(|t| t.name.clone()).collect())
}

fn pin_rows(lang: AppLanguage, e: &Editor, item: &SchematicItem, rows: &mut Vec<Row>) {
    // Pressostatos e conversores de fluidos: só os bornes elétricos.
    let fluid = rustsimu_core::pneu::svg_editaveis::bornes_editaveis(item);
    if !fluid.is_empty() {
        rows.push(Row::Divider);
        let title = tr(lang, "Numeração dos Bornes (IEC 60947-1 / IEC 81346):");
        rows.push(Row::Heading(title));
        for (i, name) in fluid {
            let label = lang.format("Borne {}:", &[&(i + 1)]);
            let label = label.trim_end_matches(':').to_string();
            rows.push(beside(label, &item.pins[i], name, Input::Pin(i)));
        }
        return;
    }
    let names = pin_names(item);
    if names.is_empty() {
        return;
    }
    rows.push(Row::Divider);
    let title = tr(lang, "Numeração dos Bornes (IEC 60947-1 / IEC 81346):");
    rows.push(Row::Heading(title));
    for (i, name) in names.iter().enumerate().take(item.pins.len()) {
        let label = lang.format("Borne {}:", &[&(i + 1)]);
        let label = label.trim_end_matches(':').to_string();
        rows.push(beside(label, &item.pins[i], name, Input::Pin(i)));
    }
    let preset = |text: &'static str, id: &'static str| {
        let pins = rustsimu_core::properties::iec_pins(id);
        let on = item.pins.iter().zip(pins).all(|(a, b)| a.trim() == *b);
        choice(lang.tr(text), on, Change::IecPins(id))
    };
    let mut presets = Vec::new();
    let native = find_symbol(item.tipo);
    if native.is_some() && symbols::is_power_apparatus(item) {
        rows.push(Row::Note(
            lang.tr("• Ímpares (1, 3, 5 / L1, L2, L3): Entrada de alimentação\n• Pares (2, 4, 6 / T1, T2, T3): Saída para carga/motor")
                .to_string(),
        ));
        if names.first().is_some_and(|n| n == "U1") {
            presets.push(preset("U1, V1, W1, PE", "motor_3p"));
        }
        if names.len() >= 6 {
            presets.push(preset("1-2, 3-4, 5-6", "power_3p"));
            presets.push(preset("L1-T1, L2-T2, L3-T3", "power_3p_phases"));
        } else if names.len() == 2 {
            presets.push(preset("1-2", "power_1p"));
            presets.push(preset("L1-T1", "power_1p_phases"));
        }
    }
    if symbols::is_coil_or_timer_apparatus(item) {
        presets.push(preset("A1-A2 (IEC)", "coil"));
    }
    if item.is_lamp_or_signaling() {
        presets.push(preset("X1-X2 (IEC)", "lamp"));
    }
    if !presets.is_empty() {
        rows.push(Row::Choices {
            label: lang.tr("Predefinições").to_string(),
            choices: presets,
        });
    }
    let kind = native.and_then(|s| symbols::detect_contact_kind(item.tipo, &s.pins));
    if let Some(kind) = kind {
        let now = symbols::detect_current_sequence(&item.pins, kind);
        let used =
            symbols::find_occupied_sequences_for_tag(&e.doc().items, &item.tag, Some(item.id));
        let sequences = (1..=9).map(|digit| {
            let pins = kind.generate_pins(digit).join("-");
            // O asterisco marca as que outro contacto do aparelho já usa.
            let mark = if used.contains(&digit) { " *" } else { "" };
            let change = Change::Sequence(digit);
            choice(format!("{pins}{mark}"), now == Some(digit), change)
        });
        rows.push(Row::Choices {
            label: lang.tr("Predefinições").to_string(),
            choices: sequences.collect(),
        });
        if !used.is_empty() {
            rows.push(Row::Note(
                lang.tr("* já usada por outro contato deste aparelho.")
                    .to_string(),
            ));
        }
    }
    if symbols::is_terminal_item(item) {
        let strips = [
            ("XP (Força)", "-XP"),
            ("XC (Comando)", "-XC"),
            ("XT (Medição)", "-XT"),
            ("X1 (Geral)", "-X1"),
        ];
        rows.push(Row::Choices {
            label: tr(lang, "Régua de Bornes em Painéis (IEC 81346):"),
            choices: strips
                .map(|(name, tag)| {
                    let on = item.tag.trim() == tag;
                    choice(lang.tr(name), on, Change::Tag(tag.to_string()))
                })
                .into(),
        });
        let tag = item.tag.trim();
        let mut actions = Vec::new();
        if !tag.is_empty() {
            let text = lang.format("Renumerar régua '{}'", &[&tag]);
            actions.push((text, Act::Renumber(Some(tag.to_string()))));
        }
        let all = lang.tr("Renumerar Todas (1..N)").to_string();
        actions.push((all, Act::Renumber(None)));
        rows.push(Row::Actions {
            label: tr(lang, "Numeração dos bornes"),
            actions,
        });
    }
}

/// Chave da linha da lista de peças a que a peça pertence.
pub fn part_key(e: &Editor, item: &SchematicItem) -> Option<String> {
    parts::device_key(item, e.pages.iter().flat_map(|p| p.doc.items.iter()))
}

fn parts_rows(lang: AppLanguage, e: &Editor, item: &SchematicItem, rows: &mut Vec<Row>) {
    let Some(key) = part_key(e, item) else {
        return;
    };
    let data = e.parts.entries.get(&key).cloned().unwrap_or_default();
    rows.push(Row::Divider);
    let title = lang.tr("Lista de peças");
    rows.push(Row::Heading(title.to_string()));
    let part = |label: &'static str, value: &str, hint: &'static str, column| {
        let label = lang.tr(label).to_string();
        text_field(label, value, lang.tr(hint), Input::Part(column))
    };
    rows.push(Row::Pair(
        part("Marca", &data.brand, "ex: WEG", Field::Brand),
        part("Preço", &data.price, "0,00", Field::Price),
    ));
    let model = part("Modelo", &data.model, "Referência do modelo", Field::Model);
    rows.push(Row::Text(model));
    let note = lang.tr("Vale para todas as peças iguais na lista.");
    rows.push(Row::Note(note.to_string()));
}

/// Linhas do separador "Contactos e ligações": o aparelho a que a peça pertence, os seus
/// contactos em todas as folhas e o que está ligado a cada borne.
pub fn links(lang: AppLanguage, e: &Editor, item: &SchematicItem) -> Vec<Row> {
    let mut rows = Vec::new();
    let Some(ctx) = xref::analyze_element_xref(item.id, &e.pages, e.active, e.doc()) else {
        return vec![Row::Note(
            lang.tr("Componente sem bornes elétricos configurados.")
                .to_string(),
        )];
    };
    let link = |s: &xref::XrefItemSummary| {
        let pins: Vec<&str> = s.pins.iter().map(|p| p.trim()).collect();
        let pins: Vec<&str> = pins.into_iter().filter(|p| !p.is_empty()).collect();
        Row::Link {
            text: format!("{} · {}", s.tag.trim(), lang.tr(&s.symbol_name)),
            detail: match pins.as_slice() {
                [] => s.grid_ref.clone(),
                _ => format!("{} · {}", s.grid_ref, pins.join("-")),
            },
            page: s.page_index,
            id: s.id,
        }
    };
    if let Some(parent) = &ctx.parent_apparatus {
        rows.push(Row::Heading(lang.tr("Aparelho principal").to_string()));
        rows.push(link(parent));
    }
    if !ctx.sibling_contacts.is_empty() {
        let title = lang.tr("Aparelho e contatos entre folhas");
        rows.push(Row::Heading(title.to_string()));
        rows.extend(ctx.sibling_contacts.iter().map(link));
    }
    let title = lang.tr("Ligações Elétricas dos Bornes (Série / Paralelo)");
    rows.push(Row::Heading(title.to_string()));
    if ctx.pin_connections.is_empty() {
        let note = lang.tr("Componente sem bornes elétricos configurados.");
        rows.push(Row::Note(note.to_string()));
    }
    for pin in &ctx.pin_connections {
        let name = lang.format("Borne {}:", &[&pin.pin_label]);
        if pin.targets.is_empty() {
            let open = lang.tr("[Aberto / Não Conectado]");
            rows.push(Row::Note(format!("{name} {open}")));
            continue;
        }
        rows.push(Row::Note(name));
        rows.extend(pin.targets.iter().map(|t| Row::Link {
            text: format!(
                "{} : {} · {}",
                t.tag.trim(),
                t.pin_label,
                lang.tr(&t.symbol_name)
            ),
            detail: format!("{} · {}", lang.tr(t.conn_type.badge_label()), t.grid_ref),
            page: e.active,
            id: t.item_id,
        }));
    }
    rows
}

/// A alteração que um texto escrito faz; `None` nas colunas da lista de peças.
pub fn change_for(input: Input, item: &SchematicItem, text: String) -> Option<Change> {
    let valve = |edit: &dyn Fn(&mut ConfigValvula)| {
        let mut cfg = ConfigValvula::de_codigo(item.symbol_id_or_slug()?)?;
        edit(&mut cfg);
        Some(Change::Valve(cfg.codigo()))
    };
    match input {
        Input::Tag => Some(Change::Tag(text)),
        Input::Function => Some(Change::Function(text)),
        Input::Value => Some(Change::Value(text)),
        Input::Pin(i) => Some(Change::Pin(i, text)),
        Input::TimerBase => Some(Change::TimerBase(text)),
        Input::TimerOff => Some(Change::TimerOffBase(text)),
        Input::Actuator(tag) => Some(Change::ActuatorTag(tag, text)),
        Input::Pressure => Some(Change::Pressure(text)),
        Input::Flow => Some(Change::Flow(text)),
        Input::Text => Some(Change::Text(text)),
        Input::ValveName => {
            valve(&|c| c.descricao = (!text.trim().is_empty()).then(|| text.clone()))
        }
        Input::ValveFlow => {
            let digits: String = text.chars().filter(char::is_ascii_digit).collect();
            let flow = digits.parse::<u32>().unwrap_or(0).min(5000);
            valve(&|c| c.caudal_lpm = flow)
        }
        Input::ArcStart => Some(Change::ArcStart(text)),
        Input::ArcSweep => Some(Change::ArcSweep(text)),
        Input::Part(_) => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rustsimu_core::parts::PartsList;
    use rustsimu_core::properties::apply;

    const LANG: AppLanguage = AppLanguage::Pt;

    fn examples() -> Vec<Editor> {
        let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/../../Projetos/");
        let files = [
            "Prensa Eletro-hidráulica.json",
            "Ciclo Eletropneumático.json",
            "Partida Direta.json",
        ];
        files
            .iter()
            .map(|file| {
                let path = std::path::Path::new(dir).join(file);
                let p = rustsimu_core::io::load_project(&path).unwrap();
                Editor::new(p.pages, 0, p.parts)
            })
            .collect()
    }

    /// Escolher uma opção deixa-a escolhida; só os passos (velocidade, traço, tempo,
    /// pressão e vazão) não ficam.
    #[test]
    fn cada_opcao_fica_escolhida() {
        let mut checked = 0;
        for mut e in examples() {
            for page in 0..e.pages.len() {
                e.show_page(page);
                for item in e.doc().items.clone() {
                    for (i, row) in rows(LANG, &e, &item).into_iter().enumerate() {
                        let tries: Vec<(usize, Change)> = match row {
                            Row::Choices { choices, .. } => {
                                let all = choices.into_iter().enumerate();
                                all.map(|(n, c)| (n, c.change)).collect()
                            }
                            Row::Check { change, .. } => vec![(0, change)],
                            _ => continue,
                        };
                        for (n, change) in tries {
                            if matches!(
                                change,
                                Change::ActuatorSpeed(..)
                                    | Change::StrokeAdjust(_)
                                    | Change::ArcSweepDegrees(_)
                                    | Change::TimerAdjust(_)
                                    | Change::TimerOffAdjust(_)
                                    | Change::PressureAdjust(_)
                                    | Change::FlowAdjust(_)
                                    | Change::TextSizeAdjust(_)
                            ) {
                                continue;
                            }
                            let mut after = item.clone();
                            apply(&mut after, change.clone());
                            let on = match rows(LANG, &e, &after).get(i) {
                                Some(Row::Choices { choices, .. }) => choices[n].on,
                                Some(Row::Check { on, .. }) => {
                                    let Row::Check { on: was, .. } = &rows(LANG, &e, &item)[i]
                                    else {
                                        unreachable!()
                                    };
                                    on != was
                                }
                                _ => false,
                            };
                            assert!(on, "tipo {} «{}»: {change:?}", item.tipo, item.tag);
                            checked += 1;
                        }
                    }
                }
            }
        }
        assert!(checked > 500, "só experimentou {checked} opções");
    }

    #[test]
    fn o_motor_mostra_o_que_esta_no_desenho() {
        let mut e = Editor::new(Vec::new(), 0, PartsList::default());
        e.edit(|doc| {
            let motor = SchematicItem::new_symbol(1, 1000, 30, 30, "-M1");
            doc.items.push(motor);
        });
        let item = e.item(1).unwrap().clone();
        let rows = rows(LANG, &e, &item);
        let has = |input| {
            rows.iter()
                .any(|r| matches!(r, Row::Text(f) if f.input == input))
        };
        for input in [Input::Tag, Input::Function, Input::Value, Input::Pin(0)] {
            assert!(has(input), "falta {input:?}: {rows:#?}");
        }
        assert!(
            rows.iter().any(|r| matches!(r, Row::Pair(..))),
            "marca e preço"
        );
        assert!(place(&e, &item).starts_with("#1 · 1."));
    }

    #[test]
    fn as_ligacoes_levam_a_pecas_que_existem() {
        let mut found = 0;
        for mut e in examples() {
            for page in 0..e.pages.len() {
                e.show_page(page);
                for item in &e.doc().items {
                    for row in links(LANG, &e, item) {
                        if let Row::Link { page, id, .. } = row {
                            assert!(e.pages[page].doc.items.iter().any(|i| i.id == id));
                            found += 1;
                        }
                    }
                }
            }
        }
        assert!(found > 50);
    }
}
