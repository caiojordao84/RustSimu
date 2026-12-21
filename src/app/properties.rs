//! Propriedades da peça selecionada.

use super::*;
use crate::properties::{self, ActuatorTag, Change};

impl CadeSimuApp {
    /// Altera a peça selecionada pelas regras do núcleo e devolve-a como ficou.
    fn change_selected(&mut self, undo: bool, change: Change) -> Option<SchematicItem> {
        let id = self.selected_id?;
        if undo {
            self.push_undo();
        }
        let item = self.doc.items.iter_mut().find(|i| i.id == id)?;
        properties::apply(item, change);
        let item = item.clone();
        self.is_modified = true;
        Some(item)
    }

    pub(super) fn update_properties(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::EditTag(tag) => {
                self.change_selected(false, Change::Tag(tag));
            }
            Message::EditFunction(text) => {
                self.change_selected(false, Change::Function(text));
            }
            Message::EditValue(value) => {
                self.change_selected(false, Change::Value(value));
            }
            Message::EditPin(i, name) => {
                self.change_selected(false, Change::Pin(i, name));
            }
            Message::SetValveConfig(codigo) => {
                let Some(cfg) = crate::pneu::valvula::ConfigValvula::de_codigo(&codigo) else {
                    return iced::Task::none();
                };
                let Some(id) = self.selected_id else {
                    return iced::Task::none();
                };
                let unchanged = self
                    .doc
                    .items
                    .iter()
                    .find(|i| i.id == id)
                    .is_none_or(|i| i.qet_type.as_deref() == Some(codigo.as_str()));
                if !unchanged {
                    self.change_selected(true, Change::Valve(codigo));
                    self.doc.sim.invalidate_cache();
                    self.is_modified = true;
                    self.status_msg = self
                        .language
                        .format("Válvula: {}.", &[&cfg.descricao_in(self.language)]);
                }
            }
            Message::ToggleShowTag(v) => {
                self.change_selected(false, Change::ShowTag(v));
            }
            Message::ToggleShowValue(v) => {
                self.change_selected(false, Change::ShowFunction(v));
            }
            Message::EditTitleBlockTitle(v) => {
                self.doc.title_block.title = v;
                self.is_modified = true;
            }
            Message::EditTitleBlockSubtitle(v) => {
                self.doc.title_block.subtitle = v;
                self.is_modified = true;
            }
            Message::EditTitleBlockAuthor(v) => {
                self.doc.title_block.drawn_by = v;
                self.is_modified = true;
            }
            Message::SelectPropTab(tab) => {
                self.prop_tab = tab;
            }
            Message::SetDetectorMode(mode) => {
                if let Some(item) = self.change_selected(true, Change::Detector(mode)) {
                    if matches!(item.tipo, 7500..=7590) && item.tipo != 7551 {
                        self.status_msg = self
                            .language
                            .format("Detector configurado para modo {}.", &[&item.value]);
                    }
                }
            }
            Message::SetActuatorValveType(code) => {
                if let Some(valve) = crate::io::NativeValveType::from_code(&code) {
                    let changed = self.change_selected(true, Change::ActuatorValve(valve));
                    if changed.is_some_and(|item| crate::properties::is_actuator(&item)) {
                        self.status_msg = self.language.format(
                            "Válvula do atuador alterada para '{}'.",
                            &[&self.language.tr(valve.label())],
                        );
                    }
                }
            }
            Message::SetActuatorCoilTags(y1, y2) => {
                self.change_selected(false, Change::ActuatorTag(ActuatorTag::CoilAdvance, y1));
                self.change_selected(false, Change::ActuatorTag(ActuatorTag::CoilRetract, y2));
            }
            Message::SetActuatorLimitTags(fc0, fc1) => {
                self.change_selected(false, Change::ActuatorTag(ActuatorTag::LimitRetracted, fc0));
                self.change_selected(false, Change::ActuatorTag(ActuatorTag::LimitExtended, fc1));
            }
            Message::AdjustActuatorSpeeds(advance, retract) => {
                self.change_selected(true, Change::ActuatorSpeed(advance, retract));
            }
            Message::SetWireCustomColor(rgb) => {
                let ids: std::collections::HashSet<i32> = if self.selected_ids.is_empty() {
                    self.selected_id.into_iter().collect()
                } else {
                    self.selected_ids.clone()
                };
                let changes = self
                    .doc
                    .items
                    .iter()
                    .any(|i| ids.contains(&i.id) && i.is_wire() && i.color != rgb as i32);
                if changes {
                    self.push_undo();
                    for item in self.doc.items.iter_mut() {
                        if ids.contains(&item.id) && item.is_wire() {
                            item.color = rgb as i32;
                        }
                    }
                    self.is_modified = true;
                    self.status_msg = if rgb == 0 {
                        self.language.tr("Fio com a cor do condutor.").into()
                    } else {
                        self.language.tr("Cor própria aplicada ao fio.").into()
                    };
                }
            }
            Message::SetLampColor(code) => {
                if let Some(_item) = self.change_selected(true, Change::LampColor(code)) {
                    self.status_msg = self
                        .language
                        .format("Cor da lâmpada alterada para código {}.", &[&code]);
                }
            }
            Message::SetPulseDuration(dur) => {
                self.change_selected(true, Change::Value(dur));
            }
            Message::TogglePulsingSignaling(pulsing) => {
                if let Some(_item) = self.change_selected(true, Change::Pulsing(pulsing)) {
                    self.status_msg = if pulsing {
                        self.language
                            .tr("Sinalizador configurado para modo pulsante.")
                            .to_string()
                    } else {
                        self.language
                            .tr("Sinalizador configurado para modo contínuo.")
                            .to_string()
                    };
                }
            }
            Message::SetCoilPattern(pat) => {
                if let Some(_item) = self.change_selected(true, Change::Coil(pat)) {
                    self.status_msg = self.language.format(
                        "Padrão da bobina alterado para '{}'.",
                        &[&self.language.tr(pat.label())],
                    );
                }
            }
            Message::SetTimerBaseValue(val) => {
                self.change_selected(false, Change::TimerBase(val));
            }
            Message::SetTimerScaleMultiplier(mult) => {
                if let Some(_item) = self.change_selected(true, Change::TimerScale(mult)) {
                    self.status_msg = self.language.format(
                        "Escala do temporizador alterada para '{}'.",
                        &[&self.language.tr(mult.label())],
                    );
                }
            }
            Message::AdjustTimerPreset(delta) => {
                if let Some(item) = self.change_selected(true, Change::TimerAdjust(delta)) {
                    let base = crate::sim::timers::format_timer_seconds(item.timer_base_value());
                    self.status_msg = self.language.format(
                        "Temporização ajustada para {}s (Base {}).",
                        &[&item.value, &base],
                    );
                }
            }
            Message::ApplyTimerQuickPreset(seconds) => {
                if let Some(item) = self.change_selected(true, Change::TimerSeconds(seconds)) {
                    self.status_msg = self
                        .language
                        .format("Tempo predefinido de {} s aplicado.", &[&item.value]);
                }
            }
            Message::SetTimerCyclicOffBaseValue(val) => {
                self.change_selected(false, Change::TimerOffBase(val));
            }
            Message::SetTimerCyclicOffMultiplier(mult) => {
                if let Some(_item) = self.change_selected(true, Change::TimerOffScale(mult)) {
                    self.status_msg = self.language.format(
                        "Escala T_OFF alterada para '{}'.",
                        &[&self.language.tr(mult.label())],
                    );
                }
            }
            Message::AdjustTimerCyclicOff(delta) => {
                self.change_selected(true, Change::TimerOffAdjust(delta));
            }
            Message::ResetTimerSimulation(item_id) => {
                let s = self.doc.sim.get_mut(item_id);
                s.timer_elapsed_ms = 0;
                s.timer_phase = 0;
                self.status_msg = self
                    .language
                    .tr("Temporizador reiniciado para o início da contagem.")
                    .to_string();
            }
            Message::ApplyTerminalStripTagPreset(strip_tag) => {
                if let Some(_item) = self.change_selected(true, Change::Tag(strip_tag.to_string()))
                {
                    self.status_msg = self
                        .language
                        .format("Régua de bornes classificada como '{}'.", &[&strip_tag]);
                }
            }
            Message::ApplyIecNumberingPreset(preset) => {
                if let Some(_item) = self.change_selected(true, Change::IecPins(preset)) {
                    self.status_msg = self
                        .language
                        .format("Padrão IEC '{}' aplicado.", &[&preset]);
                }
            }
            Message::SelectPinSequence(digit) => {
                if let Some(item) = self.change_selected(true, Change::Sequence(digit)) {
                    if let Some(sym) = find_symbol(item.tipo) {
                        self.status_msg = self.language.format(
                            "Sequência {} aplicada aos bornes do componente '{}' (Tag: {}).",
                            &[&digit, &self.language.tr(sym.name), &item.tag],
                        );
                    }
                }
            }
            Message::XrefSearchChanged(q) => {
                self.xref_search = q;
            }
            Message::NavigateToElement {
                page_index,
                item_id,
            } => {
                if page_index < self.pages.len() && page_index != self.active_page_index {
                    self.pages[self.active_page_index].doc = self.doc.clone();
                    self.active_page_index = page_index;
                    self.doc = self.pages[page_index].doc.clone();
                }
                self.select_single(Some(item_id));
                if let Some(item) = self.doc.items.iter().find(|i| i.id == item_id) {
                    let (sheet_w, sheet_h) = crate::xref::sheet_dimensions(&self.doc);
                    let cell = crate::xref::calculate_grid_cell(
                        item.x1 as f32,
                        item.y1 as f32,
                        sheet_w,
                        sheet_h,
                    );
                    self.status_msg = self.language.format(
                        "Navegado para elemento #{} '{}' na Folha {} ({})",
                        &[&item_id, &item.tag, &(page_index + 1), &cell],
                    );
                }
            }
            Message::RenumberTerminalStrip(strip_tag) => {
                self.push_undo();
                crate::xref::renumber_terminal_strip(
                    &strip_tag,
                    &mut self.pages,
                    self.active_page_index,
                    &mut self.doc,
                );
                self.is_modified = true;
                self.status_msg = self.language.format(
                    "Régua de bornes '{}' renumerada sequencialmente.",
                    &[&strip_tag],
                );
            }
            Message::RenumberAllTerminalStrips => {
                self.push_undo();
                crate::xref::renumber_all_terminal_strips(
                    &mut self.pages,
                    self.active_page_index,
                    &mut self.doc,
                );
                self.is_modified = true;
                self.status_msg = self
                    .language
                    .tr("Todas as réguas de bornes do projeto foram renumeradas sequencialmente.")
                    .to_string();
            }
            Message::EditItemTrailingText(txt) => {
                self.change_selected(false, Change::Text(txt));
            }
            Message::SetItemTextSubvariant(sub) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self
                        .doc
                        .items
                        .iter_mut()
                        .find(|i| i.id == id && i.tipo == 8)
                    {
                        item.subvariant = sub;
                        item.sync_text_bounds();
                        self.is_modified = true;
                    }
                }
            }
            Message::SetItemTextSize(world_h) => {
                self.change_selected(true, Change::TextSize(world_h));
            }
            Message::AdjustItemTextSize(delta) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self
                        .doc
                        .items
                        .iter_mut()
                        .find(|i| i.id == id && i.tipo == 8)
                    {
                        let next_h = (item.text_world_height() + delta).clamp(2.0, 16.0);
                        item.set_text_world_height(next_h);
                        item.sync_text_bounds();
                        self.is_modified = true;
                    }
                }
            }
            Message::ToggleItemTextBold => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self
                        .doc
                        .items
                        .iter_mut()
                        .find(|i| i.id == id && i.tipo == 8)
                    {
                        let next_bold = !item.text_is_bold();
                        item.set_text_bold(next_bold);
                        self.is_modified = true;
                    }
                }
            }
            Message::SetItemTextOrientation(rot) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self
                        .doc
                        .items
                        .iter_mut()
                        .find(|i| i.id == id && i.tipo == 8)
                    {
                        item.orientation = rot.rem_euclid(4);
                        item.sync_text_bounds();
                        self.is_modified = true;
                    }
                }
            }
            Message::EditItemArcStart(val) => {
                if let Some(id) = self.selected_id {
                    if let Ok(deg) = val.trim().parse::<i32>() {
                        if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                            item.aux_coords[0] = deg.clamp(-360, 360);
                            self.is_modified = true;
                        }
                    }
                }
            }
            Message::EditItemArcSweep(val) => {
                if let Some(id) = self.selected_id {
                    if let Ok(deg) = val.trim().parse::<i32>() {
                        if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                            item.aux_coords[1] = deg.clamp(-360, 360);
                            self.is_modified = true;
                        }
                    }
                }
            }
            Message::SetItemGraphicLineStyle(style) => {
                self.mutate_selected_graphic(|item| item.set_graphic_line_style(style));
            }
            Message::SetItemGraphicStrokeWidth(w) => {
                self.mutate_selected_graphic(|item| item.set_graphic_stroke_width(w));
            }
            Message::AdjustItemGraphicStrokeWidth(delta) => {
                self.mutate_selected_graphic(|item| {
                    let next_w = item.graphic_stroke_width() + delta;
                    item.set_graphic_stroke_width(next_w);
                });
            }
            Message::ToggleItemGraphicFill => {
                self.mutate_selected_graphic(|item| {
                    let next = !item.graphic_has_fill();
                    item.set_graphic_fill(next);
                });
            }
            Message::ToggleItemRectRounded => {
                self.mutate_selected_graphic(|item| {
                    if matches!(item.tipo, 2 | 4) {
                        item.subvariant = if item.subvariant == 1 { 0 } else { 1 };
                    }
                });
            }
            Message::SetItemArcSweepPreset(deg) => {
                self.mutate_selected_graphic(|item| {
                    if item.tipo == 10 {
                        item.aux_coords[1] = deg.clamp(-360, 360);
                    }
                });
            }
            Message::SetPneuPressureUnit(unit) => {
                if let Some(item) = self.change_selected(true, Change::PressureUnit(unit)) {
                    self.status_msg = self.language.format(
                        "Pressão operacional da fonte de ar: {} {}",
                        &[&item.pins[2], &unit.as_code()],
                    );
                }
            }
            Message::SetPneuPressureValue(raw) => {
                self.change_selected(false, Change::Pressure(raw));
            }
            Message::AdjustPneuPressure(delta) => {
                if let Some(item) = self.change_selected(true, Change::PressureAdjust(delta)) {
                    self.status_msg = self.language.format(
                        "Pressão operacional ajustada para {} {} ({} MPa).",
                        &[
                            &item.pins[2],
                            &item.pneu_pressure_unit().as_code(),
                            &format_args!("{:.2}", item.pneu_pressure_mpa()),
                        ],
                    );
                }
            }
            Message::SetPneuFlowUnit(unit) => {
                if let Some(item) = self.change_selected(true, Change::FlowUnit(unit)) {
                    self.status_msg = self.language.format(
                        "Vazão máxima da fonte de ar: {} {}",
                        &[&item.pins[4], &unit.as_code()],
                    );
                }
            }
            Message::SetPneuFlowValue(raw) => {
                self.change_selected(false, Change::Flow(raw));
            }
            Message::AdjustPneuFlow(delta) => {
                if let Some(item) = self.change_selected(true, Change::FlowAdjust(delta)) {
                    self.status_msg = self.language.format(
                        "Vazão máxima ajustada para {} {} ({} l/min).",
                        &[
                            &item.pins[4],
                            &item.pneu_flow_unit().as_code(),
                            &format_args!("{:.0}", item.pneu_flow_lmin()),
                        ],
                    );
                }
            }
            _ => {}
        }
        iced::Task::none()
    }
}
