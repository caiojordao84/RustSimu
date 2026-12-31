//! O que se escreve ao lado de uma peça: o valor dela ou, com a simulação a correr, o estado.

use super::SheetView;
use crate::base::scene::{Color, Frame, Horizontal, Text, Vertical};
use crate::model::{transform_offset_f32, ItemSimState, MotorMode, SchematicItem};
use crate::sheet::{labels, tag};
use crate::sim::instruments::settings;
use crate::sim::measures::{control, machines, proportional, sensors};
use crate::sim::timer_preset_ms;
use crate::sim::timers::timer_off_preset_ms;
use crate::symbols::config::{selector_position, DetectorWiringMode};

/// Um texto, o canto dele com a peça em pé e a cor.
type Written = ((f32, f32), String, Color);

enum Status {
    Text(Written),
    /// A peça tem estado próprio, mas agora não há nada a dizer.
    Silent,
    /// Não é das que mostram o estado: fica o valor.
    Value,
}

impl From<Option<Written>> for Status {
    fn from(written: Option<Written>) -> Self {
        written.map_or(Self::Silent, Self::Text)
    }
}

impl<'a> SheetView<'a> {
    /// O valor da peça ou, na simulação, o estado das que o mostram por escrito.
    pub(super) fn draw_status(&self, frame: &mut Frame, item: &SchematicItem) {
        let status = if !self.sim_running {
            Status::Value
        } else if matches!(item.tipo, 8020 | 8021) {
            return self.draw_selector_position(frame, item);
        } else {
            self.live_status(item, &self.doc.sim.get(item.id))
        };
        match status {
            Status::Text((corner, content, color)) => {
                self.status_text(frame, item, corner, content, color);
            }
            Status::Silent => {}
            Status::Value => {
                if self.show_texts
                    && self.doc.settings.show_values_flag()
                    && item.show_value == 1
                    && crate::sheet::tag::has_value(item)
                {
                    let (x, y, content) = tag::value_label(item);
                    self.status_text(frame, item, (x, y), content, self.tokens().text2);
                }
            }
        }
    }

    fn live_status(&self, item: &SchematicItem, st: &ItemSimState) -> Status {
        let tok = self.tokens();
        // Ao lado da peça, onde fora da simulação está o valor.
        let by_value = |content: String, color: Color| {
            let (x, y, _) = tag::value_label(item);
            Status::Text(((x, y), content, color))
        };
        let at = |dx: i32, dy: i32| ((item.x1 + dx) as f32, (item.y1 + dy) as f32);
        match item.tipo {
            1084 | 1112..=1116 | 1119..=1121 => self.meter_status(item, by_value),
            1124..=1134 => self.sensor_status(item, by_value),
            1135..=1155 => self.control_status(item, by_value),
            1156..=1160 if st.active => {
                match proportional::reading(self.language, item, &self.doc.sim) {
                    Some(text) => by_value(text, tok.primary),
                    None => Status::Silent,
                }
            }
            1156..=1160 => Status::Silent,
            1110 | 1111 => match tag::cursor_text(item, st) {
                Some(at) => by_value(at, tok.text2),
                None => Status::Value,
            },
            9004..=9007 | 9015 => by_value(timer_text(item, st), tok.danger),
            9014 => {
                let clock = self.doc.sim.sim_clock_minutes;
                let on = crate::sim::weekly_timer_is_on(item, clock);
                let (hours, minutes) = (clock % 1440 / 60, clock % 60);
                let state = if on { "ON" } else { "OFF" };
                by_value(format!("{hours:02}:{minutes:02} {state}"), tok.danger)
            }
            9016 => {
                let preset = item.value.trim().parse::<u32>().unwrap_or(5).max(1);
                by_value(format!("{}/{preset}", st.counter_value), tok.danger)
            }
            1011 | 1012 => {
                let degrees = st.stepper_angle_tenths as f32 / 10.0;
                let color = if st.active { tok.success } else { tok.text2 };
                Status::Text((at(2, 17), format!("{degrees:.0}°"), color))
            }
            1009 => {
                let (key, color) = if st.brake_released {
                    ("LIBERADO", tok.success)
                } else {
                    ("FREADO", tok.amber)
                };
                Status::Text((at(-2, 10), self.language.tr(key).to_string(), color))
            }
            1053..=1055 | 1057..=1060 => {
                Status::Text((at(1, 20), drive_text(item.tipo, st), tok.primary))
            }
            7500..=7600 => {
                // O estado toma o lugar do valor (PNP, NPN), que diz o mesmo.
                let detected = crate::symbols::detector_detected(item, st);
                let color = if detected { tok.success } else { tok.text2 };
                by_value(self.detector_text(item, st, detected), color)
            }
            10500..=10509 | 10550 => {
                let travel = (st.actuator_pos_permille as f32 / 1000.0).clamp(0.0, 1.0);
                let moved = st.active || travel > 0.05 || st.vacuum_active;
                let color = if moved { tok.primary } else { tok.text2 };
                let content = self.actuator_text(item, st, travel);
                Status::Text((tag::actuator_text_pos(item), content, color))
            }
            9040..=9043 => {
                let written = if st.active {
                    Some(("OK".to_string(), tok.success))
                } else if st.fault {
                    Some((self.language.tr("FALHA!").to_string(), tok.danger))
                } else {
                    None
                };
                written
                    .map(|(content, color)| (at(2, 13), content, color))
                    .into()
            }
            1006 | 1007 | 1013..=1017 => {
                let text = match st.motor_mode {
                    MotorMode::Braked => Some((self.language.tr("FREADO!").to_string(), tok.amber)),
                    _ => machines::speed_text(item, &self.doc.sim).map(|text| {
                        let color = if st.active { tok.success } else { tok.text2 };
                        (text, color)
                    }),
                };
                let text = match st.fault {
                    true => Some((
                        self.language.tr("termostato aberto").to_string(),
                        tok.danger,
                    )),
                    false => text,
                };
                text.map(|(content, color)| (tag::motor_status_pos(item), content, color))
                    .into()
            }
            1000..=1010 => self
                .motor_text(item.tipo, st)
                .map(|(content, color)| (tag::motor_status_pos(item), content, color))
                .into(),
            _ => Status::Value,
        }
    }

    /// O visor de um aparelho de medida ou, se algo está mal, o aviso.
    fn meter_status(
        &self,
        item: &SchematicItem,
        written: impl Fn(String, Color) -> Status,
    ) -> Status {
        let (tok, sim) = (self.tokens(), &self.doc.sim);
        if let Some(warning) = settings::warning(self.language, item, sim) {
            return written(warning, tok.danger);
        }
        match settings::display(self.language, item, sim) {
            Some(text) => written(text, tok.primary),
            None => Status::Silent,
        }
    }

    /// O que um sensor dá, ou porque é que não lê nada.
    fn sensor_status(
        &self,
        item: &SchematicItem,
        written: impl Fn(String, Color) -> Status,
    ) -> Status {
        let (tok, sim) = (self.tokens(), &self.doc.sim);
        if let Some(trouble) = sensors::trouble(self.language, item, sim) {
            return written(trouble, tok.danger);
        }
        match sensors::outputs(item, sim) {
            Some(text) => written(text, tok.primary),
            None => Status::Silent,
        }
    }

    /// A tensão que um bloco dá, ou porque é que não a dá.
    fn control_status(
        &self,
        item: &SchematicItem,
        written: impl Fn(String, Color) -> Status,
    ) -> Status {
        let (tok, sim) = (self.tokens(), &self.doc.sim);
        if let Some(trouble) = control::trouble(self.language, item, sim) {
            return written(trouble, tok.danger);
        }
        match control::reading(self.language, item, sim) {
            Some(text) if sim.get(item.id).active => written(text, tok.primary),
            _ => Status::Silent,
        }
    }

    fn detector_text(&self, item: &SchematicItem, st: &ItemSimState, detected: bool) -> String {
        let tr = |key| self.language.tr(key).to_string();
        // O emissor de uma barreira ótica não tem saída.
        if item.tipo == 7551 {
            return if st.active {
                tr("FEIXE ATIVO")
            } else if st.manual_latched {
                tr("BLOQ")
            } else {
                "OFF".to_string()
            };
        }
        match DetectorWiringMode::from_item(item) {
            mode if !detected => mode.code().to_string(),
            DetectorWiringMode::Npn => "NPN!".to_string(),
            DetectorWiringMode::TwoWire => tr("2F!"),
            DetectorWiringMode::Pnp => "PNP!".to_string(),
        }
    }

    fn actuator_text(&self, item: &SchematicItem, st: &ItemSimState, travel: f32) -> String {
        match item.tipo {
            10507 => format!(
                "{:.0} kPa",
                crate::sim::fluids::cup_kpa(item, &self.doc.sim)
            ),
            10509 => format!("{:.0}°", st.stepper_angle_tenths as f32 / 10.0),
            _ => format!("{:.0}%", travel * 100.0),
        }
    }

    /// A avaria, o travão ou o sentido de um motor. Parado, nada.
    fn motor_text(&self, tipo: i32, st: &ItemSimState) -> Option<(String, Color)> {
        let tok = self.tokens();
        if st.fault {
            let key = if tipo == 1005 {
                "CURTO ENROL.!"
            } else {
                "FALTA DE FASE!"
            };
            Some((self.language.tr(key).to_string(), tok.danger))
        } else if st.motor_mode == MotorMode::Braked {
            Some((self.language.tr("FREADO!").to_string(), tok.amber))
        } else if st.motor_dir != 0 {
            let dir = if st.motor_dir == 1 { "CW" } else { "CCW" };
            let mode = self.language.tr(st.motor_mode.label());
            Some((format!("{mode} ({dir})"), tok.success))
        } else {
            None
        }
    }

    /// A posição de uma seletora, por baixo da manopla.
    fn draw_selector_position(&self, frame: &mut Frame, item: &SchematicItem) {
        let position = match selector_position(&self.doc.sim.get(item.id)) {
            1 => "I",
            2 => "II",
            3 => "III",
            _ => "0",
        };
        let (dx, dy) = transform_offset_f32(-7.25, 9.6, item.orientation);
        frame.fill_text(Text {
            content: position.to_string(),
            position: self.world_to_screen(item.x1 as f32 + dx, item.y1 as f32 + dy),
            color: self.tokens().primary,
            size: self.letter(labels::VALUE_TEXT),
            horizontal_alignment: Horizontal::Center,
            vertical_alignment: Vertical::Center,
            ..Text::default()
        });
    }

    /// Escreve ao lado de uma peça; `corner` é o canto do texto com a peça em pé.
    fn status_text(
        &self,
        frame: &mut Frame,
        item: &SchematicItem,
        corner: (f32, f32),
        content: String,
        color: Color,
    ) {
        let at = labels::status(item, corner, &content);
        frame.fill_text(Text {
            content,
            position: self.world_to_screen(at.x, at.y),
            color,
            size: self.letter(labels::VALUE_TEXT),
            horizontal_alignment: at.h,
            vertical_alignment: at.v,
            ..Text::default()
        });
    }
}

/// O tempo de um temporizador: o que passou e o total ou, nos cíclicos, a fase em que vai.
fn timer_text(item: &SchematicItem, st: &ItemSimState) -> String {
    let elapsed = st.timer_elapsed_ms as f64 / 1000.0;
    let preset = timer_preset_ms(&item.pins, &item.value) as f64 / 1000.0;
    if item.subvariant != 2 && !matches!(item.tipo, 9006 | 9007 | 9015) {
        return format!("{elapsed:.1}s/{preset:.1}s");
    }
    let phase = match (item.tipo, st.timer_phase) {
        (9006, 0) => "TON",
        (9006, _) => "TOF",
        (_, 0) => "ON",
        _ => "OFF",
    };
    let cycle = preset + timer_off_preset_ms(&item.pins) as f64 / 1000.0;
    let now = if cycle > 0.0 { elapsed % cycle } else { 0.0 };
    format!("{phase}: {now:.1}s")
}

/// A saída de um arrancador ou de um variador.
fn drive_text(tipo: i32, st: &ItemSimState) -> String {
    let level = st.drive_level_tenths as f32 / 10.0;
    match tipo {
        1053 => format!("{level:.0}%"),
        1054 | 1055 => {
            let dir = match st.motor_dir {
                1 => " CW",
                -1 => " CCW",
                _ => "",
            };
            format!("{level:.1} Hz{dir}")
        }
        _ => format!("{level:+.1} V"),
    }
}
