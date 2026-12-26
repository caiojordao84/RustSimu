//! Os conceitos das peças elétricas do programa, uma linha por peça.

use super::{CanonicalConcept, CoilBehavior, ContactForm, SimulationDomain};
use crate::symbols::canonical::CanonicalKind;

struct ConceptSeed {
    pub(super) concept_id: &'static str,
    pub(super) domain: SimulationDomain,
    pub(super) kind: CanonicalKind,
    pub(super) contact_form: Option<ContactForm>,
    pub(super) coil_behavior: Option<CoilBehavior>,
    pub(super) poles: u8,
    pub(super) default_symbol_id: Option<&'static str>,
    pub(super) variant_symbol_ids: &'static [&'static str],
    pub(super) default_tag_prefix: &'static str,
    pub(super) canonical_pins: &'static [&'static str],
    pub(super) name_pt: &'static str,
    pub(super) name_en: &'static str,
    pub(super) cade_tipo: Option<i32>,
    pub(super) qet_primary_path: Option<&'static str>,
    pub(super) qet_aliases: &'static [&'static str],
}

impl From<ConceptSeed> for CanonicalConcept {
    fn from(s: ConceptSeed) -> Self {
        Self {
            concept_id: s.concept_id.to_string(),
            domain: s.domain,
            kind: s.kind,
            contact_form: s.contact_form,
            coil_behavior: s.coil_behavior,
            poles: s.poles,
            default_symbol_id: s.default_symbol_id.map(str::to_string),
            variant_symbol_ids: s
                .variant_symbol_ids
                .iter()
                .map(|v| (*v).to_string())
                .collect(),
            default_tag_prefix: s.default_tag_prefix.to_string(),
            canonical_pins: s.canonical_pins.iter().map(|p| (*p).to_string()).collect(),
            name_pt: s.name_pt.to_string(),
            name_en: s.name_en.to_string(),
            cade_tipo: s.cade_tipo,
            qet_primary_path: s.qet_primary_path.map(str::to_string),
            qet_aliases: s.qet_aliases.iter().map(|a| (*a).to_string()).collect(),
            fluidsim_class: None,
            simular: true,
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn seed(
    concept_id: &'static str,
    domain: SimulationDomain,
    kind: CanonicalKind,
    contact_form: Option<ContactForm>,
    coil_behavior: Option<CoilBehavior>,
    poles: u8,
    default_symbol_id: Option<&'static str>,
    variant_symbol_ids: &'static [&'static str],
    default_tag_prefix: &'static str,
    canonical_pins: &'static [&'static str],
    name_pt: &'static str,
    name_en: &'static str,
    cade_tipo: Option<i32>,
    qet_primary_path: Option<&'static str>,
    qet_aliases: &'static [&'static str],
) -> CanonicalConcept {
    ConceptSeed {
        concept_id,
        domain,
        kind,
        contact_form,
        coil_behavior,
        poles,
        default_symbol_id,
        variant_symbol_ids,
        default_tag_prefix,
        canonical_pins,
        name_pt,
        name_en,
        cade_tipo,
        qet_primary_path,
        qet_aliases,
    }
    .into()
}

pub(super) fn builtin_concepts() -> Vec<CanonicalConcept> {
    use CanonicalKind as K;
    use CoilBehavior as B;
    use ContactForm as F;
    use SimulationDomain as D;

    vec![
        // Alimentações (3000..=3009)
        seed("el.src.phase_l", D::ElectricPower, K::Source, None, None, 1, Some("00009"), &[], "-X", &["L"], "Alimentação Fase (L)", "Phase Supply (L)", Some(3000), Some("embed://import/electric/10_allpole/100_network/phase_l.elmt"), &[]),
        seed("el.src.neutral_n", D::ElectricPower, K::Source, None, None, 1, Some("0000A"), &[], "-X", &["N"], "Alimentação Neutro (N)", "Neutral Supply (N)", Some(3001), Some("embed://import/electric/10_allpole/100_network/neutral_n.elmt"), &[]),
        seed("el.src.pe", D::ElectricPower, K::Source, None, None, 1, Some("0000B"), &[], "-PE", &["PE"], "Proteção Terra (PE)", "Protective Earth (PE)", Some(3002), Some("embed://import/electric/10_allpole/100_network/earth_pe.elmt"), &["chassis_ground", "power/chassis_ground.elmt"]),
        seed("el.src.l_n", D::ElectricPower, K::Source, None, None, 2, Some("0000C"), &[], "-X", &["L", "N"], "Alimentação Monofásica (L+N)", "Single-Phase Supply (L+N)", Some(3003), None, &[]),
        seed("el.src.3ph_l1_l2_l3", D::ElectricPower, K::Source, None, None, 3, Some("0000D"), &[], "-X", &["L1", "L2", "L3"], "Alimentação Trifásica (L1+L2+L3)", "Three-Phase Supply (L1+L2+L3)", Some(3004), None, &[]),
        seed("el.src.3ph_l1_l2_l3_pe", D::ElectricPower, K::Source, None, None, 4, Some("0000E"), &[], "-X", &["L1", "L2", "L3", "PE"], "Alimentação Trifásica + PE", "Three-Phase + PE Supply", Some(3005), None, &[]),
        seed("el.src.3ph_l1_l2_l3_n", D::ElectricPower, K::Source, None, None, 4, None, &[], "-X", &["L1", "L2", "L3", "N"], "Alimentação Trifásica + N (L1+L2+L3+N)", "Three-Phase + Neutral Supply", Some(3006), None, &[]),
        seed("el.src.3ph_l1_l2_l3_n_pe", D::ElectricPower, K::Source, None, None, 5, None, &[], "-X", &["L1", "L2", "L3", "N", "PE"], "Alimentação Trifásica + N + PE", "Three-Phase + Neutral + PE Supply", Some(3007), None, &[]),
        seed("el.src.dc_pos", D::ElectricCommand, K::Source, None, None, 1, Some("0000F"), &[], "+", &["+"], "Alimentação CC Positivo (+)", "DC Positive Supply (+)", Some(3008), None, &["dc_power/terminal_plus.elmt", "power/battery_pack.elmt"]),
        seed("el.src.dc_neg", D::ElectricCommand, K::Source, None, None, 1, Some("00010"), &[], "-", &["-"], "Alimentação CC Negativo (-)", "DC Negative Supply (-)", Some(3009), None, &[]),
        seed("el.src.dc_bipolar", D::ElectricCommand, K::Source, None, None, 2, None, &[], "-G", &["+", "-"], "Alimentação CC Bipolar (+ / -)", "DC Bipolar Supply (+ / -)", Some(3010), None, &[]),
        seed("el.src.l_n_pe", D::ElectricPower, K::Source, None, None, 3, None, &[], "-X", &["L", "N", "PE"], "Alimentação Fase + Neutro + PE", "Single-Phase + N + PE Supply", Some(3011), None, &[]),
        seed("el.src.transformer.1ph", D::ElectricPower, K::Passive, None, None, 2, None, &[], "-T", &["1", "2", "3", "4"], "Transformador Monofásico", "Single-Phase Transformer", Some(3012), None, &[]),
        seed("el.src.rectifier", D::ElectricPower, K::Source, None, None, 2, None, &[], "-V", &["~", "~", "+", "-"], "Ponte Retificadora", "Bridge Rectifier", Some(3013), None, &[]),
        seed("el.src.psu.1ph", D::ElectricCommand, K::Source, None, None, 2, None, &[], "-G", &["L", "N", "PE", "+", "-"], "Fonte de Alimentação CA/CC Monofásica", "Single-Phase AC/DC Power Supply", Some(3014), None, &[]),
        seed("el.src.pe_bar", D::ElectricPower, K::Source, None, None, 1, None, &[], "-PE", &["PE"], "Alimentação Proteção (PE Barra)", "Protective Earth Bar (PE)", Some(3015), None, &[]),
        seed("el.semi.diode", D::ElectricCommand, K::Passive, None, None, 1, None, &[], "-V", &["A", "K"], "Diodo Semicondutor", "Semiconductor Diode", Some(3016), None, &[]),
        seed("el.src.transformer.3ph", D::ElectricPower, K::Passive, None, None, 3, None, &[], "-T", &["1U", "1V", "1W", "2U", "2V", "2W"], "Transformador Trifásico III", "Three-Phase Transformer", Some(3017), None, &[]),
        seed("el.src.psu.3ph", D::ElectricPower, K::Source, None, None, 3, None, &[], "-G", &["L1", "L2", "L3", "PE", "+", "-"], "Fonte de Alimentação Trifásica CA/CC III", "Three-Phase AC/DC Power Supply", Some(3018), None, &[]),
        seed("el.src.battery", D::ElectricCommand, K::Source, None, None, 1, None, &[], "-G", &["+", "-"], "Bateria CC", "DC Battery", Some(3019), None, &[]),
        seed("el.src.outlet.schuko", D::ElectricPower, K::Connector, None, None, 2, None, &[], "-X", &["L", "PE", "N", "L", "PE", "N"], "Tomada de Corrente (Schuko 2P+T)", "Schuko Socket Outlet 2P+E", Some(3020), None, &[]),

        // Fusíveis e Seccionadores (5000..=5009)
        seed("el.prot.fuse.1p", D::ElectricPower, K::Fuse, None, None, 1, Some("00011"), &[], "-F", &["1", "2"], "Fusível 1P", "Single-Pole Fuse 1P", Some(5000), Some("embed://import/electric/10_allpole/110_network_supplies/fuse.elmt"), &["qet:protection/fuse.elmt", "fuse_10a.elmt", "fusible_nh00.elmt"]),
        seed("el.prot.fuse.1pn", D::ElectricPower, K::Fuse, None, None, 2, None, &[], "-F", &["1", "N", "2", "N"], "Fusível Bipolar I+N", "Fuse I+N", Some(5001), None, &[]),
        seed("el.prot.fuse.2p", D::ElectricPower, K::Fuse, None, None, 2, None, &[], "-F", &["1", "3", "2", "4"], "Fusível Bipolar II", "Two-Pole Fuse 2P", Some(5002), None, &[]),
        seed("el.prot.fuse.3p", D::ElectricPower, K::Fuse, None, None, 3, Some("00012"), &[], "-F", &["1", "3", "5", "2", "4", "6"], "Fusível Tripolar 3P", "Three-Pole Fuse 3P", Some(5003), None, &[]),
        seed("el.prot.fuse.3pn", D::ElectricPower, K::Fuse, None, None, 4, None, &[], "-F", &["1", "3", "5", "N", "2", "4", "6", "N"], "Fusível Tetrapolar IIIN (3P+N)", "Fuse 3P+N", Some(5004), None, &[]),
        seed("el.prot.fuse_switch.1p", D::ElectricPower, K::Fuse, None, None, 1, None, &[], "-Q", &["1", "2"], "Fusível Seccionador 1P", "Switch-Disconnector Fuse 1P", Some(5005), None, &[]),
        seed("el.prot.fuse_switch.1pn", D::ElectricPower, K::Fuse, None, None, 2, None, &[], "-Q", &["1", "N", "2", "N"], "Fusível Seccionador IN (1P+N)", "Switch-Disconnector Fuse 1P+N", Some(5006), None, &[]),
        seed("el.prot.fuse_switch.2p", D::ElectricPower, K::Fuse, None, None, 2, None, &[], "-Q", &["1", "3", "2", "4"], "Fusível Seccionador II (2P)", "Switch-Disconnector Fuse 2P", Some(5007), None, &[]),
        seed("el.prot.fuse_switch.3p", D::ElectricPower, K::Fuse, None, None, 3, Some("00013"), &[], "-Q", &["1", "3", "5", "2", "4", "6"], "Fusível Seccionador 3P", "Switch-Disconnector Fuse 3P", Some(5008), None, &[]),
        seed("el.prot.fuse_switch.3pn", D::ElectricPower, K::Fuse, None, None, 4, None, &[], "-Q", &["1", "3", "5", "N", "2", "4", "6", "N"], "Fusível Seccionador IIIN (3P+N)", "Switch-Disconnector Fuse 3P+N", Some(5009), None, &[]),

        // Disjuntores, DR, DPS e Relés Térmicos (6000..=6014, 2008)
        // Os identificadores `mcb` (6000–6004) e `motor_breaker` (6008–6012) são anteriores à
        // troca dos nomes e estão gravados nos projetos: o nome da peça é o que conta.
        seed("el.prot.mcb.1p", D::ElectricPower, K::CircuitBreaker, None, None, 1, Some("00014"), &[], "-Q", &["1", "2"], "Disjuntor-Motor Guardamotor I (1P)", "Motor Protection Circuit Breaker 1P", Some(6000), Some("embed://import/electric/10_allpole/130_circuit_breakers/circuit_breaker_1p.elmt"), &[]),
        seed("el.prot.mcb.1pn", D::ElectricPower, K::CircuitBreaker, None, None, 2, None, &[], "-Q", &["1", "N", "2", "N"], "Disjuntor-Motor Guardamotor IN (1P+N)", "Motor Protection Circuit Breaker 1P+N", Some(6001), None, &[]),
        seed("el.prot.mcb.2p", D::ElectricPower, K::CircuitBreaker, None, None, 2, Some("00017"), &[], "-Q", &["1", "3", "2", "4"], "Disjuntor-Motor Guardamotor 2P", "Motor Protection Circuit Breaker 2P", Some(6002), None, &[]),
        seed("el.prot.motor_breaker.2p", D::ElectricPower, K::CircuitBreaker, None, None, 2, None, &[], "-Q", &["1", "3", "2", "4"], "Disjuntor Termomagnético 2P", "Thermal-Magnetic Circuit Breaker 2P", Some(6008), None, &[]),
        seed("el.prot.mcb.3p", D::ElectricPower, K::CircuitBreaker, None, None, 3, Some("00015"), &[], "-Q", &["1", "3", "5", "2", "4", "6"], "Disjuntor-Motor Guardamotor 3P", "Motor Protection Circuit Breaker 3P", Some(6003), Some("embed://import/electric/10_allpole/130_circuit_breakers/circuit_breaker_3p.elmt"), &[]),
        seed("el.prot.mcb.4p", D::ElectricPower, K::CircuitBreaker, None, None, 4, None, &[], "-Q", &["1", "3", "5", "7", "2", "4", "6", "8"], "Disjuntor-Motor Guardamotor 4P", "Motor Protection Circuit Breaker 4P", Some(6004), None, &[]),
        seed("el.prot.rcd.1pn", D::ElectricPower, K::CircuitBreaker, None, None, 2, None, &[], "-Q", &["1", "N", "2", "N"], "Disjuntor Diferencial Residual DR I+N (2P)", "Residual Current Device RCD 2P", Some(6005), None, &[]),
        seed("el.prot.rcd.3pn", D::ElectricPower, K::CircuitBreaker, None, None, 4, None, &[], "-Q", &["1", "3", "5", "N", "2", "4", "6", "N"], "Disjuntor Diferencial Residual DR III+N (4P)", "Residual Current Device RCD 4P", Some(6006), None, &[]),
        seed("el.prot.thermal_relay.3p", D::ElectricPower, K::ThermalContact, None, None, 3, Some("00016"), &[], "-F", &["1", "3", "5", "2", "4", "6"], "Relé Térmico de Sobrecarga 3P", "Thermal Overload Relay 3P", Some(6007), None, &[]),
        seed("el.prot.motor_breaker.3p", D::ElectricPower, K::CircuitBreaker, None, None, 3, Some("00018"), &[], "-Q", &["1", "3", "5", "2", "4", "6"], "Disjuntor Termomagnético 3P", "Thermal-Magnetic Circuit Breaker 3P", Some(6009), None, &[]),
        seed("el.prot.motor_breaker.1p", D::ElectricPower, K::CircuitBreaker, None, None, 1, None, &[], "-Q", &["1", "2"], "Disjuntor Termomagnético 1P", "Thermal-Magnetic Circuit Breaker 1P", Some(6010), None, &[]),
        seed("el.prot.motor_breaker.1pn", D::ElectricPower, K::CircuitBreaker, None, None, 2, None, &[], "-Q", &["1", "N", "2", "N"], "Disjuntor Termomagnético I+N", "Thermal-Magnetic Circuit Breaker 1P+N", Some(6011), None, &[]),
        seed("el.prot.motor_breaker.3pn", D::ElectricPower, K::CircuitBreaker, None, None, 4, None, &[], "-Q", &["1", "3", "5", "N", "2", "4", "6", "N"], "Disjuntor Termomagnético IIIN (3P+N)", "Thermal-Magnetic Circuit Breaker 3P+N", Some(6012), None, &[]),
        seed("el.prot.spd.1pn", D::ElectricPower, K::Passive, None, None, 2, None, &[], "-F", &["L", "N", "PE"], "Limitador de Sobretensão (DPS I+N)", "Surge Protection Device 1P+N", Some(6013), None, &[]),
        seed("el.prot.spd.3pn", D::ElectricPower, K::Passive, None, None, 4, None, &[], "-F", &["L1", "L2", "L3", "N", "PE"], "Limitador de Sobretensão (DPS III+N)", "Surge Protection Device 3P+N", Some(6014), None, &[]),
        seed("el.prot.contactor_breaker.3p", D::ElectricPower, K::CircuitBreaker, None, None, 3, Some("00008"), &[], "-Q", &["1", "3", "5", "2", "4", "6"], "Contator Disjuntor Trifásico 3P", "Three-Phase Contactor Breaker 3P", Some(2008), None, &[]),

        // Contatores de Potência, Seccionadoras e Intertravamento (2000..=2009)
        seed("el.pwr.contactor.1p", D::ElectricPower, K::ContactorContact, Some(F::No), None, 1, Some("00007"), &["0015E"], "-KM", &["1", "2"], "Contator de Potência 1P", "Power Contactor 1P", Some(2006), Some("embed://import/electric/10_allpole/140_contacts/contact_power_contactor.elmt"), &["contact_power_contactor"]),
        seed("el.pwr.contactor.2p", D::ElectricPower, K::ContactorContact, Some(F::No), None, 2, Some("00004"), &["00161"], "-KM", &["1", "3", "2", "4"], "Contator de Potência 2P", "Power Contactor 2P", Some(2000), Some("embed://import/electric/10_allpole/140_contacts/contact_power_contactor_4.elmt"), &["contact_power_contactor_4"]),
        seed("el.pwr.contactor.3p", D::ElectricPower, K::ContactorContact, Some(F::No), None, 3, Some("00005"), &["0015F"], "-KM", &["1", "3", "5", "2", "4", "6"], "Contator Trifásico 3P", "Three-Phase Power Contactor 3P", Some(2001), Some("embed://import/electric/10_allpole/140_contacts/contact_power_contactor_2.elmt"), &["contact_power_contactor_2"]),
        seed("el.pwr.contactor.4p", D::ElectricPower, K::ContactorContact, Some(F::No), None, 4, None, &[], "-KM", &["1", "3", "5", "7", "2", "4", "6", "8"], "Contator Tetrapolar IIII (4P)", "Four-Pole Power Contactor 4P", Some(2002), None, &[]),
        seed("el.pwr.switch.1p", D::ElectricPower, K::Disconnector, None, None, 1, None, &[], "-Q", &["1", "2"], "Interruptor de Potência Unipolar (1P)", "Single-Pole Power Switch 1P", Some(2007), None, &[]),
        seed("el.pwr.switch.2p", D::ElectricPower, K::Disconnector, None, None, 2, None, &[], "-Q", &["1", "3", "2", "4"], "Interruptor de Potência Bipolar (2P)", "Two-Pole Power Switch 2P", Some(2003), None, &[]),
        seed("el.pwr.disconnector.3p", D::ElectricPower, K::Disconnector, None, None, 3, Some("00006"), &[], "-Q", &["1", "3", "5", "2", "4", "6"], "Chave Seccionadora Tripolar 3P", "Three-Pole Switch-Disconnector 3P", Some(2004), None, &[]),
        seed("el.pwr.switch.4p", D::ElectricPower, K::Disconnector, None, None, 4, None, &[], "-Q", &["1", "3", "5", "7", "2", "4", "6", "8"], "Interruptor de Potência Tetrapolar (4P)", "Four-Pole Power Switch 4P", Some(2005), None, &[]),
        seed("el.pwr.mech_interlock", D::ElectricPower, K::Block, None, None, 0, None, &[], "", &[], "Intertravamento Mecânico", "Mechanical Interlock", Some(2009), None, &[]),

        // Motores (1000..=1012)
        seed("el.load.motor.3ph_3t", D::ElectricPower, K::Motor, None, None, 3, Some("00001"), &["0028F"], "-M", &["U1", "V1", "W1", "PE"], "Motor Assíncrono Trifásico", "Three-Phase Induction Motor", Some(1000), Some("embed://import/electric/10_allpole/391_consumers&actuators/10_engines/ac_motor_3-phases.elmt"), &["ac_motor_3-phases", "engines/starter_001.elmt"]),
        seed("el.load.motor.3ph_6t", D::ElectricPower, K::Motor, None, None, 6, Some("00002"), &[], "-M", &["U1", "V1", "W1", "PE", "W2", "U2", "V2"], "Motor Trifásico 6 Terminais (Y-D)", "Three-Phase 6-Terminal Motor", Some(1001), None, &[]),
        seed("el.load.motor.1ph", D::ElectricPower, K::Motor, None, None, 2, Some("00003"), &[], "-M", &["U1", "V1", "PE"], "Motor Monofásico", "Single-Phase Motor", Some(1002), None, &[]),
        seed("el.load.motor.dahlander", D::ElectricPower, K::Motor, None, None, 6, None, &[], "-M", &["1U", "1V", "1W", "PE", "2U", "2V", "2W"], "Motor Trifásico Dahlander (2 Velocidades)", "Dahlander Two-Speed Motor", Some(1003), None, &[]),
        seed("el.load.motor.wound_rotor", D::ElectricPower, K::Motor, None, None, 6, None, &[], "-M", &["U", "V", "W", "PE", "K", "L", "M"], "Motor Trifásico de Rotor Bobinado", "Wound-Rotor Slip-Ring Motor", Some(1004), None, &[]),
        seed("el.load.motor.two_speed", D::ElectricPower, K::Motor, None, None, 6, None, &[], "-M", &["1U", "1V", "1W", "PE", "2U", "2V", "2W"], "Motor 2 Velocidades Enrolamentos Separados", "Separate Winding Two-Speed Motor", Some(1005), None, &[]),
        seed("el.load.motor.dc_pm", D::ElectricPower, K::Motor, None, None, 2, None, &[], "-M", &["+", "-", "PE"], "Motor CC de Ímã Permanente", "Permanent Magnet DC Motor", Some(1006), None, &[]),
        seed("el.load.motor.dc_sep", D::ElectricPower, K::Motor, None, None, 4, None, &[], "-M", &["A1", "A2", "F1", "F2", "PE"], "Motor CC de Excitação Independente", "Separately Excited DC Motor", Some(1007), None, &[]),
        seed("el.load.motor.1ph_4w", D::ElectricPower, K::Motor, None, None, 4, None, &[], "-M", &["U1", "U2", "Z1", "Z2", "PE"], "Motor Monofásico 4 Fios (U1-U2/Z1-Z2)", "Four-Wire Single-Phase Motor", Some(1008), None, &[]),
        seed("el.load.brake.em", D::ElectricPower, K::Load, None, None, 2, None, &[], "-M", &["B1", "B2"], "Freio Eletromagnético de Motor", "Electromagnetic Motor Brake", Some(1009), None, &[]),
        seed("el.load.motor.steinmetz", D::ElectricPower, K::Motor, None, None, 3, None, &[], "-M", &["U1", "V1", "W1", "PE"], "Motor Trifásico Ligação Steinmetz", "Steinmetz Single-Phase 3-Ph Motor", Some(1010), None, &[]),
        seed("el.load.motor.stepper_uni", D::ElectricPower, K::Motor, None, None, 5, None, &[], "-M", &["A", "B", "C", "D", "COM"], "Motor de Passo Unipolar", "Unipolar Stepper Motor", Some(1011), None, &[]),
        seed("el.load.motor.stepper_bip", D::ElectricPower, K::Motor, None, None, 4, None, &[], "-M", &["A+", "A-", "B+", "B-"], "Motor de Passo Bipolar", "Bipolar Stepper Motor", Some(1012), None, &[]),

        // Potência e Eletrônica de Potência (1050..=1067)
        seed("el.pwr.resistor.1p", D::ElectricPower, K::Passive, None, None, 1, None, &[], "-R", &["R1", "R2"], "Resistência de Potência (1P)", "Single-Phase Power Resistor", Some(1050), None, &[]),
        seed("el.pwr.resistor.3p", D::ElectricPower, K::Passive, None, None, 3, None, &[], "-R", &["U1", "V1", "W1", "U2", "V2", "W2"], "Banco de Resistências Trifásico (3P)", "Three-Phase Resistor Bank", Some(1051), None, &[]),
        seed("el.pwr.autotransformer.3p", D::ElectricPower, K::Passive, None, None, 3, None, &[], "-T", &["U1", "V1", "W1", "U2", "V2", "W2", "K", "L", "M"], "Autotransformador Trifásico de Partida", "Three-Phase Starting Autotransformer", Some(1052), None, &[]),
        seed("el.drive.soft_starter", D::ElectricPower, K::Load, None, None, 3, None, &[], "-U", &["L1", "L2", "L3", "U", "V", "W"], "Soft-Starter CA (Estágio de Potência)", "AC Soft-Starter Power Stage", Some(1053), None, &[]),
        seed("el.drive.vfd_1ph", D::ElectricPower, K::Load, None, None, 3, None, &[], "-U", &["L", "N", "PE", "U", "V", "W"], "Inversor de Frequência VFD (Monofásico)", "Single-Phase Input AC VFD", Some(1054), None, &[]),
        seed("el.drive.vfd_3ph", D::ElectricPower, K::Load, None, None, 3, None, &[], "-U", &["L1", "L2", "L3", "U", "V", "W"], "Inversor de Frequência VFD (Trifásico)", "Three-Phase AC VFD", Some(1055), None, &[]),
        seed("el.drive.vfd_ctrl", D::ElectricCommand, K::Block, None, None, 4, None, &[], "-U", &["FWD", "REV", "V1", "V2", "COM", "ALM", "OK"], "Unidade de Controle VFD CA", "AC VFD Control Unit", Some(1056), None, &[]),
        seed("el.drive.dc_1ph_2q", D::ElectricPower, K::Load, None, None, 2, None, &[], "-U", &["L", "N", "A+", "A-", "F+", "F-"], "Variador CC Monofásico 2Q", "Single-Phase 2Q DC Drive", Some(1057), None, &[]),
        seed("el.drive.dc_1ph_4q", D::ElectricPower, K::Load, None, None, 2, None, &[], "-U", &["L", "N", "A+", "A-", "F+", "F-"], "Variador CC Monofásico 4Q Reversível", "Single-Phase 4Q Reversible DC Drive", Some(1058), None, &[]),
        seed("el.drive.dc_3ph_2q", D::ElectricPower, K::Load, None, None, 3, None, &[], "-U", &["L1", "L2", "L3", "A+", "A-", "F+", "F-"], "Variador CC Trifásico 2Q", "Three-Phase 2Q DC Drive", Some(1059), None, &[]),
        seed("el.drive.dc_3ph_4q", D::ElectricPower, K::Load, None, None, 3, None, &[], "-U", &["L1", "L2", "L3", "A+", "A-", "F+", "F-"], "Variador CC Trifásico 4Q Reversível", "Three-Phase 4Q Reversible DC Drive", Some(1060), None, &[]),
        seed("el.drive.dc_ctrl", D::ElectricCommand, K::Block, None, None, 4, None, &[], "-U", &["FWD", "REV", "V1", "V2", "COM", "OK"], "Unidade de Controle Variador CC", "DC Drive Control Unit", Some(1061), None, &[]),
        seed("el.drive.soft_ctrl", D::ElectricCommand, K::Block, None, None, 4, None, &[], "-U", &["A1", "A2", "RUN", "STOP", "BYP", "ALM"], "Unidade de Controle Soft-Starter", "Soft-Starter Control Unit", Some(1062), None, &[]),
        seed("el.drive.vfd_ctrl_ext", D::ElectricCommand, K::Block, None, None, 4, None, &[], "-U", &["A1", "A2", "I1", "I2", "I3", "I4", "COM", "R1", "R2"], "Unidade de Controle VFD CA Estendida", "Extended AC VFD Control Unit", Some(1063), None, &[]),
        seed("el.drive.stepper_uni", D::ElectricCommand, K::Load, None, None, 4, None, &[], "-U", &["+V", "0V", "CLK", "DIR", "A", "B", "C", "D"], "Driver Motor de Passo Unipolar", "Unipolar Stepper Driver", Some(1065), None, &[]),
        seed("el.drive.stepper_2clk", D::ElectricCommand, K::Load, None, None, 4, None, &[], "-U", &["+V", "0V", "CW", "CCW", "A+", "A-", "B+", "B-"], "Driver Motor de Passo Bipolar (2 CLK)", "Bipolar 2-CLK Stepper Driver", Some(1066), None, &[]),
        seed("el.drive.stepper_clkdir", D::ElectricCommand, K::Load, None, None, 4, None, &[], "-U", &["+V", "0V", "CLK", "DIR", "A+", "A-", "B+", "B-"], "Driver Motor de Passo Bipolar (CLK/DIR)", "Bipolar CLK/DIR Stepper Driver", Some(1067), None, &[]),

        // Relés Eletrônicos, SSR e Monitoramento de Fases (1070..=1076, 9040..=9045)
        seed("el.relay.ssr_dc", D::ElectricCommand, K::RelayCoil, Some(F::No), Some(B::Instantaneous), 1, None, &[], "-K", &["A1+", "A2-", "1", "2"], "Relé de Estado Sólido SSR (Controle CC)", "DC-Controlled Solid State Relay", Some(1070), None, &[]),
        seed("el.relay.ssr_ac", D::ElectricCommand, K::RelayCoil, Some(F::No), Some(B::Instantaneous), 1, None, &[], "-K", &["A1", "A2", "1", "2"], "Relé de Estado Sólido SSR (Controle CA)", "AC-Controlled Solid State Relay", Some(1071), None, &[]),
        seed("el.relay.ssr_3ph", D::ElectricPower, K::RelayCoil, Some(F::No), Some(B::Instantaneous), 3, None, &[], "-K", &["A1", "A2", "L1", "L2", "L3", "T1", "T2", "T3"], "Contator de Estado Sólido SSR Trifásico", "Three-Phase Solid State Contactor", Some(1072), None, &[]),
        seed("el.relay.ssr_3ph_rev", D::ElectricPower, K::RelayCoil, Some(F::Changeover), Some(B::Instantaneous), 3, None, &[], "-K", &["FWD", "REV", "COM", "L1", "L2", "L3", "T1", "T2", "T3"], "Contator Inversor SSR Trifásico", "Reversing Three-Phase SSR Contactor", Some(1073), None, &[]),
        seed("el.relay.elec_spst", D::ElectricCommand, K::RelayCoil, Some(F::No), Some(B::Instantaneous), 1, None, &[], "-K", &["A1", "A2", "13", "14"], "Relé Eletrônico SPST (NA)", "Electronic SPST Relay NO", Some(1074), None, &[]),
        seed("el.relay.elec_spdt", D::ElectricCommand, K::RelayCoil, Some(F::Changeover), Some(B::Instantaneous), 1, None, &[], "-K", &["A1", "A2", "11", "12", "14"], "Relé Eletrônico SPDT (Comutador)", "Electronic SPDT Changeover Relay", Some(1075), None, &[]),
        seed("el.relay.module_1ch", D::ElectricCommand, K::RelayCoil, Some(F::Changeover), Some(B::Instantaneous), 1, None, &[], "-K", &["VCC", "GND", "IN", "COM", "NO", "NC"], "Módulo Relé Eletrônico 1 Canal", "1-Channel Relay Module", Some(1076), None, &[]),
        seed("el.prot.phase_fail_n", D::ElectricPower, K::RelayCoil, Some(F::Changeover), None, 3, None, &[], "-KF", &["L1", "L2", "L3", "N", "11", "12", "14"], "Relé Supervisor Falta de Fase + Neutro", "Phase Failure Relay + Neutral", Some(9040), None, &[]),
        seed("el.prot.phase_fail", D::ElectricPower, K::RelayCoil, Some(F::Changeover), None, 3, None, &[], "-KF", &["L1", "L2", "L3", "11", "12", "14"], "Relé Supervisor Falta de Fase", "Phase Failure Relay", Some(9041), None, &[]),
        seed("el.prot.phase_seq_n", D::ElectricPower, K::RelayCoil, Some(F::Changeover), None, 3, None, &[], "-KS", &["L1", "L2", "L3", "N", "11", "12", "14"], "Relé Supervisor Sequência de Fase + Neutro", "Phase Sequence Relay + Neutral", Some(9042), None, &[]),
        seed("el.prot.phase_seq", D::ElectricPower, K::RelayCoil, Some(F::Changeover), None, 3, None, &[], "-KS", &["L1", "L2", "L3", "11", "12", "14"], "Relé Supervisor Sequência de Fase", "Phase Sequence Relay", Some(9043), None, &[]),
        seed("el.prot.iga_pop_2p", D::ElectricPower, K::CircuitBreaker, None, None, 2, None, &[], "-Q", &["1", "N", "2", "N"], "Proteção Sobretensões IGA + POP (2P)", "Surge Overvoltage IGA + POP 2P", Some(9044), None, &[]),
        seed("el.prot.iga_pop_4p", D::ElectricPower, K::CircuitBreaker, None, None, 4, None, &[], "-Q", &["1", "3", "5", "N", "2", "4", "6", "N"], "Proteção Sobretensões IGA + POP (4P)", "Surge Overvoltage IGA + POP 4P", Some(9045), None, &[]),

        // Contatos Auxiliares e Temporizados (7000..=7015)
        seed("el.aux.contact.no", D::ElectricCommand, K::ContactorContact, Some(F::No), Some(B::Instantaneous), 1, Some("00019"), &[], "-KM", &["13", "14"], "Contato Auxiliar NA (NO)", "Auxiliary Contact NO", Some(7000), Some("embed://import/electric/10_allpole/310_relays_contactors&contacts/02_contacts/contact_no.elmt"), &[]),
        seed("el.aux.contact.nc", D::ElectricCommand, K::ContactorContact, Some(F::Nc), Some(B::Instantaneous), 1, Some("0001A"), &[], "-KM", &["11", "12"], "Contato Auxiliar NF (NC)", "Auxiliary Contact NC", Some(7001), Some("embed://import/electric/10_allpole/310_relays_contactors&contacts/02_contacts/contact_nc.elmt"), &[]),
        seed("el.aux.contact.no_nc", D::ElectricCommand, K::ContactorContact, Some(F::NoNc), Some(B::Instantaneous), 2, Some("0001B"), &[], "-KM", &["11", "13", "12", "14"], "Contato Auxiliar Duplo NA+NF", "Dual Auxiliary Contact NO+NC", Some(7002), None, &[]),
        seed("el.aux.contact.co", D::ElectricCommand, K::ContactorContact, Some(F::Changeover), Some(B::Instantaneous), 1, None, &[], "-KM", &["11", "12", "14"], "Contato Auxiliar Comutador (CON)", "Changeover Auxiliary Contact", Some(7003), None, &[]),
        seed("el.aux.timer_on.no", D::ElectricCommand, K::ContactorContact, Some(F::No), Some(B::OnDelay), 1, Some("0001C"), &[], "-KT", &["67", "68"], "Contato Temporizado NA (On-Delay)", "On-Delay Timer Contact NO", Some(7004), None, &[]),
        seed("el.aux.timer_on.nc", D::ElectricCommand, K::ContactorContact, Some(F::Nc), Some(B::OnDelay), 1, Some("0001D"), &[], "-KT", &["55", "56"], "Contato Temporizado NF (On-Delay)", "On-Delay Timer Contact NC", Some(7005), None, &[]),
        seed("el.aux.timer_on.no_nc", D::ElectricCommand, K::ContactorContact, Some(F::NoNc), Some(B::OnDelay), 1, Some("0001E"), &[], "-KT", &["15", "17", "16", "18"], "Contato Temporizado Comutador NA+NF (On-Delay)", "On-Delay Dual Timer Contact NO+NC", Some(7006), None, &[]),
        seed("el.aux.timer_on.co", D::ElectricCommand, K::ContactorContact, Some(F::Changeover), Some(B::OnDelay), 1, None, &[], "-KT", &["15", "16", "18"], "Contato Temporizado Comutador CON (On-Delay)", "On-Delay Changeover Timer Contact", Some(7007), None, &[]),
        seed("el.aux.timer_off.no", D::ElectricCommand, K::ContactorContact, Some(F::No), Some(B::OffDelay), 1, Some("0001F"), &[], "-KT", &["27", "28"], "Contato Temporizado NA (Off-Delay)", "Off-Delay Timer Contact NO", Some(7008), None, &[]),
        seed("el.aux.timer_off.nc", D::ElectricCommand, K::ContactorContact, Some(F::Nc), Some(B::OffDelay), 1, Some("00020"), &[], "-KT", &["15", "16"], "Contato Temporizado NF (Off-Delay)", "Off-Delay Timer Contact NC", Some(7009), None, &[]),
        seed("el.aux.timer_off.no_nc", D::ElectricCommand, K::ContactorContact, Some(F::NoNc), Some(B::OffDelay), 2, None, &[], "-KT", &["15", "17", "16", "18"], "Contato Temporizado Duplo NA+NF (Off-Delay)", "Off-Delay Dual Timer Contact NO+NC", Some(7010), None, &[]),
        seed("el.aux.timer_off.co", D::ElectricCommand, K::ContactorContact, Some(F::Changeover), Some(B::OffDelay), 1, None, &[], "-KT", &["15", "16", "18"], "Contato Temporizado Comutador CON (Off-Delay)", "Off-Delay Changeover Timer Contact", Some(7011), None, &[]),
        seed("el.aux.timer_on_off.no", D::ElectricCommand, K::ContactorContact, Some(F::No), Some(B::Cyclic), 1, None, &[], "-KT", &["67", "68"], "Contato Temporizado NA (TON+TOF)", "On/Off-Delay Timer Contact NO", Some(7012), None, &[]),
        seed("el.aux.timer_on_off.nc", D::ElectricCommand, K::ContactorContact, Some(F::Nc), Some(B::Cyclic), 1, None, &[], "-KT", &["55", "56"], "Contato Temporizado NF (TON+TOF)", "On/Off-Delay Timer Contact NC", Some(7013), None, &[]),
        seed("el.aux.timer_on_off.no_nc", D::ElectricCommand, K::ContactorContact, Some(F::NoNc), Some(B::Cyclic), 2, None, &[], "-KT", &["15", "17", "16", "18"], "Contato Temporizado Duplo NA+NF (TON+TOF)", "On/Off-Delay Dual Timer Contact NO+NC", Some(7014), None, &[]),
        seed("el.aux.timer_on_off.co", D::ElectricCommand, K::ContactorContact, Some(F::Changeover), Some(B::Cyclic), 1, None, &[], "-KT", &["15", "16", "18"], "Contato Temporizado Comutador CON (TON+TOF)", "On/Off-Delay Changeover Timer Contact", Some(7015), None, &[]),

        // Botões Pulsadores Monoestáveis (8000..=8003) — convergência CADe_SIMU + QET + RustSimu
        seed(
            "el.act.pb.no",
            D::ElectricCommand,
            K::MomentaryButton,
            Some(F::No),
            None,
            1,
            Some("00021"),
            &["001F8", "001F9", "001FA"],
            "-S",
            &["13", "14"],
            "Botão Pulsador Monoestável NA (NO)",
            "Momentary Pushbutton NO",
            Some(8000),
            Some("embed://import/electric/10_allpole/380_signaling_operating/20_push_buttons/push-button.elmt"),
            &[
                "electric/10_allpole/380_signaling_operating/20_push_buttons/push-button.elmt",
                "electric/10_allpole/380_signaling_operating/20_push_buttons/push-button_2.elmt",
                "electric/10_allpole/380_signaling_operating/20_push_buttons/push-button_3.elmt",
                "buttons/pushbutton_green.elmt",
                "commandes/bouton_poussoir.elmt",
                "bedienung/drucktaster_rot.elmt",
                "push-button",
                "push-button_2",
                "push-button_3",
                "push_button",
            ],
        ),
        seed(
            "el.act.pb.nc",
            D::ElectricCommand,
            K::MomentaryButton,
            Some(F::Nc),
            None,
            1,
            Some("00022"),
            &["001FB"],
            "-S",
            &["11", "12"],
            "Botão Pulsador Monoestável NF (NC)",
            "Momentary Pushbutton NC",
            Some(8001),
            Some("embed://import/electric/10_allpole/380_signaling_operating/20_push_buttons/push-button__nc.elmt"),
            &[
                "electric/10_allpole/380_signaling_operating/20_push_buttons/push-button__nc.elmt",
                "push-button__nc",
            ],
        ),
        seed("el.act.pb.no_nc", D::ElectricCommand, K::MomentaryButton, Some(F::NoNc), None, 2, Some("00023"), &[], "-S", &["11", "13", "12", "14"], "Botão Pulsador Duplo NA+NF", "Dual Pushbutton NO+NC", Some(8002), None, &[]),
        seed("el.act.pb.co", D::ElectricCommand, K::MomentaryButton, Some(F::Changeover), None, 1, Some("00024"), &[], "-S", &["11", "12", "14"], "Botão Pulsador Comutador (CON)", "Changeover Pushbutton", Some(8003), None, &[]),

        // Botões Cogumelo (8004..=8007)
        seed("el.act.mushroom.no", D::ElectricCommand, K::MomentaryButton, Some(F::No), None, 1, Some("00025"), &[], "-S", &["13", "14"], "Botão Cogumelo NA", "Mushroom Pushbutton NO", Some(8004), None, &[]),
        seed("el.act.mushroom.nc", D::ElectricCommand, K::MomentaryButton, Some(F::Nc), None, 1, None, &[], "-S", &["11", "12"], "Botão Cogumelo NF", "Mushroom Pushbutton NC", Some(8005), None, &[]),
        seed("el.act.mushroom.no_nc", D::ElectricCommand, K::MomentaryButton, Some(F::NoNc), None, 2, None, &[], "-S", &["11", "13", "12", "14"], "Botão Cogumelo Duplo NA+NF", "Dual Mushroom Pushbutton NO+NC", Some(8006), None, &[]),
        seed("el.act.mushroom.co", D::ElectricCommand, K::MomentaryButton, Some(F::Changeover), None, 1, None, &[], "-S", &["11", "12", "14"], "Botão Cogumelo Comutador", "Changeover Mushroom Pushbutton", Some(8007), None, &[]),

        // Chaves Seletoras / Interruptores (8008..=8011, 8020..=8022)
        seed("el.act.selector.no", D::ElectricCommand, K::LatchingSwitch, Some(F::No), Some(B::Latching), 1, None, &["00218"], "-S", &["13", "14"], "Chave Seletora / Interruptor NA", "Selector / Toggle Switch NO", Some(8008), None, &["two-positions_luminous_rotative_button"]),
        seed("el.act.selector.nc", D::ElectricCommand, K::LatchingSwitch, Some(F::Nc), Some(B::Latching), 1, None, &[], "-S", &["11", "12"], "Chave Seletora / Interruptor NF", "Selector / Toggle Switch NC", Some(8009), None, &[]),
        seed("el.act.selector.no_nc", D::ElectricCommand, K::LatchingSwitch, Some(F::NoNc), Some(B::Latching), 2, None, &[], "-S", &["11", "13", "12", "14"], "Chave Seletora Dupla NA+NF", "Dual Selector Switch NO+NC", Some(8010), None, &[]),
        seed("el.act.selector.co", D::ElectricCommand, K::LatchingSwitch, Some(F::Changeover), Some(B::Latching), 1, None, &[], "-S", &["11", "12", "14"], "Chave Seletora Comutadora", "Changeover Selector Switch", Some(8011), None, &[]),
        seed("el.act.selector_3pos.i_0_ii", D::ElectricCommand, K::SelectorSwitch, Some(F::ThreeWay), Some(B::Latching), 2, None, &[], "-S", &["1", "2", "4"], "Chave Seletora 3 Posições (I-0-II)", "3-Position Selector Switch (I-0-II)", Some(8020), None, &[]),
        seed("el.act.selector_3pos.i_ii_iii", D::ElectricCommand, K::SelectorSwitch, Some(F::ThreeWay), Some(B::Latching), 3, None, &[], "-S", &["1", "2", "4", "6"], "Chave Seletora 3 Posições (I-II-III)", "3-Position Selector Switch (I-II-III)", Some(8021), None, &[]),
        seed("el.act.crossover_switch", D::ElectricCommand, K::SelectorSwitch, Some(F::ThreeWay), Some(B::Latching), 2, None, &[], "-S", &["1", "2", "3", "4"], "Chave Inversora / Cruzamento", "Crossover Switch", Some(8022), None, &[]),

        // Sensores Fim de Curso (8012..=8015)
        seed("el.act.limit_switch.no", D::ElectricCommand, K::LimitSwitch, Some(F::No), None, 1, None, &[], "-SQ", &["13", "14"], "Sensor Fim de Curso NA", "Limit Switch NO", Some(8012), None, &["sensors/limitswitch_no.elmt"]),
        seed("el.act.limit_switch.nc", D::ElectricCommand, K::LimitSwitch, Some(F::Nc), None, 1, None, &[], "-SQ", &["11", "12"], "Sensor Fim de Curso NF", "Limit Switch NC", Some(8013), None, &["automatisme/endschalter_nc.elmt"]),
        seed("el.act.limit_switch.no_nc", D::ElectricCommand, K::LimitSwitch, Some(F::NoNc), None, 2, None, &[], "-SQ", &["11", "13", "12", "14"], "Sensor Fim de Curso Duplo NA+NF", "Dual Limit Switch NO+NC", Some(8014), None, &[]),
        seed("el.act.limit_switch.co", D::ElectricCommand, K::LimitSwitch, Some(F::Changeover), None, 1, None, &[], "-SQ", &["11", "12", "14"], "Sensor Fim de Curso Comutador", "Changeover Limit Switch", Some(8015), None, &[]),

        // Contatos Auxiliares do Relé Térmico (8016..=8019)
        seed("el.aux.thermal_contact.no", D::ElectricCommand, K::ThermalContact, Some(F::No), None, 1, Some("00026"), &[], "-F", &["97", "98"], "Contato Auxiliar Relé Térmico NA (97-98)", "Thermal Relay Auxiliary Contact NO (97-98)", Some(8016), None, &[]),
        seed("el.aux.thermal_contact.nc", D::ElectricCommand, K::ThermalContact, Some(F::Nc), None, 1, Some("00027"), &[], "-F", &["95", "96"], "Contato Auxiliar Relé Térmico NF (95-96)", "Thermal Relay Auxiliary Contact NC (95-96)", Some(8017), None, &[]),
        seed("el.aux.thermal_contact.no_nc", D::ElectricCommand, K::ThermalContact, Some(F::NoNc), None, 2, None, &[], "-F", &["95", "97", "96", "98"], "Contato Auxiliar Relé Térmico Duplo", "Thermal Relay Dual Contact NO+NC", Some(8018), None, &[]),
        seed("el.aux.thermal_contact.co", D::ElectricCommand, K::ThermalContact, Some(F::Changeover), None, 1, None, &[], "-F", &["95", "96", "98"], "Contato Auxiliar Relé Térmico Comutador", "Thermal Relay Changeover Contact", Some(8019), None, &[]),

        // Bloco 2D + Botões de Emergência (8023, 8030..=8034)
        seed("el.block.pb_2d_panel", D::PanelBlock, K::Block, None, None, 0, Some("00028"), &[], "-BK", &[], "Botão Pulsador 2D (Painel)", "2D Panel Pushbutton", Some(8023), None, &[]),
        seed("el.act.estop.nc", D::ElectricCommand, K::EmergencyStop, Some(F::Nc), Some(B::Latching), 1, None, &[], "-S", &["11", "12"], "Botão de Emergência com Trava NF", "Emergency Stop Latch NC", Some(8030), None, &[]),
        seed("el.act.estop.no", D::ElectricCommand, K::EmergencyStop, Some(F::No), Some(B::Latching), 1, None, &[], "-S", &["13", "14"], "Botão de Emergência com Trava NA", "Emergency Stop Latch NO", Some(8031), None, &[]),
        seed("el.act.estop.no_nc", D::ElectricCommand, K::EmergencyStop, Some(F::NoNc), Some(B::Latching), 2, None, &[], "-S", &["11", "13", "12", "14"], "Botão de Emergência com Trava Duplo NA+NF", "Dual Emergency Stop Latch NO+NC", Some(8032), None, &[]),
        seed("el.act.estop.turn_nc", D::ElectricCommand, K::EmergencyStop, Some(F::Nc), Some(B::Latching), 1, None, &[], "-S", &["11", "12"], "Botão de Emergência Girar para Destravar NF", "Emergency Stop Turn-to-Release NC", Some(8033), None, &[]),
        seed("el.act.estop.key_nc", D::ElectricCommand, K::EmergencyStop, Some(F::Nc), Some(B::Latching), 1, None, &[], "-S", &["11", "12"], "Botão de Emergência com Chave NF", "Emergency Stop Key-Release NC", Some(8034), None, &[]),

        // Bobinas, Temporizadores, Horário, Contador e Sinalização (9000..=9016)
        seed("el.coil.contactor", D::ElectricCommand, K::RelayCoil, None, Some(B::Instantaneous), 1, Some("00029"), &["0013F", "00140", "00141", "00142"], "-KM", &["A1", "A2"], "Bobina de Contator / Relé", "Contactor / Relay Coil", Some(9000), Some("embed://import/electric/10_allpole/310_relays_contactors&contacts/01_coils/coil.elmt"), &["coil", "coil_2", "coil_3", "coil_4"]),
        seed("el.coil.bistable", D::ElectricCommand, K::RelayCoil, None, Some(B::Latching), 1, None, &[], "-KM", &["A1", "A2", "A3", "A4"], "Bobina Biestável (Set / Reset)", "Bistable Latching Coil", Some(9001), None, &[]),
        seed("el.coil.telerruptor", D::ElectricCommand, K::RelayCoil, None, Some(B::Latching), 1, None, &[], "-K", &["A1", "A2"], "Bobina de Telerruptor (Pulso Alternado)", "Telerruptor Impulse Relay", Some(9002), None, &[]),
        seed("el.coil.solenoid", D::ElectricCommand, K::RelayCoil, None, Some(B::Instantaneous), 1, None, &[], "-Y", &["A1", "A2"], "Bobina de Solenoide / Eletroválvula", "Solenoid Valve Actuator Coil", Some(9003), Some("embed://import/electric/10_allpole/391_consumers&actuators/20_valves/solenoid_valve.elmt"), &["solenoid_valve", "solenoid"]),
        seed("el.coil.timer.on_delay", D::ElectricCommand, K::RelayCoil, None, Some(B::OnDelay), 1, Some("0002A"), &[], "-KT", &["A1", "A2"], "Temporizador ao Trabalho (On-Delay)", "On-Delay Timer Coil", Some(9004), None, &[]),
        seed("el.coil.timer.off_delay", D::ElectricCommand, K::RelayCoil, None, Some(B::OffDelay), 1, Some("0002B"), &[], "-KT", &["A1", "A2"], "Temporizador à Desconexão (Off-Delay)", "Off-Delay Timer Coil", Some(9005), None, &[]),
        seed("el.coil.timer.on_off_delay", D::ElectricCommand, K::RelayCoil, None, Some(B::Cyclic), 1, None, &[], "-KT", &["A1", "A2"], "Temporizador Conexão-Desconexão (TON+TOF)", "On/Off-Delay Timer Coil", Some(9006), None, &[]),
        seed("el.coil.timer.flasher", D::ElectricCommand, K::RelayCoil, None, Some(B::Cyclic), 1, None, &[], "-KT", &["A1", "A2"], "Relé Intermitente (Pisca-Pisca)", "Flasher Relay Coil", Some(9007), None, &[]),
        seed("el.sig.lamp", D::ElectricCommand, K::Lamp, None, None, 1, Some("0002C"), &["01B75", "01B76", "01B77", "01B78"], "-H", &["X1", "X2"], "Sinaleiro Luminoso (Piloto)", "Pilot Indicator Lamp", Some(9008), Some("embed://import/electric/10_allpole/380_signaling_operating/11_optical_signaling/pilot_light.elmt"), &["voyant-blanc", "voyant-bleu", "voyant-orange", "voyant-rouge", "signal/warning_light_red.elmt", "eclairage/lampe_temoin.elmt", "signalisation/voyant_led.elmt"]),
        seed("el.sig.lamp.flashing", D::ElectricCommand, K::Lamp, None, None, 1, None, &[], "-H", &["X1", "X2"], "Piloto de Sinalização Intermitente", "Flashing Pilot Lamp", Some(9009), None, &[]),
        seed("el.sig.bell", D::ElectricCommand, K::Load, None, None, 1, None, &[], "-H", &["X1", "X2"], "Timbre / Campainha", "Electric Bell", Some(9010), None, &[]),
        seed("el.sig.buzzer_elec", D::ElectricCommand, K::Load, None, None, 1, None, &[], "-H", &["X1", "X2"], "Zumbador (Buzzer)", "Electronic Buzzer", Some(9011), None, &[]),
        seed("el.sig.siren", D::ElectricCommand, K::Load, None, None, 1, None, &[], "-H", &["X1", "X2"], "Sirene Industrial", "Industrial Siren", Some(9012), None, &[]),
        seed("el.sig.buzzer", D::ElectricCommand, K::Load, None, None, 1, Some("0002D"), &[], "-H", &["X1", "X2"], "Sirene / Alarme Sonoro (Buzzer)", "Audible Buzzer / Horn", Some(9013), None, &["actuators/horn_12v.elmt", "alarmes/sirene_electronique.elmt", "horn_001.elmt"]),
        seed("el.coil.weekly_timer", D::ElectricCommand, K::RelayCoil, None, Some(B::Cyclic), 1, None, &[], "-KT", &["A1", "A2"], "Interruptor Horário Semanal", "Weekly Time Switch", Some(9014), None, &[]),
        seed("el.coil.pulse_gen", D::ElectricCommand, K::RelayCoil, None, Some(B::Cyclic), 1, None, &[], "-KT", &["A1", "A2"], "Gerador de Pulsos", "Pulse Generator", Some(9015), None, &[]),
        seed("el.coil.counter", D::ElectricCommand, K::RelayCoil, None, Some(B::Latching), 1, None, &[], "-KC", &["A1", "A2", "R1", "R2"], "Contador de Pulsos Eletromecânico", "Electromechanical Pulse Counter", Some(9016), None, &[]),

        // Detectores Industriais — Barra 9 (7500..=7600)
        seed("el.det.inductive.no", D::ElectricCommand, K::LimitSwitch, Some(F::No), None, 1, None, &[], "-B", &["+", "-", "Q"], "Detector Indutivo NA", "Inductive Proximity Sensor NO", Some(7500), None, &[]),
        seed("el.det.inductive.nc", D::ElectricCommand, K::LimitSwitch, Some(F::Nc), None, 1, None, &[], "-B", &["+", "-", "Q"], "Detector Indutivo NF", "Inductive Proximity Sensor NC", Some(7520), None, &[]),
        seed("el.det.capacitive.no", D::ElectricCommand, K::LimitSwitch, Some(F::No), None, 1, None, &[], "-B", &["+", "-", "Q"], "Detector Capacitivo NA", "Capacitive Proximity Sensor NO", Some(7506), None, &[]),
        seed("el.det.capacitive.nc", D::ElectricCommand, K::LimitSwitch, Some(F::Nc), None, 1, None, &[], "-B", &["+", "-", "Q"], "Detector Capacitivo NF", "Capacitive Proximity Sensor NC", Some(7526), None, &[]),
        seed("el.det.magnetic.no", D::ElectricCommand, K::LimitSwitch, Some(F::No), None, 1, None, &[], "-B", &["+", "-", "Q"], "Detector Magnético Reed NA", "Magnetic Reed Sensor NO", Some(7512), None, &[]),
        seed("el.det.magnetic.nc", D::ElectricCommand, K::LimitSwitch, Some(F::Nc), None, 1, None, &[], "-B", &["+", "-", "Q"], "Detector Magnético Reed NF", "Magnetic Reed Sensor NC", Some(7532), None, &[]),
        seed("el.det.photo.diffuse", D::ElectricCommand, K::LimitSwitch, Some(F::No), None, 1, None, &[], "-B", &["+", "-", "Q"], "Detector Fotoelétrico Difuso NA", "Diffuse Photoelectric Sensor NO", Some(7550), None, &[]),
        seed("el.det.photo.emitter", D::ElectricCommand, K::Block, None, None, 1, None, &[], "-B", &["+", "-"], "Detector Fotoelétrico Barreira (Emissor)", "Through-Beam Photoelectric Emitter", Some(7551), None, &[]),
        seed("el.det.photo.receiver", D::ElectricCommand, K::LimitSwitch, Some(F::No), None, 1, None, &[], "-B", &["+", "-", "Q"], "Detector Fotoelétrico Barreira (Receptor)", "Through-Beam Photoelectric Receiver", Some(7553), None, &[]),
        seed("el.det.photo.reflex", D::ElectricCommand, K::LimitSwitch, Some(F::No), None, 1, None, &[], "-B", &["+", "-", "Q"], "Detector Fotoelétrico Reflexivo", "Retro-Reflective Photoelectric Sensor", Some(7559), None, &[]),
        seed("el.det.ultrasonic.no", D::ElectricCommand, K::LimitSwitch, Some(F::No), None, 1, None, &[], "-B", &["+", "-", "Q"], "Detector Ultrassônico NA", "Ultrasonic Proximity Sensor NO", Some(7570), None, &[]),
        seed("el.det.ultrasonic.nc", D::ElectricCommand, K::LimitSwitch, Some(F::Nc), None, 1, None, &[], "-B", &["+", "-", "Q"], "Detector Ultrassônico NF", "Ultrasonic Proximity Sensor NC", Some(7582), None, &[]),
        seed("el.det.pressure.no", D::ElectricCommand, K::PressureSwitch, Some(F::No), None, 1, None, &[], "-P", &["+", "-", "Q"], "Pressostato / Vacuostato Eletrônico NA", "Electronic Pressure/Vacuum Switch NO", Some(7576), None, &[]),
        seed("el.det.pressure.nc", D::ElectricCommand, K::PressureSwitch, Some(F::Nc), None, 1, None, &[], "-P", &["+", "-", "Q"], "Pressostato / Vacuostato Eletrônico NF", "Electronic Pressure/Vacuum Switch NC", Some(7588), None, &[]),
        seed("el.det.limit_2w.no", D::ElectricCommand, K::LimitSwitch, Some(F::No), None, 1, None, &[], "-S", &["1", "2"], "Detector Final de Curso 2 Fios NA", "Two-Wire Limit Detector NO", Some(7594), None, &[]),
        seed("el.det.limit_2w.nc", D::ElectricCommand, K::LimitSwitch, Some(F::Nc), None, 1, None, &[], "-S", &["1", "2"], "Detector Final de Curso 2 Fios NF", "Two-Wire Limit Detector NC", Some(7600), None, &[]),

        // Atuadores Pneumáticos Nativos (Barra 16: 10500..=10509) e Atuador Linear Elétrico (10550)
        seed("pneu.native.cyl_single_spring_ret", D::Electropneumatic, K::PneumaticCylinder, None, Some(B::Instantaneous), 4, None, &[], "-A1", &["Y1+", "Y1-", "1", "3"], "Cilindro Simples Efeito (Retorno Mola)", "Single-Acting Spring-Return Cylinder", Some(10500), None, &[]),
        seed("pneu.native.cyl_single_spring_ext", D::Electropneumatic, K::PneumaticCylinder, None, Some(B::Instantaneous), 4, None, &[], "-A1", &["Y1+", "Y1-", "1", "3"], "Cilindro Simples Efeito (Avanço Mola)", "Single-Acting Spring-Extend Cylinder", Some(10501), None, &[]),
        seed("pneu.native.cyl_double_acting", D::Electropneumatic, K::PneumaticCylinder, None, Some(B::Latching), 7, None, &[], "-A1", &["Y1+", "Y1-", "Y2+", "Y2-", "1", "3", "5"], "Cilindro Pneumático Dupla Ação", "Double-Acting Pneumatic Cylinder", Some(10502), None, &[]),
        seed("pneu.native.cyl_rodless", D::Electropneumatic, K::PneumaticCylinder, None, Some(B::Latching), 7, None, &[], "-A1", &["Y1+", "Y1-", "Y2+", "Y2-", "1", "3", "5"], "Cilindro Pneumático Sem Haste", "Rodless Pneumatic Cylinder", Some(10503), None, &[]),
        seed("pneu.native.cyl_magnetic", D::Electropneumatic, K::PneumaticCylinder, None, Some(B::Latching), 7, None, &[], "-A1", &["Y1+", "Y1-", "Y2+", "Y2-", "1", "3", "5"], "Cilindro Magnético (Reed)", "Magnetic Double-Acting Cylinder", Some(10504), None, &[]),
        seed("pneu.native.cyl_double_rod", D::Electropneumatic, K::PneumaticCylinder, None, Some(B::Latching), 7, None, &[], "-A1", &["Y1+", "Y1-", "Y2+", "Y2-", "1", "3", "5"], "Cilindro Dupla Haste Passante", "Double-Rod Through Pneumatic Cylinder", Some(10505), None, &[]),
        seed("pneu.native.gripper", D::Electropneumatic, K::PneumaticCylinder, None, Some(B::Instantaneous), 5, None, &[], "-G1", &["Y1+", "Y1-", "1", "3", "5"], "Garra Pneumática", "Pneumatic Parallel/Angular Gripper", Some(10506), None, &[]),
        seed("pneu.native.suction_vacuum", D::Electropneumatic, K::PneumaticCylinder, None, Some(B::Instantaneous), 4, None, &[], "-V1", &["Y1+", "Y1-", "1", "3"], "Ventosa com Gerador de Vácuo", "Vacuum Suction Cup / Venturi Ejector", Some(10507), None, &[]),
        seed("pneu.native.rotary_actuator", D::Electropneumatic, K::PneumaticCylinder, None, Some(B::Latching), 7, None, &[], "-A1", &["Y1+", "Y1-", "Y2+", "Y2-", "1", "3", "5"], "Atuador Rotativo / Oscilador Pneumático", "Pneumatic Rotary Actuator", Some(10508), None, &[]),
        seed("pneu.native.pneumatic_motor", D::Electropneumatic, K::Motor, None, None, 7, None, &[], "-M1", &["Y1+", "Y1-", "Y2+", "Y2-", "1", "3", "5"], "Motor Pneumático Reversível", "Reversible Pneumatic Motor", Some(10509), None, &[]),
        seed("el.act.linear_electric", D::ElectricPower, K::Motor, None, None, 3, None, &[], "-M1", &["AV", "RET", "COM"], "Atuador Linear Elétrico (Husillo)", "Electric Linear Actuator (Lead Screw)", Some(10550), None, &[]),

        // Bornes de Régua (4011, 4012, 4015..=4017)
        seed("el.term.square_1p", D::ElectricCommand, K::Terminal, None, None, 1, None, &[], "-X", &["1", "1"], "Borne Quadrado (1P)", "Square Terminal Block 1P", Some(4011), None, &[]),
        seed("el.term.round_1p", D::ElectricCommand, K::Terminal, None, None, 1, None, &[], "-X", &["1", "1"], "Borne Redondo (1P)", "Round Terminal Block 1P", Some(4012), None, &[]),
        seed("el.term.strip_2p", D::ElectricCommand, K::Terminal, None, None, 2, None, &[], "-X", &["1", "2", "1", "2"], "Régua de Bornes (2P)", "Terminal Strip 2P", Some(4015), None, &[]),
        seed("el.term.strip_3p", D::ElectricCommand, K::Terminal, None, None, 3, None, &[], "-X", &["1", "2", "3", "1", "2", "3"], "Régua de Bornes (3P)", "Terminal Strip 3P", Some(4016), None, &[]),
        seed("el.term.strip_4p", D::ElectricCommand, K::Terminal, None, None, 4, None, &[], "-X", &["1", "2", "3", "4", "1", "2", "3", "4"], "Régua de Bornes (4P)", "Terminal Strip 4P", Some(4017), None, &[]),

        // Conectores & Âncoras (pneumática v1 vem de `fluidsim_kb`)
        seed("el.conn.terminal", D::ElectricCommand, K::Terminal, None, None, 1, None, &[], "-X", &["1", "2"], "Borne de Passagem / Conector", "Feed-Through Terminal / Connector", None, None, &[]),
        seed("hyd.valve.dir", D::Hydraulic, K::SelectorSwitch, None, None, 4, None, &[], "-V", &["P", "T", "A", "B"], "Válvula Direcional Hidráulica", "Hydraulic Directional Valve", None, None, &[]),
        seed("hyd.pump", D::Hydraulic, K::Source, None, None, 2, None, &["0213C", "02142"], "-P", &["1", "2"], "Bomba / Motor Hidráulico", "Hydraulic Pump / Motor", None, None, &[]),
        seed("hyd.cylinder", D::Hydraulic, K::Load, None, None, 2, None, &[], "-A", &["1", "2"], "Cilindro Hidráulico", "Hydraulic Cylinder", None, None, &[]),
        seed("hyd.tank", D::Hydraulic, K::Source, None, None, 1, None, &[], "-T", &["T"], "Reservatório Hidráulico", "Hydraulic Tank", None, None, &[]),




    ]
}
