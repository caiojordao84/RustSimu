//! O estado da simulação de cada peça e dos fios.

use crate::base::tables::HashMap;

use serde::{Deserialize, Serialize};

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
    /// Quanto brilha cada LED da peça, ou se cada díodo do desenho conduz: de 0 a 4.
    pub glow: [u8; 2],
}

impl ItemSimState {
    pub fn new() -> Self {
        Self::default()
    }
}

/// Estado dinâmico completo de simulação de um circuito/folha esquemática.
/// Totalmente transitório e desacoplado dos dados persistidos de desenho do circuito.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct SimState {
    pub items: HashMap<i32, ItemSimState>,
    /// Cache da rede topológica estática do circuito (evita recalculação O(N^2) a cada tick).
    pub network_cache: Option<std::sync::Arc<crate::model::network::NetworkGraph>>,
    /// Motor de fluidos, ar e óleo (domínio separado de [`Potential`]).
    pub fluids: fluidos::motor::MotorFluidos,
    /// Onde estava cada cilindro antes do último passo, em milésimos do curso.
    pub rods_before: HashMap<i32, u64>,
    /// As peças que o circuito já deixa atuadas antes de começar. É da folha parada, e por isso
    /// [`Self::reset`] não lhe mexe.
    pub held: crate::base::tables::HashSet<i32>,
    /// Pressão por id de cabo, para colorir tubos (Suprimento / Escape).
    pub fluid_by_wire: HashMap<i32, fluidos::contrato::NoFluido>,
    /// Cabos que levam óleo, para os distinguir dos de ar.
    pub oil_wires: crate::base::tables::HashSet<i32>,
    /// Cabos ligados por engano a peças de ar e de óleo.
    pub mixed_fluid_wires: crate::base::tables::HashSet<i32>,
    /// Pressão (kPa) do troço de cada tubo, para a escala de cor e a leitura em bar.
    pub fluid_kpa_by_wire: HashMap<i32, u32>,
    /// Tubos em vácuo.
    pub vacuum_wires: crate::base::tables::HashSet<i32>,
    /// A tensão das bobinas ligadas, pela TAG (V).
    pub coil_volts: HashMap<String, f64>,
    /// O que cada amplificador alimentado pede, pela TAG dele.
    pub drives: HashMap<String, crate::model::Drive>,
    /// As tensões e as correntes da folha.
    pub electric: crate::model::network::ElectricReading,
    pub energy: crate::model::network::Energy,
    /// O que os aparelhos de medida mostram, pelo id da peça.
    pub meters: HashMap<i32, crate::model::instruments::Meter>,
    /// O que os sensores de medida leram e têm nas saídas, pelo id da peça.
    pub sensors: HashMap<i32, crate::model::sensors::Sensor>,
    /// Relógio interno da simulação para Interruptor Horário Semanal (`9014`, minutos desde Segunda 00:00).
    pub sim_clock_minutes: u32,
    /// Contador de ticks da simulação.
    pub sim_tick_count: u64,
}

impl SimState {
    /// O que a simulação sabe do tubo (ou fio) `id`; `None` se não leva ar nem óleo.
    pub fn tube_reading(&self, id: i32) -> Option<crate::model::network::LeituraTubo> {
        let estado = *self.fluid_by_wire.get(&id)?;
        Some(crate::model::network::LeituraTubo {
            oleo: self.oil_wires.contains(&id),
            estado,
            kpa: self.fluid_kpa_by_wire.get(&id).copied().unwrap_or(0),
            vacuo: self.vacuum_wires.contains(&id),
            misturado: self.mixed_fluid_wires.contains(&id),
        })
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

    /// Zera todos os estados da simulação (desliga componentes, zera timers e potenciais) e invalida o cache de rede.
    pub fn reset(&mut self) {
        self.items.clear();
        self.network_cache = None;
        self.fluids = Default::default();
        self.rods_before.clear();
        self.fluid_by_wire.clear();
        self.oil_wires.clear();
        self.mixed_fluid_wires.clear();
        self.fluid_kpa_by_wire.clear();
        self.vacuum_wires.clear();
        self.coil_volts.clear();
        self.drives.clear();
        self.electric = Default::default();
        self.energy = Default::default();
        self.meters.clear();
        self.sensors.clear();
        self.sim_clock_minutes = 0;
        self.sim_tick_count = 0;
    }
}
