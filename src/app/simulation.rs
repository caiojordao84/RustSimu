//! Arranque, passo e interação com a simulação.

use super::*;

impl CadeSimuApp {
    pub(super) fn run_sim_step(&mut self, dt_ms: u64) {
        if self.sim_all_pages && self.pages.len() > 1 {
            if self.active_page_index < self.pages.len() {
                self.pages[self.active_page_index].doc = self.doc.clone();
            }
            crate::sim::step_simulation_pages(&mut self.pages, dt_ms);
            if let Some(active_page) = self.pages.get(self.active_page_index) {
                self.doc.sim = active_page.doc.sim.clone();
            }
        } else {
            step_simulation(&mut self.doc, dt_ms);
            if self.active_page_index < self.pages.len() {
                self.pages[self.active_page_index].doc.sim = self.doc.sim.clone();
            }
        }
    }

    /// Folhas cujos comandos se podem acionar: todas, ou só a aberta quando a
    /// simulação está restrita a ela.
    pub fn sim_command_pages(&self) -> Vec<usize> {
        if self.sim_all_pages && self.pages.len() > 1 {
            (0..self.pages.len()).collect()
        } else {
            vec![self.active_page_index]
        }
    }

    /// Documento de uma folha. O da folha aberta é `self.doc`; a cópia em
    /// `pages` pode estar atrasada.
    pub fn page_doc(&self, page: usize) -> Option<&SchematicDocument> {
        if page == self.active_page_index {
            Some(&self.doc)
        } else {
            self.pages.get(page).map(|p| &p.doc)
        }
    }

    fn page_doc_mut(&mut self, page: usize) -> Option<&mut SchematicDocument> {
        if page == self.active_page_index {
            Some(&mut self.doc)
        } else {
            self.pages.get_mut(page).map(|p| &mut p.doc)
        }
    }

    fn sim_item_label(&self, item: &SchematicItem, fallback: &'static str) -> String {
        find_symbol(item.tipo)
            .map(|s| self.language.tr(s.name))
            .or_else(|| {
                item.qet_type
                    .as_deref()
                    .map(|s| s.split('/').next_back().unwrap_or(s))
            })
            .unwrap_or(self.language.tr(fallback))
            .to_string()
    }

    /// Aciona uma peça da folha `page` e recalcula o circuito.
    pub(super) fn sim_press(&mut self, page: usize, id: i32) {
        // A janela do variador só existe para as peças da folha aberta.
        if page == self.active_page_index {
            if let Some(clicked) = self.doc.items.iter().find(|i| i.id == id) {
                if matches!(clicked.tipo, 1054..=1061 | 1063) {
                    let target_id = if matches!(clicked.tipo, 1056 | 1061 | 1063) {
                        let t = clicked.tag.trim();
                        self.doc
                            .items
                            .iter()
                            .find(|o| {
                                matches!(o.tipo, 1054 | 1055 | 1057..=1060)
                                    && !t.is_empty()
                                    && o.tag.trim().eq_ignore_ascii_case(t)
                            })
                            .map(|o| o.id)
                            .unwrap_or(id)
                    } else {
                        id
                    };
                    self.active_drive_popup_id = Some(target_id);
                }
            }
        }
        let Some(doc) = self.page_doc_mut(page) else {
            return;
        };
        press_component_on_sim(doc, id);
        self.run_sim_step(0);
        let Some((doc, item)) = self
            .page_doc(page)
            .and_then(|d| d.items.iter().find(|i| i.id == id).map(|i| (d, i)))
        else {
            return;
        };
        let label = self.sim_item_label(item, "Item");
        self.status_msg = if crate::sim::is_item_momentary(item) {
            self.language.format(
                "Simulação: '{}' ({}) -> PRESSIONADO (solte o mouse para retornar)",
                &[&item.tag, &label],
            )
        } else {
            let state = if doc.sim_fault(item.id) {
                "DESARMADO POR CURTO-CIRCUITO (TRIP)"
            } else if doc.sim_latched(item.id) {
                "ACIONADO / FECHADO"
            } else {
                "REARME / REPOUSO"
            };
            self.language.format(
                "Simulação: '{}' ({}) -> {}",
                &[&item.tag, &label, &self.language.tr(state)],
            )
        };
    }

    /// Solta um botão da folha `page`; as outras peças ficam como estão.
    pub(super) fn sim_release(&mut self, page: usize, id: i32) {
        let Some((tag, label)) = self
            .page_doc(page)
            .and_then(|d| d.items.iter().find(|i| i.id == id))
            .filter(|i| crate::sim::is_item_momentary(i))
            .map(|i| (i.tag.clone(), self.sim_item_label(i, "Botão")))
        else {
            return;
        };
        if let Some(doc) = self.page_doc_mut(page) {
            release_component_on_sim(doc, id);
        }
        self.run_sim_step(0);
        self.status_msg = self.language.format(
            "Simulação: '{}' ({}) -> SOLTO (retornou ao estado original)",
            &[&tag, &label],
        );
    }

    pub(super) fn update_simulation(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::SimStartStop => {
                let next = if self.sim_running {
                    Message::StopSimulation
                } else {
                    Message::ToggleSimulation
                };
                return self.update_simulation(next);
            }
            Message::SimPressOnPage { page, id } if self.sim_running => self.sim_press(page, id),
            Message::SimReleaseOnPage { page, id } if self.sim_running => {
                self.sim_release(page, id)
            }
            Message::ToggleSimulation => {
                self.sim_running = !self.sim_running;
                self.sim_paused = false;
                if self.sim_running {
                    self.tool = EditorTool::Select;
                    self.selected_id = None;
                    self.run_sim_step(0);
                    self.status_msg =
                        self.language.tr("Simulação ativa. Clique nos botões e interruptores para acioná-los. F5 para parar.")
                            .to_string();
                } else {
                    self.status_msg = self.language.tr("Simulação pausada.").to_string();
                }
            }
            Message::PauseSimulation => {
                if !self.sim_running {
                    self.sim_running = true;
                    self.sim_paused = true;
                    self.tool = EditorTool::Select;
                    self.selected_id = None;
                    self.run_sim_step(0);
                    self.status_msg = self
                        .language
                        .tr("Simulação iniciada em modo pausado.")
                        .to_string();
                } else {
                    self.sim_paused = !self.sim_paused;
                    self.status_msg = if self.sim_paused {
                        self.language.tr("Simulação pausada.").to_string()
                    } else {
                        self.language.tr("Simulação retomada.").to_string()
                    };
                }
            }
            Message::StepSimulation => {
                if !self.sim_running {
                    self.sim_running = true;
                    self.tool = EditorTool::Select;
                    self.selected_id = None;
                }
                self.sim_paused = true;
                let dt = self.doc.settings.sim_tick_period_ms();
                self.run_sim_step(dt);
                self.status_msg = self
                    .language
                    .format("Passo de simulação avançado ({} ms).", &[&dt]);
            }
            Message::StopSimulation => {
                self.sim_running = false;
                self.sim_paused = false;
                self.active_drive_popup_id = None;
                self.doc.reset_simulation_state();
                for page in &mut self.pages {
                    page.doc.reset_simulation_state();
                }
                self.status_msg = self
                    .language
                    .tr("Simulação parada e estados reiniciados.")
                    .to_string();
            }
            Message::SimTick if self.sim_running && !self.sim_paused => {
                let dt = self.doc.settings.sim_tick_period_ms();
                self.run_sim_step(dt);
            }
            Message::SetSimAllPages(enabled) => {
                self.sim_all_pages = enabled;
                self.status_msg = if enabled {
                    self.language
                        .tr("Simulação multipágina ativada.")
                        .to_string()
                } else {
                    self.language
                        .tr("Simulação restrita à folha atual.")
                        .to_string()
                };
            }
            Message::TriggerRcdTest(item_id)
                if self.sim_running && crate::sim::trigger_rcd_test(&mut self.doc, item_id) =>
            {
                self.run_sim_step(0);
                self.status_msg = self
                    .language
                    .tr("Teste diferencial (T) acionado: DR desarmado.")
                    .to_string();
            }
            Message::TriggerPopOvervoltage(item_id)
                if self.sim_running
                    && crate::sim::trigger_pop_overvoltage(&mut self.doc, item_id) =>
            {
                self.run_sim_step(0);
                self.status_msg = self
                    .language
                    .tr("Sobretensão POP acionada: proteção IGA+POP aberta.")
                    .to_string();
            }
            Message::SetDriveSetpoint { item_id, tenths } => {
                crate::sim::set_drive_setpoint(&mut self.doc, item_id, tenths);
                if self.sim_running {
                    self.run_sim_step(0);
                }
            }
            Message::ToggleDriveRun { item_id, mode } => {
                crate::sim::set_drive_direction(&mut self.doc, item_id, mode);
                if self.sim_running {
                    self.run_sim_step(0);
                }
            }
            Message::CloseDrivePopup => {
                self.active_drive_popup_id = None;
            }
            _ => {}
        }
        iced::Task::none()
    }
}
