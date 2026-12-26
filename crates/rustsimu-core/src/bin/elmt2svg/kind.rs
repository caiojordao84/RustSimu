//! O que cada elemento é na simulação, pelas palavras com que os elementos do QElectroTech se
//! chamam.

use rustsimu_core::symbols::canonical::CanonicalKind;

/// Verifica se o elemento corresponde a um controlador/módulo CLP (PLC) ou bloco de controle lógico.
/// Conforme diretriz do projeto, blocos de CLP são tratados como blocos de montagem visual não cabáveis (kind: "block").
fn is_plc_element(slug: &str, category: &str, name_en: &str) -> bool {
    let s = slug.to_ascii_lowercase();
    let cat = category.to_ascii_lowercase();
    let name = name_en.to_ascii_lowercase();

    // Categorias de fabricantes e controladores
    if cat.contains("plc_controllers")
        || cat.contains("plc_and_controllers")
        || cat.contains("41_plc_controllers")
        || cat.contains("arduino")
        || cat.contains("unitronics_plc")
        || cat.contains("020_controller")
        || cat.contains("safety_controllers")
        || cat.contains("6es7")
        || cat.contains("6es5")
        || cat.contains("s7_300")
        || cat.contains("s7_1500")
    {
        return true;
    }

    // Slugs e identificadores
    if s.contains("plc_")
        || s.contains("_plc")
        || s == "plc"
        || s.contains("automate_")
        || s.contains("_automate")
        || s == "automate"
        || s.contains("automatisme")
    {
        return true;
    }

    // Nomes em inglês
    name.contains("plc ")
        || name.contains(" plc")
        || name.starts_with("plc")
        || name.contains("automate")
}

/// Classifica o elemento em um dos tipos canônicos da biblioteca.
pub fn classify_element_kind(
    slug: &str,
    category: &str,
    name_en: &str,
    terminals_count: usize,
) -> CanonicalKind {
    if terminals_count == 0 || is_plc_element(slug, category, name_en) {
        return CanonicalKind::Block;
    }
    let s = slug.to_ascii_lowercase();
    let cat = category.to_ascii_lowercase();
    let name = name_en.to_ascii_lowercase();

    if s.contains("emergency") || name.contains("emergency") {
        return CanonicalKind::EmergencyStop;
    }
    if s.contains("limitswitch") || s.contains("limit_switch") || s.contains("endschalter") {
        return CanonicalKind::LimitSwitch;
    }
    if s.contains("push_button")
        || s.contains("pushbutton")
        || s.contains("taster")
        || s.contains("horn_switch")
        || s.contains("pulsador")
    {
        return CanonicalKind::MomentaryButton;
    }
    if s.contains("selector")
        || (s.contains("schalter") && (s.contains("pos") || s.contains("step")))
    {
        return CanonicalKind::SelectorSwitch;
    }
    if s.contains("breaker")
        || s.contains("disjoncteur")
        || s.contains("leistungs_schalter")
        || s.contains("disjuntor")
    {
        return CanonicalKind::CircuitBreaker;
    }
    if s.contains("fuse")
        || s.contains("sicherung")
        || s.contains("fusivel")
        || s.contains("fusível")
    {
        return CanonicalKind::Fuse;
    }
    if s.contains("disconnector") || s.contains("seccionador") || s.contains("trennschalter") {
        return CanonicalKind::Disconnector;
    }
    if s.contains("switch") || s.contains("interrupteur") || s.contains("chave") {
        return CanonicalKind::LatchingSwitch;
    }
    if s.contains("motor") || s.contains("moteur") || cat.contains("engines") {
        return CanonicalKind::Motor;
    }
    if s.contains("lamp")
        || s.contains("light")
        || s.contains("voyant")
        || s.contains("sinaleiro")
        || s.contains("led")
    {
        return CanonicalKind::Lamp;
    }
    if s.contains("coil") || s.contains("bobina") || s.contains("rele") || s.contains("relay") {
        return CanonicalKind::RelayCoil;
    }
    if s.contains("thermal") || s.contains("thermique") || s.contains("bimetal") {
        return CanonicalKind::ThermalContact;
    }
    if s.contains("contact") || s.contains("contato") {
        return CanonicalKind::ContactorContact;
    }
    if s.contains("battery")
        || s.contains("source")
        || s.contains("power_supply")
        || s.contains("ground")
        || s.contains("earth")
        || s.contains("alimenta")
        || cat.contains("network_supplies")
    {
        return CanonicalKind::Source;
    }
    if s.contains("terminal") || s.contains("borne") || cat.contains("terminals") {
        return CanonicalKind::Terminal;
    }
    if s.contains("connector")
        || s.contains("plug")
        || s.contains("stecker")
        || cat.contains("connectors")
    {
        return CanonicalKind::Connector;
    }
    if s.contains("siren")
        || s.contains("buzzer")
        || s.contains("horn")
        || s.contains("heater")
        || s.contains("resistor")
        || cat.contains("consumers")
    {
        return CanonicalKind::Load;
    }
    if s.contains("splitter")
        || s.contains("verteiler")
        || s.contains("splice")
        || s.contains("distributor")
    {
        return CanonicalKind::Passive;
    }

    CanonicalKind::Passive
}
