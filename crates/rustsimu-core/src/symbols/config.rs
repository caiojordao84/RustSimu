//! O que as propriedades de uma peça querem dizer: a válvula de um atuador, o funcionamento de uma
//! bobina, a saída de um detetor, a posição de uma seletora e os polos de um fusível.

use crate::model::{ItemSimState, SchematicItem};

/// Tipo de válvula de comando integrada aos atuadores pneumáticos nativos (`10500..=10509`)
/// e atuador linear elétrico (`10550`), espelhando `DLG 276` (`Editar_Neuma.cpp`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeValveType {
    /// Acionamento direto sem válvula direcional integrada (ou elétrico direto em `10550`).
    Direct,
    /// Válvula 3/2 vias monoestável (retorno por mola).
    Valve32,
    /// Válvula 4/2 vias.
    Valve42,
    /// Válvula 5/2 vias monoestável (retorno por mola).
    Valve52Mono,
    /// Válvula 5/2 vias biestável (duplo solenoide / piloto).
    Valve52Bi,
    /// Válvula 5/3 vias centro fechado.
    Valve53Closed,
    /// Válvula 5/3 vias centro em exaustão / descarga.
    Valve53Exhaust,
}

impl NativeValveType {
    /// Identificador textual curto gravado em `pins[8]`.
    pub const fn as_code(self) -> &'static str {
        match self {
            Self::Direct => "DIRETA",
            Self::Valve32 => "3/2",
            Self::Valve42 => "4/2",
            Self::Valve52Mono => "5/2M",
            Self::Valve52Bi => "5/2B",
            Self::Valve53Closed => "5/3C",
            Self::Valve53Exhaust => "5/3E",
        }
    }

    /// Código inteiro auxiliar compatível com `subvariant` no `.cad`.
    pub fn code_id(self) -> i32 {
        match self {
            Self::Direct => 0,
            Self::Valve32 => 1,
            Self::Valve42 => 2,
            Self::Valve52Mono => 3,
            Self::Valve52Bi => 4,
            Self::Valve53Closed => 5,
            Self::Valve53Exhaust => 6,
        }
    }

    /// Converte código textual (`"3/2"`, `"4/2"`, `"5/2M"`, `"5/2B"`, `"5/3C"`, `"5/3E"`, `"DIRETA"`).
    pub fn from_code(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_uppercase().as_str() {
            "DIRETA" | "DIRECT" => Some(Self::Direct),
            "3/2" => Some(Self::Valve32),
            "4/2" => Some(Self::Valve42),
            "5/2M" | "5/2_MONO" => Some(Self::Valve52Mono),
            "5/2B" | "5/2" | "5/2_BI" => Some(Self::Valve52Bi),
            "5/3C" | "5/3_CF" => Some(Self::Valve53Closed),
            "5/3E" | "5/3_CE" => Some(Self::Valve53Exhaust),
            _ => None,
        }
    }

    /// Converte `subvariant` inteiro (`0..=6`).
    pub fn from_code_id(id: i32) -> Option<Self> {
        match id {
            0 => Some(Self::Direct),
            1 => Some(Self::Valve32),
            2 => Some(Self::Valve42),
            3 => Some(Self::Valve52Mono),
            4 => Some(Self::Valve52Bi),
            5 => Some(Self::Valve53Closed),
            6 => Some(Self::Valve53Exhaust),
            _ => None,
        }
    }

    /// Válvula padrão por `tipo` nativo do CADe_SIMU (`10500..=10509`, `10550`).
    pub fn default_for_tipo(tipo: i32) -> Self {
        match tipo {
            10500 | 10501 | 10507 => Self::Valve32,
            10506 => Self::Valve52Mono,
            10502..=10505 | 10508 => Self::Valve52Bi,
            10509 => Self::Valve53Closed,
            10550 => Self::Direct,
            _ => Self::Direct,
        }
    }

    /// Rótulo legível na UI.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Direct => "Direta / Elétrica",
            Self::Valve32 => "3/2 Monoestável",
            Self::Valve42 => "4/2 Vias",
            Self::Valve52Mono => "5/2 Monoestável",
            Self::Valve52Bi => "5/2 Biestável",
            Self::Valve53Closed => "5/3 Centro Fechado",
            Self::Valve53Exhaust => "5/3 Centro Exaustão",
        }
    }

    /// Todas as opções selecionáveis no inspetor.
    pub const ALL: &'static [NativeValveType] = &[
        Self::Direct,
        Self::Valve32,
        Self::Valve42,
        Self::Valve52Mono,
        Self::Valve52Bi,
        Self::Valve53Closed,
        Self::Valve53Exhaust,
    ];
}

/// Configuração completa de um atuador nativo (`10500..=10509` ou `10550`) extraída do formato estendido `.cad`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NativeActuatorConfig {
    pub valve_type: NativeValveType,
    pub advance_speed_pct: u8,
    pub retract_speed_pct: u8,
    pub coil_advance_tag: String,
    pub coil_retract_tag: String,
    pub fc_retracted_tag: String,
    pub fc_extended_tag: String,
    pub fc_mid_tag: String,
    pub mid_pos_pct: u8,
}

impl NativeActuatorConfig {
    /// A eletroválvula com que o atuador `tipo` trabalha. Os projetos antigos podem ter uma que ele
    /// não pode levar, como uma 3/2 num de dupla ação: vale a que faz o mesmo com as vias dele.
    pub fn fitted_valve(&self, tipo: i32) -> NativeValveType {
        use NativeValveType as V;
        let two_coils =
            matches!(tipo, 10502..=10505 | 10508 | 10509) || !self.coil_retract_tag.is_empty();
        match tipo {
            10500 | 10501 | 10507 => match self.valve_type {
                V::Valve42 if two_coils => V::Valve52Bi,
                V::Valve42 | V::Direct | V::Valve52Mono => V::Valve32,
                // O ejetor só recebe ar com Y1, também com uma de três posições.
                V::Valve53Closed | V::Valve53Exhaust if tipo == 10507 => V::Valve32,
                fits => fits,
            },
            10502..=10506 | 10508 | 10509 => match self.valve_type {
                V::Direct | V::Valve32 => V::Valve52Mono,
                fits => fits,
            },
            _ => self.valve_type,
        }
    }

    /// Se a válvula usa um segundo solenoide, em vez de voltar por uma mola.
    pub fn has_two_coils(&self, tipo: i32) -> bool {
        use NativeValveType as V;
        self.holds_position(tipo)
            || matches!(
                self.fitted_valve(tipo),
                V::Valve53Closed | V::Valve53Exhaust
            )
    }

    /// Se a válvula fica onde o último solenoide a pôs.
    pub fn holds_position(&self, tipo: i32) -> bool {
        use NativeValveType as V;
        let two_coils =
            matches!(tipo, 10502..=10505 | 10508 | 10509) || !self.coil_retract_tag.is_empty();
        match self.fitted_valve(tipo) {
            V::Valve52Bi => true,
            V::Valve42 => two_coils,
            _ => false,
        }
    }
}

/// Extrai a configuração paramétrica de atuadores nativos (`10500..=10509` e `10550`)
/// a partir dos campos estendidos de `SchematicItem` (`pins[4..9]`, `extra_int1`, `extra_int2`, `aux_coords`, `subvariant`).
pub fn parse_native_actuator_config(item: &SchematicItem) -> NativeActuatorConfig {
    let valve_type = NativeValveType::from_code(&item.pins[8])
        .or_else(|| {
            if item.subvariant > 0 {
                NativeValveType::from_code_id(item.subvariant)
            } else {
                None
            }
        })
        .unwrap_or_else(|| NativeValveType::default_for_tipo(item.tipo));

    let adv_speed = if (1..=100).contains(&item.extra_int1) {
        item.extra_int1 as u8
    } else {
        50
    };
    let ret_speed = if (1..=100).contains(&item.extra_int2) {
        item.extra_int2 as u8
    } else {
        50
    };
    let mid_pct = if (1..=99).contains(&item.aux_coords[0]) {
        item.aux_coords[0] as u8
    } else {
        50
    };

    NativeActuatorConfig {
        valve_type,
        advance_speed_pct: adv_speed,
        retract_speed_pct: ret_speed,
        coil_advance_tag: item.pins[4].trim().to_string(),
        coil_retract_tag: item.pins[5].trim().to_string(),
        fc_retracted_tag: item.pins[6].trim().to_string(),
        fc_extended_tag: item.pins[7].trim().to_string(),
        fc_mid_tag: item.trailing_str.trim().to_string(),
        mid_pos_pct: mid_pct,
    }
}

/// Aplica `NativeActuatorConfig` nos campos estendidos `.cad` de `SchematicItem`,
/// preservando compatibilidade de serialização/deserialização `.cad` (9 pinos + inteiros estendidos).
pub fn apply_native_actuator_config(item: &mut SchematicItem, cfg: &NativeActuatorConfig) {
    item.pins[4] = cfg.coil_advance_tag.trim().to_string();
    item.pins[5] = cfg.coil_retract_tag.trim().to_string();
    item.pins[6] = cfg.fc_retracted_tag.trim().to_string();
    item.pins[7] = cfg.fc_extended_tag.trim().to_string();
    item.pins[8] = cfg.valve_type.as_code().to_string();
    item.subvariant = cfg.valve_type.code_id();
    item.extra_int1 = i32::from(cfg.advance_speed_pct.clamp(1, 100));
    item.extra_int2 = i32::from(cfg.retract_speed_pct.clamp(1, 100));
    item.aux_coords[0] = i32::from(cfg.mid_pos_pct.clamp(1, 99));
    item.trailing_str = cfg.fc_mid_tag.trim().to_string();
}

/// Funcionamento de uma bobina ou de um relé temporizador (IEC / EN 50012).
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

    pub fn from_item(item: &SchematicItem) -> Self {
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

    pub fn is_timer(self) -> bool {
        !matches!(self, CoilPattern::Standard | CoilPattern::Latching)
    }
}

/// Modo elétrico do detector industrial (`DLG 210`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DetectorWiringMode {
    Pnp,
    Npn,
    TwoWire,
}

impl DetectorWiringMode {
    /// Interpreta o modo elétrico salvo em `item.value` / `item.extra_int1`.
    pub fn from_item(item: &SchematicItem) -> Self {
        if matches!(item.tipo, 7594 | 7600) {
            return Self::TwoWire;
        }
        let v = item.value.trim().to_ascii_uppercase();
        if v.contains("NPN") || item.extra_int1 == 1 {
            Self::Npn
        } else if v.contains("2F") || v.contains("2W") || item.extra_int1 == 2 {
            Self::TwoWire
        } else {
            Self::Pnp
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Pnp => "PNP",
            Self::Npn => "NPN",
            Self::TwoWire => "2F",
        }
    }
}

/// Retorna `true` para detectores de 2 fios nativos ou configurados em modo 2 fios (`2F`).
#[inline]
pub fn is_detector_two_wire(item: &SchematicItem) -> bool {
    matches!(item.tipo, 7594 | 7600)
        || (matches!(item.tipo, 7500..=7590)
            && item.tipo != 7551
            && DetectorWiringMode::from_item(item) == DetectorWiringMode::TwoWire)
}

/// Posição de uma seletora 8020/8021 (0 = circuito aberto). Acionada pela etiqueta, sem posição
/// escolhida, está na I.
pub fn selector_position(state: &crate::model::ItemSimState) -> u8 {
    match state.switch_pos {
        0 if state.manual_latched => 1,
        pos => pos,
    }
}

/// Um seccionador com um cartucho em cada lâmina: abre e fecha à mão, e fundir não o abre.
pub fn is_fuse_switch(tipo: i32) -> bool {
    matches!(tipo, 5005..=5009)
}

/// Polos com cartucho nos fusíveis: as fases, que vêm primeiro. O neutro não tem elo.
pub fn fused_poles(tipo: i32) -> usize {
    match tipo {
        5000 | 5001 | 5005 | 5006 => 1,
        5002 | 5007 => 2,
        5003 | 5004 | 5008 | 5009 => 3,
        _ => 0,
    }
}

/// Polos fundidos de um fusível, um bit por fase. O clique funde a primeira fase; um
/// curto-circuito funde as fases por onde passa.
pub fn blown_poles(tipo: i32, state: &ItemSimState) -> u8 {
    if fused_poles(tipo) == 0 || !state.manual_latched {
        0
    } else if is_fuse_switch(tipo) {
        state.blown_poles
    } else {
        state.blown_poles.max(1)
    }
}

/// Motores elétricos com veio: o freio (1009) não gira.
pub(crate) fn turns(tipo: i32) -> bool {
    matches!(tipo, 1000..=1008 | 1010..=1016)
}
