use super::commands::{BROKEN, SHORTED, START_ON};
use super::*;

const NUMBER: Param = Param {
    key: "flow",
    name: "",
    sheet_name: "",
    kind: Kind::Number {
        unit: "l/min",
        min: 0.1,
        max: 5000.0,
        start: 60.0,
    },
};

fn button() -> SchematicItem {
    SchematicItem::new_symbol(1, 8000, 0, 0, "-S1")
}

#[test]
fn um_numero_fica_na_faixa_e_aceita_a_virgula() {
    let read = |t: &str| NUMBER.read(t);
    assert_eq!(read(" 12,5 ").as_deref(), Some("12.5"));
    assert_eq!(read("0").as_deref(), Some("0.1"));
    assert_eq!(read("1e9").as_deref(), Some("5000"));
    for bad in ["", "abc", "NaN", "inf", "1.2.3"] {
        assert_eq!(read(bad), None, "{bad}");
    }
}

#[test]
fn so_se_guarda_o_que_nao_e_o_inicial() {
    let mut item = button();
    set(&mut item, START_ON, "1");
    assert!(is_on(&item, START_ON));
    set(&mut item, START_ON, "talvez");
    assert!(is_on(&item, START_ON), "um texto sem sentido não muda nada");
    set(&mut item, START_ON, "0");
    assert!(item.params.is_empty());
    set(&mut item, "outra", "1");
    assert!(item.params.is_empty(), "a peça não tem esse ajuste");
}

#[test]
fn as_falhas_contrarias_excluem_se() {
    let mut item = button();
    set_fault(&mut item, SHORTED, true);
    set_fault(&mut item, BROKEN, true);
    assert!(has_fault(&item, BROKEN) && !has_fault(&item, SHORTED));
    set_fault(&mut item, BROKEN, false);
    assert!(item.params.is_empty());
}

/// Um projeto de outra versão, ou estragado, não dá à peça o que ela não tem.
#[test]
fn o_que_a_peca_nao_conhece_nao_conta() {
    let mut item = button();
    item.params.insert(START_ON.into(), "7".into());
    assert!(!is_on(&item, START_ON));
    item.tipo = 7000;
    item.params.insert(BROKEN.into(), "1".into());
    assert!(!has_fault(&item, BROKEN));
}

#[test]
fn as_chaves_nao_se_repetem_e_as_faixas_fazem_sentido() {
    let mut parts = std::collections::HashSet::new();
    for part in all() {
        assert!(parts.insert(part.part), "{} repetida", part.part);
        let of_faults = part.faults.iter().flat_map(|f| f.params);
        let params: Vec<&Param> = part.params.iter().chain(of_faults).collect();
        let keys = params.iter().map(|p| p.key);
        let mut seen = std::collections::HashSet::new();
        for key in keys.chain(part.faults.iter().map(|f| f.key)) {
            assert!(seen.insert(key), "{}: {key} repetida", part.part);
        }
        for param in params {
            assert_eq!(param.read(&param.start()), Some(param.start()), "{param:?}");
            if let Kind::Number { min, max, .. } = param.kind {
                assert!(min < max, "{param:?}");
            }
        }
        for fault in part.faults {
            for other in fault.excludes {
                assert!(part.fault(other).is_some(), "{}: {other}", part.part);
            }
        }
    }
}

#[test]
fn a_abertura_e_a_pressao_de_comutacao_ficam_no_valor_da_peca() {
    let part = |class: &str, value: &str| {
        let mut item = SchematicItem::new_wire(1, 20000, 0, 0, 0, 0);
        item.symbol_id = Some(class.into());
        item.value = value.into();
        item
    };
    // Os projetos antigos têm-nas aí, escritas à mão.
    for (written, expected) in [("30 %", 30.0), ("12,6%", 12.6), ("250", 100.0), ("", 50.0)] {
        let valve = part("PVS4", written);
        assert_eq!(number(&valve, air::OPENING), Some(expected), "{written}");
    }
    for (written, expected) in [
        ("3 bar", 0.3),
        ("0,25 MPa", 0.25),
        ("4", 0.4),
        ("-0.05 MPa", -0.05),
        ("", 0.01),
    ] {
        let switch = part("PSW1", written);
        let read = number(&switch, flow::SWITCH_PRESSURE);
        assert_eq!(read, Some(expected), "{written}");
    }
    let mut valve = part("PVS4", "30 %");
    set(&mut valve, air::OPENING, "45,5");
    assert_eq!(valve.value, "45.5 %");
    set(&mut valve, air::OPENING, "");
    assert_eq!(valve.value, "100 %");
    let mut switch = part("PEW", "3 bar");
    set(&mut switch, flow::SWITCH_PRESSURE, "-1,5");
    assert_eq!(switch.value, "-1.5 MPa");
    assert!(switch.params.is_empty());
}
