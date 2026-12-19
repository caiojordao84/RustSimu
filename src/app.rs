mod edit;
mod file;
mod lib_editor;
mod library;
mod pages;
mod parts;
mod properties;
mod shortcuts;
mod simulation;
mod view_layout;
mod wiring;

use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

use iced::widget::{column, mouse_area, stack, text_editor, Space, Stack};
use iced::{Element, Length, Subscription, Theme, Vector};

use crate::canvas_view::{CanvasMessage, EditorTool};
use crate::drag::DragAttachments;
use crate::io::{build_dol_starter_preset, load_document, save_document};
use crate::layout::{Kind, Layout, Msg as LayoutMsg};
use crate::model::{GraphicLineStyle, SchematicDocument, SchematicItem};
use crate::recovery::{PendingRecovery, RecoverySession};
use crate::sim::{press_component_on_sim, release_component_on_sim, step_simulation};
use crate::symbols::{
    classify_apparatus_role, detect_contact_kind, extract_tag_prefix,
    find_occupied_sequences_for_tag, find_symbol, next_sequential_tag_for_role, SymbolCategory,
};
use crate::theme::{ThemeMode, MENU_H};

/// Opção do menu dropdown sequencial de contatos (IEC 60947).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PinSequenceOption {
    pub digit: u8,
    pub in_use: bool,
    pub is_suggested: bool,
    pub label: String,
}

impl std::fmt::Display for PinSequenceOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label)
    }
}

/// Padrão funcional de bobinas e temporizadores (IEC 60947 / EN 50012).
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

    pub fn from_item(item: &crate::model::SchematicItem) -> Self {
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
}

impl std::fmt::Display for CoilPattern {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label())
    }
}

/// Formato de arquivo para salvamento nativo do projeto (Decisão D1: JSON padrão, TOML ou QET).
/// O formato legado `.cad` é monofolha e foi reclassificado exclusivamente para Exportação e Importação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SaveFormat {
    Json,
    Toml,
    Qet,
}

impl SaveFormat {
    pub const ALL: [SaveFormat; 3] = [SaveFormat::Json, SaveFormat::Toml, SaveFormat::Qet];

    pub fn extension(self) -> &'static str {
        match self {
            SaveFormat::Json => "json",
            SaveFormat::Toml => "toml",
            SaveFormat::Qet => "qet",
        }
    }

    pub fn filter_label(self) -> &'static str {
        match self {
            SaveFormat::Json => "Projeto JSON (*.json)",
            SaveFormat::Toml => "Projeto TOML (*.toml)",
            SaveFormat::Qet => "Projeto QElectroTech (*.qet)",
        }
    }

    pub fn from_path(path: &std::path::Path) -> Option<Self> {
        let ext = path.extension()?.to_str()?.to_ascii_lowercase();
        match ext.as_str() {
            "json" => Some(SaveFormat::Json),
            "toml" => Some(SaveFormat::Toml),
            "qet" => Some(SaveFormat::Qet),
            _ => None,
        }
    }
}

impl std::fmt::Display for SaveFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            SaveFormat::Json => write!(f, "Formato .JSON (Padrão)"),
            SaveFormat::Toml => write!(f, "Formato .TOML"),
            SaveFormat::Qet => write!(f, "Formato .QET (QElectroTech)"),
        }
    }
}

pub use crate::export::{ExportFormat, ExportScope};
pub use crate::sim::timers::TimerScaleMultiplier;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportPageOption {
    pub index: usize,
    pub label: String,
}

impl std::fmt::Display for ExportPageOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label)
    }
}

/// Opções do dropdown de navegação de páginas do projeto na aba Projetos.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectPageOption {
    pub index: usize,
    pub label: String,
}

impl std::fmt::Display for ProjectPageOption {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label)
    }
}

/// Opções do dropdown de visibilidade de textos e tags do esquema.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextVisibility {
    #[default]
    On,
    Off,
}

impl TextVisibility {
    pub const ALL: [Self; 2] = [Self::On, Self::Off];

    pub fn label(self) -> &'static str {
        match self {
            Self::On => "Textos: Ligado",
            Self::Off => "Textos: Desligado",
        }
    }
}

impl std::fmt::Display for TextVisibility {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label())
    }
}

#[derive(Debug, Clone)]
pub enum Message {
    Canvas(CanvasMessage),
    ShowPartsList,
    /// Campo de uma linha do esquema, pela chave da linha.
    PartsEdit(String, crate::parts::Field, String),
    PartsToggleExcluded(String, bool),
    PartsEditManual(usize, crate::parts::Field, String),
    PartsAddManual,
    PartsRemoveManual(usize),
    PartsCurrency(String),
    ExportPartsCsv,
    PartsCsvChosen(Option<std::path::PathBuf>),
    CloseConversionReport,
    SelectCategory(SymbolCategory),
    SelectTool(EditorTool),
    ToggleSimulation,
    PauseSimulation,
    StepSimulation,
    StopSimulation,
    SimTick,
    SetSimAllPages(bool),
    TriggerRcdTest(i32),
    TriggerPopOvervoltage(i32),
    SetDriveSetpoint {
        item_id: i32,
        tenths: i32,
    },
    ToggleDriveRun {
        item_id: i32,
        mode: u8,
    },
    CloseDrivePopup,
    SetDetectorMode(i32),
    SetActuatorValveType(String),
    SetActuatorCoilTags(String, String),
    SetActuatorLimitTags(String, String),
    AdjustActuatorSpeeds(i32, i32),
    SetWireThickness(i32),
    ToggleGrid(bool),
    ZoomIn,
    ZoomOut,
    ZoomReset,
    RotateSelectedOrTool,
    MirrorSelectedOrTool,
    DeleteSelected,
    NewDocument,
    LoadPresetDol,
    OpenFileDialog,
    FileOpened(Option<PathBuf>),
    #[allow(dead_code)]
    SelectSaveFormat(SaveFormat),
    SaveDocument,
    SaveFileDialog,
    FileSaved(Option<PathBuf>),
    OpenExportModal,
    CloseExportModal,
    SelectExportFormat(ExportFormat),
    SelectExportScope(ExportScope),
    SelectExportPage(usize),
    ToggleExportCajetin(bool),
    ToggleExportShowTerminals(bool),
    ToggleExportMonochrome(bool),
    ConfirmExport,
    FileExported(
        Option<PathBuf>,
        Box<SchematicDocument>,
        String,
        ExportFormat,
        ExportScope,
        crate::export::ExportOptions,
        Option<i32>,
    ),
    FilePathChanged(String),
    LoadFromPath,
    SaveAsCad,
    SaveAsJson,
    SaveAsToml,
    EditTag(String),
    EditFunction(String),
    EditValue(String),
    EditPin(usize, String),
    /// Nova configuração (código `VALV:`) da válvula configurável selecionada.
    SetValveConfig(String),
    ToggleShowTag(bool),
    ToggleShowValue(bool),
    EditTitleBlockTitle(String),
    EditTitleBlockSubtitle(String),
    EditTitleBlockAuthor(String),
    NavigateToElement {
        page_index: usize,
        item_id: i32,
    },
    RenumberTerminalStrip(String),
    RenumberAllTerminalStrips,
    XrefSearchChanged(String),
    ModifiersChanged(iced::keyboard::Modifiers),
    PrevFolio,
    NextFolio,
    SelectFolio(usize),
    CycleTheme,
    LayoutMsg(LayoutMsg),
    CollectionSearchChanged(String),
    SelectCollectionSymbol(i32),
    StartSymbolDrag(i32),
    InsertSelectedCollectionSymbol,
    SetLibraryModeCade(bool),
    SelectCadeCategoryFilter(Option<SymbolCategory>),
    CanonicalSearchChanged(String),
    SelectCanonicalFamily(Option<String>),
    SelectCanonicalKind(Option<String>),
    SelectCanonicalPage(usize),
    NextCanonicalPage,
    PrevCanonicalPage,
    SelectCanonicalSymbol(String),
    StartCanonicalSymbolDrag(String),
    InsertSelectedCanonicalSymbol,
    /// Classe FluidSIM v1 (`PVWM8`, `PAL1`, …) — paleta Pneumática/Eletropneumática.
    SelectFluidsimClass(String),
    PlaceFluidsimClass(String),
    CancelAction,
    GlobalMouseReleased,
    SelectPropTab(usize),
    CloseDocument,
    SelectPage(usize),
    AddPageBefore(usize),
    AddPageAfter(usize),
    DeletePage(usize),
    MovePage(usize, usize),
    StartEditingPageName(usize),
    UpdateEditingPageName(String),
    CommitEditingPageName,
    StartEditingPageNumber(usize),
    UpdateEditingPageNumber(String),
    CommitEditingPageNumber,
    TogglePageContextMenu(usize),
    ClosePageContextMenu,
    SaveAndCloseLastPage,
    ConfirmCloseLastPage,
    CancelCloseLastPage,
    ToggleMenu(Option<ActiveMenu>),
    CloseMenu,
    Undo,
    Redo,
    Cut,
    Copy,
    Paste,
    Duplicate,
    RotateClockwise,
    RotateCounterClockwise,
    MirrorHorizontal,
    MirrorVertical,
    AlignToGrid,
    FitToPage,
    ToggleShowTexts,
    ToggleAutoConnect,
    ToggleAutoDisconnect,
    SetGridDensity(crate::model::GridDensity),
    SaveAll,
    SaveCopyDialog,
    FileCopySaved(Option<PathBuf>),
    ClearRecentFiles,
    PrintDocument,
    OpenPrintModal,
    ClosePrintModal,
    SelectPrintScope(ExportScope),
    SelectPrintPage(usize),
    TogglePrintCajetin(bool),
    /// Junta a lista de peças ao PDF do projeto.
    TogglePrintParts(bool),
    TogglePrintMonochrome(bool),
    ConfirmPrint,
    SavePrintPdf,
    ShowAbout,
    CloseAbout,
    ToggleLeftDockCollapse,
    ToggleRightDockCollapse,
    SelectLeftDockTab(usize),
    RecentProjectSelected(String),
    SelectRecentProject(String),
    RequestDeleteRecentProject(String),
    ConfirmDeleteRecentProject,
    CancelDeleteRecentProject,
    DeleteRecentProject(String),
    SetLampColor(i32),
    SetPulseDuration(String),
    TogglePulsingSignaling(bool),
    SetCoilPattern(CoilPattern),
    SetTimerBaseValue(String),
    SetTimerScaleMultiplier(TimerScaleMultiplier),
    AdjustTimerPreset(f64),
    ApplyTimerQuickPreset(f64),
    SetTimerCyclicOffBaseValue(String),
    SetTimerCyclicOffMultiplier(TimerScaleMultiplier),
    AdjustTimerCyclicOff(f64),
    ResetTimerSimulation(i32),
    ApplyTerminalStripTagPreset(&'static str),
    ApplyIecNumberingPreset(&'static str),
    SelectPinSequence(u8),
    PasteAtOriginalPos,
    SelectAll,
    DeselectAll,
    InvertSelection,
    GroupSelected,
    UngroupSelected,
    InsertLastElement,
    /// Separador da biblioteca: 0 elétrico, 1 pneumática, 2 hidráulica.
    SetLibraryDomain(u8),
    /// Abre ou fecha um grupo da biblioteca.
    ToggleLibraryGroup(String),
    CloseContextMenu,
    /// `F5`: arranca a simulação ou para-a.
    SimStartStop,
    /// Painel de comandos: aciona uma peça da folha `page`, aberta ou não.
    SimPressOnPage {
        page: usize,
        id: i32,
    },
    SimReleaseOnPage {
        page: usize,
        id: i32,
    },
    /// Setas: desloca a seleção pela grelha (passos de grelha).
    NudgeSelection(i32, i32),
    /// `/`: abre a biblioteca e põe o cursor na procura.
    FocusPartSearch,
    CopyElementInfo,
    PasteElementInfo,
    ZoomContent,
    ExportDialog,
    ToggleSnap,
    ColorElement,
    SetTextVisibility(TextVisibility),
    CloseColorModal,
    SelectColor(i32),
    InputColorHex(String),
    ConfirmColorModal,
    ApplyColor(i32),
    InsertImageDialog,
    ImageFileSelected(Option<PathBuf>),
    AddGridRow,
    RemoveGridRow,
    AddGridCol,
    RemoveGridCol,
    OpenPagePropertiesModal,
    ClosePagePropertiesModal,
    EditPagePropName(String),
    EditPagePropTitle(String),
    EditPagePropSubtitle(String),
    EditPagePropEntity(String),
    EditPagePropAuthor(String),
    EditPagePropWidthMm(String),
    EditPagePropHeightMm(String),
    ApplyPageProperties,
    EditItemTrailingText(String),
    EditItemArcStart(String),
    EditItemArcSweep(String),
    ToggleSubmenu(&'static str),
    ShowProjectsDock,
    ToggleFullCrosshair,
    ToggleTextGrid,
    ToggleAlignmentGuides,
    ToggleKeepHeadersVisible,
    ToggleCellBounds,
    ToggleShowTerminals,
    ToggleShowCajetin,
    SetSheetBgPreset(Option<i32>),
    ZoomFit,
    CenterOnCursor,
    OpenProjectPropertiesModal,
    CloseProjectPropertiesModal,
    EditProjectPropTitle(String),
    EditProjectPropEntity(String),
    EditProjectPropAuthor(String),
    EditProjectPropVersion(String),
    ToggleProjectAutoSave(bool),
    ApplyProjectProperties,
    OpenSettingsModal,
    CloseSettingsModal,
    SetThemeMode(ThemeMode),
    RefreshSystemTheme,
    SystemThemeDetected(bool),
    OpenShortcutsModal,
    /// `Backspace`: desfaz o último canto do fio, ou apaga a seleção.
    BackspacePressed,
    /// Janela das cores dos condutores.
    OpenWireColors,
    CloseWireColors,
    SetWireColorHex(crate::wires::Conductor, String),
    PickWireColor(crate::wires::Conductor, u32),
    /// Cor só dos fios selecionados; 0 volta à cor do condutor.
    SetWireCustomColor(u32),
    /// Troca as duas cores do tracejado da terra.
    SwapPeStripe,
    ResetWireColors,
    CloseShortcutsModal,
    ToggleFocusCanvas,
    ExitApplication,
    OpenTextEditorModal(i32),
    CloseTextEditorModal,
    ConfirmTextEditorModal,
    TextEditorAction(text_editor::Action),
    SetTextEditorSubvariant(i32),
    SetTextEditorSize(f32),
    AdjustTextEditorSize(f32),
    ToggleTextEditorBold,
    SetTextEditorOrientation(i32),
    SetTextEditorColor(i32),
    SetItemTextSubvariant(i32),
    SetItemTextSize(f32),
    AdjustItemTextSize(f32),
    ToggleItemTextBold,
    SetItemTextOrientation(i32),
    SetItemGraphicLineStyle(GraphicLineStyle),
    SetItemGraphicStrokeWidth(f32),
    AdjustItemGraphicStrokeWidth(f32),
    ToggleItemGraphicFill,
    ToggleItemRectRounded,
    SetItemArcSweepPreset(i32),
    SetPneuPressureUnit(crate::model::PneuPressureUnit),
    SetPneuPressureValue(String),
    AdjustPneuPressure(f32),
    SetPneuFlowUnit(crate::model::PneuFlowUnit),
    SetPneuFlowValue(String),
    AdjustPneuFlow(f32),
    ZoomPrevious,
    OpenPrintPreview,
    ExportDrawnRegionImage(ExportFormat),
    SetLanguage(crate::i18n::AppLanguage),
    SetActiveFillColor(i32),
    SelectPagePropFormat(crate::model::PageFormat),
    SelectPagePropCajetinStyle(crate::model::CajetinStyle),
    EditPagePropCheckedBy(String),
    EditPagePropCheckedDate(String),
    EditPagePropDrawnDate(String),
    EditPagePropSheet(String),
    EditPagePropFileRef(String),
    EditPagePropSignature(String),
    OpenLibraryManager,
    CloseLibraryManager,
    OpenSymbolEditor,
    CloseSymbolEditor,
    LibSelectLibrary(usize),
    LibSelectSymbol(usize),
    LibEditNewLibName(String),
    LibEditNewSymName(String),
    LibCreateLibrary,
    LibDeleteLibrary,
    LibNewSymbol,
    LibEditSelectedSymbol,
    LibDeleteSymbol,
    LibSetTool(crate::ui::LibEditorTool),
    LibSetZoom(f32),
    LibToggleSnap(bool),
    LibEditPinLabel(String),
    LibEditTextContent(String),
    LibCanvasClick(i32, i32),
    LibFinishPolygon,
    LibUndoPrimitive,
    LibNormalizeSymbol,
    LibSaveSymbol,
    /// Grava ou limpa a cópia de recuperação.
    RecoveryTick,
    RestoreRecovery,
    DiscardRecovery,
    /// Mantém as cópias em disco para a próxima abertura.
    PostponeRecovery,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ActiveMenu {
    Ficheiro,
    Editar,
    Inserir,
    Folha,
    Simular,
    Ver,
    Ajuda,
}

pub struct CadeSimuApp {
    pub doc: SchematicDocument,
    pub pages: Vec<crate::model::ProjectPage>,
    pub active_page_index: usize,
    pub is_modified: bool,
    pub editing_page_name: Option<String>,
    pub editing_page_target: Option<usize>,
    pub editing_page_number: Option<(usize, String)>,
    pub last_page_tab_click: Option<(usize, std::time::Instant)>,
    pub page_context_menu: Option<usize>,
    pub show_close_last_page_modal: bool,
    pub pending_close_after_save: bool,
    pub qet_project: Option<crate::qet::QetProject>,
    /// Modelos, marcas e preços escritos na lista de peças.
    pub parts: crate::parts::PartsList,
    /// A lista de peças ocupa o lugar da folha.
    pub show_parts_list: bool,
    /// O que a última importação ou exportação deixou de fora; mostrado numa janela.
    pub conversion_report: Option<crate::conversion::ConversionReport>,
    pub active_category: SymbolCategory,
    pub tool: EditorTool,
    pub selected_id: Option<i32>,
    pub selected_ids: std::collections::HashSet<i32>,
    /// Menu de contexto aberto: peça (se houver) e posição na janela.
    pub context_menu: Option<(Option<i32>, iced::Point)>,
    /// Separador da biblioteca: 0 elétrico, 1 pneumática, 2 hidráulica.
    pub library_domain: u8,
    /// Grupo aberto na biblioteca (só um de cada vez).
    pub library_open_group: Option<String>,
    /// Durante um `Ctrl` + arrastar: original -> cópia.
    pub drag_copy_map: std::collections::HashMap<i32, i32>,
    pub is_shift_pressed: bool,
    pub is_ctrl_pressed: bool,
    pub is_alt_pressed: bool,
    pub sim_running: bool,
    pub sim_paused: bool,
    pub sim_all_pages: bool,
    pub active_drive_popup_id: Option<i32>,
    pub show_grid: bool,
    pub snap_to_grid: bool,
    pub grid_density: crate::model::GridDensity,
    pub show_texts: bool,
    pub auto_connect: bool,
    pub auto_disconnect: bool,
    pub zoom: f32,
    pub pan: Vector,
    pub zoom_history: Vec<(f32, Vector)>,
    pub active_fill_color: i32,
    pub language: crate::i18n::AppLanguage,
    persist_preferences: bool,
    pub lib_editor: crate::ui::LibEditorState,
    pub placement_orientation: i32,
    pub cursor_world: (i32, i32),
    pub file_path: String,
    pub current_file: Option<PathBuf>,
    pub recent_files: Vec<String>,
    pub last_dir: PathBuf,
    pub save_format: SaveFormat,
    pub status_msg: String,
    pub theme_mode: ThemeMode,
    pub system_is_dark: bool,
    pub layout: Layout,
    pub collection_search: String,
    pub selected_collection_sym: Option<i32>,
    pub dragging_symbol: Option<i32>,
    pub last_collection_click: Option<(i32, std::time::Instant)>,
    pub last_placed_sym: Option<i32>,
    pub show_cade_native_catalog: bool,
    pub cade_category_filter: Option<SymbolCategory>,
    // Biblioteca Canônica D2
    pub canonical_search: String,
    pub canonical_family_filter: Option<String>,
    pub canonical_kind_filter: Option<String>,
    pub canonical_page: usize,
    pub selected_canonical_id: Option<String>,
    pub dragging_canonical_id: Option<String>,
    pub last_canonical_click: Option<(String, std::time::Instant)>,
    pub prop_tab: usize,
    pub xref_search: String,
    pub left_dock_tab: usize,
    pub selected_recent_project: Option<String>,
    pub last_recent_project_click: Option<(String, std::time::Instant)>,
    pub show_confirm_delete_modal: bool,
    pub project_to_delete: Option<String>,
    pub left_dock_collapsed: bool,
    pub right_dock_collapsed: bool,
    pub open_menu: Option<ActiveMenu>,
    pub show_about_modal: bool,
    pub show_export_modal: bool,
    pub show_print_modal: bool,
    pub show_page_properties_modal: bool,
    pub show_color_modal: bool,
    pub page_prop_name: String,
    pub page_prop_title: String,
    pub page_prop_subtitle: String,
    pub page_prop_entity: String,
    pub page_prop_author: String,
    pub page_prop_width_mm: String,
    pub page_prop_height_mm: String,
    pub page_prop_format: crate::model::PageFormat,
    pub page_prop_cajetin_style: crate::model::CajetinStyle,
    pub page_prop_checked_by: String,
    pub page_prop_checked_date: String,
    pub page_prop_drawn_date: String,
    pub page_prop_sheet: String,
    pub page_prop_file_ref: String,
    pub page_prop_signature: String,
    pub pending_color_hex: String,
    pub pending_color_int: i32,
    pub export_format: ExportFormat,
    pub export_scope: ExportScope,
    pub export_page_index: usize,
    pub export_include_cajetin: bool,
    pub export_show_terminals: bool,
    pub export_monochrome: bool,
    pub print_scope: ExportScope,
    pub print_page_index: usize,
    pub print_include_cajetin: bool,
    pub print_include_parts: bool,
    pub print_monochrome: bool,
    pub open_submenu: Option<&'static str>,
    pub show_full_crosshair: bool,
    pub show_text_grid: bool,
    pub show_alignment_guides: bool,
    pub keep_headers_visible: bool,
    pub show_cell_bounds: bool,
    pub show_terminals: bool,
    pub show_cajetin: bool,
    pub show_project_properties_modal: bool,
    pub show_settings_modal: bool,
    pub show_shortcuts_modal: bool,
    /// Janela das cores dos condutores aberta.
    pub show_wire_colors: bool,
    /// Ponto onde o fio em curso continua (ferramenta Fio).
    pub wire_anchor: Option<(i32, i32)>,
    /// Pontos de partida dos troços já feitos no fio em curso, para o `Backspace`.
    pub wire_run: Vec<(i32, i32)>,
    /// Cores dos condutores (preferência do utilizador, vale para todos os projetos).
    pub wire_colors: crate::wires::WireColors,
    /// Texto a meio de ser escrito nos campos de cor.
    pub wire_color_drafts: std::collections::HashMap<crate::wires::Conductor, String>,
    pub show_text_editor_modal: bool,
    pub text_editor_item_id: Option<i32>,
    pub text_editor_is_new: bool,
    pub text_editor_content: text_editor::Content,
    pub text_editor_subvariant: i32,
    pub text_editor_size_world: f32,
    pub text_editor_bold: bool,
    pub text_editor_orientation: i32,
    pub text_editor_color: i32,
    pub proj_prop_title: String,
    pub proj_prop_entity: String,
    pub proj_prop_author: String,
    pub proj_prop_version: String,
    pub proj_prop_auto_save: bool,
    pub focus_canvas: bool,
    pub undo_stack: Vec<SchematicDocument>,
    pub redo_stack: Vec<SchematicDocument>,
    pub drag_undo_snapshot: Option<SchematicDocument>,
    /// Cópia de recuperação desta janela (ausente em testes).
    recovery: Option<RecoverySession>,
    /// Cópias de sessões anteriores à espera de decisão; a primeira está em exibição.
    pub pending_recoveries: Vec<PendingRecovery>,
    /// Cabos e nós ligados aos elementos em arraste, fotografados no início do movimento.
    drag_attachments: Option<DragAttachments>,
    pub clipboard: Option<Vec<SchematicItem>>,
    pub copied_info: Option<(String, String, [String; 9])>,
}

fn load_recent_files(dir: &std::path::Path) -> Vec<String> {
    let mut files = Vec::new();
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.flatten() {
            let p = entry.path();
            if let Some(ext) = p.extension().and_then(|s| s.to_str()) {
                if matches!(ext, "cad" | "qet" | "json" | "toml") {
                    files.push(p.to_string_lossy().to_string());
                }
            }
        }
    }
    files.sort();
    files
}

fn default_projects_dir() -> PathBuf {
    crate::paths::find_bundled_projects_dir()
}

async fn pick_save_project_path(
    lang: crate::i18n::AppLanguage,
    title: String,
    start_dir: PathBuf,
    default_name: String,
    preferred_fmt: SaveFormat,
) -> Option<PathBuf> {
    let mut dialog = rfd::AsyncFileDialog::new()
        .set_title(&title)
        .set_directory(&start_dir)
        .set_file_name(&default_name);

    let mut order = vec![preferred_fmt];
    for fmt in SaveFormat::ALL {
        if fmt != preferred_fmt {
            order.push(fmt);
        }
    }
    for fmt in order {
        dialog = dialog.add_filter(lang.tr(fmt.filter_label()), &[fmt.extension()]);
    }

    dialog.save_file().await.map(|h| h.path().to_path_buf())
}

impl CadeSimuApp {
    pub fn new() -> (Self, iced::Task<Message>) {
        Self::with_preferences(crate::prefs::Preferences::default())
    }

    // Apenas a criação de uma folha usa os textos iniciais localizados.
    // Trocar o idioma nunca altera dados de uma folha já aberta.
    fn example(lang: crate::i18n::AppLanguage) -> SchematicDocument {
        let mut doc = build_dol_starter_preset();
        doc.title_block = Self::blank(lang).title_block;
        doc
    }

    fn blank(lang: crate::i18n::AppLanguage) -> SchematicDocument {
        let mut doc = SchematicDocument::default();
        doc.title_block.title = lang.tr("Partida Direta Trifásica").into();
        doc.title_block.subtitle = lang.tr("Potência e Comando").into();
        doc.title_block.checked_by = lang.tr("Engenharia").into();
        doc
    }

    fn with_preferences(prefs: crate::prefs::Preferences) -> (Self, iced::Task<Message>) {
        let doc = Self::example(prefs.language);
        let examples_dir = default_projects_dir();
        let last_dir = crate::paths::default_writable_dir(Some(&examples_dir));
        let default_file = last_dir.join("partida_direta.cad");
        let layout = Layout::new(1420.0);
        let pages = vec![crate::model::ProjectPage::new(
            1,
            prefs.language.tr("Potência e Comando"),
            doc.clone(),
        )];
        let recent_files = load_recent_files(&examples_dir);
        (
            Self {
                doc,
                pages,
                active_page_index: 0,
                is_modified: false,
                editing_page_name: None,
                editing_page_target: None,
                editing_page_number: None,
                last_page_tab_click: None,
                page_context_menu: None,
                show_close_last_page_modal: false,
                pending_close_after_save: false,
                qet_project: None,
                parts: Default::default(),
                show_parts_list: false,
                conversion_report: None,
                active_category: SymbolCategory::BreakersRelays,
                tool: EditorTool::Select,
                selected_id: None,
                selected_ids: std::collections::HashSet::new(),
                context_menu: None,
                library_domain: 0,
                library_open_group: None,
                drag_copy_map: std::collections::HashMap::new(),
                is_shift_pressed: false,
                is_ctrl_pressed: false,
                is_alt_pressed: false,
                sim_running: false,
                sim_paused: false,
                sim_all_pages: true,
                active_drive_popup_id: None,
                show_grid: true,
                snap_to_grid: true,
                grid_density: crate::model::GridDensity::Medium,
                show_texts: true,
                auto_connect: true,
                auto_disconnect: false,
                zoom: 3.2,
                pan: Vector::new(35.0, 20.0),
                zoom_history: Vec::new(),
                active_fill_color: 0x0025_63EB,
                language: prefs.language,
                persist_preferences: false,
                lib_editor: crate::ui::LibEditorState::default(),
                placement_orientation: 0,
                cursor_world: (0, 0),
                file_path: default_file.to_string_lossy().to_string(),
                current_file: Some(default_file),
                recent_files,
                last_dir,
                save_format: SaveFormat::Json,
                status_msg: prefs.language.tr("Pronto - RustSimu ativo").to_owned(),
                theme_mode: ThemeMode::Dark,
                system_is_dark: crate::theme::detect_system_dark(),
                layout,
                collection_search: String::new(),
                selected_collection_sym: Some(6003),
                dragging_symbol: None,
                last_collection_click: None,
                last_placed_sym: None,
                show_cade_native_catalog: true,
                cade_category_filter: None,
                canonical_search: String::new(),
                canonical_family_filter: None,
                canonical_kind_filter: None,
                canonical_page: 0,
                selected_canonical_id: Some("00001".to_string()),
                dragging_canonical_id: None,
                last_canonical_click: None,
                prop_tab: 0,
                xref_search: String::new(),
                left_dock_tab: 0,
                selected_recent_project: None,
                last_recent_project_click: None,
                show_confirm_delete_modal: false,
                project_to_delete: None,
                left_dock_collapsed: false,
                right_dock_collapsed: false,
                open_menu: None,
                show_about_modal: false,
                show_export_modal: false,
                show_print_modal: false,
                show_page_properties_modal: false,
                show_color_modal: false,
                page_prop_name: prefs.language.tr("Potência e Comando").to_string(),
                page_prop_title: String::new(),
                page_prop_subtitle: String::new(),
                page_prop_entity: String::new(),
                page_prop_author: String::new(),
                page_prop_width_mm: "210".to_string(),
                page_prop_height_mm: "279".to_string(),
                page_prop_format: crate::model::PageFormat::A4Horizontal,
                page_prop_cajetin_style: crate::model::CajetinStyle::Cajetin1,
                page_prop_checked_by: prefs.language.tr("Engenharia").to_string(),
                page_prop_checked_date: "31/10/2026".to_string(),
                page_prop_drawn_date: "31/10/2026".to_string(),
                page_prop_sheet: "1 / 1".to_string(),
                page_prop_file_ref: "DOL_3F.cad".to_string(),
                page_prop_signature: String::new(),
                pending_color_hex: "#000000".to_string(),
                pending_color_int: 0,
                export_format: ExportFormat::Cad,
                export_scope: ExportScope::Page,
                export_page_index: 0,
                export_include_cajetin: true,
                export_show_terminals: false,
                export_monochrome: false,
                print_scope: ExportScope::Page,
                print_page_index: 0,
                print_include_cajetin: true,
                print_include_parts: true,
                print_monochrome: false,
                open_submenu: None,
                show_full_crosshair: false,
                show_text_grid: false,
                show_alignment_guides: false,
                keep_headers_visible: false,
                show_cell_bounds: false,
                show_terminals: true,
                show_cajetin: true,
                show_project_properties_modal: false,
                show_settings_modal: false,
                show_shortcuts_modal: false,
                show_wire_colors: false,
                wire_anchor: None,
                wire_run: Vec::new(),
                wire_colors: prefs.wire_colors,
                wire_color_drafts: Default::default(),
                show_text_editor_modal: false,
                text_editor_item_id: None,
                text_editor_is_new: false,
                text_editor_content: text_editor::Content::new(),
                text_editor_subvariant: 0,
                text_editor_size_world: 3.2,
                text_editor_bold: false,
                text_editor_orientation: 0,
                text_editor_color: 0,
                proj_prop_title: String::new(),
                proj_prop_entity: String::new(),
                proj_prop_author: String::new(),
                proj_prop_version: "Rev 1.0".to_string(),
                proj_prop_auto_save: false,
                focus_canvas: false,
                undo_stack: Vec::new(),
                redo_stack: Vec::new(),
                drag_undo_snapshot: None,
                drag_attachments: None,
                recovery: None,
                pending_recoveries: Vec::new(),
                clipboard: None,
                copied_info: None,
            },
            iced::Task::none(),
        )
    }

    /// Abre o aplicativo com registro de falhas e recuperação de projetos não salvos.
    pub fn launch() -> (Self, iced::Task<Message>) {
        let (mut app, task) = Self::with_preferences(crate::prefs::Preferences::load());
        app.persist_preferences = true;
        app.start_recovery(&crate::recovery::recovery_dir());
        (app, task)
    }

    pub fn is_dark(&self) -> bool {
        match self.theme_mode.resolve(self.system_is_dark) {
            crate::theme::AppTheme::Dark => true,
            crate::theme::AppTheme::Light => false,
        }
    }

    pub fn theme(&self) -> Theme {
        self.theme_mode.resolve(self.system_is_dark).theme()
    }

    pub fn subscription(&self) -> Subscription<Message> {
        let mut subs = Vec::new();
        if self.sim_running && !self.sim_paused {
            let period_ms = self.doc.settings.sim_tick_period_ms();
            subs.push(
                iced::time::every(Duration::from_millis(period_ms)).map(|_| Message::SimTick),
            );
        }
        if self.recovery.is_some() {
            subs.push(
                iced::time::every(crate::recovery::AUTOSAVE_PERIOD).map(|_| Message::RecoveryTick),
            );
        }
        if self.theme_mode == ThemeMode::System {
            subs.push(
                iced::time::every(Duration::from_secs(4)).map(|_| Message::RefreshSystemTheme),
            );
        }
        if self.layout.drag.is_some() {
            subs.push(iced::event::listen_with(
                |event, _status, _window| match event {
                    iced::Event::Mouse(iced::mouse::Event::CursorMoved { position }) => {
                        Some(Message::LayoutMsg(crate::layout::Msg::DragMove(position.x)))
                    }
                    iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                        iced::mouse::Button::Left,
                    )) => Some(Message::LayoutMsg(crate::layout::Msg::DragEnd)),
                    _ => None,
                },
            ));
        }
        subs.push(
            iced::window::resize_events().map(|(_id, size)| {
                Message::LayoutMsg(crate::layout::Msg::WindowResized(size.width))
            }),
        );
        subs.push(iced::event::listen_with(
            |event, status, _window| match event {
                iced::Event::Keyboard(iced::keyboard::Event::ModifiersChanged(modifiers)) => {
                    Some(Message::ModifiersChanged(modifiers))
                }
                iced::Event::Mouse(iced::mouse::Event::ButtonReleased(
                    iced::mouse::Button::Left,
                )) if status == iced::event::Status::Ignored => Some(Message::GlobalMouseReleased),
                iced::Event::Keyboard(iced::keyboard::Event::KeyPressed {
                    key, modifiers, ..
                }) => {
                    let is_escape = matches!(
                        key,
                        iced::keyboard::Key::Named(iced::keyboard::key::Named::Escape)
                    );
                    if is_escape || status == iced::event::Status::Ignored {
                        shortcuts::map_keyboard_shortcut(key, modifiers)
                    } else {
                        None
                    }
                }
                _ => None,
            },
        ));
        Subscription::batch(subs)
    }

    pub fn update(&mut self, message: Message) -> iced::Task<Message> {
        let page_before = (self.active_page_index, self.pages.len());
        let task = self.dispatch(message);
        // O histórico guarda uma única folha: aplicá-lo a outra substituiria o seu conteúdo.
        if page_before != (self.active_page_index, self.pages.len()) {
            self.clear_history();
        }
        task
    }

    fn dispatch(&mut self, message: Message) -> iced::Task<Message> {
        // Se um menu suspenso estiver aberto e o usuário disparar uma ação qualquer, fecha o menu automaticamente
        if !matches!(
            message,
            Message::ToggleMenu(_)
                | Message::ToggleSubmenu(_)
                | Message::CloseMenu
                | Message::SimTick
                | Message::RecoveryTick
                | Message::RefreshSystemTheme
                | Message::SystemThemeDetected(_)
                | Message::ModifiersChanged(_)
                | Message::Canvas(CanvasMessage::CursorMoved(_, _))
        ) {
            self.open_menu = None;
            self.context_menu = None;
        }

        match message {
            Message::CloseContextMenu => iced::Task::none(),
            Message::ShowPartsList
            | Message::PartsEdit(..)
            | Message::PartsToggleExcluded(..)
            | Message::PartsEditManual(..)
            | Message::PartsAddManual
            | Message::PartsRemoveManual(_)
            | Message::PartsCurrency(_)
            | Message::ExportPartsCsv
            | Message::PartsCsvChosen(_) => self.update_parts(message),
            Message::CloseConversionReport => {
                self.conversion_report = None;
                iced::Task::none()
            }
            Message::ModifiersChanged(modifiers) => {
                self.is_shift_pressed = modifiers.shift();
                self.is_ctrl_pressed = modifiers.control() || modifiers.command();
                self.is_alt_pressed = modifiers.alt();
                iced::Task::none()
            }
            Message::RecoveryTick
            | Message::RestoreRecovery
            | Message::DiscardRecovery
            | Message::PostponeRecovery => {
                self.update_recovery(message);
                iced::Task::none()
            }
            Message::NewDocument
            | Message::LoadPresetDol
            | Message::OpenFileDialog
            | Message::FileOpened(_)
            | Message::SelectSaveFormat(_)
            | Message::SaveDocument
            | Message::SaveFileDialog
            | Message::FileSaved(_)
            | Message::OpenExportModal
            | Message::CloseExportModal
            | Message::SelectExportFormat(_)
            | Message::SelectExportScope(_)
            | Message::SelectExportPage(_)
            | Message::ToggleExportCajetin(_)
            | Message::ToggleExportShowTerminals(_)
            | Message::ToggleExportMonochrome(_)
            | Message::ConfirmExport
            | Message::FileExported(..)
            | Message::FilePathChanged(_)
            | Message::LoadFromPath
            | Message::SaveAsCad
            | Message::SaveAsJson
            | Message::SaveAsToml
            | Message::CloseDocument
            | Message::SaveAll
            | Message::SaveCopyDialog
            | Message::FileCopySaved(_)
            | Message::ClearRecentFiles
            | Message::PrintDocument
            | Message::OpenPrintModal
            | Message::OpenPrintPreview
            | Message::ClosePrintModal
            | Message::SelectPrintScope(_)
            | Message::SelectPrintPage(_)
            | Message::TogglePrintCajetin(_)
            | Message::TogglePrintParts(_)
            | Message::TogglePrintMonochrome(_)
            | Message::ConfirmPrint
            | Message::SavePrintPdf
            | Message::ExportDrawnRegionImage(_)
            | Message::RecentProjectSelected(_)
            | Message::SelectRecentProject(_)
            | Message::RequestDeleteRecentProject(_)
            | Message::ConfirmDeleteRecentProject
            | Message::CancelDeleteRecentProject
            | Message::DeleteRecentProject(_)
            | Message::ExportDialog => self.update_file(message),

            Message::Undo
            | Message::Redo
            | Message::Cut
            | Message::Copy
            | Message::Paste
            | Message::Duplicate
            | Message::DeleteSelected
            | Message::BackspacePressed
            | Message::SelectAll
            | Message::DeselectAll
            | Message::InvertSelection
            | Message::GroupSelected
            | Message::UngroupSelected
            | Message::PasteAtOriginalPos
            | Message::CopyElementInfo
            | Message::PasteElementInfo
            | Message::RotateClockwise
            | Message::RotateCounterClockwise
            | Message::RotateSelectedOrTool
            | Message::MirrorHorizontal
            | Message::MirrorVertical
            | Message::MirrorSelectedOrTool
            | Message::AlignToGrid
            | Message::FitToPage
            | Message::InsertLastElement
            | Message::NudgeSelection(_, _)
            | Message::ColorElement
            | Message::CloseColorModal
            | Message::SelectColor(_)
            | Message::InputColorHex(_)
            | Message::ConfirmColorModal
            | Message::ApplyColor(_)
            | Message::InsertImageDialog
            | Message::ImageFileSelected(_)
            | Message::AddGridRow
            | Message::RemoveGridRow
            | Message::AddGridCol
            | Message::RemoveGridCol
            | Message::CancelAction
            | Message::GlobalMouseReleased => self.update_edit(message),

            Message::SelectPage(_)
            | Message::AddPageBefore(_)
            | Message::AddPageAfter(_)
            | Message::DeletePage(_)
            | Message::MovePage(..)
            | Message::StartEditingPageName(_)
            | Message::UpdateEditingPageName(_)
            | Message::CommitEditingPageName
            | Message::StartEditingPageNumber(_)
            | Message::UpdateEditingPageNumber(_)
            | Message::CommitEditingPageNumber
            | Message::TogglePageContextMenu(_)
            | Message::ClosePageContextMenu
            | Message::SaveAndCloseLastPage
            | Message::ConfirmCloseLastPage
            | Message::CancelCloseLastPage
            | Message::PrevFolio
            | Message::NextFolio
            | Message::SelectFolio(_)
            | Message::OpenPagePropertiesModal
            | Message::ClosePagePropertiesModal
            | Message::EditPagePropName(_)
            | Message::EditPagePropTitle(_)
            | Message::EditPagePropSubtitle(_)
            | Message::EditPagePropEntity(_)
            | Message::EditPagePropAuthor(_)
            | Message::EditPagePropWidthMm(_)
            | Message::EditPagePropHeightMm(_)
            | Message::SelectPagePropFormat(_)
            | Message::SelectPagePropCajetinStyle(_)
            | Message::EditPagePropCheckedBy(_)
            | Message::EditPagePropCheckedDate(_)
            | Message::EditPagePropDrawnDate(_)
            | Message::EditPagePropSheet(_)
            | Message::EditPagePropFileRef(_)
            | Message::EditPagePropSignature(_)
            | Message::ApplyPageProperties => self.update_pages(message),

            Message::OpenLibraryManager
            | Message::CloseLibraryManager
            | Message::OpenSymbolEditor
            | Message::CloseSymbolEditor
            | Message::LibSelectLibrary(_)
            | Message::LibSelectSymbol(_)
            | Message::LibEditNewLibName(_)
            | Message::LibEditNewSymName(_)
            | Message::LibCreateLibrary
            | Message::LibDeleteLibrary
            | Message::LibNewSymbol
            | Message::LibEditSelectedSymbol
            | Message::LibDeleteSymbol
            | Message::LibSetTool(_)
            | Message::LibSetZoom(_)
            | Message::LibToggleSnap(_)
            | Message::LibEditPinLabel(_)
            | Message::LibEditTextContent(_)
            | Message::LibCanvasClick(..)
            | Message::LibFinishPolygon
            | Message::LibUndoPrimitive
            | Message::LibNormalizeSymbol
            | Message::LibSaveSymbol => self.update_lib_editor(message),
            Message::OpenProjectPropertiesModal
            | Message::CloseProjectPropertiesModal
            | Message::EditProjectPropTitle(_)
            | Message::EditProjectPropEntity(_)
            | Message::EditProjectPropAuthor(_)
            | Message::EditProjectPropVersion(_)
            | Message::ToggleProjectAutoSave(_)
            | Message::ApplyProjectProperties => self.update_pages(message),

            Message::SelectCategory(_)
            | Message::CollectionSearchChanged(_)
            | Message::SetLibraryDomain(_)
            | Message::ToggleLibraryGroup(_)
            | Message::FocusPartSearch
            | Message::SelectCollectionSymbol(_)
            | Message::StartSymbolDrag(_)
            | Message::InsertSelectedCollectionSymbol
            | Message::SetLibraryModeCade(_)
            | Message::SelectCadeCategoryFilter(_)
            | Message::CanonicalSearchChanged(_)
            | Message::SelectCanonicalFamily(_)
            | Message::SelectCanonicalKind(_)
            | Message::SelectCanonicalPage(_)
            | Message::NextCanonicalPage
            | Message::PrevCanonicalPage
            | Message::SelectCanonicalSymbol(_)
            | Message::StartCanonicalSymbolDrag(_)
            | Message::InsertSelectedCanonicalSymbol
            | Message::SelectFluidsimClass(_)
            | Message::PlaceFluidsimClass(_) => self.update_library(message),

            Message::EditTag(_)
            | Message::EditFunction(_)
            | Message::EditValue(_)
            | Message::EditPin(..)
            | Message::SetValveConfig(_)
            | Message::ToggleShowTag(_)
            | Message::ToggleShowValue(_)
            | Message::EditTitleBlockTitle(_)
            | Message::EditTitleBlockSubtitle(_)
            | Message::EditTitleBlockAuthor(_)
            | Message::SelectPropTab(_)
            | Message::SetLampColor(_)
            | Message::SetWireCustomColor(_)
            | Message::SetPulseDuration(_)
            | Message::TogglePulsingSignaling(_)
            | Message::SetCoilPattern(_)
            | Message::SetTimerBaseValue(_)
            | Message::SetTimerScaleMultiplier(_)
            | Message::AdjustTimerPreset(_)
            | Message::ApplyTimerQuickPreset(_)
            | Message::SetTimerCyclicOffBaseValue(_)
            | Message::SetTimerCyclicOffMultiplier(_)
            | Message::AdjustTimerCyclicOff(_)
            | Message::ResetTimerSimulation(_)
            | Message::ApplyTerminalStripTagPreset(_)
            | Message::ApplyIecNumberingPreset(_)
            | Message::SelectPinSequence(_)
            | Message::NavigateToElement { .. }
            | Message::RenumberTerminalStrip(_)
            | Message::RenumberAllTerminalStrips
            | Message::XrefSearchChanged(_)
            | Message::EditItemTrailingText(_)
            | Message::EditItemArcStart(_)
            | Message::EditItemArcSweep(_)
            | Message::SetItemTextSubvariant(_)
            | Message::SetItemTextSize(_)
            | Message::AdjustItemTextSize(_)
            | Message::ToggleItemTextBold
            | Message::SetItemTextOrientation(_)
            | Message::SetItemGraphicLineStyle(_)
            | Message::SetItemGraphicStrokeWidth(_)
            | Message::AdjustItemGraphicStrokeWidth(_)
            | Message::ToggleItemGraphicFill
            | Message::ToggleItemRectRounded
            | Message::SetItemArcSweepPreset(_)
            | Message::SetPneuPressureUnit(_)
            | Message::SetPneuPressureValue(_)
            | Message::AdjustPneuPressure(_)
            | Message::SetPneuFlowUnit(_)
            | Message::SetPneuFlowValue(_)
            | Message::AdjustPneuFlow(_)
            | Message::SetDetectorMode(_)
            | Message::SetActuatorValveType(_)
            | Message::SetActuatorCoilTags(_, _)
            | Message::SetActuatorLimitTags(_, _)
            | Message::AdjustActuatorSpeeds(_, _) => self.update_properties(message),

            Message::ToggleSimulation
            | Message::SimStartStop
            | Message::SimPressOnPage { .. }
            | Message::SimReleaseOnPage { .. }
            | Message::PauseSimulation
            | Message::StepSimulation
            | Message::StopSimulation
            | Message::SimTick
            | Message::SetSimAllPages(_)
            | Message::TriggerRcdTest(_)
            | Message::TriggerPopOvervoltage(_)
            | Message::SetDriveSetpoint { .. }
            | Message::ToggleDriveRun { .. }
            | Message::CloseDrivePopup => self.update_simulation(message),

            Message::SelectTool(_)
            | Message::SetWireThickness(_)
            | Message::ToggleGrid(_)
            | Message::ZoomIn
            | Message::ZoomOut
            | Message::ZoomReset
            | Message::ZoomFit
            | Message::ZoomContent
            | Message::ZoomPrevious
            | Message::CenterOnCursor
            | Message::SetLanguage(_)
            | Message::SetActiveFillColor(_)
            | Message::ToggleShowTexts
            | Message::SetTextVisibility(_)
            | Message::ToggleAutoConnect
            | Message::ToggleAutoDisconnect
            | Message::SetGridDensity(_)
            | Message::ToggleSnap
            | Message::ToggleFullCrosshair
            | Message::ToggleTextGrid
            | Message::ToggleAlignmentGuides
            | Message::ToggleKeepHeadersVisible
            | Message::ToggleCellBounds
            | Message::ToggleShowTerminals
            | Message::ToggleShowCajetin
            | Message::SetSheetBgPreset(_)
            | Message::CycleTheme
            | Message::SetThemeMode(_)
            | Message::RefreshSystemTheme
            | Message::SystemThemeDetected(_)
            | Message::LayoutMsg(_)
            | Message::ToggleLeftDockCollapse
            | Message::ToggleRightDockCollapse
            | Message::SelectLeftDockTab(_)
            | Message::ShowProjectsDock
            | Message::ToggleFocusCanvas
            | Message::ToggleMenu(_)
            | Message::ToggleSubmenu(_)
            | Message::CloseMenu
            | Message::OpenSettingsModal
            | Message::CloseSettingsModal
            | Message::OpenShortcutsModal
            | Message::CloseShortcutsModal
            | Message::OpenWireColors
            | Message::CloseWireColors
            | Message::SetWireColorHex(..)
            | Message::PickWireColor(..)
            | Message::SwapPeStripe
            | Message::ResetWireColors
            | Message::ShowAbout
            | Message::CloseAbout
            | Message::ExitApplication
            | Message::OpenTextEditorModal(_)
            | Message::CloseTextEditorModal
            | Message::ConfirmTextEditorModal
            | Message::TextEditorAction(_)
            | Message::SetTextEditorSubvariant(_)
            | Message::SetTextEditorSize(_)
            | Message::AdjustTextEditorSize(_)
            | Message::ToggleTextEditorBold
            | Message::SetTextEditorOrientation(_)
            | Message::SetTextEditorColor(_)
            | Message::Canvas(_) => self.update_view_layout(message),
        }
    }

    pub fn view(&self) -> Element<'_, Message> {
        let workspace_body: Element<'_, Message> = if self.focus_canvas {
            iced::widget::container(crate::ui::view_sheet_panel(self))
                .width(Length::Fill)
                .height(Length::Fill)
                .style(crate::theme::workspace)
                .into()
        } else {
            // As propriedades só aparecem com algo selecionado, e nunca a simular.
            let right_hidden = self.sim_running
                || self.show_parts_list
                || (self.selected_id.is_none() && self.selected_ids.is_empty());
            self.layout.view(
                self.left_dock_collapsed,
                self.right_dock_collapsed,
                right_hidden,
                Message::LayoutMsg,
                |kind| match kind {
                    Kind::Collections => crate::ui::view_collections_panel(self),
                    Kind::Sheet => crate::ui::view_sheet_panel(self),
                    Kind::Properties => crate::ui::view_properties_panel(self),
                },
            )
        };

        let main_ui = column![
            crate::ui::view_menubar(self),
            crate::ui::view_toolbar(self),
            workspace_body,
            crate::ui::view_statusbar(self),
        ]
        .width(Length::Fill)
        .height(Length::Fill);

        let mut layers: Vec<Element<'_, Message>> = vec![main_ui.into()];

        // Menu suspenso flutuante: renderizado em camada sobreposta sem empurrar a toolbar ou o canvas
        if let Some(active) = self.open_menu {
            let backdrop = column![
                Space::with_height(MENU_H),
                mouse_area(Space::new(Length::Fill, Length::Fill))
                    .on_press(Message::ToggleMenu(None)),
            ]
            .width(Length::Fill)
            .height(Length::Fill);

            let dropdown_content = column![
                Space::with_height(MENU_H),
                crate::ui::view_dropdown_menu(self, active),
            ]
            .width(Length::Fill);

            let menu_overlay = stack![backdrop, dropdown_content,]
                .width(Length::Fill)
                .height(Length::Fill);

            layers.push(menu_overlay.into());
        }

        if let Some((id, at)) = self.context_menu {
            layers.push(crate::ui::context_menu::view_context_menu(self, id, at));
        }

        // Modal Sobre o RustSimu: camada modal elevada com escurecimento de fundo
        if self.show_about_modal {
            layers.push(crate::ui::view_about_modal(self));
        }

        // Modal de Exportação Universal (Decisão D1)
        if self.show_export_modal {
            layers.push(crate::ui::view_export_modal(self));
        }

        // Modal de Impressão Vetorial
        if self.show_print_modal {
            layers.push(crate::ui::view_print_modal(self));
        }

        if let Some(report) = &self.conversion_report {
            layers.push(crate::ui::modals::view_conversion_report_modal(
                self, report,
            ));
        }

        // Modal de Propriedades da Página
        if self.show_page_properties_modal {
            layers.push(crate::ui::view_page_properties_modal(self));
        }

        // Modal de Propriedades do Projeto
        if self.show_project_properties_modal {
            layers.push(crate::ui::view_project_properties_modal(self));
        }

        // Modal de Configurações Gerais
        if self.show_settings_modal {
            layers.push(crate::ui::view_settings_modal(self));
        }

        if self.show_wire_colors {
            layers.push(crate::ui::wire_colors::view_wire_colors_modal(self));
        }

        // Modal de Atalhos de Teclado
        if self.show_shortcuts_modal {
            layers.push(crate::ui::view_shortcuts_modal(self));
        }

        // Modal de Seleção de Cor do Elemento
        if self.show_color_modal {
            layers.push(crate::ui::view_color_modal(self));
        }

        // Modal Editor Completo de Texto (`tipo == 8`)
        if self.show_text_editor_modal {
            layers.push(crate::ui::view_text_editor_modal(self));
        }

        // Modal Gerenciador de Bibliotecas (.lib, DLG 132)
        if self.lib_editor.open_manager {
            layers.push(crate::ui::view_library_manager_modal(self));
        }

        // Modal Editor Visual de Símbolos (.lib, DLG 133)
        if self.lib_editor.open_editor {
            layers.push(crate::ui::view_symbol_editor_modal(self));
        }

        // Modal de Confirmação de Exclusão de Projeto Recente
        if self.show_confirm_delete_modal {
            layers.push(crate::ui::view_confirm_delete_project_modal(self));
        }

        // Modal de Aviso de Fechamento ao Excluir a Última Folha
        if self.show_close_last_page_modal {
            layers.push(crate::ui::view_close_last_page_modal(self));
        }

        // Projeto não salvo de uma sessão anterior
        if let Some(pending) = self.pending_recoveries.first() {
            layers.push(crate::ui::view_recovery_modal(self, &pending.copy));
        }

        // Popup flutuante do Variador CA/CC ao vivo na simulação (DLG 220 / 222)
        if self.sim_running && self.active_drive_popup_id.is_some() {
            layers.push(crate::ui::view_drive_popup_modal(self));
        }

        Stack::with_children(layers)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }

    pub fn view_toolbar(&self) -> Element<'_, Message> {
        crate::ui::view_toolbar(self)
    }
}
