//! Que contactos ficam atuados: à mão, pela bobina, pelo tempo, por um cilindro ou por um disparo.

use crate::base::tables::HashSet;

use super::ExternalSimContext;
use crate::model::{SchematicItem, SimState};
use crate::sim::rules::{is_fuse, is_qet_switch_or_button};
use crate::sim::timers::ActiveTimers;
use crate::symbols::canonical::{kind_of, CanonicalKind};

/// O que comanda os contactos numa volta do cálculo, pelas TAGs.
pub(super) struct Commands<'a> {
    pub coils: &'a HashSet<String>,
    pub timers: &'a ActiveTimers,
    /// Os fins de curso premidos por atuadores nossos, e tudo o que está em `fluid`.
    pub sensors: &'a HashSet<String>,
    /// Os contactos que os cilindros e a pressão atuam.
    pub fluid: &'a HashSet<String>,
    /// Disjuntores, interruptores e botões atuados à mão.
    pub switched: HashSet<String>,
    /// O disparo abre os polos e os contactos do mesmo aparelho, com a bobina alimentada ou não.
    pub tripped: HashSet<String>,
    /// Contactores que o encravamento mecânico não deixa fechar.
    pub blocked: HashSet<String>,
}

impl Commands<'_> {
    /// O contactor fecharia, se o encravamento deixasse.
    pub(super) fn wants_to_close(&self, tag: &String) -> bool {
        !self.tripped.contains(tag)
            && (self.coils.contains(tag)
                || self.timers.ton_triggered.contains(tag)
                || self.timers.flasher_triggered.contains(tag)
                || self.switched.contains(tag))
    }
}

/// As TAGs do que foi atuado à mão ou disparou, desta folha e das outras.
pub(super) fn switched_by_hand(
    items: &[SchematicItem],
    sim: &SimState,
    ext: Option<&ExternalSimContext>,
) -> HashSet<String> {
    let mut switched: HashSet<String> = ext
        .map(|e| e.thermal_faults.iter().cloned().collect())
        .unwrap_or_default();
    for item in items {
        let tag = item.tag.trim().to_uppercase();
        if tag.is_empty() {
            continue;
        }
        let s = sim.get(item.id);
        let on = match item.tipo {
            5000..=5004 => !s.manual_latched,
            2003..=2005 | 2007 | 5005..=5009 | 6000..=6014 | 8000..=8034 | 9044 | 9045 => {
                s.manual_latched
            }
            _ => false,
        };
        if on {
            switched.insert(tag);
        }
    }
    switched
}

/// Atua cada contacto da folha conforme o que o comanda.
pub(super) fn set_contacts(items: &[SchematicItem], sim: &mut SimState, commands: &Commands) {
    for item in items {
        let tag = item.tag.trim().to_uppercase();
        let has = |tags: &HashSet<String>| !tag.is_empty() && tags.contains(&tag);
        let s = sim.get_mut(item.id);
        match item.tipo {
            3021 | 3022 | 3033 | 3034 => s.active = super::sources::voltage(item) != 0.,
            3025 | 3027..=3029 => {
                s.active = crate::symbols::params::number(item, "rms") != Some(0.)
            }
            3023 => s.active = super::sources::connected(item),
            3030 => s.active = s.manual_latched,
            // Fusíveis simples: conduzem até fundirem.
            5000..=5004 => s.active = !s.manual_latched,
            // Contactos auxiliares do relé térmico: à mão ou com o disparo do relé.
            8016..=8019 => {
                s.active = s.manual_latched || has(&commands.switched) || has(&commands.tripped);
            }
            // Fins de curso mecânicos: à mão ou por um atuador com a mesma TAG.
            8012..=8015 => s.active = s.manual_latched || has(commands.sensors),
            // Disjuntores, fusíveis seccionadores, interruptores, botões, emergências e seletoras.
            2003..=2005
            | 2007
            | 5005..=5009
            | 6000..=6014
            | 8000..=8011
            | 8020..=8023
            | 8030..=8034
            | 9044
            | 9045 => s.active = s.manual_latched,
            // Contactores de potência e contactos auxiliares instantâneos.
            2000 | 2001 | 2002 | 2006 | 2008 | 7000..=7003 => {
                if item.tipo == 2008 {
                    s.fault = s.manual_latched;
                }
                let held = has(&commands.blocked) || has(&commands.tripped);
                s.active = !held
                    && (has(commands.coils)
                        || has(commands.fluid)
                        || has(&commands.timers.ton_triggered)
                        || has(&commands.timers.flasher_triggered)
                        || has(&commands.switched));
            }
            // Contactos temporizados: ao trabalho, ao repouso e os dois.
            7004..=7007 => s.active = has(&commands.timers.ton_triggered),
            7008..=7011 => s.active = has(&commands.timers.tof_triggered),
            7012..=7015 => s.active = has(&commands.timers.ton_tof_triggered),
            _ => {
                let pressed = s.manual_latched || commands.fluid.contains(&tag);
                if let Some(active) = foreign_contact(item, s.manual_latched, pressed) {
                    s.active = active;
                }
            }
        }
    }
}

/// Uma peça de fora, pelo que o nome dela diz que é. `None`: não é um contacto.
pub(super) fn foreign_contact(item: &SchematicItem, by_hand: bool, pressed: bool) -> Option<bool> {
    let slug = item.symbol_id_or_slug()?;
    match kind_of(slug) {
        Some(
            CanonicalKind::MomentaryButton
            | CanonicalKind::LatchingSwitch
            | CanonicalKind::SelectorSwitch
            | CanonicalKind::EmergencyStop
            | CanonicalKind::CircuitBreaker
            | CanonicalKind::Disconnector,
        ) => Some(by_hand),
        Some(CanonicalKind::LimitSwitch) => Some(pressed),
        Some(CanonicalKind::Fuse) => Some(!by_hand),
        Some(_) => None,
        None if is_qet_switch_or_button(slug) => Some(by_hand),
        None if is_fuse(item) => Some(!by_hand),
        None => None,
    }
}
