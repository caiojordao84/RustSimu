//! Propriedades da peça selecionada.

use super::*;

impl CadeSimuApp {
    pub(super) fn update_properties(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::EditTag(new_tag) => {
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        item.tag = new_tag;
                        self.is_modified = true;
                    }
                }
            }
            Message::EditFunction(new_fn) => {
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        item.function = if new_fn.trim().is_empty() {
                            None
                        } else {
                            Some(new_fn)
                        };
                        self.is_modified = true;
                    }
                }
            }
            Message::EditValue(new_val) => {
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        item.value = new_val;
                        self.is_modified = true;
                    }
                }
            }
            Message::EditPin(pin_idx, val) => {
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        if pin_idx < item.pins.len() {
                            item.pins[pin_idx] = val;
                            self.is_modified = true;
                        }
                    }
                }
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
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        item.qet_type = Some(codigo.clone());
                        item.symbol_id = Some(codigo);
                        // Os nomes dos bornes; as casas 7 e 8 guardam os vínculos elétricos.
                        for pin in item.pins.iter_mut().take(7) {
                            pin.clear();
                        }
                        for (k, nome) in cfg.bornes().into_iter().take(7).enumerate() {
                            item.pins[k] = nome;
                        }
                    }
                    self.doc.sim.invalidate_cache();
                    self.is_modified = true;
                    self.status_msg = self
                        .language
                        .format("Válvula: {}.", &[&cfg.descricao_in(self.language)]);
                }
            }
            Message::ToggleShowTag(v) => {
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        item.show_tag = if v { 1 } else { 0 };
                        self.is_modified = true;
                    }
                }
            }
            Message::ToggleShowValue(v) => {
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        item.show_value = if v { 1 } else { 0 };
                        self.is_modified = true;
                    }
                }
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
            Message::SetDetectorMode(mode_id) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        if matches!(item.tipo, 7500..=7590) && item.tipo != 7551 {
                            let label = match mode_id {
                                1 => "NPN",
                                2 => "2F",
                                _ => "PNP",
                            };
                            item.extra_int1 = mode_id.clamp(0, 2);
                            item.value = label.to_string();
                            self.is_modified = true;
                            self.status_msg = self
                                .language
                                .format("Detector configurado para modo {}.", &[&label]);
                        }
                    }
                }
            }
            Message::SetActuatorValveType(code) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        if matches!(item.tipo, 10500..=10509 | 10550) {
                            let mut cfg = crate::io::parse_native_actuator_config(item);
                            if let Some(vt) = crate::io::NativeValveType::from_code(&code) {
                                cfg.valve_type = vt;
                                crate::io::apply_native_actuator_config(item, &cfg);
                                item.value = vt.as_code().to_string();
                                self.is_modified = true;
                                self.status_msg = self.language.format(
                                    "Válvula do atuador alterada para '{}'.",
                                    &[&self.language.tr(vt.label())],
                                );
                            }
                        }
                    }
                }
            }
            Message::SetActuatorCoilTags(y1, y2) => {
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        if matches!(item.tipo, 10500..=10509 | 10550) {
                            let mut cfg = crate::io::parse_native_actuator_config(item);
                            cfg.coil_advance_tag = y1;
                            cfg.coil_retract_tag = y2;
                            crate::io::apply_native_actuator_config(item, &cfg);
                            self.is_modified = true;
                        }
                    }
                }
            }
            Message::SetActuatorLimitTags(fc0, fc1) => {
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        if matches!(item.tipo, 10500..=10509 | 10550) {
                            let mut cfg = crate::io::parse_native_actuator_config(item);
                            cfg.fc_retracted_tag = fc0;
                            cfg.fc_extended_tag = fc1;
                            crate::io::apply_native_actuator_config(item, &cfg);
                            self.is_modified = true;
                        }
                    }
                }
            }
            Message::AdjustActuatorSpeeds(adv_delta, ret_delta) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        if matches!(item.tipo, 10500..=10509 | 10550) {
                            let mut cfg = crate::io::parse_native_actuator_config(item);
                            let na =
                                (i32::from(cfg.advance_speed_pct) + adv_delta).clamp(10, 100) as u8;
                            let nr =
                                (i32::from(cfg.retract_speed_pct) + ret_delta).clamp(10, 100) as u8;
                            cfg.advance_speed_pct = na;
                            cfg.retract_speed_pct = nr;
                            crate::io::apply_native_actuator_config(item, &cfg);
                            self.is_modified = true;
                        }
                    }
                }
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
            Message::SetLampColor(color_code) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        item.color = color_code;
                        self.is_modified = true;
                        self.status_msg = self
                            .language
                            .format("Cor da lâmpada alterada para código {}.", &[&color_code]);
                    }
                }
            }
            Message::SetPulseDuration(dur) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        item.value = dur;
                        self.is_modified = true;
                    }
                }
            }
            Message::TogglePulsingSignaling(pulsing) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        item.extra_int1 = if pulsing { 1 } else { 0 };
                        if pulsing && item.value.trim().is_empty() {
                            item.value = "0.5".to_string();
                        }
                        self.is_modified = true;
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
            }
            Message::SetCoilPattern(pat) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        match pat {
                            CoilPattern::Standard => {
                                item.tipo = 9000;
                                item.subvariant = 0;
                            }
                            CoilPattern::OnDelay => {
                                item.tipo = 9004;
                                item.subvariant = 0;
                                if item.pins[2].trim().is_empty() {
                                    item.pins[2] = "0".to_string(); // x 1 Seg
                                }
                                if item.pins[3].trim().is_empty() {
                                    item.pins[3] = if item.value.trim().is_empty() {
                                        "3".to_string()
                                    } else {
                                        item.value.clone()
                                    };
                                }
                                item.value = item.pins[3].clone();
                            }
                            CoilPattern::OffDelay => {
                                item.tipo = 9005;
                                item.subvariant = 0;
                                if item.pins[2].trim().is_empty() {
                                    item.pins[2] = "0".to_string(); // x 1 Seg
                                }
                                if item.pins[3].trim().is_empty() {
                                    item.pins[3] = if item.value.trim().is_empty() {
                                        "3".to_string()
                                    } else {
                                        item.value.clone()
                                    };
                                }
                                item.value = item.pins[3].clone();
                            }
                            CoilPattern::Cyclic => {
                                item.tipo = 9004;
                                item.subvariant = 2;
                                if item.pins[2].trim().is_empty() {
                                    item.pins[2] = "0".to_string(); // T_ON mult x 1 Seg
                                }
                                if item.pins[3].trim().is_empty() {
                                    item.pins[3] = if item.value.trim().is_empty() {
                                        "1".to_string()
                                    } else {
                                        item.value.clone()
                                    };
                                }
                                if item.pins[4].trim().is_empty() {
                                    item.pins[4] = "0".to_string(); // T_OFF mult x 1 Seg
                                }
                                if item.pins[5].trim().is_empty() {
                                    item.pins[5] = "1".to_string(); // T_OFF base 1s
                                }
                                item.value = item.pins[3].clone();
                            }
                            CoilPattern::Latching => {
                                item.tipo = 9000;
                                item.subvariant = 1;
                            }
                        }
                        self.is_modified = true;
                        self.status_msg = self.language.format(
                            "Padrão da bobina alterado para '{}'.",
                            &[&self.language.tr(pat.label())],
                        );
                    }
                }
            }
            Message::SetTimerBaseValue(val) => {
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        let mult = crate::sim::timers::timer_scale_multiplier(&item.pins);
                        let base_num = val.trim().parse::<f64>().unwrap_or(1.0);
                        let eff_sec = (base_num * mult.factor()).max(0.01);
                        let formatted_eff = crate::sim::timers::format_timer_seconds(eff_sec);
                        item.pins[3] = formatted_eff.clone();
                        item.value = formatted_eff;
                        self.is_modified = true;
                    }
                }
            }
            Message::SetTimerScaleMultiplier(mult) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        let cur_base =
                            crate::sim::timers::timer_base_value(&item.pins, &item.value);
                        item.pins[2] = mult.code().to_string();
                        let new_eff_sec = (cur_base * mult.factor()).max(0.01);
                        let formatted_eff = crate::sim::timers::format_timer_seconds(new_eff_sec);
                        item.pins[3] = formatted_eff.clone();
                        item.value = formatted_eff;
                        self.is_modified = true;
                        self.status_msg = self.language.format(
                            "Escala do temporizador alterada para '{}'.",
                            &[&self.language.tr(mult.label())],
                        );
                    }
                }
            }
            Message::AdjustTimerPreset(delta) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        let mult = crate::sim::timers::timer_scale_multiplier(&item.pins);
                        let cur_eff = crate::sim::timers::timer_preset_ms(&item.pins, &item.value)
                            as f64
                            / 1000.0;
                        let new_eff = (cur_eff + delta).max(0.01);
                        let formatted_eff = crate::sim::timers::format_timer_seconds(new_eff);
                        item.pins[3] = formatted_eff.clone();
                        item.value = formatted_eff;
                        self.is_modified = true;
                        let base = new_eff / mult.factor();
                        let disp_eff = crate::sim::timers::format_timer_seconds(new_eff);
                        let disp_base = crate::sim::timers::format_timer_seconds(base);
                        self.status_msg = self.language.format(
                            "Temporização ajustada para {}s (Base {}).",
                            &[&disp_eff, &disp_base],
                        );
                    }
                }
            }
            Message::ApplyTimerQuickPreset(target_sec) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        if target_sec < 1.0 {
                            item.pins[2] = crate::sim::timers::TimerScaleMultiplier::X0_1
                                .code()
                                .to_string();
                        } else if target_sec >= 60.0 && (target_sec % 60.0).abs() < 1e-6 {
                            item.pins[2] = crate::sim::timers::TimerScaleMultiplier::X60
                                .code()
                                .to_string();
                        } else if target_sec >= 10.0 && (target_sec % 10.0).abs() < 1e-6 {
                            item.pins[2] = crate::sim::timers::TimerScaleMultiplier::X10
                                .code()
                                .to_string();
                        } else {
                            item.pins[2] = crate::sim::timers::TimerScaleMultiplier::X1
                                .code()
                                .to_string();
                        }
                        let formatted = crate::sim::timers::format_timer_seconds(target_sec);
                        item.pins[3] = formatted.clone();
                        item.value = formatted.clone();
                        self.is_modified = true;
                        self.status_msg = self
                            .language
                            .format("Tempo predefinido de {} s aplicado.", &[&formatted]);
                    }
                }
            }
            Message::SetTimerCyclicOffBaseValue(val) => {
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        let mult = crate::sim::timers::timer_off_scale_multiplier(&item.pins);
                        let base_num = val.trim().parse::<f64>().unwrap_or(1.0);
                        let eff_sec = (base_num * mult.factor()).max(0.01);
                        let formatted_eff = crate::sim::timers::format_timer_seconds(eff_sec);
                        item.pins[5] = formatted_eff;
                        self.is_modified = true;
                    }
                }
            }
            Message::SetTimerCyclicOffMultiplier(mult) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        let cur_base = crate::sim::timers::timer_off_base_value(&item.pins);
                        item.pins[4] = mult.code().to_string();
                        let new_eff_sec = (cur_base * mult.factor()).max(0.01);
                        let formatted_eff = crate::sim::timers::format_timer_seconds(new_eff_sec);
                        item.pins[5] = formatted_eff;
                        self.is_modified = true;
                        self.status_msg = self.language.format(
                            "Escala T_OFF alterada para '{}'.",
                            &[&self.language.tr(mult.label())],
                        );
                    }
                }
            }
            Message::AdjustTimerCyclicOff(delta) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        let cur_eff =
                            crate::sim::timers::timer_off_preset_ms(&item.pins) as f64 / 1000.0;
                        let new_eff = (cur_eff + delta).max(0.01);
                        let formatted_eff = crate::sim::timers::format_timer_seconds(new_eff);
                        item.pins[5] = formatted_eff;
                        self.is_modified = true;
                    }
                }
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
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        item.tag = strip_tag.to_string();
                        self.is_modified = true;
                        self.status_msg = self
                            .language
                            .format("Régua de bornes classificada como '{}'.", &[&strip_tag]);
                    }
                }
            }
            Message::ApplyIecNumberingPreset(preset) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        match preset {
                            "power_3p" => {
                                item.pins[0] = "1".to_string();
                                item.pins[1] = "3".to_string();
                                item.pins[2] = "5".to_string();
                                item.pins[3] = "2".to_string();
                                item.pins[4] = "4".to_string();
                                item.pins[5] = "6".to_string();
                            }
                            "power_3p_phases" => {
                                item.pins[0] = "L1".to_string();
                                item.pins[1] = "L2".to_string();
                                item.pins[2] = "L3".to_string();
                                item.pins[3] = "T1".to_string();
                                item.pins[4] = "T2".to_string();
                                item.pins[5] = "T3".to_string();
                            }
                            "power_1p" => {
                                item.pins[0] = "1".to_string();
                                item.pins[1] = "2".to_string();
                            }
                            "power_1p_phases" => {
                                item.pins[0] = "L1".to_string();
                                item.pins[1] = "T1".to_string();
                            }
                            "aux_no" => {
                                item.pins[0] = "13".to_string();
                                item.pins[1] = "14".to_string();
                            }
                            "aux_nc" => {
                                item.pins[0] = "21".to_string();
                                item.pins[1] = "22".to_string();
                            }
                            "thermal" => {
                                item.pins[0] = "95".to_string();
                                item.pins[1] = "96".to_string();
                                item.pins[2] = "97".to_string();
                                item.pins[3] = "98".to_string();
                            }
                            "coil" => {
                                item.pins[0] = "A1".to_string();
                                item.pins[1] = "A2".to_string();
                            }
                            "lamp" => {
                                item.pins[0] = "X1".to_string();
                                item.pins[1] = "X2".to_string();
                            }
                            _ => {}
                        }
                        self.is_modified = true;
                        self.status_msg = self
                            .language
                            .format("Padrão IEC '{}' aplicado.", &[&preset]);
                    }
                }
            }
            Message::SelectPinSequence(digit) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        if let Some(sym) = find_symbol(item.tipo) {
                            if let Some(kind) = detect_contact_kind(item.tipo, &sym.pins) {
                                let new_pins = kind.generate_pins(digit);
                                for (idx, p_val) in new_pins.into_iter().enumerate() {
                                    if idx < item.pins.len() {
                                        item.pins[idx] = p_val;
                                    }
                                }
                                self.is_modified = true;
                                self.status_msg = self.language.format("Sequência {} aplicada aos bornes do componente '{}' (Tag: {}).", &[&digit, &self.language.tr(sym.name), &item.tag]);
                            }
                        }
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
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        item.trailing_str = txt;
                        item.sync_text_bounds();
                        self.is_modified = true;
                    }
                }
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
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self
                        .doc
                        .items
                        .iter_mut()
                        .find(|i| i.id == id && i.tipo == 8)
                    {
                        item.set_text_world_height(world_h);
                        item.sync_text_bounds();
                        self.is_modified = true;
                    }
                }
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
            Message::SetPneuPressureUnit(new_unit) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        let mpa = item.pneu_pressure_mpa();
                        let converted = new_unit.from_mpa(mpa).clamp(0.0, new_unit.max_value());
                        item.pins[1] = new_unit.as_code().to_string();
                        item.pins[2] = new_unit.format_value(converted);
                        self.is_modified = true;
                        self.status_msg = self.language.format(
                            "Pressão operacional da fonte de ar: {} {}",
                            &[&item.pins[2], &new_unit.as_code()],
                        );
                    }
                }
            }
            Message::SetPneuPressureValue(raw) => {
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        let unit = item.pneu_pressure_unit();
                        if item.pins[1].trim().is_empty() {
                            item.pins[1] = unit.as_code().to_string();
                        }
                        item.pins[2] = raw;
                        self.is_modified = true;
                    }
                }
            }
            Message::AdjustPneuPressure(delta) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        let unit = item.pneu_pressure_unit();
                        let next_val =
                            (item.pneu_pressure_value() + delta).clamp(0.0, unit.max_value());
                        item.pins[1] = unit.as_code().to_string();
                        item.pins[2] = unit.format_value(next_val);
                        self.is_modified = true;
                        self.status_msg = self.language.format(
                            "Pressão operacional ajustada para {} {} ({} MPa).",
                            &[
                                &item.pins[2],
                                &unit.as_code(),
                                &format_args!("{:.2}", unit.to_mpa(next_val)),
                            ],
                        );
                    }
                }
            }
            Message::SetPneuFlowUnit(new_unit) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        let lmin = item.pneu_flow_lmin();
                        let converted = new_unit.from_lmin(lmin).clamp(0.0, new_unit.max_value());
                        item.pins[3] = new_unit.as_code().to_string();
                        item.pins[4] = new_unit.format_value(converted);
                        self.is_modified = true;
                        self.status_msg = self.language.format(
                            "Vazão máxima da fonte de ar: {} {}",
                            &[&item.pins[4], &new_unit.as_code()],
                        );
                    }
                }
            }
            Message::SetPneuFlowValue(raw) => {
                if let Some(id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        let unit = item.pneu_flow_unit();
                        if item.pins[3].trim().is_empty() {
                            item.pins[3] = unit.as_code().to_string();
                        }
                        item.pins[4] = raw;
                        self.is_modified = true;
                    }
                }
            }
            Message::AdjustPneuFlow(delta) => {
                if let Some(id) = self.selected_id {
                    self.push_undo();
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        let unit = item.pneu_flow_unit();
                        let next_val =
                            (item.pneu_flow_value() + delta).clamp(0.0, unit.max_value());
                        item.pins[3] = unit.as_code().to_string();
                        item.pins[4] = unit.format_value(next_val);
                        self.is_modified = true;
                        self.status_msg = self.language.format(
                            "Vazão máxima ajustada para {} {} ({} l/min).",
                            &[
                                &item.pins[4],
                                &unit.as_code(),
                                &format_args!("{:.0}", unit.to_lmin(next_val)),
                            ],
                        );
                    }
                }
            }
            _ => {}
        }
        iced::Task::none()
    }
}
