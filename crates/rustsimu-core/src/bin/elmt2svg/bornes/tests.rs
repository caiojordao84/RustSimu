use super::*;

/// Os nomes que recebem os bornes de uma peça: de cada um diz-se o nome que trazia, o sítio e o lado.
fn names(
    kind: CanonicalKind,
    name: [&str; 3],
    terminals: &[(&str, f64, f64, &str)],
) -> Vec<String> {
    let [id, pt, en] = name;
    let mut list: Vec<Terminal> = terminals
        .iter()
        .map(|&(name, x, y, orientation)| Terminal {
            name: name.into(),
            x: x as _,
            y: y as _,
            orientation: orientation.into(),
        })
        .collect();
    normalize_canonical_terminals(kind, id, pt, en, &mut list);
    list.into_iter().map(|t| t.name).collect()
}

#[test]
fn a_bobina_e_a_lampada_tem_o_primeiro_borne_em_cima() {
    let coil = names(
        CanonicalKind::RelayCoil,
        ["contactor_coil", "Bobina", "Coil"],
        &[("", 0.0, 24.0, "s"), ("", 0.0, -24.0, "n")],
    );
    assert_eq!(coil, ["A2", "A1"]);
    let lamp = names(
        CanonicalKind::Lamp,
        ["pilot_lamp", "Lâmpada piloto", "Pilot lamp"],
        &[("", 0.0, -20.0, "n"), ("", 0.0, 20.0, "s")],
    );
    assert_eq!(lamp, ["X1", "X2"]);
}

#[test]
fn os_contactos_termicos_sao_97_98_e_95_96() {
    let pins = [("", 0.0, -20.0, "n"), ("", 0.0, 20.0, "s")];
    let open = names(
        CanonicalKind::ThermalContact,
        ["thermal_no", "Contato NA térmico", "Thermal contact NO"],
        &pins,
    );
    assert_eq!(open, ["97", "98"]);
    let closed = names(
        CanonicalKind::ThermalContact,
        ["thermal_nc", "Contato NF térmico", "Thermal contact NC"],
        &pins,
    );
    assert_eq!(closed, ["95", "96"]);
}

/// Contam-se os polos da esquerda para a direita, venham os bornes pela ordem que vierem.
#[test]
fn os_polos_de_um_disjuntor_e_de_um_motor_seguem_a_posicao() {
    let breaker = names(
        CanonicalKind::CircuitBreaker,
        ["circuit_breaker_3p", "Disjuntor 3P", "Circuit breaker 3P"],
        &[
            ("", 48.0, -48.0, "n"),
            ("", 48.0, 48.0, "s"),
            ("", 0.0, -48.0, "n"),
            ("", 0.0, 48.0, "s"),
            ("", 24.0, -48.0, "n"),
            ("", 24.0, 48.0, "s"),
        ],
    );
    assert_eq!(breaker, ["5", "6", "1", "2", "3", "4"]);
    let motor = names(
        CanonicalKind::Motor,
        ["motor_3p", "Motor trifásico", "Three-phase motor"],
        &[
            ("", 0.0, -30.0, "n"),
            ("", 24.0, -30.0, "n"),
            ("", 48.0, -30.0, "n"),
        ],
    );
    assert_eq!(motor, ["U", "V", "W"]);
}

#[test]
fn dois_bornes_com_o_mesmo_nome_ficam_diferentes() {
    let module = names(
        CanonicalKind::Passive,
        ["module", "Módulo", "Module"],
        &[("GND", 0.0, 0.0, "n"), ("GND", 10.0, 0.0, "n")],
    );
    assert_eq!(module, ["GND", "GND_2"]);
}
