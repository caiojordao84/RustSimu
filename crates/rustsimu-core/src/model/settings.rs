//! As opções de um projeto: grelha, folha, moldura, legenda e o que se mostra.

use serde::{Deserialize, Serialize};

use super::{GRID_MODULE_UNITS, SUB_GRID_UNITS};

/// Densidade da grade do diagrama (pontos por centímetro / passo da grade).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum GridDensity {
    Fine, // 10 pts/cm -> passo 3 (Meio Módulo 2 mm)
    #[default]
    Medium, // 5 pts/cm  -> passo 6 (Módulo Principal 4 mm)
    Coarse, // 2.5 pts/cm -> passo 12 (Passo Duplo 8 mm)
}

impl GridDensity {
    pub const ALL: [GridDensity; 3] = [GridDensity::Fine, GridDensity::Medium, GridDensity::Coarse];

    /// Nome curto, para os menus.
    pub fn short_label(self) -> &'static str {
        match self {
            GridDensity::Fine => "Fino (2 mm)",
            GridDensity::Medium => "Médio (4 mm)",
            GridDensity::Coarse => "Largo (8 mm)",
        }
    }

    /// Código guardado nas preferências.
    pub fn code(self) -> &'static str {
        match self {
            GridDensity::Fine => "fino",
            GridDensity::Medium => "medio",
            GridDensity::Coarse => "largo",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|d| d.code() == code)
    }

    pub fn label(self) -> &'static str {
        match self {
            GridDensity::Fine => "Fina (10 pts/cm - 2 mm)",
            GridDensity::Medium => "Média (5 pts/cm - 4 mm)",
            GridDensity::Coarse => "Larga (2.5 pts/cm - 8 mm)",
        }
    }

    pub fn step(self) -> i32 {
        match self {
            GridDensity::Fine => SUB_GRID_UNITS as i32,
            GridDensity::Medium => GRID_MODULE_UNITS as i32,
            GridDensity::Coarse => (GRID_MODULE_UNITS * 2.0) as i32,
        }
    }
}

/// Estilo de traço para figuras vetoriais auxiliares (`tipo == 1..=4`), mapeado em `extra_int1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum GraphicLineStyle {
    #[default]
    Solid = 0,
    Dash = 1,
    Dot = 2,
    DashDot = 3,
}

impl GraphicLineStyle {
    pub const ALL: [GraphicLineStyle; 4] = [
        GraphicLineStyle::Solid,
        GraphicLineStyle::Dash,
        GraphicLineStyle::Dot,
        GraphicLineStyle::DashDot,
    ];

    pub fn from_raw(val: i32) -> Self {
        match val {
            1 => GraphicLineStyle::Dash,
            2 => GraphicLineStyle::Dot,
            3 => GraphicLineStyle::DashDot,
            _ => GraphicLineStyle::Solid,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            GraphicLineStyle::Solid => "Contínuo",
            GraphicLineStyle::Dash => "Tracejado",
            GraphicLineStyle::Dot => "Pontilhado",
            GraphicLineStyle::DashDot => "Traço-Ponto",
        }
    }
}

/// Formatos de folha suportados pelo CADe_SIMU (`DLG 130` / `Configuracion.cpp`).
// RE: 0x00434680 (`format_code` em `DocumentSettings`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum PageFormat {
    A4Vertical = 0,
    #[default]
    A4Horizontal = 1,
    A3Format1 = 2,
    A3Format2 = 3,
    Custom = 4,
}

impl PageFormat {
    pub const ALL: [PageFormat; 5] = [
        PageFormat::A4Vertical,
        PageFormat::A4Horizontal,
        PageFormat::A3Format1,
        PageFormat::A3Format2,
        PageFormat::Custom,
    ];

    pub fn from_code(code: i32) -> Self {
        match code {
            0 => PageFormat::A4Vertical,
            2 => PageFormat::A3Format1,
            3 => PageFormat::A3Format2,
            4 => PageFormat::Custom,
            _ => PageFormat::A4Horizontal,
        }
    }

    pub fn code(self) -> i32 {
        self as i32
    }

    pub fn label(self) -> &'static str {
        match self {
            PageFormat::A4Vertical => "A4 Vertical (210 x 297 mm)",
            PageFormat::A4Horizontal => "A4 Horizontal (297 x 210 mm)",
            PageFormat::A3Format1 => "A3 Formato 1 (420 x 297 mm)",
            PageFormat::A3Format2 => "A3 Formato 2 (297 x 420 mm)",
            PageFormat::Custom => "Personalizado",
        }
    }

    pub fn dimensions_mm(self, custom_w: i32, custom_h: i32) -> (f32, f32) {
        match self {
            PageFormat::A4Vertical => (210.0, 297.0),
            PageFormat::A4Horizontal => (297.0, 210.0),
            PageFormat::A3Format1 => (420.0, 297.0),
            PageFormat::A3Format2 => (297.0, 420.0),
            PageFormat::Custom => (custom_w.max(100) as f32, custom_h.max(100) as f32),
        }
    }
}

/// Estilo da legenda/carimbo (Cajetín) em `DLG 130` & `DLG 204`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum CajetinStyle {
    None = 0,
    #[default]
    Cajetin1 = 1,
    Cajetin2 = 2,
}

impl CajetinStyle {
    pub const ALL: [CajetinStyle; 3] = [
        CajetinStyle::None,
        CajetinStyle::Cajetin1,
        CajetinStyle::Cajetin2,
    ];
}

/// Bloco de legenda (Cajetín) do CADe_SIMU (serializado após `&&&` no formato `.cad`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct TitleBlock {
    pub drawn_date: String,
    pub drawn_by: String,
    pub checked_date: String,
    pub checked_by: String,
    pub entity: String,
    pub title: String,
    pub subtitle: String,
    pub sheet: String,
    pub file_ref: String,
    pub signature: String,
    /// Onde fica o que a folha mostra ("Quadro", "Máquina"); ver [`crate::sheet::sheet_tree`].
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub location: String,
    /// Para que serve ("Potência", "Comando").
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub function: String,
    /// O modelo do utilizador com que a legenda se desenha; sem ele, o do estilo da folha.
    /// Ver [`crate::sheet::title_block`].
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub design: Option<crate::model::title_block::Link>,
    /// Os campos do utilizador, pelo nome que têm no modelo.
    #[serde(default, skip_serializing_if = "std::collections::BTreeMap::is_empty")]
    pub extra: std::collections::BTreeMap<String, String>,
}

impl Default for TitleBlock {
    fn default() -> Self {
        Self {
            drawn_date: "31/10/2026".to_string(),
            drawn_by: "RustSimu".to_string(),
            checked_date: "31/10/2026".to_string(),
            checked_by: "Engenharia".to_string(),
            entity: "RustSimu".to_string(),
            title: "Partida Direta Trifasica".to_string(),
            subtitle: "Potencia e Comando".to_string(),
            sheet: "1 / 1".to_string(),
            file_ref: "DOL_3F.cad".to_string(),
            signature: "".to_string(),
            location: String::new(),
            function: String::new(),
            design: None,
            extra: Default::default(),
        }
    }
}

impl TitleBlock {
    /// A legenda de uma folha nova, só com a data.
    pub fn blank(date: String) -> Self {
        Self {
            drawn_date: date,
            drawn_by: String::new(),
            checked_date: String::new(),
            checked_by: String::new(),
            entity: String::new(),
            title: String::new(),
            subtitle: String::new(),
            sheet: String::new(),
            file_ref: String::new(),
            signature: String::new(),
            location: String::new(),
            function: String::new(),
            design: None,
            extra: Default::default(),
        }
    }
}

fn default_grid_cols() -> i32 {
    8
}

fn default_grid_rows() -> i32 {
    6
}

/// Configurações da folha e visualização do documento (serializadas entre `$$$` e `&&&`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DocumentSettings {
    pub format_code: i32,
    pub format_orientation: i32,
    pub border_ref: i32,
    pub show_pin_refs: i32,
    pub line_thickness: i32,
    pub color_mode: i32,
    pub sim_speed: i32,
    pub auto_number: i32,
    pub displace_lines: i32,
    /// Altura da folha no formato personalizado, em mm. Os outros formatos têm o seu tamanho.
    pub custom_height_mm: i32,
    /// Largura da folha no formato personalizado, em mm. Projetos antigos podem trazer aqui
    /// a altura de uma A4 deitada (210); como só conta no formato personalizado, não importa.
    pub custom_width_mm: i32,
    pub view_flags: [i32; 14],
    #[serde(default = "default_grid_cols")]
    pub grid_cols: i32,
    #[serde(default = "default_grid_rows")]
    pub grid_rows: i32,
    #[serde(default)]
    pub sheet_bg_color: Option<i32>,
}

impl Default for DocumentSettings {
    fn default() -> Self {
        Self {
            format_code: 1,
            format_orientation: 1,
            border_ref: 1,
            show_pin_refs: 2,
            line_thickness: 4,
            color_mode: 0,
            sim_speed: 1,
            auto_number: 0,
            displace_lines: 0,
            custom_height_mm: 210,
            custom_width_mm: 279,
            view_flags: [1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1],
            grid_cols: default_grid_cols(),
            grid_rows: default_grid_rows(),
            sheet_bg_color: None,
        }
    }
}

impl DocumentSettings {
    /// Número efetivo de colunas na régua da folha (padrão 8, intervalo 4..=24).
    pub fn effective_grid_cols(&self) -> i32 {
        if self.grid_cols > 0 {
            self.grid_cols.clamp(4, 24)
        } else {
            8
        }
    }

    /// Número efetivo de linhas na régua da folha (padrão 6, intervalo 4..=16).
    pub fn effective_grid_rows(&self) -> i32 {
        if self.grid_rows > 0 {
            self.grid_rows.clamp(4, 16)
        } else {
            6
        }
    }

    /// Fórmula nativa de período do timer WM_TIMER extraída de `0x008691f0`: `1000 - sim_speed * 18` ms.
    pub fn raw_cade_timer_ms(&self) -> u64 {
        (1000 - self.sim_speed.clamp(0, 55) * 18).max(10) as u64
    }

    /// Período efetivo de tick da simulação em ms (mantém 40 ms suaves quando `sim_speed <= 1`).
    pub fn sim_tick_period_ms(&self) -> u64 {
        if self.sim_speed <= 1 {
            40
        } else {
            self.raw_cade_timer_ms()
        }
    }

    #[inline]
    pub fn show_tags_flag(&self) -> bool {
        self.view_flags[0] != 0
    }

    #[inline]
    pub fn show_pin_numbers_flag(&self) -> bool {
        self.show_pin_refs >= 1 && self.view_flags[1] != 0
    }

    #[inline]
    pub fn show_values_flag(&self) -> bool {
        self.view_flags[2] != 0
    }

    #[inline]
    pub fn line_displacement_offset(&self) -> f32 {
        if self.displace_lines != 0 {
            1.5
        } else {
            0.0
        }
    }

    pub fn page_format(&self) -> PageFormat {
        PageFormat::from_code(self.format_code)
    }

    pub fn set_page_format(&mut self, fmt: PageFormat) {
        self.format_code = fmt.code();
        self.format_orientation = match fmt {
            PageFormat::A4Vertical | PageFormat::A3Format2 => 0,
            _ => 1,
        };
        if fmt != PageFormat::Custom {
            let (w_mm, h_mm) = fmt.dimensions_mm(self.custom_width_mm, self.custom_height_mm);
            self.custom_width_mm = w_mm.round() as i32;
            self.custom_height_mm = h_mm.round() as i32;
        }
    }

    pub fn cajetin_style(&self) -> CajetinStyle {
        if self.view_flags[3] == 0 || self.border_ref == 0 {
            CajetinStyle::None
        } else if self.border_ref == 2 {
            CajetinStyle::Cajetin2
        } else {
            CajetinStyle::Cajetin1
        }
    }

    pub fn set_cajetin_style(&mut self, style: CajetinStyle) {
        self.border_ref = style as i32;
        self.view_flags[3] = if style == CajetinStyle::None { 0 } else { 1 };
    }
}
