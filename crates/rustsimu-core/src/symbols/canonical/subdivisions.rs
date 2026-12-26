//! As divisões da biblioteca: que símbolos entram em cada uma.

use super::{CanonicalElement, CanonicalKind as K};

/// Uma divisão leva os símbolos destas espécies, e os que têm uma destas palavras no caminho da
/// categoria ou no nome (`slug`).
struct Subdivision {
    id: &'static str,
    kinds: &'static [K],
    category: &'static [&'static str],
    slug: &'static [&'static str],
}

const fn of(
    id: &'static str,
    kinds: &'static [K],
    category: &'static [&'static str],
    slug: &'static [&'static str],
) -> Subdivision {
    Subdivision {
        id,
        kinds,
        category,
        slug,
    }
}

const SUBDIVISIONS: [Subdivision; 26] = [
    // Elétrica / Geral
    of("motor", &[K::Motor], &["engine", "motor"], &[]),
    of(
        "circuit_breaker",
        &[K::CircuitBreaker, K::Disconnector],
        &["breaker", "disjoncteur", "disjuntor"],
        &[],
    ),
    of("fuse", &[K::Fuse], &["fuse", "sicherung", "fusivel"], &[]),
    of(
        "relay_coil",
        &[K::RelayCoil],
        &["coil", "bobina", "rele"],
        &[],
    ),
    of(
        "contactor_contact",
        &[K::ContactorContact, K::ThermalContact],
        &["contact", "contato"],
        &[],
    ),
    of(
        "momentary_button",
        &[K::MomentaryButton, K::EmergencyStop],
        &["button", "pulsador", "botao"],
        &[],
    ),
    of(
        "latching_switch",
        &[K::LatchingSwitch, K::SelectorSwitch, K::LimitSwitch],
        &["switch", "schalter", "chave"],
        &[],
    ),
    of(
        "lamp",
        &[K::Lamp],
        &["light", "lamp", "voyant", "sinaleiro"],
        &[],
    ),
    of(
        "source",
        &[K::Source],
        &["supplies", "source", "battery", "alimenta"],
        &[],
    ),
    of(
        "terminal",
        &[K::Terminal, K::Connector],
        &["terminal", "connector", "borne"],
        &[],
    ),
    of("load", &[K::Load], &["consumer", "resistor", "heater"], &[]),
    // Pneumática
    of(
        "pneu_valves",
        &[
            K::DirectionalValve,
            K::PressureLogicValve,
            K::PneumaticExhaust,
        ],
        &["velve", "valve", "distributor"],
        &["valve"],
    ),
    of(
        "pneu_air",
        &[K::PneumaticSource],
        &[
            "compressed_air",
            "air_generation",
            "tank",
            "treatment",
            "filter",
            "pipes",
        ],
        &[],
    ),
    of(
        "pneu_actuators",
        &[K::PneumaticCylinder],
        &["actuator", "cylinder"],
        &["cylinder"],
    ),
    of(
        "pneu_sensors",
        &[K::PressureSwitch],
        &["sensor", "indicator"],
        &["sensor"],
    ),
    // Hidráulica
    of("hyd_valves", &[], &["valve"], &["valve"]),
    of("hyd_pumps", &[K::Motor], &["pump"], &["pump"]),
    of("hyd_cylinders", &[], &["cylinder"], &["cylinder"]),
    of("hyd_tanks", &[], &["tank"], &["tank"]),
    of("hyd_filters", &[], &["filter", "exchanger"], &[]),
    // CADe nativos
    of("cade_power", &[K::Source], &[], &[]),
    of(
        "cade_protection",
        &[K::CircuitBreaker, K::Fuse, K::Disconnector],
        &[],
        &[],
    ),
    of(
        "cade_control",
        &[K::ContactorContact, K::RelayCoil, K::ThermalContact],
        &[],
        &[],
    ),
    of("cade_motors", &[K::Motor], &[], &[]),
    of(
        "cade_switches",
        &[K::MomentaryButton, K::LatchingSwitch, K::SelectorSwitch],
        &[],
        &[],
    ),
    of("cade_signaling", &[K::Lamp], &[], &[]),
];

pub(super) fn matches(el: &CanonicalElement, sub: &str) -> bool {
    if sub == "block" {
        return el.kind == K::Block || !el.is_wireable();
    }
    let category = el.category.to_ascii_lowercase();
    let Some(known) = SUBDIVISIONS.iter().find(|s| s.id == sub) else {
        // Fallback genérico: compara com kind ou substring no path ou slug
        let word = sub.to_ascii_lowercase();
        return el.kind.as_str().eq_ignore_ascii_case(sub)
            || category.contains(&word)
            || el.slug.contains(&word);
    };
    known.kinds.contains(&el.kind)
        || known.category.iter().any(|word| category.contains(word))
        || known.slug.iter().any(|word| el.slug.contains(word))
}
