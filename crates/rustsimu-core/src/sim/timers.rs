//! Os temporizadores: atraso ao ligar, atraso ao desligar e intermitente.

use crate::base::tables::HashSet;

use crate::model::{ItemSimState, SchematicItem, SimState};
use crate::text::i18n::AppLanguage;

/// Escala multiplicadora de tempo dos temporizadores industriais e formato CADe_SIMU original.
/// No formato `.cad`, o código da escala de tempo fica em `pins[2]` (e `pins[4]` para T_OFF cíclico):
/// - "0": x 1 Seg (fator 1.0)
/// - "1": x 10 Seg (fator 10.0)
/// - "2": x 60 Seg (fator 60.0 / 1 min)
/// - "3": x 0.1 Seg (fator 0.1 / décimos de segundo)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimerScaleMultiplier {
    #[default]
    X1 = 0, // "0" no CADe_SIMU -> x 1 Seg
    X10 = 1,  // "1" no CADe_SIMU -> x 10 Seg
    X60 = 2,  // "2" no CADe_SIMU -> x 60 Seg (1 min)
    X0_1 = 3, // "3" no CADe_SIMU -> x 0.1 Seg (décimos de segundo)
}

impl TimerScaleMultiplier {
    pub const ALL: [TimerScaleMultiplier; 4] = [
        TimerScaleMultiplier::X0_1,
        TimerScaleMultiplier::X1,
        TimerScaleMultiplier::X10,
        TimerScaleMultiplier::X60,
    ];

    pub fn code(self) -> &'static str {
        match self {
            TimerScaleMultiplier::X1 => "0",
            TimerScaleMultiplier::X10 => "1",
            TimerScaleMultiplier::X60 => "2",
            TimerScaleMultiplier::X0_1 => "3",
        }
    }

    pub fn from_code(s: &str) -> Self {
        match s.trim() {
            "1" => TimerScaleMultiplier::X10,
            "2" => TimerScaleMultiplier::X60,
            "3" => TimerScaleMultiplier::X0_1,
            _ => TimerScaleMultiplier::X1,
        }
    }

    pub fn factor(self) -> f64 {
        match self {
            TimerScaleMultiplier::X0_1 => 0.1,
            TimerScaleMultiplier::X1 => 1.0,
            TimerScaleMultiplier::X10 => 10.0,
            TimerScaleMultiplier::X60 => 60.0,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            TimerScaleMultiplier::X0_1 => "x 0.1 Seg (Décimos)",
            TimerScaleMultiplier::X1 => "x 1 Seg (Segundos)",
            TimerScaleMultiplier::X10 => "x 10 Seg (Dezenas)",
            TimerScaleMultiplier::X60 => "x 60 Seg (Minutos)",
        }
    }
}

/// Formata a duração em segundos de forma limpa e adaptativa (sem zeros desnecessários, mas preservando centésimos).
pub fn format_timer_seconds(sec: f64) -> String {
    if (sec - sec.round()).abs() < 1e-6 {
        format!("{:.0}", sec)
    } else if (sec * 10.0 - (sec * 10.0).round()).abs() < 1e-4 {
        format!("{:.1}", sec)
    } else if (sec * 100.0 - (sec * 100.0).round()).abs() < 1e-3 {
        format!("{:.2}", sec)
    } else {
        let s = format!("{:.3}", sec);
        s.trim_end_matches('0').trim_end_matches('.').to_string()
    }
}

/// Extrai a escala multiplicadora de tempo (`pins[2]`).
pub fn timer_scale_multiplier(pins: &[String; 9]) -> TimerScaleMultiplier {
    TimerScaleMultiplier::from_code(&pins[2])
}

/// Extrai o tempo programado efetivo (em milissegundos) de um temporizador `9004` (TON) ou `9005` (TOF).
/// No formato `.cad` e no CADe_SIMU original, o tempo total em segundos fica em `pins[3]` (ou `value` no inspetor).
pub fn timer_preset_ms(pins: &[String; 9], value: &str) -> u64 {
    let sec = pins[3]
        .trim()
        .parse::<f64>()
        .ok()
        .or_else(|| value.trim().parse::<f64>().ok())
        .unwrap_or(3.0)
        .max(0.01);
    (sec * 1000.0).round() as u64
}

/// Extrai o valor base de tempo (tempo total efetivo dividido pelo fator multiplicador).
pub fn timer_base_value(pins: &[String; 9], value: &str) -> f64 {
    let mult = timer_scale_multiplier(pins);
    let total_sec = pins[3]
        .trim()
        .parse::<f64>()
        .ok()
        .or_else(|| value.trim().parse::<f64>().ok())
        .unwrap_or(3.0);
    (total_sec / mult.factor()).max(0.1)
}

/// Extrai a escala multiplicadora de tempo de repouso/desligado (T_OFF) para temporizador cíclico (`pins[4]`).
pub fn timer_off_scale_multiplier(pins: &[String; 9]) -> TimerScaleMultiplier {
    TimerScaleMultiplier::from_code(&pins[4])
}

/// Extrai o tempo desligado efetivo (em milissegundos) de um temporizador cíclico (`pins[5]`).
pub fn timer_off_preset_ms(pins: &[String; 9]) -> u64 {
    let sec = pins[5].trim().parse::<f64>().ok().unwrap_or(1.0).max(0.01);
    (sec * 1000.0).round() as u64
}

/// Extrai o valor base de tempo desligado (T_OFF efetivo dividido pelo multiplicador).
pub fn timer_off_base_value(pins: &[String; 9]) -> f64 {
    let mult = timer_off_scale_multiplier(pins);
    let total_sec = pins[5].trim().parse::<f64>().ok().unwrap_or(1.0);
    (total_sec / mult.factor()).max(0.1)
}

/// Estado agregado dos temporizadores TON, TOF, TON+TOF e pisca-pisca/pulsadores ativos por tag.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActiveTimers {
    pub ton_triggered: HashSet<String>,
    pub tof_triggered: HashSet<String>,
    pub ton_tof_triggered: HashSet<String>,
    pub flasher_triggered: HashSet<String>,
}

impl ActiveTimers {
    pub fn new() -> Self {
        Self::default()
    }
}

fn flasher_on_ms(pins: &[String; 9], value: &str) -> u64 {
    if pins[3].trim().is_empty() && value.trim().is_empty() {
        500
    } else {
        timer_preset_ms(pins, value)
    }
}

fn flasher_off_ms(pins: &[String; 9]) -> u64 {
    if pins[5].trim().is_empty() {
        500
    } else {
        timer_off_preset_ms(pins)
    }
}

fn parse_hhmm_minutes(raw: &str, default_min: u32) -> u32 {
    let trimmed = raw.trim();
    if let Some((h_str, m_str)) = trimmed.split_once(':') {
        if let (Ok(h), Ok(m)) = (h_str.trim().parse::<u32>(), m_str.trim().parse::<u32>()) {
            if h < 24 && m < 60 {
                return h * 60 + m;
            }
        }
    }
    default_min
}

/// Avalia se um Interruptor Horário Semanal (`9014`) deve estar ligado para `sim_clock_minutes`
/// (minutos corridos desde Segunda-feira 00:00).
/// - `pins[2]`: máscara de 7 dias (`'1'`/`'0'`, Seg..Dom, padrão `"1111111"`).
/// - `pins[3]`: horário ON `"HH:MM"` (padrão `"08:00"`).
/// - `pins[4]`: horário OFF `"HH:MM"` (padrão `"18:00"`).
pub fn weekly_timer_is_on(item: &SchematicItem, sim_clock_minutes: u32) -> bool {
    let norm = sim_clock_minutes % 10_080;
    let day = (norm / 1_440) as usize;
    let tod = norm % 1_440;

    let mask = item.pins[2].trim();
    let day_enabled = if mask.is_empty() {
        true
    } else {
        mask.chars()
            .nth(day)
            .map(|c| c == '1' || c == 'S' || c == 's' || c == 'X' || c == 'x')
            .unwrap_or(false)
    };
    if !day_enabled {
        return false;
    }

    let on_min = parse_hhmm_minutes(&item.pins[3], 8 * 60);
    let off_min = parse_hhmm_minutes(&item.pins[4], 18 * 60);
    if on_min == off_min {
        false
    } else if on_min < off_min {
        tod >= on_min && tod < off_min
    } else {
        tod >= on_min || tod < off_min
    }
}

/// Coleta o conjunto inicial de temporizadores TON e TOF que já se encontram disparados
/// antes do início do ciclo de resolução de cascata.
pub fn collect_initial_timers(items: &[SchematicItem], sim: &SimState) -> ActiveTimers {
    let mut timers = ActiveTimers::new();
    for item in items {
        let tag = item.tag.trim().to_uppercase();
        if tag.is_empty() {
            continue;
        }
        let s = sim.get(item.id);
        match item.tipo {
            9004 if item.subvariant == 2 => {
                let preset_on_ms = timer_preset_ms(&item.pins, &item.value);
                let preset_off_ms = timer_off_preset_ms(&item.pins);
                let total_cycle_ms = preset_on_ms.saturating_add(preset_off_ms).max(100);
                if s.active && (s.timer_elapsed_ms % total_cycle_ms) < preset_on_ms {
                    timers.ton_triggered.insert(tag);
                }
            }
            9004 => {
                let preset_ms = timer_preset_ms(&item.pins, &item.value);
                if s.active && s.timer_elapsed_ms >= preset_ms {
                    timers.ton_triggered.insert(tag);
                }
            }
            9005 if (s.active || s.timer_elapsed_ms > 0) => {
                timers.tof_triggered.insert(tag);
            }
            9006 if s.timer_phase == 1 => {
                timers.ton_tof_triggered.insert(tag);
            }
            9007 | 9015 if s.active => {
                let on_ms = flasher_on_ms(&item.pins, &item.value);
                let off_ms = flasher_off_ms(&item.pins);
                let cycle = on_ms.saturating_add(off_ms).max(50);
                if (s.timer_elapsed_ms % cycle) < on_ms {
                    timers.flasher_triggered.insert(tag);
                }
            }
            _ => {}
        }
    }
    timers
}

/// Avança os acumuladores de tempo dos temporizadores (`9004`..`9007`, `9009`, `9015`) em `dt_ms`.
/// Retorna `true` se houve alteração no conjunto de temporizadores disparados (necessitando nova cascata).
pub fn advance_timers(
    items: &[SchematicItem],
    sim: &mut SimState,
    dt_ms: u64,
    active_timers: &mut ActiveTimers,
) -> bool {
    if dt_ms == 0 {
        return false;
    }

    let mut new_ton = HashSet::default();
    let mut new_tof = HashSet::default();
    let mut new_ton_tof = HashSet::default();
    let mut new_flasher = HashSet::default();

    for item in items {
        let tag = item.tag.trim().to_uppercase();
        let s = sim.get_mut(item.id);
        match item.tipo {
            9004 if item.subvariant == 2 => {
                let preset_on_ms = timer_preset_ms(&item.pins, &item.value);
                let preset_off_ms = timer_off_preset_ms(&item.pins);
                let total_cycle_ms = preset_on_ms.saturating_add(preset_off_ms).max(100);
                if s.active {
                    s.timer_elapsed_ms = s.timer_elapsed_ms.saturating_add(dt_ms);
                    let cycle_pos = s.timer_elapsed_ms % total_cycle_ms;
                    if cycle_pos < preset_on_ms {
                        s.timer_phase = 0;
                        if !tag.is_empty() {
                            new_ton.insert(tag);
                        }
                    } else {
                        s.timer_phase = 1;
                    }
                } else {
                    s.timer_elapsed_ms = 0;
                    s.timer_phase = 0;
                }
            }
            9004 => {
                let preset_ms = timer_preset_ms(&item.pins, &item.value);
                if s.active {
                    s.timer_elapsed_ms = s.timer_elapsed_ms.saturating_add(dt_ms);
                } else {
                    s.timer_elapsed_ms = 0;
                }
                if s.active && s.timer_elapsed_ms >= preset_ms && !tag.is_empty() {
                    new_ton.insert(tag);
                }
            }
            9005 => {
                let preset_ms = timer_preset_ms(&item.pins, &item.value);
                if s.active {
                    s.timer_elapsed_ms = preset_ms;
                } else {
                    s.timer_elapsed_ms = s.timer_elapsed_ms.saturating_sub(dt_ms);
                }
                if (s.active || s.timer_elapsed_ms > 0) && !tag.is_empty() {
                    new_tof.insert(tag);
                }
            }
            9006 => {
                let t_on = timer_preset_ms(&item.pins, &item.value);
                let t_off = timer_off_preset_ms(&item.pins);
                if s.active {
                    if s.timer_phase == 0 {
                        s.timer_elapsed_ms = s.timer_elapsed_ms.saturating_add(dt_ms);
                        if s.timer_elapsed_ms >= t_on {
                            s.timer_phase = 1;
                            s.timer_elapsed_ms = t_off;
                        }
                    } else {
                        s.timer_elapsed_ms = t_off;
                    }
                } else if s.timer_phase == 1 {
                    s.timer_elapsed_ms = s.timer_elapsed_ms.saturating_sub(dt_ms);
                    if s.timer_elapsed_ms == 0 {
                        s.timer_phase = 0;
                    }
                } else {
                    s.timer_elapsed_ms = 0;
                }
                if s.timer_phase == 1 && !tag.is_empty() {
                    new_ton_tof.insert(tag);
                }
            }
            9007 | 9015 => {
                let on_ms = flasher_on_ms(&item.pins, &item.value);
                let off_ms = flasher_off_ms(&item.pins);
                let cycle = on_ms.saturating_add(off_ms).max(50);
                if s.active {
                    s.timer_elapsed_ms = s.timer_elapsed_ms.saturating_add(dt_ms);
                    if (s.timer_elapsed_ms % cycle) < on_ms {
                        s.timer_phase = 0;
                        if !tag.is_empty() {
                            new_flasher.insert(tag);
                        }
                    } else {
                        s.timer_phase = 1;
                    }
                } else {
                    s.timer_elapsed_ms = 0;
                    s.timer_phase = 0;
                }
            }
            9009 => {
                if s.active {
                    s.timer_elapsed_ms = s.timer_elapsed_ms.saturating_add(dt_ms);
                    s.timer_phase = ((s.timer_elapsed_ms / 500) % 2) as u8;
                } else {
                    s.timer_elapsed_ms = 0;
                    s.timer_phase = 0;
                }
            }
            _ => {}
        }
    }

    let changed = new_ton != active_timers.ton_triggered
        || new_tof != active_timers.tof_triggered
        || new_ton_tof != active_timers.ton_tof_triggered
        || new_flasher != active_timers.flasher_triggered;
    if changed {
        active_timers.ton_triggered = new_ton;
        active_timers.tof_triggered = new_tof;
        active_timers.ton_tof_triggered = new_ton_tof;
        active_timers.flasher_triggered = new_flasher;
    }
    changed
}

/// O que um temporizador está a fazer, para o acompanhar durante a simulação.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TimerStatus {
    /// Bobina sem tensão e nada a contar.
    Idle,
    /// A contar: segundos passados e o tempo programado.
    Counting { elapsed: f64, total: f64 },
    /// O tempo chegou ao fim e os contactos mudaram.
    Done,
    /// Ao repouso com a bobina ligada: os contactos já mudaram, à espera de a desligar.
    Held,
    /// Cíclico: fase ligada (`on`) ou desligada, segundos passados na fase e a duração dela.
    Cycle { on: bool, elapsed: f64, total: f64 },
}

impl TimerStatus {
    /// Estado de um temporizador ao trabalho, ao repouso ou cíclico; `None` noutras peças.
    pub fn of(item: &SchematicItem, state: &ItemSimState) -> Option<Self> {
        let preset = timer_preset_ms(&item.pins, &item.value);
        let secs = |ms: u64| ms as f64 / 1000.0;
        let status = match item.tipo {
            9004 if item.subvariant == 2 => {
                if !state.active {
                    return Some(Self::Idle);
                }
                let off = timer_off_preset_ms(&item.pins);
                // As mesmas contas de `advance_timers`.
                let pos = state.timer_elapsed_ms % preset.saturating_add(off).max(100);
                if pos < preset {
                    Self::Cycle {
                        on: true,
                        elapsed: secs(pos),
                        total: secs(preset),
                    }
                } else {
                    Self::Cycle {
                        on: false,
                        elapsed: secs(pos - preset),
                        total: secs(off),
                    }
                }
            }
            9004 if !state.active => Self::Idle,
            9004 if state.timer_elapsed_ms >= preset => Self::Done,
            9004 => Self::Counting {
                elapsed: secs(state.timer_elapsed_ms),
                total: secs(preset),
            },
            9005 if state.active => Self::Held,
            9005 if state.timer_elapsed_ms > 0 => Self::Counting {
                // Guarda o que falta; mostra-se o que já passou.
                elapsed: secs(preset.saturating_sub(state.timer_elapsed_ms)),
                total: secs(preset),
            },
            9005 => Self::Idle,
            _ => return None,
        };
        Some(status)
    }

    /// Leitura curta, já traduzida.
    pub fn text(self, lang: AppLanguage) -> String {
        let time = |elapsed: f64, total: f64| {
            format!("{elapsed:.1} s / {} s", format_timer_seconds(total))
        };
        match self {
            Self::Idle => lang.tr("em repouso").to_string(),
            Self::Done => lang.tr("disparado").to_string(),
            Self::Held => lang.tr("ligado").to_string(),
            Self::Counting { elapsed, total } => time(elapsed, total),
            Self::Cycle { on, elapsed, total } => {
                let phase = if on { "T_ON" } else { "T_OFF" };
                format!("{phase} {}", time(elapsed, total))
            }
        }
    }
}

/// Período (s), frequência (Hz) e razão cíclica (%) de um temporizador cíclico.
pub fn cycle_summary(on_s: f64, off_s: f64) -> (f64, f64, f64) {
    let period = (on_s + off_s).max(0.01);
    (period, 1.0 / period, on_s / period * 100.0)
}

/// Volta a contar do princípio, como se a bobina acabasse de ser ligada.
pub fn reset_timer(state: &mut ItemSimState) {
    state.timer_elapsed_ms = 0;
    state.timer_phase = 0;
}

impl SchematicItem {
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
}

#[cfg(test)]
mod tests;
