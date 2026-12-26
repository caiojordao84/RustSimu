//! Adivinhar o que uma peça de fora é, pelas palavras do nome dela.

use super::ContactForm;

/// Normaliza caminhos QET (`embed://`, barras invertidas, maiúsculas e `.elmt`).
pub fn normalize_qet_key(raw: &str) -> String {
    raw.trim()
        .replace('\\', "/")
        .trim_start_matches("embed://")
        .trim_start_matches("import/")
        .trim_start_matches("qet:")
        .to_ascii_lowercase()
}

pub(super) fn extract_qet_stem(path: &str) -> Option<String> {
    let last = path.rsplit('/').next()?.trim_end_matches(".elmt").trim();
    if last.is_empty() {
        None
    } else {
        Some(last.to_string())
    }
}

pub(super) fn compute_pin_remap(
    source_pins: &[String],
    canonical_pins: &[String],
) -> Vec<(usize, String)> {
    let mut remap = Vec::new();
    let non_empty_src: Vec<(usize, &str)> = source_pins
        .iter()
        .enumerate()
        .map(|(idx, p)| (idx, p.trim()))
        .filter(|(_, p)| !p.is_empty())
        .collect();

    if canonical_pins.is_empty() {
        return remap;
    }

    if non_empty_src.is_empty() {
        for (idx, canon) in canonical_pins.iter().enumerate() {
            remap.push((idx, canon.clone()));
        }
        return remap;
    }

    if non_empty_src.len() == canonical_pins.len() {
        for ((idx, src), canon) in non_empty_src.iter().zip(canonical_pins.iter()) {
            if src != canon {
                remap.push((*idx, canon.clone()));
            }
        }
    }
    remap
}

fn tokenize_semantic_words(raw: &str) -> Vec<String> {
    normalize_qet_key(raw)
        .trim_end_matches(".elmt")
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_string())
        .collect()
}

fn has_token(tokens: &[String], candidates: &[&str]) -> bool {
    tokens.iter().any(|tok| candidates.iter().any(|c| tok == c))
}

fn has_stem(joined: &str, stems: &[&str]) -> bool {
    stems.iter().any(|s| joined.contains(s))
}

fn detect_contact_form(tokens: &[String], joined: &str) -> Option<ContactForm> {
    let has_no = has_token(tokens, &["no", "na", "schliesser", "travail", "open"]);
    let has_nc = has_token(
        tokens,
        &["nc", "nf", "oeffner", "offner", "repos", "closed"],
    );
    let has_co = has_token(
        tokens,
        &[
            "co",
            "con",
            "com",
            "spdt",
            "changeover",
            "inverseur",
            "wechsler",
        ],
    ) || joined.contains("two-way");

    if has_co || (has_no && has_nc && joined.contains("changeover")) {
        Some(ContactForm::Changeover)
    } else if has_no && has_nc {
        Some(ContactForm::NoNc)
    } else if has_nc || joined.contains("normally_closed") {
        Some(ContactForm::Nc)
    } else if has_no || joined.contains("normally_open") {
        Some(ContactForm::No)
    } else {
        None
    }
}

/// Parser léxico-semântico multi-idioma (PT / EN / FR / DE / ES) para símbolos externos sem alias exato.
pub(super) fn infer_concept_id_from_tokens(
    path_or_slug: &str,
    name_hint: Option<&str>,
    pins: &[String],
) -> Option<&'static str> {
    let mut tokens = tokenize_semantic_words(path_or_slug);
    tokens.extend(name_hint.into_iter().flat_map(tokenize_semantic_words));
    let joined = format!(
        "{} {}",
        normalize_qet_key(path_or_slug),
        name_hint.unwrap_or("").to_ascii_lowercase()
    );
    let pin_count = pins.iter().filter(|p| !p.trim().is_empty()).count();
    pneumatic(&joined, path_or_slug, name_hint)
        .or_else(|| hydraulic(&joined))
        .or_else(|| contact(&joined, detect_contact_form(&tokens, &joined), pin_count))
        .or_else(|| coil_or_protection(&joined, pin_count))
        .or_else(|| signal_load_or_supply(&joined, pin_count))
}

fn pneumatic(joined: &str, path_or_slug: &str, name_hint: Option<&str>) -> Option<&'static str> {
    use crate::symbols::pneu::qet_map::concept_id_from_qet_pneumatic;
    let has = |stems: &[&str]| has_stem(joined, stems);
    if !has(&["pneumatic", "pneumatik", "compressed_air"]) {
        return None;
    }
    let known = concept_id_from_qet_pneumatic(path_or_slug)
        .or_else(|| name_hint.and_then(concept_id_from_qet_pneumatic));
    if known.is_some() {
        return known;
    }
    if has(&["cylinder", "actuator", "verin", "zylinder", "cilindro"]) {
        return Some(if has(&["double", "2_way"]) {
            "pneu.cylinder.double"
        } else {
            "pneu.cylinder.single"
        });
    }
    if has(&["valve", "ventil", "distributeur", "valvula"]) {
        return Some(if has(&["5_2", "5-2", "5/2"]) {
            "pneu.valve.5_2"
        } else {
            "pneu.valve.3_2"
        });
    }
    has(&["compressor", "air_supply", "source"]).then_some("pneu.source.air")
}

fn hydraulic(joined: &str) -> Option<&'static str> {
    if !has_stem(joined, &["hydraulic", "hydraulik"]) {
        return None;
    }
    let parts: [(&[&str], _); 4] = [
        (&["pump", "bomba", "pompe"], "hyd.pump"),
        (&["tank", "reservoir"], "hyd.tank"),
        (&["cylinder", "verin", "cilindro"], "hyd.cylinder"),
        (
            &["valve", "ventil", "distributeur", "valvula"],
            "hyd.valve.dir",
        ),
    ];
    let found = parts.iter().find(|(stems, _)| has_stem(joined, stems));
    found.map(|(_, concept)| *concept)
}

/// Botões, chaves e contactos, pela forma do contacto.
fn contact(joined: &str, form: Option<ContactForm>, pin_count: usize) -> Option<&'static str> {
    let has = |stems: &[&str]| has_stem(joined, stems);
    // Aberto, fechado, os dois, comutador e o que não diz a forma.
    let by_form = |[no, nc, no_nc, changeover, unknown]: [&'static str; 5]| {
        Some(match form {
            Some(ContactForm::No) => no,
            Some(ContactForm::Nc) => nc,
            Some(ContactForm::NoNc) => no_nc,
            Some(ContactForm::Changeover) => changeover,
            Some(ContactForm::ThreeWay) | None => unknown,
        })
    };
    if has(&[
        "emergency",
        "notaus",
        "arret_urgence",
        "emergencia",
        "cogumelo",
        "mushroom",
    ]) {
        return by_form([
            "el.act.estop.no",
            "el.act.estop.nc",
            "el.act.estop.no_nc",
            "el.act.estop.nc",
            "el.act.estop.nc",
        ]);
    }
    // Fim de curso / microswitch
    if has(&[
        "limitswitch",
        "limit_switch",
        "endschalter",
        "microswitch",
        "fin_de_course",
        "fim_de_curso",
    ]) {
        return by_form([
            "el.act.limit_switch.no",
            "el.act.limit_switch.nc",
            "el.act.limit_switch.no_nc",
            "el.act.limit_switch.co",
            "el.act.limit_switch.no",
        ]);
    }
    // Botões pulsadores monoestáveis
    if has(&[
        "push_button",
        "push-button",
        "pushbutton",
        "bouton_poussoir",
        "drucktaster",
        "taster",
        "pulsador",
        "horn_switch",
    ]) {
        return by_form([
            "el.act.pb.no",
            "el.act.pb.nc",
            "el.act.pb.no_nc",
            "el.act.pb.co",
            "el.act.pb.no",
        ]);
    }
    // Chaves seletoras / interruptores
    if has(&[
        "selector",
        "rotative",
        "interrupteur",
        "schalter",
        "ignition",
    ]) {
        return by_form([
            "el.act.selector.no",
            "el.act.selector.nc",
            "el.act.selector.no_nc",
            "el.act.selector.co",
            "el.act.selector.no",
        ]);
    }
    // Contatos auxiliares / temporizados / térmicos
    if has(&["thermal", "thermique", "overcurrent", "surcharge"]) && has(&["contact", "relais"]) {
        return by_form([
            "el.aux.thermal_contact.no",
            "el.aux.thermal_contact.nc",
            "el.aux.thermal_contact.no_nc",
            "el.aux.thermal_contact.co",
            "el.aux.thermal_contact.nc",
        ]);
    }
    let contactor = has(&["contactor", "contacteur"]);
    if pin_count >= 5 && (contactor || has(&["schuetz", "schütz"])) {
        return Some("el.pwr.contactor.3p");
    }
    if pin_count == 4 && contactor {
        return Some("el.pwr.contactor.2p");
    }
    if has(&["contact"]) {
        return by_form([
            "el.aux.contact.no",
            "el.aux.contact.nc",
            "el.aux.contact.no_nc",
            "el.aux.contact.no",
            "el.aux.contact.no",
        ]);
    }
    None
}

fn coil_or_protection(joined: &str, pin_count: usize) -> Option<&'static str> {
    let has = |stems: &[&str]| has_stem(joined, stems);
    if has(&["coil", "bobine", "spule", "bobina"]) {
        return Some(if has(&["on_delay", "on-delay", "travail", "anzugsverz"]) {
            "el.coil.timer.on_delay"
        } else if has(&["off_delay", "off-delay", "repos", "abfallverz"]) {
            "el.coil.timer.off_delay"
        } else {
            "el.coil.contactor"
        });
    }
    if has(&["fuse", "fusible", "sicherung", "fusivel"]) {
        return Some(if pin_count >= 5 {
            "el.prot.fuse.3p"
        } else {
            "el.prot.fuse.1p"
        });
    }
    if has(&[
        "circuit_breaker",
        "circuit-breaker",
        "disjoncteur",
        "disjuntor",
        "schutzschalter",
        "magneto-thermal",
    ]) {
        return Some(match pin_count {
            0..=2 => "el.prot.mcb.1p",
            3..=4 => "el.prot.mcb.2p",
            _ => "el.prot.mcb.3p",
        });
    }
    None
}

fn signal_load_or_supply(joined: &str, pin_count: usize) -> Option<&'static str> {
    let has = |stems: &[&str]| has_stem(joined, stems);
    if has(&["horn", "buzzer", "sirene", "klaxon", "hupe"]) {
        return Some("el.sig.buzzer");
    }
    if has(&["lamp", "voyant", "light", "leuchte", "sinaleiro", "piloto"]) {
        return Some("el.sig.lamp");
    }
    if has(&["motor", "moteur"]) {
        return Some(match pin_count {
            0..=2 => "el.load.motor.1ph",
            3..=5 => "el.load.motor.3ph_3t",
            _ => "el.load.motor.3ph_6t",
        });
    }
    if has(&["ground", "earth", "masse", "terra", "erde"]) {
        return Some("el.src.pe");
    }
    if has(&["battery", "autobatterie", "terminal_plus", "vcc", "dc_pos"]) {
        return Some("el.src.dc_pos");
    }
    if has(&["terminal", "bornier", "borne", "klemme", "stecker"]) {
        return Some("el.conn.terminal");
    }
    None
}
