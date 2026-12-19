//! Painéis, menus, zoom e eventos da folha de desenho.

use super::*;

impl CadeSimuApp {
    /// Grava o idioma e as cores dos condutores nas preferências; um erro só se mostra na barra.
    fn save_preferences(&mut self) {
        // Instâncias criadas em memória não escrevem no perfil do utilizador.
        if !self.persist_preferences {
            return;
        }
        let prefs = crate::prefs::Preferences {
            language: self.language,
            wire_colors: self.wire_colors,
        };
        if let Err(e) = prefs.save() {
            self.status_msg = self.language.format(
                "Não foi possível salvar as preferências: {}",
                &[&e.text_in(self.language)],
            );
        }
    }

    pub(super) fn update_view_layout(&mut self, message: Message) -> iced::Task<Message> {
        match message {
            Message::SetWireThickness(th) => {
                let clamped = th.clamp(1, 4);
                self.doc.settings.line_thickness = clamped;
                if let Some(sel_id) = self.selected_id {
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == sel_id) {
                        if item.is_wire() {
                            item.extra_int1 = clamped;
                        }
                    }
                }
                self.is_modified = true;
                self.status_msg = self
                    .language
                    .format("Espessura de cabo ajustada para nível {}.", &[&clamped]);
            }
            Message::SelectTool(tool) => {
                self.wire_anchor = None;
                self.wire_run.clear();
                if self.sim_running && !matches!(tool, EditorTool::Select | EditorTool::Pan) {
                    self.sim_running = false;
                    self.doc.reset_simulation_state();
                    self.status_msg = self
                        .language
                        .tr("Simulação encerrada para edição.")
                        .to_string();
                }
                self.tool = tool;
                match self.tool {
                    EditorTool::Select => {
                        self.status_msg =
                            self.language.tr("Modo Seleção: clique para selecionar ou arraste para seleção múltipla.")
                                .to_string();
                    }
                    EditorTool::Pan => {
                        self.status_msg = self
                            .language
                            .tr("Modo Mover. Arraste para deslocar a folha.")
                            .to_string();
                    }
                    EditorTool::DrawWire3Phase {
                        horizontal,
                        with_neutral,
                    } => {
                        let kind = if with_neutral {
                            self.language.tr("Trifásico + Neutro")
                        } else {
                            self.language.tr("Trifásico")
                        };
                        let ori = if horizontal { "Horizontal" } else { "Vertical" };
                        self.status_msg = self.language.format(
                            "Modo Cabo {} ({}): clique inicial e clique final.",
                            &[&kind, &ori],
                        );
                    }
                    EditorTool::ZoomWindow => {
                        self.status_msg = self
                            .language
                            .tr("Zoom Janela: arraste um retângulo sobre a área a ampliar.")
                            .to_string();
                    }
                    EditorTool::FillBucket => {
                        self.status_msg =
                            self.language.tr("Balde de Preenchimento: clique em um retângulo ou elipse para preencher cor.")
                                .to_string();
                    }
                    _ => {}
                }
            }
            Message::ToggleGrid(v) => {
                self.show_grid = v;
            }
            Message::ZoomIn => {
                self.push_zoom_history();
                self.zoom = (self.zoom * 1.15).clamp(0.4, 8.0);
            }
            Message::ZoomOut => {
                self.push_zoom_history();
                self.zoom = (self.zoom / 1.15).clamp(0.4, 8.0);
            }
            Message::ZoomReset => {
                self.push_zoom_history();
                self.zoom = if self.qet_project.is_some() {
                    1.05
                } else {
                    3.2
                };
                self.pan = Vector::new(35.0, 20.0);
            }
            Message::ZoomFit => {
                self.push_zoom_history();
                let (sheet_w, sheet_h) = crate::xref::sheet_dimensions(&self.doc);
                let left_w = if self.focus_canvas {
                    0.0
                } else if self.left_dock_collapsed {
                    28.0
                } else {
                    self.layout.left_width
                };
                let right_w = if self.focus_canvas {
                    0.0
                } else if self.right_dock_collapsed {
                    28.0
                } else {
                    self.layout.right_width
                };
                let avail_w = (self.layout.window_w - left_w - right_w - 40.0).max(240.0);
                let avail_h = 620.0_f32;
                let zx = avail_w / sheet_w.max(100.0);
                let zy = avail_h / sheet_h.max(100.0);
                self.zoom = zx.min(zy).clamp(0.6, 6.0);
                self.pan = Vector::new((avail_w - sheet_w * self.zoom) * 0.5 + 20.0, 20.0);
                self.status_msg = self
                    .language
                    .tr("Zoom ajustado às dimensões da folha.")
                    .to_string();
            }
            Message::ZoomPrevious => {
                if self.apply_zoom_previous() {
                    self.status_msg = self.language.tr("Zoom anterior restaurado.").to_string();
                } else {
                    self.status_msg = self
                        .language
                        .tr("Nenhum histórico de zoom anterior.")
                        .to_string();
                }
            }
            Message::SetLanguage(lang) => {
                self.language = lang;
                self.open_menu = None;
                self.open_submenu = None;
                self.status_msg = self
                    .language
                    .format("Idioma selecionado: {}", &[&lang.label()]);
                self.save_preferences();
            }
            Message::SetActiveFillColor(col) => {
                self.active_fill_color = col;
                self.status_msg = self.language.format(
                    "Cor do balde definida para #{}.",
                    &[&format_args!("{:06X}", col & 0xFFFFFF)],
                );
            }
            Message::CenterOnCursor => {
                let (tx, ty) = if self.cursor_world != (0, 0) {
                    (self.cursor_world.0 as f32, self.cursor_world.1 as f32)
                } else if let Some(sel) = self
                    .selected_id
                    .and_then(|id| self.doc.items.iter().find(|i| i.id == id))
                {
                    (sel.x1 as f32, sel.y1 as f32)
                } else {
                    let (sw, sh) = crate::xref::sheet_dimensions(&self.doc);
                    (sw * 0.5, sh * 0.5)
                };
                let left_w = if self.focus_canvas {
                    0.0
                } else if self.left_dock_collapsed {
                    28.0
                } else {
                    self.layout.left_width
                };
                let right_w = if self.focus_canvas {
                    0.0
                } else if self.right_dock_collapsed {
                    28.0
                } else {
                    self.layout.right_width
                };
                let cx_px = ((self.layout.window_w - left_w - right_w) * 0.5).max(160.0);
                let cy_px = 320.0;
                self.pan = Vector::new(cx_px - tx * self.zoom, cy_px - ty * self.zoom);
                self.status_msg = self.language.format(
                    "Visualização centralizada em ({}, {}).",
                    &[&format_args!("{:.0}", tx), &format_args!("{:.0}", ty)],
                );
            }
            Message::Canvas(cmsg) => match cmsg {
                CanvasMessage::SelectItem(sel) => {
                    self.select_single(sel);
                }
                CanvasMessage::ToggleItemSelection(id) => {
                    self.toggle_selection(id);
                }
                CanvasMessage::SelectItems { ids, additive } => {
                    self.select_multiple(ids, additive);
                    let count = self.selected_ids.len();
                    if count > 1 {
                        self.status_msg = self
                            .language
                            .format("{} elementos selecionados.", &[&count]);
                    }
                }
                CanvasMessage::EditItemTag(id) => {
                    self.select_single(Some(id));
                    self.right_dock_collapsed = false;
                    self.prop_tab = 0;
                    return iced::widget::text_input::focus(iced::widget::text_input::Id::new(
                        crate::ui::properties::TAG_INPUT_ID,
                    ));
                }
                CanvasMessage::ContextMenu { id, at } => {
                    if let Some(id) = id {
                        let selected =
                            self.selected_id == Some(id) || self.selected_ids.contains(&id);
                        if !selected {
                            self.select_single(Some(id));
                        }
                    }
                    self.open_menu = None;
                    self.context_menu = Some((id, at));
                }
                CanvasMessage::DuplicateForDrag(id) => {
                    let selected = self.selected_id == Some(id) || self.selected_ids.contains(&id);
                    if !selected {
                        self.select_single(Some(id));
                    }
                    let pairs = self.duplicate_selection(0);
                    self.drag_copy_map = pairs.into_iter().collect();
                    self.status_msg = self
                        .language
                        .tr("Solte a cópia no local desejado.")
                        .to_string();
                }
                CanvasMessage::MoveItem { id, x1, y1 } => {
                    let id = self.drag_copy_map.get(&id).copied().unwrap_or(id);
                    let old_pos = self
                        .doc
                        .items
                        .iter()
                        .find(|i| i.id == id)
                        .map(|i| (i.x1, i.y1));
                    if let Some((ox, oy)) = old_pos {
                        let (dx, dy) = (x1 - ox, y1 - oy);
                        if dx != 0 || dy != 0 {
                            if self.drag_undo_snapshot.is_none() {
                                self.drag_undo_snapshot = Some(self.doc.clone());
                                self.drag_attachments = None;
                            }
                            let moved = if self.selected_ids.contains(&id) {
                                self.selected_ids.clone()
                            } else {
                                HashSet::from([id])
                            };
                            self.translate_connected(moved, dx, dy);
                        }
                    }
                }
                CanvasMessage::EndMoveItem { id: _ } => {
                    if !self.drag_copy_map.is_empty() {
                        // A cópia já guardou o seu passo de desfazer.
                        self.drag_copy_map.clear();
                        self.drag_undo_snapshot = None;
                    }
                    self.commit_drag_undo();
                }
                CanvasMessage::PlaceComponent { tipo, x, y } => {
                    self.last_placed_sym = Some(tipo);
                    self.dragging_symbol = None;
                    self.tool = EditorTool::Select;
                    if let Some(sym) = find_symbol(tipo) {
                        self.push_undo();
                        let new_id = self.doc.next_id();
                        let mut item = sym.instantiate(new_id, x, y, self.placement_orientation);
                        let role = classify_apparatus_role(item.tipo);

                        if role.is_independent_apparatus() {
                            // Aparelhos primários (bobinas, disjuntores, botões, motores, sinaleiros...)
                            // recebem tag sequencial automática entre elementos do mesmo tipo: -KM1, -KM2, -S1, -S2, etc.
                            let prefix = if sym.default_tag.is_empty() {
                                "-K"
                            } else {
                                sym.default_tag
                            };
                            item.tag = next_sequential_tag_for_role(&self.doc.items, role, prefix);
                        } else if role.is_subordinate_contact() {
                            // Contatos subordinados (contatores de força, contatos auxiliares NA/NF, temporizados, térmicos)
                            // Devem se vincular ao aparelho pai correspondente existente no esquema, se houver
                            if let Some(parent_role) = role.required_parent_role() {
                                let parent_item = self.doc.items.iter().rfind(|i| {
                                    classify_apparatus_role(i.tipo) == parent_role
                                        && !i.tag.trim().is_empty()
                                });
                                if let Some(parent) = parent_item {
                                    item.tag = parent.tag.clone();
                                } else if !sym.default_tag.is_empty() {
                                    item.tag = format!("{}1", sym.default_tag.trim());
                                }
                            }

                            // Para contatos auxiliares NA/NF com numeração sequencial de bornes IEC:
                            if let Some(kind) = detect_contact_kind(item.tipo, &sym.pins) {
                                let occupied = find_occupied_sequences_for_tag(
                                    &self.doc.items,
                                    &item.tag,
                                    None,
                                );
                                if !occupied.is_empty() {
                                    let next_seq =
                                        (1..=9).find(|d| !occupied.contains(d)).unwrap_or(1);
                                    let new_pins = kind.generate_pins(next_seq);
                                    for (idx, p_val) in new_pins.into_iter().enumerate() {
                                        if idx < item.pins.len() {
                                            item.pins[idx] = p_val;
                                        }
                                    }
                                }
                            }
                        }

                        // Autoconectar terminais alinhados (padrão ativado)
                        if self.auto_connect {
                            let pins = sym.world_pins(&item);
                            for (_, _, (px, py)) in pins {
                                let hits_wire = self.doc.items.iter().any(|other| {
                                    if other.is_wire() {
                                        (other.x1 == px && other.y1 == py)
                                            || (other.x2 == px && other.y2 == py)
                                    } else {
                                        false
                                    }
                                });
                                if hits_wire {
                                    let junc_id = self.doc.next_id();
                                    self.doc
                                        .items
                                        .push(crate::model::SchematicItem::new_junction(
                                            junc_id, px, py,
                                        ));
                                }
                            }
                        }

                        self.doc.items.push(item);
                        self.selected_id = Some(new_id);
                        self.is_modified = true;
                        self.status_msg = self.language.format(
                            "Inserido '{}' em ({}, {}).",
                            &[&self.language.tr(sym.name), &x, &y],
                        );
                    }
                }
                CanvasMessage::PlaceCanonicalComponent { symbol_id, x, y } => {
                    self.dragging_canonical_id = None;
                    self.tool = EditorTool::Select;
                    // FluidSIM v1: symbol_id é a classe (PVWM8, PAL1, …).
                    if crate::pneu::valvula::e_configuravel(&symbol_id) {
                        self.place_configurable_valve(&symbol_id, x, y);
                    } else if let Some(concept) = crate::dictionary::global_concept_dictionary()
                        .get_by_fluidsim_class(&symbol_id)
                    {
                        crate::pneu::palette::ensure_svg_registrados();
                        self.push_undo();
                        let new_id = self.doc.next_id();
                        let prefix = concept.default_tag_prefix.as_str();
                        let count = self
                            .doc
                            .items
                            .iter()
                            .filter(|i| i.tag.starts_with(prefix))
                            .count()
                            + 1;
                        let tag = format!("{prefix}{count}");
                        let mut pins: [String; 9] = Default::default();
                        for (idx, p) in concept.canonical_pins.iter().take(9).enumerate() {
                            pins[idx] = p.clone();
                        }
                        // As peças de comando elétrico do FluidSIM têm equivalente nativo, que é
                        // o que o simulador elétrico conhece.
                        let native = concept.cade_tipo;
                        let value = crate::pneu::valor_inicial(&symbol_id);
                        let item = SchematicItem {
                            id: new_id,
                            tipo: native.unwrap_or(20000),
                            tag,
                            value: value.to_string(),
                            pins,
                            pin_visibility: [1; 9],
                            x1: x,
                            y1: y,
                            x2: x,
                            y2: y,
                            aux_coords: [0; 4],
                            color: 0,
                            orientation: self.placement_orientation,
                            subvariant: 0,
                            show_tag: 1,
                            show_value: 0,
                            extra_int1: 0,
                            extra_int2: 0,
                            trailing_str: String::new(),
                            qet_type: native.is_none().then(|| symbol_id.clone()),
                            qet_uuid: None,
                            symbol_id: native.is_none().then(|| symbol_id.clone()),
                            symbol_state: Some('0'),
                            group_id: None,
                            function: None,
                            concept_id: Some(concept.concept_id.clone()),
                        };
                        self.doc.items.push(item);
                        self.selected_id = Some(new_id);
                        self.is_modified = true;
                        self.status_msg = self.language.format(
                            "'{}' inserido em ({}, {}).",
                            &[&self.language.tr(&concept.name_pt), &x, &y],
                        );
                    } else if let Some(dict) = crate::canonical::global_dictionary() {
                        if let Some(el) = dict.get_by_id(&symbol_id) {
                            self.push_undo();
                            let new_id = self.doc.next_id();
                            let native_tipo = if el.family == "cade_native" {
                                el.slug
                                    .split('_')
                                    .next()
                                    .and_then(|p| p.parse::<i32>().ok())
                                    .unwrap_or(0)
                            } else {
                                0
                            };

                            let prefix = crate::pneu::qet_hidraulico::prefixo_tag(&el.slug)
                                .unwrap_or_else(|| el.kind.default_tag_prefix());

                            let count = self
                                .doc
                                .items
                                .iter()
                                .filter(|i| i.tag.starts_with(prefix))
                                .count()
                                + 1;
                            let tag = format!("{}{}", prefix, count);

                            let mut pins: [String; 9] = Default::default();
                            for (idx, term) in el.terminals.iter().take(9).enumerate() {
                                pins[idx] = term.name.clone();
                            }

                            let mut item = SchematicItem {
                                id: new_id,
                                tipo: native_tipo,
                                tag,
                                value: String::new(),
                                pins,
                                pin_visibility: [1; 9],
                                x1: x,
                                y1: y,
                                x2: 0,
                                y2: 0,
                                aux_coords: [0, 0, 0, 0],
                                color: 0,
                                orientation: self.placement_orientation,
                                subvariant: 0,
                                show_tag: 1,
                                show_value: 0,
                                extra_int1: 0,
                                extra_int2: 0,
                                trailing_str: String::new(),
                                qet_type: Some(el.slug.clone()),
                                qet_uuid: None,
                                symbol_id: Some(el.id.clone()),
                                symbol_state: Some('0'),
                                group_id: None,
                                function: None,
                                concept_id: None,
                            };
                            if let Some(part) = crate::sim::fluids::fluidsim_class_of(&item)
                                .and_then(|c| crate::pneu::hidraulica::peca_da_classe(&c))
                            {
                                item.value = part.valor_inicial.into();
                            }
                            let dict = crate::dictionary::global_concept_dictionary();
                            item.concept_id = dict
                                .resolve_item(&item)
                                .or_else(|| {
                                    dict.resolve_external_qet(
                                        &el.slug,
                                        Some(&el.name_en),
                                        &item.pins,
                                    )
                                })
                                .map(|r| r.concept.concept_id.clone());

                            self.doc.items.push(item);
                            self.selected_id = Some(new_id);
                            self.is_modified = true;
                            self.status_msg = self.language.format(
                                "Símbolo '{}' ({}) inserido em ({}, {}).",
                                &[&self.language.qet_name(el), &el.id, &x, &y],
                            );
                        }
                    }
                }
                CanvasMessage::WireClick { tipo, x, y } => {
                    self.wire_click(tipo, x, y);
                }
                CanvasMessage::AddWire {
                    tipo,
                    x1,
                    y1,
                    x2,
                    y2,
                } => {
                    self.push_undo();
                    let new_id = self.doc.next_id();
                    let mut wire = SchematicItem::new_wire(new_id, tipo, x1, y1, x2, y2);
                    if self.doc.settings.auto_number != 0 {
                        let used: std::collections::HashSet<u32> = self
                            .doc
                            .items
                            .iter()
                            .filter(|i| i.is_wire())
                            .filter_map(|i| i.tag.trim().parse::<u32>().ok())
                            .collect();
                        let next_num = (1..).find(|n| !used.contains(n)).unwrap_or(1);
                        wire.tag = next_num.to_string();
                        wire.show_tag = 1;
                    }
                    self.doc.items.push(wire);
                    self.is_modified = true;
                    self.status_msg = self.language.format(
                        "Cabo traçado de ({}, {}) a ({}, {}).",
                        &[&x1, &y1, &x2, &y2],
                    );
                }
                CanvasMessage::AddWire3Phase {
                    horizontal,
                    with_neutral,
                    x1,
                    y1,
                    x2,
                    y2,
                } => {
                    self.push_undo();
                    let count = if with_neutral { 4 } else { 3 };
                    let step = crate::model::GRID_MODULE_UNITS as i32;
                    let mut used: std::collections::HashSet<u32> = self
                        .doc
                        .items
                        .iter()
                        .filter(|i| i.is_wire())
                        .filter_map(|i| i.tag.trim().parse::<u32>().ok())
                        .collect();
                    for idx in 0..count {
                        let (dx, dy) = if horizontal {
                            (0, idx * step)
                        } else {
                            (idx * step, 0)
                        };
                        let tipo = if with_neutral && idx == 3 { 4009 } else { 4000 };
                        let new_id = self.doc.next_id();
                        let mut wire = SchematicItem::new_wire(
                            new_id,
                            tipo,
                            x1 + dx,
                            y1 + dy,
                            x2 + dx,
                            y2 + dy,
                        );
                        if self.doc.settings.auto_number != 0 {
                            let next_num = (1..).find(|n| !used.contains(n)).unwrap_or(1);
                            used.insert(next_num);
                            wire.tag = next_num.to_string();
                            wire.show_tag = 1;
                        }
                        self.doc.items.push(wire);
                    }
                    self.is_modified = true;
                    let kind = if with_neutral {
                        self.language.tr("3F+N")
                    } else {
                        self.language.tr("3F")
                    };
                    self.status_msg = self.language.format(
                        "Barramento {} traçado de ({}, {}) a ({}, {}).",
                        &[&kind, &x1, &y1, &x2, &y2],
                    );
                }
                CanvasMessage::AddJunction { x, y } => {
                    self.push_undo();
                    let new_id = self.doc.next_id();
                    self.doc
                        .items
                        .push(SchematicItem::new_junction(new_id, x, y));
                    self.is_modified = true;
                    self.status_msg = self
                        .language
                        .format("Conexão (nó) adicionada em ({}, {}).", &[&x, &y]);
                }
                CanvasMessage::AddGraphicItem {
                    tipo,
                    subvariant,
                    x1,
                    y1,
                    x2,
                    y2,
                } => {
                    self.push_undo();
                    let new_id = self.doc.next_id();
                    let (nx1, ny1, nx2, ny2) = if tipo == 8 {
                        (x1.min(x2), y1.min(y2), x1.max(x2), y1.max(y2))
                    } else {
                        (x1, y1, x2, y2)
                    };
                    let mut item = SchematicItem::new_graphic(new_id, tipo, nx1, ny1, nx2, ny2);
                    item.subvariant = subvariant;
                    if tipo == 8 {
                        item.orientation = self.placement_orientation.rem_euclid(4);
                        item.trailing_str = if subvariant == 1 {
                            self.language.tr("Campo de texto").to_string()
                        } else {
                            self.language.tr("Texto").to_string()
                        };
                        item.sync_text_bounds();
                    } else if tipo == 10 {
                        item.aux_coords[0] = 0;
                        item.aux_coords[1] = 90;
                    }
                    self.doc.items.push(item);
                    self.select_single(Some(new_id));
                    if tipo == 8 {
                        self.tool = EditorTool::Select;
                        self.prop_tab = 0;
                        self.open_text_editor_modal(new_id, true);
                    }
                    self.is_modified = true;
                    let kind_name = match (tipo, subvariant) {
                        (8, 1) => self.language.tr("Campo de texto"),
                        (8, _) => self.language.tr("Texto em uma linha"),
                        (1, _) => self.language.tr("Linha Gráfica"),
                        (2, _) => self.language.tr("Retângulo"),
                        (3, _) => self.language.tr("Círculo / Elipse"),
                        (4, _) => self.language.tr("Retângulo Preenchido"),
                        (5, _) => self.language.tr("Elipse Preenchida"),
                        (9, _) => self.language.tr("Imagem"),
                        (10, _) => self.language.tr("Arco"),
                        _ => self.language.tr("Objeto Gráfico"),
                    };
                    self.status_msg = self
                        .language
                        .format("{} inserido em ({}, {}).", &[&kind_name, &nx1, &ny1]);
                }
                CanvasMessage::EditTextItem(id) => {
                    self.select_single(Some(id));
                    self.prop_tab = 0;
                    self.open_text_editor_modal(id, false);
                    self.status_msg = self.language.format("Editando texto #{}.", &[&id]);
                }
                CanvasMessage::ResizeGraphicHandle { id, handle, x, y } => {
                    if self.drag_undo_snapshot.is_none() {
                        self.drag_undo_snapshot = Some(self.doc.clone());
                    }
                    // Ponta de fio: os fios e o nó que estavam nessa ponta vão com ela.
                    if let Some(w) = self.doc.items.iter().find(|i| i.id == id && i.is_wire()) {
                        let old_pt = if handle == 0 {
                            (w.x1, w.y1)
                        } else {
                            (w.x2, w.y2)
                        };
                        for other in self.doc.items.iter_mut().filter(|i| i.id != id) {
                            if other.is_wire() {
                                if (other.x1, other.y1) == old_pt {
                                    (other.x1, other.y1) = (x, y);
                                }
                                if (other.x2, other.y2) == old_pt {
                                    (other.x2, other.y2) = (x, y);
                                }
                            } else if other.is_junction() && (other.x1, other.y1) == old_pt {
                                (other.x1, other.y1) = (x, y);
                            }
                        }
                        self.doc.sim.invalidate_cache();
                    }
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        if item.is_wire() {
                            self.status_msg = self
                                .language
                                .tr("Fio: arraste a ponta para esticar ou encolher.")
                                .to_string();
                        }
                        if handle == 0 {
                            item.x1 = x;
                            item.y1 = y;
                        } else {
                            item.x2 = x;
                            item.y2 = y;
                        }
                        self.is_modified = true;
                        if item.tipo == 1 {
                            let len =
                                ((item.x2 - item.x1) as f32).hypot((item.y2 - item.y1) as f32);
                            self.status_msg = self.language.format(
                                "Linha #{}: ({}, {}) → ({}, {}) · L={}",
                                &[
                                    &id,
                                    &item.x1,
                                    &item.y1,
                                    &item.x2,
                                    &item.y2,
                                    &format_args!("{:.1}", len),
                                ],
                            );
                        } else if !item.is_wire() {
                            self.status_msg = self.language.format(
                                "Geometria #{}: {} x {}",
                                &[
                                    &id,
                                    &((item.x2 - item.x1).abs()),
                                    &((item.y2 - item.y1).abs()),
                                ],
                            );
                        }
                    }
                }
                CanvasMessage::EndResizeGraphicHandle => {
                    self.commit_drag_undo();
                }
                CanvasMessage::DeleteItem(id) => {
                    self.push_undo();
                    self.doc.items.retain(|i| i.id != id);
                    self.is_modified = true;
                    if self.selected_id == Some(id) {
                        self.selected_id = None;
                    }
                }
                CanvasMessage::SimPressComponent(id) => {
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
                    press_component_on_sim(&mut self.doc, id);
                    self.run_sim_step(0);
                    if let Some(item) = self.doc.items.iter().find(|i| i.id == id) {
                        let label = find_symbol(item.tipo)
                            .map(|s| self.language.tr(s.name))
                            .or_else(|| {
                                item.qet_type
                                    .as_deref()
                                    .map(|s| s.split('/').next_back().unwrap_or(s))
                            })
                            .unwrap_or(self.language.tr("Item"));
                        if crate::sim::is_item_momentary(item) {
                            self.status_msg = self.language.format(
                                "Simulação: '{}' ({}) -> PRESSIONADO (solte o mouse para retornar)",
                                &[&item.tag, &label],
                            );
                        } else {
                            self.status_msg = self.language.format(
                                "Simulação: '{}' ({}) -> {}",
                                &[
                                    &item.tag,
                                    &label,
                                    &(if self.doc.sim_fault(item.id) {
                                        self.language.tr("DESARMADO POR CURTO-CIRCUITO (TRIP)")
                                    } else if self.doc.sim_latched(item.id) {
                                        self.language.tr("ACIONADO / FECHADO")
                                    } else {
                                        self.language.tr("REARME / REPOUSO")
                                    }),
                                ],
                            );
                        }
                    }
                }
                CanvasMessage::SimReleaseComponent(id) => {
                    let maybe_info = self.doc.items.iter().find(|i| i.id == id).and_then(|item| {
                        if crate::sim::is_item_momentary(item) {
                            let tag = item.tag.clone();
                            let label = find_symbol(item.tipo)
                                .map(|s| self.language.tr(s.name).to_string())
                                .or_else(|| {
                                    item.qet_type
                                        .as_deref()
                                        .map(|s| s.split('/').next_back().unwrap_or(s).to_string())
                                })
                                .unwrap_or_else(|| self.language.tr("Botão").to_string());
                            Some((tag, label))
                        } else {
                            None
                        }
                    });
                    if let Some((tag, label)) = maybe_info {
                        release_component_on_sim(&mut self.doc, id);
                        self.run_sim_step(0);
                        self.status_msg = self.language.format(
                            "Simulação: '{}' ({}) -> SOLTO (retornou ao estado original)",
                            &[&tag, &label],
                        );
                    }
                }
                CanvasMessage::RotatePlacement => {
                    self.placement_orientation = (self.placement_orientation + 1) % 4;
                }
                CanvasMessage::PanBy(dx, dy) => {
                    self.pan.x += dx;
                    self.pan.y += dy;
                }
                CanvasMessage::ZoomAt { factor, cursor } => {
                    self.push_zoom_history();
                    let old_zoom = self.zoom;
                    let new_zoom = (old_zoom * factor).clamp(0.4, 8.0);
                    let wx = (cursor.x - self.pan.x) / old_zoom;
                    let wy = (cursor.y - self.pan.y) / old_zoom;
                    self.zoom = new_zoom;
                    self.pan.x = cursor.x - wx * new_zoom;
                    self.pan.y = cursor.y - wy * new_zoom;
                }
                CanvasMessage::ZoomToRect {
                    min_x,
                    min_y,
                    max_x,
                    max_y,
                    viewport_w,
                    viewport_h,
                } => {
                    self.push_zoom_history();
                    let w = (max_x - min_x).abs().max(6.0);
                    let h = (max_y - min_y).abs().max(6.0);
                    let vw = viewport_w.max(240.0);
                    let vh = viewport_h.max(200.0);
                    let new_zoom = ((vw * 0.90) / w).min((vh * 0.90) / h).clamp(0.4, 8.0);
                    let cx = (min_x + max_x) * 0.5;
                    let cy = (min_y + max_y) * 0.5;
                    self.zoom = new_zoom;
                    self.pan = Vector::new(vw * 0.5 - cx * new_zoom, vh * 0.5 - cy * new_zoom);
                    self.tool = EditorTool::Select;
                    self.status_msg = self.language.tr("Zoom Janela aplicado.").to_string();
                }
                CanvasMessage::FillGraphicAt { id } => {
                    self.push_undo();
                    let fill_col = if self.active_fill_color != 0 {
                        self.active_fill_color
                    } else {
                        0x0025_63EB
                    };
                    if let Some(item) = self.doc.items.iter_mut().find(|i| i.id == id) {
                        if crate::model::apply_fill_bucket_to_item(item, fill_col) {
                            self.is_modified = true;
                            self.status_msg = self.language.format(
                                "Preenchimento de cor aplicado na figura #{} (#{}).",
                                &[&id, &format_args!("{:06X}", fill_col & 0xFFFFFF)],
                            );
                        }
                    }
                }
                CanvasMessage::CursorMoved(wx, wy) => {
                    self.cursor_world = (wx, wy);
                }
                CanvasMessage::CancelAction if self.drop_wire() => {}
                CanvasMessage::CancelAction => {
                    if let Some(snapshot) = self.drag_undo_snapshot.take() {
                        self.doc = snapshot;
                        self.status_msg = self.language.tr("Movimento cancelado.").to_string();
                    } else {
                        self.status_msg = self
                            .language
                            .tr("Ação cancelada. Modo de seleção ativado.")
                            .to_string();
                    }
                    self.tool = EditorTool::Select;
                    self.dragging_symbol = None;
                    self.dragging_canonical_id = None;
                }
            },
            Message::CycleTheme => {
                self.theme_mode = self.theme_mode.next();
                if self.theme_mode == ThemeMode::System {
                    self.system_is_dark = crate::theme::detect_system_dark();
                }
            }
            Message::SetThemeMode(mode) => {
                self.theme_mode = mode;
                if mode == ThemeMode::System {
                    self.system_is_dark = crate::theme::detect_system_dark();
                }
                self.status_msg = match mode {
                    ThemeMode::System => self
                        .language
                        .tr("Tema da interface: Automático (Sistema).")
                        .to_string(),
                    ThemeMode::Light => self.language.tr("Tema da interface: Claro.").to_string(),
                    ThemeMode::Dark => self.language.tr("Tema da interface: Escuro.").to_string(),
                };
            }
            Message::RefreshSystemTheme => {
                if self.theme_mode == ThemeMode::System {
                    return iced::Task::perform(
                        async { crate::theme::detect_system_dark() },
                        Message::SystemThemeDetected,
                    );
                }
            }
            Message::SystemThemeDetected(is_dark) => {
                if self.system_is_dark != is_dark {
                    self.system_is_dark = is_dark;
                    if self.theme_mode == ThemeMode::System {
                        self.status_msg = if is_dark {
                            self.language
                                .tr("Tema do sistema alterado para Escuro.")
                                .to_string()
                        } else {
                            self.language
                                .tr("Tema do sistema alterado para Claro.")
                                .to_string()
                        };
                    }
                }
            }
            Message::LayoutMsg(msg) => {
                self.layout.update(msg);
            }
            Message::ToggleMenu(menu) => {
                if self.open_menu == menu {
                    self.open_menu = None;
                } else {
                    self.open_menu = menu;
                }
                self.open_submenu = None;
            }
            Message::ToggleSubmenu(key) => {
                if self.open_submenu == Some(key) {
                    self.open_submenu = None;
                } else {
                    self.open_submenu = Some(key);
                }
            }
            Message::CloseMenu => {
                self.open_menu = None;
                self.open_submenu = None;
                self.tool = EditorTool::Select;
            }
            Message::ShowProjectsDock => {
                self.left_dock_collapsed = false;
                self.left_dock_tab = 1;
                self.focus_canvas = false;
                self.open_menu = None;
                self.open_submenu = None;
                self.status_msg = self
                    .language
                    .tr("Painel de Projetos exibido no dock esquerdo.")
                    .to_string();
            }
            Message::ToggleFullCrosshair => {
                self.show_full_crosshair = !self.show_full_crosshair;
                self.status_msg = if self.show_full_crosshair {
                    self.language
                        .tr("Mira em toda a folha ativada.")
                        .to_string()
                } else {
                    self.language
                        .tr("Mira em toda a folha desativada.")
                        .to_string()
                };
            }
            Message::ToggleTextGrid => {
                self.show_text_grid = !self.show_text_grid;
                self.status_msg = if self.show_text_grid {
                    self.language
                        .tr("Grade de alinhamento de texto visível.")
                        .to_string()
                } else {
                    self.language
                        .tr("Grade de alinhamento de texto oculta.")
                        .to_string()
                };
            }
            Message::ToggleAlignmentGuides => {
                self.show_alignment_guides = !self.show_alignment_guides;
                self.status_msg = if self.show_alignment_guides {
                    self.language
                        .tr("Guias de alinhamento entre elementos ativadas.")
                        .to_string()
                } else {
                    self.language
                        .tr("Guias de alinhamento desativadas.")
                        .to_string()
                };
            }
            Message::ToggleKeepHeadersVisible => {
                self.keep_headers_visible = !self.keep_headers_visible;
                self.status_msg = if self.keep_headers_visible {
                    self.language
                        .tr("Cabeçalhos da grade mantidos visíveis ao rolar.")
                        .to_string()
                } else {
                    self.language
                        .tr("Cabeçalhos fixos da grade desativados.")
                        .to_string()
                };
            }
            Message::ToggleCellBounds => {
                self.show_cell_bounds = !self.show_cell_bounds;
                self.status_msg = if self.show_cell_bounds {
                    self.language
                        .tr("Limites internos das células da grade visíveis.")
                        .to_string()
                } else {
                    self.language
                        .tr("Limites das células da grade ocultos.")
                        .to_string()
                };
            }
            Message::ToggleShowTerminals => {
                self.show_terminals = !self.show_terminals;
                self.status_msg = if self.show_terminals {
                    self.language
                        .tr("Indicadores de bornes/terminais visíveis.")
                        .to_string()
                } else {
                    self.language
                        .tr("Indicadores de bornes/terminais ocultos.")
                        .to_string()
                };
            }
            Message::ToggleShowCajetin => {
                self.show_cajetin = !self.show_cajetin;
                self.status_msg = if self.show_cajetin {
                    self.language.tr("Carimbo da folha visível.").to_string()
                } else {
                    self.language.tr("Carimbo da folha oculto.").to_string()
                };
            }
            Message::SetSheetBgPreset(preset) => {
                self.push_undo();
                self.doc.settings.sheet_bg_color = preset;
                self.sync_active_page();
                self.is_modified = true;
                self.status_msg = match preset {
                    None => self
                        .language
                        .tr("Cor de fundo da folha restaurada para o padrão do tema.")
                        .to_string(),
                    Some(rgb) => self.language.format(
                        "Cor de fundo da folha alterada para #{}.",
                        &[&format_args!("{:06X}", rgb)],
                    ),
                };
            }
            Message::OpenSettingsModal => {
                self.show_settings_modal = true;
                self.open_menu = None;
                self.open_submenu = None;
            }
            Message::CloseSettingsModal => {
                self.show_settings_modal = false;
            }
            Message::OpenShortcutsModal => {
                self.show_shortcuts_modal = true;
                self.open_menu = None;
                self.open_submenu = None;
            }
            Message::CloseShortcutsModal => {
                self.show_shortcuts_modal = false;
            }
            Message::OpenWireColors => {
                self.show_wire_colors = true;
                self.wire_color_drafts.clear();
                self.open_menu = None;
                self.open_submenu = None;
            }
            Message::CloseWireColors => {
                self.show_wire_colors = false;
                self.wire_color_drafts.clear();
            }
            Message::SetWireColorHex(c, s) => {
                if let Some(rgb) = crate::wires::parse_hex(&s) {
                    if s.trim().trim_start_matches('#').len() == 6 {
                        self.wire_colors.set(c, rgb);
                        self.save_preferences();
                    }
                }
                self.wire_color_drafts.insert(c, s);
            }
            Message::PickWireColor(c, rgb) => {
                self.wire_colors.set(c, rgb);
                self.wire_color_drafts.remove(&c);
                self.save_preferences();
            }
            Message::SwapPeStripe => {
                let w = &mut self.wire_colors;
                std::mem::swap(&mut w.pe, &mut w.pe_stripe);
                self.wire_color_drafts.remove(&crate::wires::Conductor::PE);
                self.save_preferences();
            }
            Message::ResetWireColors => {
                self.wire_colors = crate::wires::DEFAULT_WIRE_COLORS;
                self.wire_color_drafts.clear();
                self.save_preferences();
            }
            Message::OpenTextEditorModal(id) => {
                self.open_text_editor_modal(id, false);
            }
            Message::CloseTextEditorModal => {
                self.close_text_editor_modal();
            }
            Message::ConfirmTextEditorModal => {
                self.confirm_text_editor_modal();
            }
            Message::TextEditorAction(action) => {
                self.text_editor_content.perform(action);
            }
            Message::SetTextEditorSubvariant(sub) => {
                self.text_editor_subvariant = sub;
            }
            Message::SetTextEditorSize(sz) => {
                self.text_editor_size_world = sz.clamp(2.0, 16.0);
            }
            Message::AdjustTextEditorSize(delta) => {
                self.text_editor_size_world =
                    (self.text_editor_size_world + delta).clamp(2.0, 16.0);
            }
            Message::ToggleTextEditorBold => {
                self.text_editor_bold = !self.text_editor_bold;
            }
            Message::SetTextEditorOrientation(rot) => {
                self.text_editor_orientation = rot.rem_euclid(4);
            }
            Message::SetTextEditorColor(rgb) => {
                self.text_editor_color = rgb;
            }
            Message::ToggleFocusCanvas => {
                self.focus_canvas = !self.focus_canvas;
                self.open_menu = None;
                self.open_submenu = None;
                self.status_msg = if self.focus_canvas {
                    self.language
                        .tr("Apenas a folha. Esc restaura os painéis.")
                        .to_string()
                } else {
                    self.language
                        .tr("Painéis laterais restaurados.")
                        .to_string()
                };
            }
            Message::ExitApplication => {
                return iced::exit();
            }
            Message::SetTextVisibility(vis) => {
                self.show_texts = matches!(vis, TextVisibility::On);
                self.status_msg = if self.show_texts {
                    self.language
                        .tr("Visibilidade de textos ativada.")
                        .to_string()
                } else {
                    self.language
                        .tr("Visibilidade de textos desativada.")
                        .to_string()
                };
            }
            Message::ToggleShowTexts => {
                self.show_texts = !self.show_texts;
                self.status_msg = if self.show_texts {
                    self.language.tr("Textos e nomes visíveis.").to_string()
                } else {
                    self.language.tr("Textos e nomes ocultos.").to_string()
                };
            }
            Message::ToggleAutoConnect => {
                self.auto_connect = !self.auto_connect;
                self.status_msg = self.language.format(
                    "Autoconexão de terminais: {}",
                    &[&if self.auto_connect {
                        self.language.tr("Ativada")
                    } else {
                        self.language.tr("Desativada")
                    }],
                );
            }
            Message::ToggleAutoDisconnect => {
                self.auto_disconnect = !self.auto_disconnect;
                self.status_msg = self.language.format(
                    "Desconectar ao mover: {}",
                    &[&if self.auto_disconnect {
                        self.language.tr("Ativado")
                    } else {
                        self.language.tr("Desativado")
                    }],
                );
            }
            Message::SetGridDensity(density) => {
                self.grid_density = density;
                self.status_msg = self.language.format(
                    "Densidade da grade: {}.",
                    &[&self.language.tr(density.label())],
                );
            }
            Message::ShowAbout => {
                self.show_about_modal = true;
                self.open_menu = None;
            }
            Message::CloseAbout => {
                self.show_about_modal = false;
            }
            Message::ToggleLeftDockCollapse => {
                self.left_dock_collapsed = !self.left_dock_collapsed;
            }
            Message::ToggleRightDockCollapse => {
                self.right_dock_collapsed = !self.right_dock_collapsed;
            }
            Message::SelectLeftDockTab(idx) => {
                self.left_dock_tab = idx;
            }
            Message::ZoomContent => {
                self.push_zoom_history();
                if self.doc.items.is_empty() {
                    self.zoom = 3.2;
                    self.pan = Vector::new(35.0, 20.0);
                } else {
                    let mut min_x = i32::MAX;
                    let mut max_x = i32::MIN;
                    let mut min_y = i32::MAX;
                    let mut max_y = i32::MIN;
                    for item in &self.doc.items {
                        min_x = min_x.min(item.x1).min(item.x2);
                        max_x = max_x.max(item.x1).max(item.x2);
                        min_y = min_y.min(item.y1).min(item.y2);
                        max_y = max_y.max(item.y1).max(item.y2);
                    }
                    let cx = (min_x + max_x) as f32 / 2.0;
                    let cy = (min_y + max_y) as f32 / 2.0;
                    self.pan = Vector::new(-cx * 2.5 + 400.0, -cy * 2.5 + 300.0);
                    self.zoom = 2.5;
                }
                self.status_msg = self
                    .language
                    .tr("Zoom ajustado ao conteúdo dos elementos.")
                    .to_string();
            }
            Message::ToggleSnap => {
                self.snap_to_grid = !self.snap_to_grid;
                self.status_msg = if self.snap_to_grid {
                    self.language.tr("Ajuste à grade ativado.").to_string()
                } else {
                    self.language.tr("Ajuste à grade desativado.").to_string()
                };
            }
            _ => {}
        }
        iced::Task::none()
    }

    pub fn push_zoom_history(&mut self) {
        let entry = (self.zoom, self.pan);
        if self.zoom_history.last().is_some_and(|&(z, p)| {
            (z - entry.0).abs() < 1e-3
                && (p.x - entry.1.x).abs() < 0.5
                && (p.y - entry.1.y).abs() < 0.5
        }) {
            return;
        }
        self.zoom_history.push(entry);
        if self.zoom_history.len() > 24 {
            self.zoom_history.remove(0);
        }
    }

    pub fn apply_zoom_previous(&mut self) -> bool {
        if let Some((z, p)) = self.zoom_history.pop() {
            self.zoom = z;
            self.pan = p;
            true
        } else {
            false
        }
    }
}
