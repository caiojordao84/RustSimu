//! Peças elétricas: contactos, bobinas, detetores, atuadores, fontes e lâmpadas.

use super::fluids::fluid_rows;
use super::{beside, choice, field, swatch, tr, Input, Row};
use crate::sheet::editor::Editor;
use rustsimu_core::editing::properties::{self, is_actuator, ActuatorTag, Change};
use rustsimu_core::model::{PneuFlowUnit, PneuPressureUnit, SchematicItem};
use rustsimu_core::sim::timers::{self, format_timer_seconds, TimerScaleMultiplier};
use rustsimu_core::symbols;
use rustsimu_core::symbols::config::{
    parse_native_actuator_config, CoilPattern, DetectorWiringMode, NativeActuatorConfig,
};
use rustsimu_core::text::i18n::AppLanguage;

/// Um contacto cuja TAG não é a de nenhum aparelho: diz o que falta e propõe as TAGs que há.
pub(super) fn loose_contact_rows(
    lang: AppLanguage,
    e: &Editor,
    item: &SchematicItem,
    rows: &mut Vec<Row>,
) {
    let Some(tags) = rustsimu_core::project::xref::tags_for_loose_contact(&e.pages, item) else {
        return;
    };
    if !item.tag.trim().is_empty() {
        let missing = symbols::classify_item_role(item).missing_parent();
        rows.push(Row::Note(format!("{}.", lang.tr(missing))));
    }
    if !tags.is_empty() {
        let tags = tags.into_iter().map(|tag| {
            let change = Change::Tag(tag.clone());
            choice(tag, false, change)
        });
        rows.push(Row::Choices {
            label: tr(lang, "Vincular a:"),
            choices: tags.collect(),
        });
    }
}

/// Os parâmetros próprios de cada género de peça.
pub(super) fn special_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    if symbols::is_coil_or_timer_apparatus(item) {
        coil_rows(lang, item, rows);
    } else if matches!(item.tipo, 7500..=7600) {
        detector_rows(lang, item, rows);
    } else if is_actuator(item) {
        actuator_rows(lang, item, rows);
    } else if item.sets_air_pressure() {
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
        speed_rows(lang, &cfg, rows);
    }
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

/// A velocidade do atuador elétrico. Os de ar têm-na nos ajustes, com a eletroválvula.
fn speed_rows(lang: AppLanguage, cfg: &NativeActuatorConfig, rows: &mut Vec<Row>) {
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
}

fn source_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let or = |text: &str, default: String| match text.trim() {
        "" => default,
        _ => text.to_string(),
    };
    rows.push(Row::Divider);
    // Uma reguladora só limita a pressão do ar que recebe: a vazão é a da fonte.
    let regulator = !item.is_air_supply();
    let title = match regulator {
        true => "Regulador de pressão (ISO 1219):",
        false => "Fonte de Ar Comprimido (ISO 1219):",
    };
    rows.push(Row::Heading(tr(lang, title)));

    let unit = item.pneu_pressure_unit();
    let value = or(&item.pins[2], unit.format_value(unit.default_value()));
    let max = format!("{:.0}", unit.max_value());
    // «-0.1» e «0», sem zeros a mais.
    let min = unit.format_value(properties::least(item, unit));
    let min = match min.contains('.') {
        true => min.trim_end_matches('0').trim_end_matches('.'),
        false => min.as_str(),
    };
    let label = lang.format(
        "Pressão de trabalho ({} a {} {})",
        &[&min, &max, &unit.as_code()],
    );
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
    if regulator {
        return;
    }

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
pub(super) fn adjust(value: String, step: f32, unit: &str, change: fn(f32) -> Change) -> Row {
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
}
