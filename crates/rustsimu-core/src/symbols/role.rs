//! O papel de uma peça no esquema: aparelho com TAG própria ou contacto de outro.

use crate::model::SchematicItem;

/// Classificação funcional de um componente para hierarquia e sequenciamento de tags (IEC 81346 / IEC 60204-1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ApparatusRole {
    /// Bobina de contator ou relé de comando (A1-A2, ex: -KM1, -KM2, -KA1)
    Coil,
    /// Temporizador / relé temporizado (A1-A2, ex: -KT1, -KT2)
    Timer,
    /// Relé térmico de sobrecarga de potência (ex: -F1, -F2)
    ThermalRelay,
    /// Disjuntor termomagnético / motor (ex: -Q1, -Q2)
    Breaker,
    /// Fusível de proteção (ex: -F1, -F2)
    Fuse,
    /// Motor elétrico (ex: -M1, -M2)
    Motor,
    /// Botoeira / chave seletora / interruptor de comando (ex: -S1, -S2, -B1, -B2)
    SwitchOrButton,
    /// Sinaleiro luminoso / piloto / sirene (ex: -H1, -H2)
    Signaling,
    /// Polos principais de potência de contator (1-2, 3-4, 5-6, vinculados a uma bobina -KM)
    PowerContactorPoles,
    /// Contato auxiliar de contator (NA/NF, vinculado a uma bobina -KM)
    AuxiliaryContact,
    /// Contato temporizado (NA/NF, vinculado a um relé temporizador -KT)
    TimedContact,
    /// Contato auxiliar de relé térmico (95-96 / 97-98, vinculado a um relé térmico -F)
    ThermalAuxContact,
    /// Borne de ligação / passagem em régua de bornes (ex: -X1, -XP, -XC, -XT)
    Terminal,
    /// Alimentação ou outro componente passivo
    Other,
}

impl ApparatusRole {
    /// Indica se o aparelho é primário/independente, devendo gerar uma tag sequencial própria (-KM1, -KM2, -S1, -S2, etc.).
    pub fn is_independent_apparatus(self) -> bool {
        matches!(
            self,
            ApparatusRole::Coil
                | ApparatusRole::Timer
                | ApparatusRole::ThermalRelay
                | ApparatusRole::Breaker
                | ApparatusRole::Fuse
                | ApparatusRole::Motor
                | ApparatusRole::SwitchOrButton
                | ApparatusRole::Signaling
                | ApparatusRole::Terminal
        )
    }

    /// Indica se é um contato subordinado a um aparelho atuador pai.
    pub fn is_subordinate_contact(self) -> bool {
        matches!(
            self,
            ApparatusRole::PowerContactorPoles
                | ApparatusRole::AuxiliaryContact
                | ApparatusRole::TimedContact
                | ApparatusRole::ThermalAuxContact
        )
    }

    /// Indica se o aparelho pertence ao circuito de potência/força (1 dígito por polo: 1-2, 3-4, 5-6).
    pub fn is_power_circuit(self) -> bool {
        matches!(
            self,
            ApparatusRole::PowerContactorPoles
                | ApparatusRole::Breaker
                | ApparatusRole::ThermalRelay
                | ApparatusRole::Fuse
                | ApparatusRole::Motor
        )
    }

    /// Papel do aparelho pai necessário para acionar este contato.
    pub fn required_parent_role(self) -> Option<ApparatusRole> {
        match self {
            ApparatusRole::PowerContactorPoles | ApparatusRole::AuxiliaryContact => {
                Some(ApparatusRole::Coil)
            }
            ApparatusRole::TimedContact => Some(ApparatusRole::Timer),
            ApparatusRole::ThermalAuxContact => Some(ApparatusRole::ThermalRelay),
            _ => None,
        }
    }

    /// O que falta a este contacto quando nenhum aparelho tem a TAG dele.
    pub fn missing_parent(self) -> &'static str {
        match self.required_parent_role() {
            Some(ApparatusRole::ThermalRelay) => "Nenhum relé térmico tem esta TAG",
            Some(ApparatusRole::Timer) => "Nenhum temporizador tem esta TAG",
            _ => "Nenhuma bobina tem esta TAG",
        }
    }
}

pub fn classify_apparatus_role(tipo: i32) -> ApparatusRole {
    match tipo {
        9000..=9003 | 9016 => ApparatusRole::Coil,
        9004..=9007 | 9014..=9015 => ApparatusRole::Timer,
        6007 => ApparatusRole::ThermalRelay,
        6000..=6006 | 6008..=6014 | 9044 | 9045 => ApparatusRole::Breaker,
        5000..=5009 => ApparatusRole::Fuse,
        1000..=1008 | 1010..=1016 => ApparatusRole::Motor,
        8000..=8015 | 8020..=8023 | 8030..=8034 | 2003..=2005 | 2007 | 7500..=7600 => {
            ApparatusRole::SwitchOrButton
        }
        9008..=9013 => ApparatusRole::Signaling,
        2000..=2002 | 2006 | 2008 => ApparatusRole::PowerContactorPoles,
        7000..=7003 => ApparatusRole::AuxiliaryContact,
        7004..=7015 => ApparatusRole::TimedContact,
        8016..=8019 => ApparatusRole::ThermalAuxContact,
        4011 | 4012 | 4015 | 4016 | 4017 => ApparatusRole::Terminal,
        _ => ApparatusRole::Other,
    }
}

/// Classifica o papel funcional do elemento no circuito (suportando símbolos nativos CADe e canônicos QET).
pub fn classify_item_role(item: &SchematicItem) -> ApparatusRole {
    if let Some(res) = crate::symbols::dictionary::global_concept_dictionary().resolve_item(item) {
        if let Some(cade_tipo) = res.concept.cade_tipo {
            let r = classify_apparatus_role(cade_tipo);
            if r != ApparatusRole::Other {
                return r;
            }
        }
        match res.concept.kind {
            crate::symbols::canonical::CanonicalKind::RelayCoil => return ApparatusRole::Coil,
            crate::symbols::canonical::CanonicalKind::CircuitBreaker => {
                return ApparatusRole::Breaker
            }
            crate::symbols::canonical::CanonicalKind::Fuse => return ApparatusRole::Fuse,
            crate::symbols::canonical::CanonicalKind::Motor => return ApparatusRole::Motor,
            crate::symbols::canonical::CanonicalKind::Lamp => return ApparatusRole::Signaling,
            crate::symbols::canonical::CanonicalKind::MomentaryButton
            | crate::symbols::canonical::CanonicalKind::LatchingSwitch
            | crate::symbols::canonical::CanonicalKind::LimitSwitch
            | crate::symbols::canonical::CanonicalKind::EmergencyStop
            | crate::symbols::canonical::CanonicalKind::SelectorSwitch => {
                return ApparatusRole::SwitchOrButton;
            }
            crate::symbols::canonical::CanonicalKind::ContactorContact => {
                return if res.concept.poles >= 3 {
                    ApparatusRole::PowerContactorPoles
                } else {
                    ApparatusRole::AuxiliaryContact
                };
            }
            crate::symbols::canonical::CanonicalKind::ThermalContact => {
                return ApparatusRole::ThermalAuxContact;
            }
            crate::symbols::canonical::CanonicalKind::Terminal
            | crate::symbols::canonical::CanonicalKind::Connector => {
                return ApparatusRole::Terminal;
            }
            _ => {}
        }
    }

    if let Some(slug) = item.symbol_id_or_slug() {
        if let Some(dict) = crate::symbols::canonical::global_dictionary() {
            if let Some(el) = dict.get(slug) {
                match el.kind {
                    crate::symbols::canonical::CanonicalKind::RelayCoil => {
                        return ApparatusRole::Coil
                    }
                    crate::symbols::canonical::CanonicalKind::CircuitBreaker => {
                        return ApparatusRole::Breaker
                    }
                    crate::symbols::canonical::CanonicalKind::Fuse => return ApparatusRole::Fuse,
                    crate::symbols::canonical::CanonicalKind::Motor => return ApparatusRole::Motor,
                    crate::symbols::canonical::CanonicalKind::Lamp => {
                        return ApparatusRole::Signaling
                    }
                    crate::symbols::canonical::CanonicalKind::MomentaryButton
                    | crate::symbols::canonical::CanonicalKind::LatchingSwitch
                    | crate::symbols::canonical::CanonicalKind::LimitSwitch
                    | crate::symbols::canonical::CanonicalKind::EmergencyStop
                    | crate::symbols::canonical::CanonicalKind::SelectorSwitch => {
                        return ApparatusRole::SwitchOrButton;
                    }
                    crate::symbols::canonical::CanonicalKind::ContactorContact => {
                        return if el.terminals.len() >= 6 {
                            ApparatusRole::PowerContactorPoles
                        } else {
                            ApparatusRole::AuxiliaryContact
                        };
                    }
                    crate::symbols::canonical::CanonicalKind::ThermalContact => {
                        return ApparatusRole::ThermalAuxContact;
                    }
                    crate::symbols::canonical::CanonicalKind::Terminal
                    | crate::symbols::canonical::CanonicalKind::Connector => {
                        return ApparatusRole::Terminal;
                    }
                    _ => {}
                }
            }
        }
    }

    let role = classify_apparatus_role(item.tipo);
    if role == ApparatusRole::Other {
        let tag = item.tag.trim().to_uppercase();
        if (tag.starts_with("-X") || tag.starts_with('X')) && !(3000..=3009).contains(&item.tipo) {
            return ApparatusRole::Terminal;
        }
    }
    role
}

/// Verifica se o elemento é um borne de passagem ou conector de régua de bornes (IEC 81346).
pub fn is_terminal_item(item: &SchematicItem) -> bool {
    if classify_item_role(item) == ApparatusRole::Terminal {
        return true;
    }
    let tag = item.tag.trim().to_uppercase();
    (tag.starts_with("-X") || tag.starts_with('X')) && !(3000..=3009).contains(&item.tipo)
}

/// Verifica se o elemento pertence a um circuito de potência/força (IEC 60947-1).
pub fn is_power_apparatus(item: &SchematicItem) -> bool {
    let role = classify_item_role(item);
    if role.is_power_circuit() {
        return true;
    }
    matches!(
        item.tipo,
        1000..=1018 | 1050..=1067 | 1070..=1073 | 1080..=1121 | 1124..=1160 | 2000..=2008 | 5000..=5009 | 6000..=6014 | 9044 | 9045
    )
}

/// Verifica se o elemento é uma bobina ou relé temporizador (IEC 60947 / EN 50012).
pub fn is_coil_or_timer_apparatus(item: &SchematicItem) -> bool {
    let role = classify_item_role(item);
    matches!(role, ApparatusRole::Coil | ApparatusRole::Timer)
        || matches!(item.tipo, 9000..=9007 | 9014..=9016)
}
