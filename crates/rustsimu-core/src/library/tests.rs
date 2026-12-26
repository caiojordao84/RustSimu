use super::*;

#[test]
fn sigla_do_contato_nao_se_confunde_com_a_categoria_ou_parte_de_uma_palavra() {
    let open = crate::symbols::find_symbol_ref(7000).unwrap();
    let closed = crate::symbols::find_symbol_ref(7001).unwrap();
    for query in ["nc", "nf", "contacto auxiliar nc", "auxiliary contact nc"] {
        assert!(matches_symbol(closed, query), "{query}");
        assert!(!matches_symbol(open, query), "{query}");
    }
    for query in ["na", "no", "contacto auxiliar na", "auxiliary contact no"] {
        assert!(matches_symbol(open, query), "{query}");
        assert!(!matches_symbol(closed, query), "{query}");
    }
    assert!(!has_contact_code("Contator de potência", ["NF", "NC"]));
    assert!(has_contact_code("Pushbutton NO+NC", ["NF", "NC"]));
}

#[test]
fn eletrovalvulas_ficam_com_as_valvulas() {
    for c in [
        "PVWE1", "PVWE3", "PVWE4", "PVWE5", "PVWE5E", "PVWM1", "PVWP3", "HV42E",
    ] {
        assert_eq!(fluid_group(c), "Válvulas direcionais", "{c}");
    }
    assert_eq!(fluid_group("PSW1"), "Sensores e medição");
    assert_eq!(fluid_group("PAL2"), "Cilindros e motores");
    assert_eq!(fluid_group("PVS1"), "Outras válvulas");
}

#[test]
fn pecas_eletricas_do_fluidsim_nao_se_repetem_na_paleta() {
    let dict = crate::symbols::dictionary::global_concept_dictionary();
    for c in ["E_Y001", "E_S011", "E_S031"] {
        assert!(
            dict.get_by_fluidsim_class(c)
                .and_then(|k| k.cade_tipo)
                .is_some(),
            "{c}"
        );
    }
}
