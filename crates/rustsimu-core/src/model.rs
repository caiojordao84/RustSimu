use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// Módulo principal da grade: 4.0 mm = 48 px a 300 DPI = 6.0 unidades CADe (espaço padrão entre bornes).
pub const GRID_MODULE_MM: f32 = 4.0;
pub const GRID_MODULE_PX_300DPI: f32 = 48.0;
pub const GRID_MODULE_UNITS: f32 = 6.0;

/// Meio módulo (sub-grade): 2.0 mm = 24 px a 300 DPI = 3.0 unidades CADe (centralização de corpos e eixos).
pub const SUB_GRID_MM: f32 = 2.0;
pub const SUB_GRID_PX_300DPI: f32 = 24.0;
pub const SUB_GRID_UNITS: f32 = 3.0;

/// Dimensões padronizadas dos bornes de conexão:
/// 8 px de diâmetro (4 px de raio) a 300 DPI = 0.67 mm diâmetro (0.33 mm raio) = 0.5 unidades CADe de raio (1.0 unidade de diâmetro).
pub const TERMINAL_DIAMETER_PX_300DPI: f32 = 8.0;
pub const TERMINAL_RADIUS_PX_300DPI: f32 = 4.0;
pub const TERMINAL_DIAMETER_MM: f32 = 0.67;
pub const TERMINAL_RADIUS_MM: f32 = 0.333;
pub const TERMINAL_RADIUS_UNITS: f32 = 0.5;
pub const TERMINAL_DIAMETER_UNITS: f32 = 1.0;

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

impl std::fmt::Display for GridDensity {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label())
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

impl std::fmt::Display for PageFormat {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label())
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

    pub fn label(self) -> &'static str {
        match self {
            CajetinStyle::None => "Nenhum",
            CajetinStyle::Cajetin1 => "Cajetín 1 (Compacto)",
            CajetinStyle::Cajetin2 => "Cajetín 2 (Completo ISO)",
        }
    }
}

impl std::fmt::Display for CajetinStyle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label())
    }
}

/// Aplica o balde de preenchimento de cor (`Rellenar color`, ferramenta `6`, `0x8017` `0x00439310`)
/// em figuras fechadas (`tipo = 2, 3, 4, 5`), convertendo vazadas (`2 -> 4`, `3 -> 5`).
// RE: 0x00439310 (`tipo == 2..=5`)
pub fn apply_fill_bucket_to_item(item: &mut SchematicItem, color_rgb: i32) -> bool {
    match item.tipo {
        2 | 4 => {
            item.tipo = 4;
            item.color = color_rgb;
            item.set_graphic_fill(true);
            true
        }
        3 | 5 => {
            item.tipo = 5;
            item.color = color_rgb;
            item.set_graphic_fill(true);
            true
        }
        _ => false,
    }
}

/// Potencial elétrico propagado nos barramentos, cabos e terminais durante a simulação.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize, Default)]
pub enum Potential {
    #[default]
    None,
    L1,
    L2,
    L3,
    N,
    PE,
    DcPos,
    DcNeg,
    ShortCircuit,
}

impl Potential {
    pub fn is_energized(self) -> bool {
        !matches!(self, Potential::None)
    }

    pub fn label(self) -> &'static str {
        match self {
            Potential::None => "0",
            Potential::L1 => "L1",
            Potential::L2 => "L2",
            Potential::L3 => "L3",
            Potential::N => "N",
            Potential::PE => "PE",
            Potential::DcPos => "+",
            Potential::DcNeg => "-",
            Potential::ShortCircuit => "CC!",
        }
    }
}

/// Modo de operação de motores elétricos (Partida Direta, Y/Δ, Dahlander, Rotor, VFD, CC, Passo).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum MotorMode {
    #[default]
    Off,
    Direct,
    Star,
    Delta,
    LowSpeed,
    HighSpeed,
    RotorStart,
    RotorShorted,
    Braked,
    SoftStarting,
    VfdDrive,
    DcDrive,
    Stepper,
}

impl MotorMode {
    pub fn label(self) -> &'static str {
        match self {
            MotorMode::Off => "PARADO",
            MotorMode::Direct => "DIRETA",
            MotorMode::Star => "ESTRELA (Y)",
            MotorMode::Delta => "TRIÂNGULO (Δ)",
            MotorMode::LowSpeed => "BAIXA VEL.",
            MotorMode::HighSpeed => "ALTA VEL.",
            MotorMode::RotorStart => "PARTIDA ROTOR",
            MotorMode::RotorShorted => "NOMINAL ROTOR",
            MotorMode::Braked => "FREADO",
            MotorMode::SoftStarting => "SOFT-START",
            MotorMode::VfdDrive => "INVERSOR CA",
            MotorMode::DcDrive => "MOTOR CC",
            MotorMode::Stepper => "PASSO",
        }
    }
}

/// Estado de simulação transitório de um elemento individual do circuito.
/// Desacoplado do modelo puro do circuito (`SchematicItem`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ItemSimState {
    pub active: bool,
    pub manual_latched: bool,
    pub timer_elapsed_ms: u64,
    pub timer_phase: u8, // 0 = TON (ativo/pulso), 1 = TOFF (repouso no ciclo)
    pub fault: bool,
    pub motor_dir: i8, // 0 = parado, 1 = horário (CW), -1 = anti-horário (CCW)
    pub motor_mode: MotorMode,
    pub potential: Potential,
    pub switch_pos: u8,
    pub latched_coil: bool,
    pub prev_input: bool,
    pub prev_input_b: bool,
    pub counter_value: u32,
    pub drive_level_tenths: i32,
    pub drive_setpoint_tenths: i32,
    pub drive_setpoint_custom: bool,
    pub stepper_angle_tenths: i32,
    pub stepper_phase: u8,
    pub brake_released: bool,
    pub actuator_pos_permille: i32,
    pub valve_spool: i8,
    pub vacuum_active: bool,
    pub sensor_triggered: bool,
    /// Polos fundidos de um fusível (bit 0 = primeira fase). Ver `sim::rules::blown_poles`.
    pub blown_poles: u8,
}

impl ItemSimState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Estado dinâmico completo de simulação de um circuito/folha esquemática.
/// Totalmente transitório e desacoplado dos dados persistidos de desenho do circuito.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SimState {
    pub items: HashMap<i32, ItemSimState>,
    /// Cache da rede topológica estática do circuito (evita recalculação O(N^2) a cada tick).
    pub network_cache: Option<std::sync::Arc<crate::sim::NetworkGraph>>,
    /// Motor de fluidos, ar e óleo (domínio separado de [`Potential`]).
    pub fluids: crate::pneu::MotorFluidos,
    /// Pressão por id de cabo, para colorir tubos (Suprimento / Escape).
    pub fluid_by_wire: HashMap<i32, crate::pneu::NoFluido>,
    /// Cabos que levam óleo, para os distinguir dos de ar.
    pub oil_wires: std::collections::HashSet<i32>,
    /// Cabos ligados por engano a peças de ar e de óleo.
    pub mixed_fluid_wires: std::collections::HashSet<i32>,
    /// Pressão (kPa) do troço de cada tubo, para a escala de cor e a leitura em bar.
    pub fluid_kpa_by_wire: HashMap<i32, u32>,
    /// Tubos em vácuo.
    pub vacuum_wires: std::collections::HashSet<i32>,
    /// Relógio interno da simulação para Interruptor Horário Semanal (`9014`, minutos desde Segunda 00:00).
    pub sim_clock_minutes: u32,
    /// Contador de ticks da simulação.
    pub sim_tick_count: u64,
}

impl SimState {
    /// O que a simulação sabe do tubo (ou fio) `id`; `None` se não leva ar nem óleo.
    pub fn tube_reading(&self, id: i32) -> Option<crate::pneu::pressao::LeituraTubo> {
        let estado = *self.fluid_by_wire.get(&id)?;
        Some(crate::pneu::pressao::LeituraTubo {
            oleo: self.oil_wires.contains(&id),
            estado,
            kpa: self.fluid_kpa_by_wire.get(&id).copied().unwrap_or(0),
            vacuo: self.vacuum_wires.contains(&id),
            misturado: self.mixed_fluid_wires.contains(&id),
        })
    }

    pub fn new() -> Self {
        Self::default()
    }

    /// Invalida explicitamente o cache de rede da folha.
    #[inline]
    pub fn invalidate_cache(&mut self) {
        self.network_cache = None;
    }

    /// Retorna uma cópia do estado do item pelo seu ID (ou estado padrão se não registrado).
    #[inline]
    pub fn get(&self, id: i32) -> ItemSimState {
        self.items.get(&id).copied().unwrap_or_default()
    }

    /// Retorna uma referência mutável ao estado do item, criando-o com valores padrão se não existir.
    #[inline]
    pub fn get_mut(&mut self, id: i32) -> &mut ItemSimState {
        self.items.entry(id).or_default()
    }

    /// Define o estado do item informado.
    #[inline]
    pub fn set(&mut self, id: i32, state: ItemSimState) {
        self.items.insert(id, state);
    }

    /// Define apenas a flag de acionamento manual do item.
    #[inline]
    pub fn set_latched(&mut self, id: i32, latched: bool) {
        self.get_mut(id).manual_latched = latched;
    }

    /// Define apenas a flag ativa do item.
    #[inline]
    pub fn set_active(&mut self, id: i32, active: bool) {
        self.get_mut(id).active = active;
    }

    /// Retorna se o item está ativo na simulação.
    #[inline]
    pub fn is_active(&self, id: i32) -> bool {
        self.items.get(&id).map(|s| s.active).unwrap_or(false)
    }

    /// Retorna se o item está com acionamento manual travado na simulação.
    #[inline]
    pub fn is_latched(&self, id: i32) -> bool {
        self.items
            .get(&id)
            .map(|s| s.manual_latched)
            .unwrap_or(false)
    }

    /// Retorna se o item está em estado de falha/trip na simulação.
    #[inline]
    pub fn is_fault(&self, id: i32) -> bool {
        self.items.get(&id).map(|s| s.fault).unwrap_or(false)
    }

    /// Zera todos os estados da simulação (desliga componentes, zera timers e potenciais) e invalida o cache de rede.
    pub fn reset(&mut self) {
        self.items.clear();
        self.network_cache = None;
        self.fluids = Default::default();
        self.fluid_by_wire.clear();
        self.oil_wires.clear();
        self.mixed_fluid_wires.clear();
        self.fluid_kpa_by_wire.clear();
        self.vacuum_wires.clear();
        self.sim_clock_minutes = 0;
        self.sim_tick_count = 0;
    }
}

/// Unidade de pressão operacional para fonte de ar comprimido (padrão FluidSIM: `MPa`, `bar`, `PSI`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PneuPressureUnit {
    #[default]
    MPa,
    Bar,
    Psi,
}

impl PneuPressureUnit {
    pub const ALL: [PneuPressureUnit; 3] = [
        PneuPressureUnit::MPa,
        PneuPressureUnit::Bar,
        PneuPressureUnit::Psi,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::MPa => "MPa",
            Self::Bar => "bar",
            Self::Psi => "PSI",
        }
    }

    pub fn as_code(self) -> &'static str {
        self.code()
    }

    pub fn format_value(self, val: f32) -> String {
        match self {
            Self::MPa => format!("{val:.2}"),
            Self::Bar | Self::Psi => format!("{val:.1}"),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::MPa => "MPa (0 ~ 2)",
            Self::Bar => "bar (0 ~ 20)",
            Self::Psi => "PSI (0 ~ 294)",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s.trim() {
            "bar" | "BAR" => Self::Bar,
            "PSI" | "psi" => Self::Psi,
            _ => Self::MPa,
        }
    }

    pub fn max_value(self) -> f32 {
        match self {
            Self::MPa => 2.0,
            Self::Bar => 20.0,
            Self::Psi => 294.0,
        }
    }

    pub fn default_value(self) -> f32 {
        match self {
            Self::MPa => 0.6,
            Self::Bar => 6.0,
            Self::Psi => 88.2,
        }
    }

    pub fn step(self) -> f32 {
        match self {
            Self::MPa => 0.1,
            Self::Bar => 1.0,
            Self::Psi => 10.0,
        }
    }

    pub fn to_mpa(self, val: f32) -> f32 {
        let mpa = match self {
            Self::MPa => val,
            Self::Bar => val / 10.0,
            Self::Psi => val / 147.0,
        };
        mpa.clamp(0.0, 2.0)
    }

    pub fn from_mpa(self, mpa: f32) -> f32 {
        let mpa = mpa.clamp(0.0, 2.0);
        match self {
            Self::MPa => mpa,
            Self::Bar => mpa * 10.0,
            Self::Psi => mpa * 147.0,
        }
    }
}

impl std::fmt::Display for PneuPressureUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label())
    }
}

/// Unidade de vazão máxima (flow rate) para fonte de ar comprimido (`l/min`, `US gal/min`, `UK gal/min`, `g/s`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum PneuFlowUnit {
    #[default]
    LMin,
    UsGalMin,
    UkGalMin,
    GramSec,
}

impl PneuFlowUnit {
    pub const ALL: [PneuFlowUnit; 4] = [
        PneuFlowUnit::LMin,
        PneuFlowUnit::UsGalMin,
        PneuFlowUnit::UkGalMin,
        PneuFlowUnit::GramSec,
    ];

    pub fn code(self) -> &'static str {
        match self {
            Self::LMin => "l/min",
            Self::UsGalMin => "US gal/min",
            Self::UkGalMin => "UK gal/min",
            Self::GramSec => "g/s",
        }
    }

    pub fn as_code(self) -> &'static str {
        self.code()
    }

    pub fn format_value(self, val: f32) -> String {
        match self {
            Self::LMin => format!("{val:.0}"),
            Self::UsGalMin | Self::UkGalMin | Self::GramSec => format!("{val:.1}"),
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::LMin => "l/min (0 ~ 5000)",
            Self::UsGalMin => "US gal/min (0 ~ 1321)",
            Self::UkGalMin => "UK gal/min (0 ~ 1100)",
            Self::GramSec => "g/s (0 ~ 108)",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s.trim() {
            "US gal/min" => Self::UsGalMin,
            "UK gal/min" => Self::UkGalMin,
            "g/s" => Self::GramSec,
            _ => Self::LMin,
        }
    }

    pub fn max_value(self) -> f32 {
        match self {
            Self::LMin => 5000.0,
            Self::UsGalMin => 1321.0,
            Self::UkGalMin => 1100.0,
            Self::GramSec => 108.0,
        }
    }

    pub fn default_value(self) -> f32 {
        match self {
            Self::LMin => 1000.0,
            Self::UsGalMin => 264.2,
            Self::UkGalMin => 220.0,
            Self::GramSec => 21.6,
        }
    }

    pub fn step(self) -> f32 {
        match self {
            Self::LMin => 100.0,
            Self::UsGalMin => 25.0,
            Self::UkGalMin => 20.0,
            Self::GramSec => 2.0,
        }
    }

    pub fn to_lpm(self, val: f32) -> f32 {
        let lpm = match self {
            Self::LMin => val,
            Self::UsGalMin => val * (5000.0 / 1321.0),
            Self::UkGalMin => val * (5000.0 / 1100.0),
            Self::GramSec => val * (5000.0 / 108.0),
        };
        lpm.clamp(0.0, 5000.0)
    }

    pub fn from_lpm(self, lpm: f32) -> f32 {
        let lpm = lpm.clamp(0.0, 5000.0);
        match self {
            Self::LMin => lpm,
            Self::UsGalMin => lpm * (1321.0 / 5000.0),
            Self::UkGalMin => lpm * (1100.0 / 5000.0),
            Self::GramSec => lpm * (108.0 / 5000.0),
        }
    }

    pub fn to_lmin(self, val: f32) -> f32 {
        self.to_lpm(val)
    }

    pub fn from_lmin(self, lmin: f32) -> f32 {
        self.from_lpm(lmin)
    }
}

impl std::fmt::Display for PneuFlowUnit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.label())
    }
}

/// Transformação exata de coordenadas `(dx, dy)` para as 8 orientações (`0..=7`)
/// extraída de `0x00846951` (`CCADe_SIMUView` / `Dibujo.cpp`) em `CADe_SIMU.exe`.
pub fn transform_offset(dx: i32, dy: i32, orientation: i32) -> (i32, i32) {
    match orientation.rem_euclid(8) {
        0 => (dx, dy),
        1 => (-dy, dx),
        2 => (-dx, -dy),
        3 => (dy, -dx),
        4 => (-dx, dy),
        5 => (dx, -dy),
        6 => (-dy, -dx),
        7 => (dy, dx),
        _ => (dx, dy),
    }
}

/// Versão em ponto flutuante da transformação de orientação para primitivas vetoriais `Dibujo` (escala 1/5).
pub fn transform_offset_f32(dx: f32, dy: f32, orientation: i32) -> (f32, f32) {
    match orientation.rem_euclid(8) {
        0 => (dx, dy),
        1 => (-dy, dx),
        2 => (-dx, -dy),
        3 => (dy, -dx),
        4 => (-dx, dy),
        5 => (dx, -dy),
        6 => (-dy, -dx),
        7 => (dy, dx),
        _ => (dx, dy),
    }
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
    pub fn show_cajetin_flag(&self) -> bool {
        self.view_flags[3] != 0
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

/// `tipo` dos tubos de ar e de óleo. O meio fica em `subvariant` (`0` ar, `1` óleo).
pub const TUBO: i32 = 4005;
/// Código da ferramenta Tubo de óleo em `EditorTool::DrawWire`; o troço fica um [`TUBO`] com
/// `subvariant == 1`.
pub const FERRAMENTA_TUBO_OLEO: i32 = 4025;

/// Item do diagrama esquemático, compatível 1:1 com os arrays paralelos de `CCADe_SIMUView`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchematicItem {
    pub id: i32,
    /// Código `tipo` original do CADe_SIMU (`1`, `8`, `1000..10550`).
    pub tipo: i32,
    /// Identificador do componente (`this + 0x3f64`, ex: `-KM1`, `-Q1`, `-S1`, `-M1`).
    pub tag: String,
    /// Valor / Texto secundário (`this + 0x21424`, ex: tempo do temporizador `"5"` s).
    pub value: String,
    /// Nomes dos até 9 terminais (`this + 0x465e4 .. 0x55fe4`, ex: `["1","3","5","2","4","6",...]`).
    pub pins: [String; 9],
    /// Visibilidade dos terminais (`this + 0x57f24 .. 0x67924`, `1` = visível).
    pub pin_visibility: [i32; 9],
    /// Coordenada principal X1 (`this + 0x5ea4`) na escala `.cad` (1 passo da grade = 3).
    pub x1: i32,
    /// Coordenada principal Y1 (`this + 0x7de4`) na escala `.cad` (1 passo da grade = 3).
    pub y1: i32,
    /// Coordenada secundária X2 (`this + 0x9d24`, usada em cabos/linhas/retângulos).
    pub x2: i32,
    /// Coordenada secundária Y2 (`this + 0xbc64`, usada em cabos/linhas/retângulos).
    pub y2: i32,
    /// Coordenadas auxiliares de caixa delimitadora (`0xdba4`, `0xfae4`, `0x11a24`, `0x13964`).
    pub aux_coords: [i32; 4],
    /// Cor / estado salvo (`this + 0x177e4`).
    pub color: i32,
    /// Orientação `0..=7` (`this + 0x19724`).
    pub orientation: i32,
    /// Espessura / subvariante (`this + 0x1b664`).
    pub subvariant: i32,
    /// Exibir tag (`this + 0x1d5a4`, `1` = sim).
    pub show_tag: i32,
    /// Exibir valor (`this + 0x1f4e4`, `1` = sim).
    pub show_value: i32,
    /// Inteiros de configuração (`this + 0x23364`, `0x252a4`).
    pub extra_int1: i32,
    pub extra_int2: i32,
    /// String final (`this + 0x69864`, usada para textos `tipo == 8`).
    pub trailing_str: String,
    /// Tipo de elemento original do QElectroTech (ex: "embed://import/classic_car/Chassis_ground_001.elmt")
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qet_type: Option<String>,
    /// UUID original do elemento no arquivo .qet
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qet_uuid: Option<String>,
    /// Identificador Canônico D2 (5 hex maiúsculo, ex: "00020").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol_id: Option<String>,
    /// Estado dinâmico do símbolo D2 (1 hex maiúsculo, ex: '0', '1').
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub symbol_state: Option<char>,
    /// Identificador opcional do grupo ao qual o elemento pertence (Ctrl+G).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group_id: Option<u32>,
    /// Função descritiva do elemento (ex: "Alimentação Principal", "Comando Bomba").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub function: Option<String>,
    /// Conceito semântico canônico unificado do RustSimu (ex: "el.act.pb.no").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub concept_id: Option<String>,
}

impl SchematicItem {
    /// Retorna a função descritiva do elemento ou seu valor como fallback.
    pub fn function_or_value(&self) -> &str {
        self.function.as_deref().unwrap_or(&self.value)
    }

    /// Retorna o identificador de símbolo canônico ou slug/tipo legado.
    pub fn symbol_id_or_slug(&self) -> Option<&str> {
        self.symbol_id.as_deref().or(self.qet_type.as_deref())
    }

    /// Retorna o código de estado do símbolo ('0' como padrão).
    pub fn symbol_state_code(&self) -> char {
        self.symbol_state.unwrap_or('0')
    }

    /// Define o símbolo canônico e seu estado inicial.
    pub fn set_symbol(&mut self, symbol_id: &str, state: Option<char>) {
        self.symbol_id = Some(symbol_id.trim().to_ascii_uppercase());
        self.symbol_state = Some(state.unwrap_or('0').to_ascii_uppercase());
    }
    /// Retorna o estado dinâmico de simulação deste item a partir de um `SimState`.
    pub fn sim(&self, sim: &SimState) -> ItemSimState {
        sim.get(self.id)
    }

    /// Retorna o valor base configurado para temporização (`pins[3]` ou fallback em `value`).
    pub fn timer_base_value(&self) -> f64 {
        crate::sim::timers::timer_base_value(&self.pins, &self.value)
    }

    /// Retorna a escala multiplicadora de tempo configurada (`pins[2]`).
    pub fn timer_scale_multiplier(&self) -> crate::sim::timers::TimerScaleMultiplier {
        crate::sim::timers::timer_scale_multiplier(&self.pins)
    }

    /// Retorna o tempo efetivo total em segundos (base * multiplicador).
    pub fn timer_effective_seconds(&self) -> f64 {
        self.timer_base_value() * self.timer_scale_multiplier().factor()
    }

    /// Retorna o valor base de tempo desligado para temporizador cíclico (`pins[5]`).
    pub fn timer_off_base_value(&self) -> f64 {
        crate::sim::timers::timer_off_base_value(&self.pins)
    }

    /// Retorna a escala multiplicadora de tempo desligado para temporizador cíclico (`pins[4]`).
    pub fn timer_off_scale_multiplier(&self) -> crate::sim::timers::TimerScaleMultiplier {
        crate::sim::timers::timer_off_scale_multiplier(&self.pins)
    }

    /// Retorna o tempo desligado efetivo total em segundos (base * multiplicador).
    pub fn timer_off_effective_seconds(&self) -> f64 {
        self.timer_off_base_value() * self.timer_off_scale_multiplier().factor()
    }

    /// TAGs dos aparelhos elétricos ligados a uma peça de fluidos, guardadas nos dois últimos
    /// campos de `pins` (as peças de fluidos têm no máximo cinco vias).
    ///
    /// Válvula: solenoides `a` e `b`. Cilindro: fins de curso recuado e avançado. Bomba: motor
    /// elétrico que a aciona, no primeiro.
    pub fn fluid_links(&self) -> [&str; 2] {
        [self.pins[7].trim(), self.pins[8].trim()]
    }

    pub fn set_fluid_links(&mut self, first: &str, second: &str) {
        self.pins[7] = first.to_string();
        self.pins[8] = second.to_string();
    }

    /// Verifica se este item é uma fonte de ar comprimido pneumática (`PPE1`, `PRV`, `PVP1`, `PPE2`).
    pub fn is_pneumatic_air_source(&self) -> bool {
        if let Some(fc) = crate::sim::fluids::fluidsim_class_of(self) {
            matches!(fc.as_str(), "PPE1" | "PRV" | "PVP1" | "PPE2")
        } else {
            false
        }
    }

    /// Unidade de pressão operacional configurada na fonte de ar comprimido (`pins[1]`, padrão `MPa`).
    pub fn pneu_pressure_unit(&self) -> PneuPressureUnit {
        PneuPressureUnit::from_code(&self.pins[1])
    }

    /// Valor numérico de pressão na unidade selecionada (`pins[2]`, padrão `0.6 MPa`).
    pub fn pneu_pressure_raw_value(&self) -> f32 {
        let unit = self.pneu_pressure_unit();
        self.pins[2]
            .trim()
            .replace(',', ".")
            .parse::<f32>()
            .unwrap_or_else(|_| unit.default_value())
            .clamp(0.0, unit.max_value())
    }

    /// Pressão operacional efetiva convertida para `MPa` (`0.0..=2.0`, padrão `0.6 MPa`).
    pub fn pneu_pressure_mpa(&self) -> f32 {
        let unit = self.pneu_pressure_unit();
        unit.to_mpa(self.pneu_pressure_raw_value())
    }

    /// Pressão operacional efetiva em `kPa` inteiros (`1 MPa = 1000 kPa`, padrão `600` = `0.60 MPa`).
    pub fn pneu_pressure_kpa(&self) -> u32 {
        (self.pneu_pressure_mpa() * 1000.0)
            .round()
            .clamp(0.0, 2000.0) as u32
    }

    /// Unidade de vazão máxima configurada na fonte de ar comprimido (`pins[3]`, padrão `l/min`).
    pub fn pneu_flow_unit(&self) -> PneuFlowUnit {
        PneuFlowUnit::from_code(&self.pins[3])
    }

    /// Valor numérico de vazão máxima na unidade selecionada (`pins[4]`, padrão `1000 l/min`).
    pub fn pneu_flow_raw_value(&self) -> f32 {
        let unit = self.pneu_flow_unit();
        self.pins[4]
            .trim()
            .replace(',', ".")
            .parse::<f32>()
            .unwrap_or_else(|_| unit.default_value())
            .clamp(0.0, unit.max_value())
    }

    /// Vazão máxima efetiva convertida para `l/min` (`0.0..=5000.0`, padrão `1000.0 l/min`).
    pub fn pneu_flow_lpm(&self) -> f32 {
        let unit = self.pneu_flow_unit();
        unit.to_lpm(self.pneu_flow_raw_value())
    }

    /// Vazão máxima efetiva em `l/min` inteiros (`0..=5000`, padrão `1000`).
    pub fn pneu_flow_lpm_u32(&self) -> u32 {
        self.pneu_flow_lpm().round().clamp(0.0, 5000.0) as u32
    }

    pub fn pneu_pressure_value(&self) -> f32 {
        self.pneu_pressure_raw_value()
    }

    pub fn pneu_flow_value(&self) -> f32 {
        self.pneu_flow_raw_value()
    }

    pub fn pneu_flow_lmin(&self) -> f32 {
        self.pneu_flow_lpm()
    }

    /// Verifica se este `tipo` utiliza o formato estendido (11 strings + 24 inteiros) no `.cad`
    /// conforme `0x00431886` em `CADe_SIMU.exe` (`1052`, `1073`, `10500..=10550`).
    pub fn is_extended_cad_type(tipo: i32) -> bool {
        tipo == 1052 || tipo == 1073 || (10500..=10550).contains(&tipo)
    }

    /// Verifica se este item é um cabo/condutor elétrico (`4000` Fase, `4009` Neutro, `4010` PE, etc.).
    /// Nota: `4001` no `.cad` é o ponto de conexão (Empalme/Nó) e `1` é linha gráfica.
    pub fn is_wire(&self) -> bool {
        matches!(
            self.tipo,
            4000 | 4002 | 4003 | 4004 | 4005 | 4006 | 4007 | 4008 | 4009 | 4010 | 4018 | 4019
        )
    }

    /// Tubo de ar ou de óleo (ferramenta Tubo).
    #[inline]
    pub fn is_tube(&self) -> bool {
        self.tipo == TUBO
    }

    /// Tubo de óleo: tubo com `subvariant == 1`. Os outros tubos são de ar.
    #[inline]
    pub fn is_oil_tube(&self) -> bool {
        self.is_tube() && self.subvariant == 1
    }

    /// Indica linha tronco visual de mangueira multipolar (`4002` com `subvariant == 1`).
    #[inline]
    pub fn is_hose_trunk(&self) -> bool {
        self.tipo == 4002 && self.subvariant == 1
    }

    /// Indica porta de entrada/saída de mangueira multipolar (`4003`/`4004` com `subvariant == 1`).
    #[inline]
    pub fn is_hose_port(&self) -> bool {
        matches!(self.tipo, 4003 | 4004) && self.subvariant == 1
    }

    /// Verifica se este item é um ponto de conexão (nó / junção `4001`, `4013` ou `4014`).
    pub fn is_junction(&self) -> bool {
        matches!(self.tipo, 4001 | 4013 | 4014)
    }

    /// Verifica se este item é um sinaleiro luminoso / lâmpada indicadora / piloto.
    /// Contatos auxiliares (7000..=7015) NUNCA são sinalizadores luminosos.
    pub fn is_lamp_or_signaling(&self) -> bool {
        if (7000..=7015).contains(&self.tipo) {
            return false;
        }
        if matches!(self.tipo, 9008..=9013) {
            return true;
        }
        if let Some(ref qet) = self.qet_type {
            let lower = qet.to_lowercase();
            if lower.contains("voyant")
                || lower.contains("lamp")
                || lower.contains("light")
                || lower.contains("pilot")
                || lower.contains("sinaleiro")
                || lower.contains("sinalizador")
                || lower.contains("indicator")
            {
                return true;
            }
        }
        crate::symbols::find_symbol(self.tipo)
            .map(|s| {
                let n = s.name.to_lowercase();
                let sl = s.short_label.to_lowercase();
                n.contains("sinaleiro")
                    || n.contains("piloto")
                    || n.contains("lâmpada")
                    || n.contains("lampada")
                    || n.contains("lamp")
                    || n.contains("sinalizador")
                    || n.contains("indicador")
                    || n.contains("voyant")
                    || sl.contains("piloto")
                    || sl.contains("lamp")
            })
            .unwrap_or(false)
    }

    pub fn new_wire(id: i32, tipo: i32, x1: i32, y1: i32, x2: i32, y2: i32) -> Self {
        Self {
            id,
            tipo,
            tag: String::new(),
            value: String::new(),
            pins: Default::default(),
            pin_visibility: [0; 9],
            x1,
            y1,
            x2,
            y2,
            aux_coords: [0, 0, 0, 0],
            color: 0,
            orientation: 0,
            subvariant: 0,
            show_tag: 0,
            show_value: 0,
            extra_int1: 0,
            extra_int2: 0,
            trailing_str: String::new(),
            qet_type: None,
            qet_uuid: None,
            symbol_id: None,
            symbol_state: None,
            group_id: None,
            function: None,
            concept_id: None,
        }
    }

    pub fn new_junction(id: i32, x: i32, y: i32) -> Self {
        Self::new_wire(id, 4001, x, y, x, y)
    }

    pub fn new_graphic(id: i32, tipo: i32, x1: i32, y1: i32, x2: i32, y2: i32) -> Self {
        let mut item = Self::new_wire(id, tipo, x1, y1, x2, y2);
        if tipo == 8 {
            // Padrão CADe_SIMU: lfHeight -16 (3.2u), lfWeight 400 (Regular)
            item.extra_int1 = -16;
            item.show_value = 400;
        }
        item
    }

    #[inline]
    pub fn is_graphic(&self) -> bool {
        matches!(self.tipo, 1..=5 | 8 | 9 | 10)
    }

    /// Indica se este item é uma figura vetorial auxiliar (`1`=Linha, `2`=Retângulo, `3`=Elipse,
    /// `4`=Retângulo preenchido, `5`=Elipse preenchida, `10`=Arco RustSimu).
    #[inline]
    pub fn is_vector_graphic(&self) -> bool {
        matches!(self.tipo, 1..=5 | 10)
    }

    /// Indica se este item é uma imagem BMP importada (`tipo == 9`, RE: 0x004338f0).
    #[inline]
    pub fn is_image_graphic(&self) -> bool {
        self.tipo == 9
    }

    /// Indica se este item é um objeto gráfico ou imagem de desenho (`1..=5 | 9 | 10`).
    #[inline]
    pub fn is_graphic_object(&self) -> bool {
        matches!(self.tipo, 1..=5 | 9 | 10)
    }

    /// Altura tipográfica em unidades de mundo `.cad` para anotações de texto (`tipo == 8`).
    ///
    /// No formato `.cad` nativo, `extra_int1` armazena `lfHeight` Win32 GDI (ex.: `-16` ≈ 3.2 u).
    pub fn text_world_height(&self) -> f32 {
        if self.extra_int1 == 0 {
            3.2
        } else {
            ((self.extra_int1.unsigned_abs() as f32) * 0.20).clamp(2.0, 16.0)
        }
    }

    /// Define a altura tipográfica de um item de texto (`tipo == 8`) convertendo para `lfHeight` em `extra_int1`.
    pub fn set_text_world_height(&mut self, world_h: f32) {
        let clamped = world_h.clamp(2.0, 16.0);
        let lf_height = ((clamped / 0.20).round() as i32).max(10);
        self.extra_int1 = -lf_height;
    }

    /// Indica se o texto (`tipo == 8`) está em negrito conforme `lfWeight` em `show_value` (>= 600).
    #[inline]
    pub fn text_is_bold(&self) -> bool {
        self.show_value >= 600
    }

    /// Define o peso tipográfico de um item de texto (`400` normal, `700` negrito).
    pub fn set_text_bold(&mut self, bold: bool) {
        self.show_value = if bold { 700 } else { 400 };
    }

    /// Calcula `(largura, altura)` locais não rotacionadas do texto (`tipo == 8`) em unidades de mundo.
    pub fn text_local_size(&self) -> (i32, i32) {
        let world_h = self.text_world_height();
        let line_h = world_h * 1.32;
        let max_chars = self
            .trailing_str
            .split('\n')
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(0)
            .max(4);
        let line_count = self.trailing_str.split('\n').count().max(1);
        let est_w = (max_chars as f32 * world_h * 0.62).ceil() as i32;
        let est_h = (line_count as f32 * line_h).ceil() as i32;

        if self.subvariant == 1 {
            let box_w = if self.x2 != self.x1 {
                (self.x2 - self.x1).abs().max(24)
            } else {
                est_w.max(24) + 4
            };
            let box_h = if self.y2 != self.y1 {
                (self.y2 - self.y1).abs().max(8).max(est_h + 3)
            } else {
                est_h.max(8) + 3
            };
            (box_w, box_h)
        } else {
            (est_w.max(6), est_h.max(4))
        }
    }

    /// Sincroniza `(x2, y2)` após edição de conteúdo/tamanho/modo em itens de texto (`tipo == 8`).
    pub fn sync_text_bounds(&mut self) {
        if self.tipo != 8 {
            return;
        }
        let (w, h) = self.text_local_size();
        self.x2 = self.x1 + w;
        self.y2 = self.y1 + h;
    }

    /// Retorna `(min_x, min_y, max_x, max_y)` em coordenadas de mundo considerando fonte, múltiplas linhas e rotação.
    pub fn text_world_bounds(&self) -> (i32, i32, i32, i32) {
        let (w, h) = self.text_local_size();
        let ox = if self.subvariant == 1 {
            self.x1.min(self.x2)
        } else {
            self.x1
        };
        let oy = if self.subvariant == 1 {
            self.y1.min(self.y2)
        } else {
            self.y1
        };
        let corners = [(0, 0), (w, 0), (0, h), (w, h)];
        let rot = self.orientation.rem_euclid(4);
        let mut min_x = i32::MAX;
        let mut max_x = i32::MIN;
        let mut min_y = i32::MAX;
        let mut max_y = i32::MIN;
        for (cx, cy) in corners {
            let (rx, ry) = transform_offset(cx, cy, rot);
            let px = ox + rx;
            let py = oy + ry;
            min_x = min_x.min(px);
            max_x = max_x.max(px);
            min_y = min_y.min(py);
            max_y = max_y.max(py);
        }
        (min_x - 2, min_y - 2, max_x + 2, max_y + 2)
    }

    /// Estilo do traço para objetos vetoriais (`tipo == 1..=5 | 10`), persistido em `extra_int1`.
    pub fn graphic_line_style(&self) -> GraphicLineStyle {
        GraphicLineStyle::from_raw(self.extra_int1)
    }

    /// Define o estilo do traço (`extra_int1`) para objetos vetoriais (`tipo == 1..=5 | 10`).
    pub fn set_graphic_line_style(&mut self, style: GraphicLineStyle) {
        self.extra_int1 = style as i32;
    }

    /// Espessura do traço para objetos vetoriais (`tipo == 1..=5 | 9 | 10`), persistida em `extra_int2` (décimos de px).
    pub fn graphic_stroke_width(&self) -> f32 {
        if self.extra_int2 <= 0 {
            1.3
        } else {
            (self.extra_int2 as f32 / 10.0).clamp(0.6, 8.0)
        }
    }

    /// Define a espessura do traço em px base para objetos vetoriais (`extra_int2`).
    pub fn set_graphic_stroke_width(&mut self, width: f32) {
        self.extra_int2 = (width.clamp(0.6, 8.0) * 10.0).round() as i32;
    }

    /// Indica se retângulo/círculo (`tipo == 2..=5`) possui preenchimento (`4`/`5` preenchidos nativos ou `show_value != 0`).
    #[inline]
    pub fn graphic_has_fill(&self) -> bool {
        matches!(self.tipo, 4 | 5) || self.show_value != 0
    }

    /// Define preenchimento translúcido em `show_value` para retângulo/círculo (`tipo == 2..=5`).
    pub fn set_graphic_fill(&mut self, filled: bool) {
        self.show_value = if filled { 1 } else { 0 };
    }

    /// Indica se o retângulo (`tipo == 2 | 4`) possui cantos arredondados (`subvariant == 1`).
    #[inline]
    pub fn graphic_rounded_corners(&self) -> bool {
        matches!(self.tipo, 2 | 4) && self.subvariant == 1
    }

    /// Rotaciona geometricamente um objeto vetorial (`tipo 1..=5 | 10`) em 90 graus no sentido horário ao redor do centro.
    pub fn rotate_graphic_90_cw(&mut self) {
        if !self.is_vector_graphic() {
            return;
        }
        let cx = (self.x1 + self.x2) as f32 * 0.5;
        let cy = (self.y1 + self.y2) as f32 * 0.5;
        let (dx1, dy1) = (self.x1 as f32 - cx, self.y1 as f32 - cy);
        let (dx2, dy2) = (self.x2 as f32 - cx, self.y2 as f32 - cy);
        // Rotação horária de +90 graus em Y-down: (dx, dy) -> (-dy, dx)
        self.x1 = (cx - dy1).round() as i32;
        self.y1 = (cy + dx1).round() as i32;
        self.x2 = (cx - dy2).round() as i32;
        self.y2 = (cy + dx2).round() as i32;
        if self.tipo == 10 {
            let start = if self.aux_coords[0] == 0 && self.aux_coords[1] == 0 {
                0
            } else {
                self.aux_coords[0]
            };
            if self.aux_coords[1] == 0 {
                self.aux_coords[1] = 90;
            }
            self.aux_coords[0] = (start - 90).rem_euclid(360);
        }
        self.orientation = (self.orientation + 1) % 4;
    }

    pub fn new_symbol(id: i32, tipo: i32, x: i32, y: i32, tag: impl Into<String>) -> Self {
        let tag_str = tag.into();
        let mut pins: [String; 9] = Default::default();
        if let Some(sym) = crate::symbols::find_symbol(tipo) {
            for (i, p) in sym.pins.iter().enumerate().take(9) {
                pins[i] = p.default_label.to_string();
            }
        }
        Self {
            id,
            tipo,
            tag: tag_str,
            value: String::new(),
            pins,
            pin_visibility: [1; 9],
            x1: x,
            y1: y,
            x2: 0,
            y2: 0,
            aux_coords: [0, 0, 0, 0],
            color: 0,
            orientation: 0,
            subvariant: 0,
            show_tag: 1,
            show_value: 0,
            extra_int1: 0,
            extra_int2: 0,
            trailing_str: String::new(),
            qet_type: None,
            qet_uuid: None,
            symbol_id: None,
            symbol_state: None,
            group_id: None,
            function: None,
            concept_id: None,
        }
    }
}

/// Página individual de um projeto esquemático multipáginas.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectPage {
    pub id: usize,
    pub name: String,
    pub doc: SchematicDocument,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_index: Option<usize>,
}

impl ProjectPage {
    pub fn new(id: usize, name: impl Into<String>, doc: SchematicDocument) -> Self {
        Self {
            id,
            name: name.into(),
            doc,
            origin_index: None,
        }
    }

    pub fn with_origin(
        id: usize,
        name: impl Into<String>,
        doc: SchematicDocument,
        origin_index: Option<usize>,
    ) -> Self {
        Self {
            id,
            name: name.into(),
            doc,
            origin_index,
        }
    }
}

/// Versão corrente suportada do formato de projeto RustSimu.
pub const CURRENT_PROJECT_VERSION: u32 = 1;

fn default_project_version() -> u32 {
    CURRENT_PROJECT_VERSION
}

/// Projeto esquemático completo (mono ou multipáginas), formato nativo RustSimu (.json / .toml).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectDocument {
    #[serde(default = "default_project_version")]
    pub version: u32,
    pub pages: Vec<ProjectPage>,
    #[serde(default)]
    pub active_page_index: usize,
    /// Modelos, marcas e preços da lista de peças.
    #[serde(default, skip_serializing_if = "crate::parts::PartsList::is_empty")]
    pub parts: crate::parts::PartsList,
}

impl Default for ProjectDocument {
    fn default() -> Self {
        Self {
            version: 1,
            pages: Vec::new(),
            active_page_index: 0,
            parts: Default::default(),
        }
    }
}

impl ProjectDocument {
    pub fn new(pages: Vec<ProjectPage>, active_page_index: usize) -> Self {
        Self {
            version: 1,
            pages,
            active_page_index,
            parts: Default::default(),
        }
    }

    pub fn from_single_document(title: impl Into<String>, doc: SchematicDocument) -> Self {
        Self {
            version: 1,
            pages: vec![ProjectPage::new(1, title, doc)],
            active_page_index: 0,
            parts: Default::default(),
        }
    }

    pub fn active_document(&self) -> Option<&SchematicDocument> {
        self.pages
            .get(self.active_page_index)
            .map(|p| &p.doc)
            .or_else(|| self.pages.first().map(|p| &p.doc))
    }
}

/// Documento completo do CADe_SIMU (compatível com `.cad`, `.json` e `.toml`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SchematicDocument {
    /// Geometria dos bornes com que a folha foi desenhada. Ausente (`0`) em ficheiros antigos,
    /// cujos cabos são religados ao abrir (`grid_migration`).
    #[serde(default)]
    pub pin_grid_version: u32,
    pub items: Vec<SchematicItem>,
    pub settings: DocumentSettings,
    pub title_block: TitleBlock,
    /// Estado dinâmico de simulação da folha (desacoplado do modelo puro do circuito).
    #[serde(skip)]
    pub sim: SimState,
    /// Identificadores/UUIDs de elementos e condutores importados originalmente (ex: QET).
    /// Usado para rastrear remoções com segurança no salvamento.
    #[serde(skip)]
    pub imported_uuids: std::collections::HashSet<String>,
    /// Peças de um `.qet` trocadas pelas nossas: quanto o ponto de inserção do elemento
    /// original estava desviado do da nossa, para o gravar de volta no sítio certo.
    #[serde(skip)]
    pub qet_anchor_offsets: std::collections::HashMap<String, (i32, i32)>,
}

/// Versão atual da geometria dos bornes: 1 = símbolos da biblioteca na grade de 3 u;
/// 2 = disjuntores 6000/6003/6004 à altura dos contactos;
/// 3 = cilindro de ar de duplo efeito com os bornes a 15 u;
/// 4 = válvulas direcionais a metade do tamanho;
/// 5 = atuadores com eletroválvula embutida com as vias de ar;
/// 6 = central hidráulica, válvulas de óleo, pressostatos e vacuostatos redesenhados (ver
/// `grid_migration`).
pub const CURRENT_PIN_GRID_VERSION: u32 = 6;

impl Default for SchematicDocument {
    fn default() -> Self {
        Self {
            pin_grid_version: CURRENT_PIN_GRID_VERSION,
            items: Vec::new(),
            settings: DocumentSettings::default(),
            title_block: TitleBlock::default(),
            sim: SimState::default(),
            imported_uuids: std::collections::HashSet::new(),
            qet_anchor_offsets: std::collections::HashMap::new(),
        }
    }
}

impl SchematicDocument {
    pub fn next_id(&self) -> i32 {
        self.items.iter().map(|i| i.id).max().unwrap_or(0) + 1
    }

    /// Reinicia todos os estados de simulação da folha.
    pub fn reset_simulation_state(&mut self) {
        self.sim.reset();
    }

    /// Retorna uma cópia do estado de simulação do item com o ID informado.
    #[inline]
    pub fn sim_state(&self, id: i32) -> ItemSimState {
        self.sim.get(id)
    }

    /// Retorna uma referência mutável ao estado de simulação do item informado.
    #[inline]
    pub fn sim_state_mut(&mut self, id: i32) -> &mut ItemSimState {
        self.sim.get_mut(id)
    }

    /// Retorna se o item está ativo na simulação.
    #[inline]
    pub fn sim_active(&self, id: i32) -> bool {
        self.sim.is_active(id)
    }

    /// Retorna se o item está com acionamento manual travado na simulação.
    #[inline]
    pub fn sim_latched(&self, id: i32) -> bool {
        self.sim.is_latched(id)
    }

    /// Define o estado de acionamento manual travado do item informado.
    #[inline]
    pub fn set_sim_latched(&mut self, id: i32, val: bool) {
        self.sim.set_latched(id, val);
    }

    /// Retorna o sentido de rotação do motor (0 = parado, 1 = CW, -1 = CCW).
    #[inline]
    pub fn sim_motor_dir(&self, id: i32) -> i8 {
        self.sim.get(id).motor_dir
    }

    /// Retorna o modo de acionamento do motor (Off, Direct, Star, Delta).
    #[inline]
    pub fn sim_motor_mode(&self, id: i32) -> MotorMode {
        self.sim.get(id).motor_mode
    }

    /// Retorna se o item está em estado de falha/trip.
    #[inline]
    pub fn sim_fault(&self, id: i32) -> bool {
        self.sim.is_fault(id)
    }

    /// Retorna o potencial elétrico do item.
    #[inline]
    pub fn sim_potential(&self, id: i32) -> Potential {
        self.sim.get(id).potential
    }
}
