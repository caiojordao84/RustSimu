//! Que tipo de peça é: conduz, protege, comanda-se à mão, fecha só enquanto se carrega.

use crate::model::SchematicItem;
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::pneu::valvulas_fixas::corpos;
use crate::symbols::pneu::{alimentacao_oleo, blocos, bloqueio, bloqueio_oleo, tratamento, vacuo};

/// Verifica se `label` contém qualquer uma das palavras/tokens fornecidos como palavra inteira (delimitada por pontuação, barra ou underline).
pub fn has_any_token(label: &str, tokens: &[&str]) -> bool {
    let mut words = label.split(|c: char| !c.is_alphanumeric());
    words.any(|w| tokens.iter().any(|t| w.eq_ignore_ascii_case(t)))
}

/// Casador híbrido: verifica se algum radical (stem) está contido em qualquer parte de `label` (para compostos como
/// "Endschalter", "limitswitch", "microswitch", "Drucktaster", "pushbutton") OU se casa exatamente como palavra inteira (exact).
pub fn matches_label(label: &str, stems: &[&str], exact: &[&str]) -> bool {
    let l = label.to_ascii_lowercase();
    stems.iter().any(|s| l.contains(s)) || has_any_token(label, exact)
}

/// Heurística para identificar interruptores, seccionadores ou botões manuais da biblioteca QET.
pub fn is_qet_switch_or_button(label: &str) -> bool {
    matches_label(
        label,
        &[
            "switch",
            "schalter",
            "ignition",
            "button",
            "taster",
            "bouton",
            "interrupteur",
        ],
        &[],
    )
}

/// Heurística para identificar distribuidores, divisores ou conexões passivas da biblioteca QET.
pub fn is_qet_splitter_or_passive(label: &str) -> bool {
    matches_label(
        label,
        &[
            "splitter",
            "verteiler",
            "distributor",
            "splice",
            "repartiteur",
            "combine",
            "lphd",
        ],
        &[],
    )
}

/// Heurística para identificar conectores, réguas de bornes ou terminais da biblioteca QET.
/// Quando possuem exatamente 2 pinos (caso comum de bornes de passagem), conduzem de um lado para o outro.
pub fn is_qet_connector_or_terminal(label: &str) -> bool {
    matches_label(
        label,
        &[
            "terminal",
            "bornier",
            "borne",
            "connector",
            "connecteur",
            "klemme",
            "stecker",
        ],
        &[],
    )
}

/// Heurística para identificar cargas elétricas consumidoras (motores, lâmpadas, buzinas, ventoinhas) da QET.
pub fn is_qet_load(label: &str) -> bool {
    let is_switch_or_diag = matches_label(
        label,
        &["switch", "schalter"],
        &["connector", "diagram", "plan"],
    );
    !is_switch_or_diag
        && matches_label(
            label,
            &["motor", "starter", "klaxon", "sirene", "voyant"],
            &["fan", "light", "lamp", "lampe", "bulb", "horn"],
        )
}

/// Heurística para identificar fontes de alimentação contínua positiva (bateria / terminal positivo) da QET.
pub fn is_qet_source_dc_pos(label: &str) -> bool {
    matches_label(label, &["batter"], &["plus", "dcpos"])
}

/// Heurística para identificar terra / referência negativa de corrente contínua da QET.
pub fn is_qet_source_ground(label: &str) -> bool {
    matches_label(label, &["ground", "masse"], &["gnd", "earth", "terre"])
}

/// Verifica se o item pode ser acionado/comutado manualmente pelo usuário.
pub fn is_item_manual(item: &SchematicItem) -> bool {
    if matches!(
        item.tipo,
        3030
            | 2003
            | 2004
            | 2005
            | 2007
            | 2008
            | 5000..=5009
            | 6000..=6014
            | 7500..=7600
            | 8000..=8034
            | 9044
            | 9045
    ) {
        return true;
    }
    if let Some(classe) = crate::symbols::pneu::classe::fluidsim_class_of(item) {
        let valvulas = corpos(&classe);
        if !valvulas.is_empty() {
            return valvulas.iter().any(|v| !v.cfg.lados_a_mao().is_empty());
        }
        if matches!(
            classe.as_str(),
            tratamento::VALVULA_DE_PARTIDA
                | bloqueio::CONTADOR
                | bloqueio::SENSOR_DE_ANEL
                | vacuo::VENTOSA
        ) || blocos::a_mao(&classe)
            || alimentacao_oleo::a_mao(&classe)
            || bloqueio_oleo::a_mao(&classe)
            || tratamento::dreno_manual(&classe)
            || crate::symbols::pneu::qet_hidraulico::manual(&classe)
        {
            return true;
        }
    }
    if let Some(res) = crate::symbols::dictionary::global_concept_dictionary().resolve_item(item) {
        if matches!(
            res.concept.kind,
            CanonicalKind::MomentaryButton
                | CanonicalKind::LatchingSwitch
                | CanonicalKind::SelectorSwitch
                | CanonicalKind::EmergencyStop
                | CanonicalKind::LimitSwitch
                | CanonicalKind::CircuitBreaker
                | CanonicalKind::Disconnector
                | CanonicalKind::Fuse
        ) {
            return true;
        }
        if res.concept.kind == CanonicalKind::DirectionalValve {
            if let Some(classe) = res.concept.fluidsim_class.as_deref() {
                return corpos(classe)
                    .iter()
                    .any(|v| !v.cfg.lados_a_mao().is_empty());
            }
            return true;
        }
        if let Some(cade_tipo) = res.concept.cade_tipo {
            if matches!(
                cade_tipo,
                2003 | 2004 | 2005 | 2007 | 5000..=5009 | 6000..=6014 | 8000..=8034 | 9044 | 9045
            ) {
                return true;
            }
        }
    }
    if let Some(sym_ref) = item.symbol_id_or_slug() {
        if let Some(dict) = crate::symbols::canonical::global_dictionary() {
            if let Some(k) = dict.kind(sym_ref) {
                return matches!(
                    k,
                    CanonicalKind::MomentaryButton
                        | CanonicalKind::LatchingSwitch
                        | CanonicalKind::SelectorSwitch
                        | CanonicalKind::EmergencyStop
                        | CanonicalKind::LimitSwitch
                        | CanonicalKind::CircuitBreaker
                        | CanonicalKind::Disconnector
                        | CanonicalKind::Fuse
                );
            }
        }
        // Fallback para itens legados sem cadastro canônico
        return is_qet_switch_or_button(sym_ref);
    }
    false
}

/// Verifica se o `tipo` corresponde a um botão pulsador momentâneo
/// (`8000..=8003` Botões Pulsadores, `8004..=8007` Botões Cogumelo Simples, `8012..=8015` Fins de Curso, `8023` Botão 2D),
/// ou componente QET pulsador (ex: horn_switch, taster, limitswitch).
pub fn is_momentary_button(tipo: i32) -> bool {
    matches!(tipo, 8000..=8007 | 8012..=8015 | 8023)
}

pub fn is_item_momentary(item: &SchematicItem) -> bool {
    if matches!(item.tipo, 7500..=7600) {
        return false;
    }
    if item.tipo == 8023 && item.subvariant == 1 {
        return false;
    }
    if is_momentary_button(item.tipo) {
        return true;
    }
    if let Some(classe) = crate::symbols::pneu::classe::fluidsim_class_of(item) {
        let momentary = tratamento::dreno_manual(&classe) || blocos::a_mao(&classe);
        if momentary || classe == bloqueio::CONTADOR {
            return true;
        }
        if let [valvula] = corpos(&classe).as_slice() {
            let c = &valvula.cfg;
            use crate::symbols::pneu::valvula::Manual;
            let (lado, outro) = if c.esquerdo.a_mao() {
                (&c.esquerdo, &c.direito)
            } else {
                (&c.direito, &c.esquerdo)
            };
            // Botão, pedal, rolete ou manual com mola do outro lado: volta ao largar. Com um de
            // cada lado, carrega-se para mudar e larga-se.
            let fica = matches!(
                lado.manual,
                Some(Manual::Alavanca | Manual::AlavancaRetencao)
            );
            return lado.a_mao() && !fica && (outro.retorno() || outro.a_mao());
        }
    }
    if let Some(res) = crate::symbols::dictionary::global_concept_dictionary().resolve_item(item) {
        if matches!(
            res.concept.kind,
            CanonicalKind::MomentaryButton | CanonicalKind::LimitSwitch
        ) {
            return true;
        }
        if let Some(cade_tipo) = res.concept.cade_tipo {
            if is_momentary_button(cade_tipo) {
                return true;
            }
        }
    }
    if let Some(sym_ref) = item.symbol_id_or_slug() {
        if let Some(dict) = crate::symbols::canonical::global_dictionary() {
            if let Some(k) = dict.kind(sym_ref) {
                return matches!(
                    k,
                    CanonicalKind::MomentaryButton | CanonicalKind::LimitSwitch
                );
            }
        }
        // Fallback para itens legados sem cadastro canônico
        let l = sym_ref.to_ascii_lowercase();
        if l.contains("emergency") || l.contains("latch") {
            return false;
        }
        return l.contains("horn_switch")
            || l.contains("push_button")
            || l.contains("taster")
            || l.contains("limitswitch");
    }
    false
}

/// Contactor disjuntor (`2008`): fecha com a bobina da sua etiqueta e abre pelo disparo, que o
/// clique ou um curto-circuito provocam. `manual_latched` diz que está disparado, ao contrário dos
/// disjuntores, em que diz que estão ligados.
pub fn is_contactor_breaker(item: &SchematicItem) -> bool {
    item.tipo == 2008
}

/// Verifica se o item representa um disjuntor ou chave seccionadora de proteção
/// que conduz quando acionado manualmente (`sim_manual_latched == true`).
pub fn is_circuit_breaker(item: &SchematicItem) -> bool {
    if is_contactor_breaker(item) {
        return false;
    }
    if matches!(
        item.tipo,
        5005..=5009 | 6000..=6006 | 6008..=6012 | 9044 | 9045
    ) {
        return true;
    }
    if let Some(res) = crate::symbols::dictionary::global_concept_dictionary().resolve_item(item) {
        if matches!(
            res.concept.kind,
            CanonicalKind::CircuitBreaker | CanonicalKind::Disconnector
        ) {
            return true;
        }
        if let Some(cade_tipo) = res.concept.cade_tipo {
            if matches!(
                cade_tipo,
                5005..=5009 | 6000..=6006 | 6008..=6012 | 9044 | 9045
            ) {
                return true;
            }
        }
    }
    if let Some(sym_ref) = item.symbol_id_or_slug() {
        if let Some(dict) = crate::symbols::canonical::global_dictionary() {
            if let Some(k) = dict.kind(sym_ref) {
                return matches!(
                    k,
                    CanonicalKind::CircuitBreaker | CanonicalKind::Disconnector
                );
            }
        }
        // Fallback para itens legados sem cadastro canônico
        let l = sym_ref.to_ascii_lowercase();
        return l.contains("breaker")
            || l.contains("disjoncteur")
            || l.contains("leistungs_schalter");
    }
    false
}

/// Verifica se o item representa um cartucho fusível permanente
/// que conduz em repouso (`sim_manual_latched == false`) e abre ao queimar.
pub fn is_fuse(item: &SchematicItem) -> bool {
    if matches!(item.tipo, 5000..=5004) {
        return true;
    }
    if matches!(item.tipo, 5005..=5009) {
        return false;
    }
    if let Some(res) = crate::symbols::dictionary::global_concept_dictionary().resolve_item(item) {
        if let Some(cade_tipo) = res.concept.cade_tipo {
            if matches!(cade_tipo, 5005..=5009) {
                return false;
            }
            if matches!(cade_tipo, 5000..=5004) {
                return true;
            }
        }
        if res.concept.kind == CanonicalKind::Fuse {
            return true;
        }
    }
    if let Some(sym_ref) = item.symbol_id_or_slug() {
        if let Some(dict) = crate::symbols::canonical::global_dictionary() {
            if let Some(k) = dict.kind(sym_ref) {
                return k == CanonicalKind::Fuse;
            }
        }
        // Fallback para itens legados sem cadastro canônico
        let l = sym_ref.to_ascii_lowercase();
        return l.contains("fuse") || l.contains("sicherung");
    }
    false
}
