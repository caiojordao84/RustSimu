//! A numeração dos contactos (13-14, 21-22…) e os que uma TAG já tem ocupados.

use super::symbol_of;
use crate::model::symbol::SymbolPin;
use crate::model::SchematicItem;

/// Tipos de contatos elétricos e botoeiras segundo a norma IEC 60947-5-1 / EN 60947.
/// O primeiro dígito (1..=9) é o número sequencial do contato no mesmo componente.
/// O segundo dígito (função) indica o estado normal do contato:
/// - .1 / .2: Normalmente Fechado (NF / NC)
/// - .3 / .4: Normalmente Aberto (NA / NO)
/// - .5 / .6: NF especial / temporizado / desarme térmico (ex: 95-96)
/// - .7 / .8: NA especial / temporizado / desarme térmico (ex: 97-98)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ContactKind {
    /// Contato NA (NO) com 2 bornes (.3 e .4), e.g. 13-14, 23-24, 33-34...
    NO,
    /// Contato NF (NC) com 2 bornes (.1 e .2), e.g. 11-12, 21-22, 31-32...
    NC,
    /// Contato Duplo NA+NF em bloco único com 4 bornes (.1, .3, .2, .4), e.g. 11, 13, 12, 14.
    Double,
    /// Contato Comutador / Inversor (CON) com 3 bornes (.1 comum, .2 NF, .4 NA), e.g. 11, 12, 14.
    Changeover,
    /// Contato Temporizado / Especial NA com 2 bornes (.7 e .8), e.g. 67-68, 17-18, 97-98.
    TimedNO,
    /// Contato Temporizado / Especial NF com 2 bornes (.5 e .6), e.g. 55-56, 15-16, 95-96.
    TimedNC,
    /// Contato Temporizado Duplo NA+NF com 4 bornes (.5, .7, .6, .8), e.g. 15, 17, 16, 18.
    TimedDouble,
    /// Contato Temporizado Comutador CON com 3 bornes (.5 comum, .6 NF, .8 NA), e.g. 15, 16, 18.
    TimedChangeover,
    /// Contato Térmico Comutador CON com 3 bornes (.5 comum, .6 NF, .8 NA), e.g. 95, 96, 98.
    ThermalChangeover,
}

impl ContactKind {
    /// Gera a numeração dos bornes segundo a dezena sequencial `digit` (1..=9) e a norma IEC 60947.
    pub fn generate_pins(self, digit: u8) -> Vec<String> {
        let d = digit.clamp(1, 9);
        match self {
            ContactKind::NO => vec![format!("{d}3"), format!("{d}4")],
            ContactKind::NC => vec![format!("{d}1"), format!("{d}2")],
            ContactKind::Double => vec![
                format!("{d}1"),
                format!("{d}3"),
                format!("{d}2"),
                format!("{d}4"),
            ],
            ContactKind::Changeover => vec![format!("{d}1"), format!("{d}2"), format!("{d}4")],
            ContactKind::TimedNO => vec![format!("{d}7"), format!("{d}8")],
            ContactKind::TimedNC => vec![format!("{d}5"), format!("{d}6")],
            ContactKind::TimedDouble => vec![
                format!("{d}5"),
                format!("{d}7"),
                format!("{d}6"),
                format!("{d}8"),
            ],
            ContactKind::TimedChangeover | ContactKind::ThermalChangeover => {
                vec![format!("{d}5"), format!("{d}6"), format!("{d}8")]
            }
        }
    }
}

/// Identifica se um símbolo é um contato auxiliar, botão ou chave seletora com numeração sequencial IEC.
pub fn detect_contact_kind(tipo: i32, default_pins: &[SymbolPin]) -> Option<ContactKind> {
    match tipo {
        7000 | 8000 | 8004 | 8008 | 8012 | 8031 => Some(ContactKind::NO),
        7001 | 8001 | 8005 | 8009 | 8013 | 8030 | 8033 | 8034 => Some(ContactKind::NC),
        7002 | 8002 | 8006 | 8010 | 8014 | 8032 => Some(ContactKind::Double),
        7003 | 8003 | 8007 | 8011 | 8015 => Some(ContactKind::Changeover),
        7004 | 7008 | 7012 | 8016 => Some(ContactKind::TimedNO),
        7005 | 7009 | 7013 | 8017 => Some(ContactKind::TimedNC),
        7006 | 7010 | 7014 | 8018 => Some(ContactKind::TimedDouble),
        7007 | 7011 | 7015 => Some(ContactKind::TimedChangeover),
        8019 => Some(ContactKind::ThermalChangeover),
        // Símbolos que NUNCA são contatos subordinados (devem manter seus bornes fixos de catálogo):
        9000..=9007 | 9014..=9016 // Bobinas, eletroválvulas, temporizadores, relógio e contador: sempre A1-A2
        | 9008..=9013 // Sinaleiros luminosos e sirenes/timbres/zumbadores: sempre X1-X2
        | 9040..=9045 // Relés supervisores de fase e proteções IGA+POP
        | 1000..=1018 // Motores, freio, bancada e ligação de eixos
        | 1050..=1067 // Resistências, autotrafo, soft-starter, VFDs, variadores CC e drivers
        | 1080..=1160 // Passivos, semicondutores, instrumentos, lâmpadas, peças de controlo e proporcionais
        | 1070..=1076 // SSR e relés eletrônicos
        | 2000..=2009 // Contatores e interruptores de força: sempre 1-2, 3-4, 5-6, 7-8
        | 5000..=5009 // Fusíveis: 1-2, 3-4, 5-6, N
        | 6000..=6014 // Disjuntores, DR, DPS e relé térmico de força
        | 8020 | 8021 | 8022 // Chaves comutadoras multiseletoras de polos fixos
        | 3000..=3037 // Linhas de alimentação, fontes, trafos, diodos, baterias
        | 4011 | 4012 | 4015 | 4016 | 4017 // Bornes de régua -X
        | 7500..=7600 // Detectores industriais (Barra 9): pinos +, -, Q ou 1, 2
        | 10500..=10550 // Atuadores pneumáticos nativos (Barra 16) e linear elétrico 10550
        | 10000..=10112 | 10200..=10220 // Peças retiradas (symbols_retired.rs)
        => None,
        _ => {
            // Detecção heurística estrita para símbolos customizados/SVG/QET:
            // Contatos auxiliares IEC possuem 2 dígitos numéricos (ex: 13-14, 21-22).
            // NUNCA podem iniciar com letras como 'A' (A1-A2), 'X' (X1-X2), etc.
            if default_pins.len() == 2 {
                let p0 = default_pins[0].default_label.trim();
                let p1 = default_pins[1].default_label.trim();
                if p0.len() == 2 && p1.len() == 2
                    && p0.chars().all(|c| c.is_ascii_digit())
                    && p1.chars().all(|c| c.is_ascii_digit())
                {
                    if p0.ends_with('3') && p1.ends_with('4') {
                        Some(ContactKind::NO)
                    } else if p0.ends_with('1') && p1.ends_with('2') {
                        Some(ContactKind::NC)
                    } else if p0.ends_with('7') && p1.ends_with('8') {
                        Some(ContactKind::TimedNO)
                    } else if p0.ends_with('5') && p1.ends_with('6') {
                        Some(ContactKind::TimedNC)
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else if default_pins.len() == 3 {
                let p0 = default_pins[0].default_label.trim();
                let p1 = default_pins[1].default_label.trim();
                let p2 = default_pins[2].default_label.trim();
                if p0.len() == 2 && p1.len() == 2 && p2.len() == 2
                    && p0.chars().all(|c| c.is_ascii_digit())
                    && p1.chars().all(|c| c.is_ascii_digit())
                    && p2.chars().all(|c| c.is_ascii_digit())
                {
                    if p0.ends_with('1') && p1.ends_with('2') && p2.ends_with('4') {
                        Some(ContactKind::Changeover)
                    } else if p0.ends_with('5') && p1.ends_with('6') && p2.ends_with('8') {
                        Some(ContactKind::ThermalChangeover)
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else if default_pins.len() == 4 {
                let p0 = default_pins[0].default_label.trim();
                let p1 = default_pins[1].default_label.trim();
                let p2 = default_pins[2].default_label.trim();
                let p3 = default_pins[3].default_label.trim();
                if p0.len() == 2 && p1.len() == 2 && p2.len() == 2 && p3.len() == 2
                    && p0.chars().all(|c| c.is_ascii_digit())
                    && p1.chars().all(|c| c.is_ascii_digit())
                    && p2.chars().all(|c| c.is_ascii_digit())
                    && p3.chars().all(|c| c.is_ascii_digit())
                {
                    if p0.ends_with('1') && p1.ends_with('3') && p2.ends_with('2') && p3.ends_with('4') {
                        Some(ContactKind::Double)
                    } else if p0.ends_with('5') && p1.ends_with('7') && p2.ends_with('6') && p3.ends_with('8') {
                        Some(ContactKind::TimedDouble)
                    } else {
                        None
                    }
                } else {
                    None
                }
            } else {
                None
            }
        }
    }
}

/// Detecta a sequência numérica atual (1..=9) de um componente a partir dos seus bornes atuais.
pub fn detect_current_sequence(pins: &[String], kind: ContactKind) -> Option<u8> {
    let p0 = pins.first()?.trim();
    if p0.len() != 2 || !p0.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let first_char = p0.chars().next()?;
    let digit = first_char.to_digit(10)? as u8;
    if !(1..=9).contains(&digit) {
        return None;
    }
    // Confirma se o primeiro borne condiz com o padrão esperado para este tipo de contato
    let expected = kind.generate_pins(digit);
    if let Some(exp_first) = expected.first() {
        if p0 == exp_first.as_str() {
            return Some(digit);
        }
    }
    Some(digit)
}

/// Varre o esquema (`items`) em busca de outros contatos com a mesma tag e retorna o conjunto
/// de sequências numéricas (1..=9) já ocupadas.
pub fn find_occupied_sequences_for_tag(
    items: &[SchematicItem],
    target_tag: &str,
    exclude_item_id: Option<i32>,
) -> std::collections::HashSet<u8> {
    let mut occupied = std::collections::HashSet::new();
    let norm_tag = target_tag.trim();
    if norm_tag.is_empty() {
        return occupied;
    }

    for item in items {
        if Some(item.id) == exclude_item_id {
            continue;
        }
        if !item.tag.trim().eq_ignore_ascii_case(norm_tag) {
            continue;
        }

        if let Some(sym) = symbol_of(item) {
            if let Some(kind) = detect_contact_kind(item.tipo, &sym.pins) {
                if let Some(seq) = detect_current_sequence(&item.pins, kind) {
                    occupied.insert(seq);
                } else {
                    // Fallback para bornes customizados que iniciam com 1..9 e terminam em dígito funcional 1..8
                    for pin in &item.pins {
                        let p = pin.trim();
                        if p.len() == 2 && p.chars().all(|c| c.is_ascii_digit()) {
                            if let Some(c0) = p.chars().next() {
                                if let Some(d) = c0.to_digit(10) {
                                    if (1..=9).contains(&d) {
                                        if let Some(c1) = p.chars().nth(1) {
                                            if ('1'..='8').contains(&c1) {
                                                occupied.insert(d as u8);
                                                break;
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    occupied
}
