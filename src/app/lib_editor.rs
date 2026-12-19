//! Gestor e editor de símbolos próprios.

use super::*;

impl CadeSimuApp {
    pub(super) fn update_lib_editor(&mut self, message: Message) -> iced::Task<Message> {
        use crate::grid_norm::snap_to_subgrid;
        use crate::lib_format::{normalize_custom_symbol_to_grid, CustomSymbol, LibPrimitive};
        use crate::ui::LibEditorTool;

        match message {
            Message::OpenLibraryManager => {
                self.lib_editor.open_manager = true;
                self.open_menu = None;
                self.open_submenu = None;
            }
            Message::CloseLibraryManager => {
                self.lib_editor.open_manager = false;
            }
            Message::OpenSymbolEditor => {
                let sym = self
                    .lib_editor
                    .manager
                    .libraries
                    .get(self.lib_editor.selected_lib_idx)
                    .and_then(|l| l.symbols.get(self.lib_editor.selected_sym_idx))
                    .cloned()
                    .unwrap_or_default();
                self.lib_editor.editing_symbol = sym;
                self.lib_editor.pending_point = None;
                self.lib_editor.pending_poly.clear();
                self.lib_editor.open_editor = true;
                self.open_menu = None;
                self.open_submenu = None;
            }
            Message::CloseSymbolEditor => {
                self.lib_editor.open_editor = false;
                self.lib_editor.pending_point = None;
                self.lib_editor.pending_poly.clear();
            }
            Message::LibSelectLibrary(idx) => {
                if idx < self.lib_editor.manager.libraries.len() {
                    self.lib_editor.selected_lib_idx = idx;
                    self.lib_editor.selected_sym_idx = 0;
                }
            }
            Message::LibSelectSymbol(idx) => {
                self.lib_editor.selected_sym_idx = idx;
            }
            Message::LibEditNewLibName(s) => {
                self.lib_editor.new_lib_name = s;
            }
            Message::LibEditNewSymName(s) => {
                self.lib_editor.new_sym_name = s;
            }
            Message::LibCreateLibrary => {
                let name = self.lib_editor.new_lib_name.clone();
                match self.lib_editor.manager.create_library(&name) {
                    Ok(idx) => {
                        self.lib_editor.selected_lib_idx = idx;
                        self.lib_editor.selected_sym_idx = 0;
                        self.lib_editor.new_lib_name.clear();
                        self.status_msg = self.language.format("Biblioteca '{}' criada.", &[&name]);
                    }
                    Err(e) => self.status_msg = e.text_in(self.language),
                }
            }
            Message::LibDeleteLibrary => {
                let idx = self.lib_editor.selected_lib_idx;
                match self.lib_editor.manager.delete_library(idx) {
                    Ok(()) => {
                        self.lib_editor.selected_lib_idx = 0;
                        self.lib_editor.selected_sym_idx = 0;
                        self.status_msg = self.language.tr("Biblioteca removida.").to_string();
                    }
                    Err(e) => self.status_msg = e.text_in(self.language),
                }
            }
            Message::LibNewSymbol => {
                let name = if self.lib_editor.new_sym_name.trim().is_empty() {
                    self.language.tr("Novo símbolo").to_string()
                } else {
                    self.lib_editor.new_sym_name.trim().to_string()
                };
                self.lib_editor.editing_symbol = CustomSymbol::new_sample(&name);
                self.lib_editor.pending_point = None;
                self.lib_editor.pending_poly.clear();
                self.lib_editor.open_editor = true;
            }
            Message::LibEditSelectedSymbol => {
                if let Some(sym) = self
                    .lib_editor
                    .manager
                    .libraries
                    .get(self.lib_editor.selected_lib_idx)
                    .and_then(|l| l.symbols.get(self.lib_editor.selected_sym_idx))
                    .cloned()
                {
                    self.lib_editor.editing_symbol = sym;
                    self.lib_editor.pending_point = None;
                    self.lib_editor.pending_poly.clear();
                    self.lib_editor.open_editor = true;
                }
            }
            Message::LibDeleteSymbol => {
                let lib_idx = self.lib_editor.selected_lib_idx;
                let sym_idx = self.lib_editor.selected_sym_idx;
                match self.lib_editor.manager.delete_symbol(lib_idx, sym_idx) {
                    Ok(()) => {
                        self.lib_editor.selected_sym_idx = 0;
                        self.status_msg = self
                            .language
                            .tr("Símbolo removido da biblioteca.")
                            .to_string();
                    }
                    Err(e) => self.status_msg = e.text_in(self.language),
                }
            }
            Message::LibSetTool(tool) => {
                self.lib_editor.tool = tool;
                self.lib_editor.pending_point = None;
            }
            Message::LibSetZoom(z) => {
                self.lib_editor.zoom = z.clamp(6.0, 24.0);
            }
            Message::LibToggleSnap(v) => {
                self.lib_editor.snap_coords = v;
            }
            Message::LibEditPinLabel(s) => {
                self.lib_editor.pin_label_input = s;
            }
            Message::LibEditTextContent(s) => {
                self.lib_editor.text_input = s;
            }
            Message::LibCanvasClick(x, y) => {
                let (cx, cy) = if self.lib_editor.snap_coords {
                    (snap_to_subgrid(x), snap_to_subgrid(y))
                } else {
                    (x, y)
                };
                match self.lib_editor.tool {
                    LibEditorTool::Linea => {
                        if let Some((px, py)) = self.lib_editor.pending_point.take() {
                            self.lib_editor
                                .editing_symbol
                                .primitives
                                .push(LibPrimitive::Linea {
                                    x1: px,
                                    y1: py,
                                    x2: cx,
                                    y2: cy,
                                });
                        } else {
                            self.lib_editor.pending_point = Some((cx, cy));
                        }
                    }
                    LibEditorTool::Elipse => {
                        if let Some((px, py)) = self.lib_editor.pending_point.take() {
                            self.lib_editor
                                .editing_symbol
                                .primitives
                                .push(LibPrimitive::Elipse {
                                    x1: px.min(cx),
                                    y1: py.min(cy),
                                    x2: px.max(cx),
                                    y2: py.max(cy),
                                });
                        } else {
                            self.lib_editor.pending_point = Some((cx, cy));
                        }
                    }
                    LibEditorTool::Arco => {
                        if let Some((px, py)) = self.lib_editor.pending_point.take() {
                            self.lib_editor
                                .editing_symbol
                                .primitives
                                .push(LibPrimitive::Arco {
                                    x1: px.min(cx),
                                    y1: py.min(cy),
                                    x2: px.max(cx).max(px.min(cx) + 6),
                                    y2: py.max(cy).max(py.min(cy) + 6),
                                    x3: px,
                                    y3: py,
                                    x4: cx,
                                    y4: cy,
                                });
                        } else {
                            self.lib_editor.pending_point = Some((cx, cy));
                        }
                    }
                    LibEditorTool::Relleno => {
                        self.lib_editor.pending_poly.push((cx, cy));
                    }
                    LibEditorTool::Numero => {
                        let label = if self.lib_editor.pin_label_input.trim().is_empty() {
                            (self.lib_editor.editing_symbol.pins().len() + 1).to_string()
                        } else {
                            self.lib_editor.pin_label_input.trim().to_string()
                        };
                        self.lib_editor
                            .editing_symbol
                            .primitives
                            .push(LibPrimitive::Numero {
                                x: cx,
                                y: cy,
                                label,
                            });
                    }
                    LibEditorTool::Texto => {
                        let content = self.lib_editor.text_input.trim().to_string();
                        self.lib_editor
                            .editing_symbol
                            .primitives
                            .push(LibPrimitive::Texto {
                                x: cx,
                                y: cy,
                                content: if content.is_empty() {
                                    "T".to_string()
                                } else {
                                    content
                                },
                            });
                    }
                }
            }
            Message::LibFinishPolygon => {
                if self.lib_editor.pending_poly.len() >= 3 {
                    let pts = std::mem::take(&mut self.lib_editor.pending_poly);
                    self.lib_editor
                        .editing_symbol
                        .primitives
                        .push(LibPrimitive::Relleno { pts });
                }
            }
            Message::LibUndoPrimitive => {
                self.lib_editor.editing_symbol.primitives.pop();
            }
            Message::LibNormalizeSymbol => {
                let beta = normalize_custom_symbol_to_grid(&mut self.lib_editor.editing_symbol);
                self.status_msg = self.language.format(
                    "Símbolo normalizado na grade 6u/3u (fator {}).",
                    &[&format_args!("{:.2}", beta)],
                );
            }
            Message::LibSaveSymbol => {
                normalize_custom_symbol_to_grid(&mut self.lib_editor.editing_symbol);
                let lib_idx = self.lib_editor.selected_lib_idx;
                let sym = self.lib_editor.editing_symbol.clone();
                match self.lib_editor.manager.upsert_symbol(lib_idx, sym) {
                    Ok(pos) => {
                        self.lib_editor.selected_sym_idx = pos;
                        self.lib_editor.open_editor = false;
                        self.status_msg = self
                            .language
                            .tr("Símbolo salvo e alinhado à grade 6u/3u.")
                            .to_string();
                    }
                    Err(e) => self.status_msg = e.text_in(self.language),
                }
            }
            _ => {}
        }
        iced::Task::none()
    }
}
