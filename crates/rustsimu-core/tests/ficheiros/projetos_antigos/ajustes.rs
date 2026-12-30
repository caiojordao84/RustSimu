//! Projetos gravados antes de uma peça ter ajustes: ao abrir, ficam com os valores com que
//! trabalhavam.

use rustsimu_core::files::grid_migration::reconnect_moved_pins;
use rustsimu_core::model::{SchematicDocument, SchematicItem};

/// Até à versão 8 os cilindros de ar tinham todos as mesmas medidas, sem amortecimento. Um projeto
/// dessa altura fica com elas, e o que já lá estiver escrito não muda.
#[test]
fn os_cilindros_de_projetos_antigos_guardam_as_medidas_que_tinham() {
    use rustsimu_core::symbols::params::{actuators as p, number, set};
    let part = |id, class: &str| {
        let mut item = SchematicItem::new_symbol(id, 20000, 300 * id, 300, "1A1");
        item.symbol_id = Some(class.into());
        item.qet_type = Some(class.into());
        item
    };
    let mut changed = part(3, "PAL2");
    set(&mut changed, p::BORE, "50");
    let mut doc = SchematicDocument {
        items: vec![part(1, "PAL1"), part(2, "PAL2"), changed, part(4, "PALG")],
        ..Default::default()
    };
    let read = |doc: &SchematicDocument, n: usize| {
        [p::BORE, p::ROD_DIAMETER, p::MASS, p::CUSHION_OPENING].map(|k| number(&doc.items[n], k))
    };
    let new = [Some(20.0), Some(8.0), Some(0.3), Some(10.0)];
    assert_eq!(read(&doc, 1), new, "um acabado de colocar");
    doc.pin_grid_version = 8;
    reconnect_moved_pins(&mut doc);
    assert_eq!(read(&doc, 0), [Some(32.0), Some(12.0), Some(0.01), None]);
    assert_eq!(
        read(&doc, 1),
        [Some(32.0), Some(12.0), Some(0.01), Some(100.0)]
    );
    assert_eq!(read(&doc, 2)[0], Some(50.0), "o que já estava escrito");
    assert_eq!(read(&doc, 3)[0], Some(20.0), "as peças novas não mudam");
    // Só uma vez: o que se mudar depois fica.
    set(&mut doc.items[1], p::BORE, "20");
    reconnect_moved_pins(&mut doc);
    assert_eq!(read(&doc, 1)[0], Some(20.0));
}

/// Até à versão 8 uma bomba e um acumulador de óleo diziam o que davam no valor. Continuam a dá-lo,
/// também os que nada diziam, e passam a ter os ajustes todos quando se muda um.
#[test]
fn as_bombas_e_os_acumuladores_de_projetos_antigos_dao_o_que_davam() {
    use rustsimu_core::symbols::params::air::VOLUME;
    use rustsimu_core::symbols::params::supply::PRECHARGE;
    use rustsimu_core::symbols::params::{actuators::DISPLACEMENT, number, oil_supply as p, set};
    let part = |id, class: &str, value: &str| {
        let mut item = SchematicItem::new_symbol(id, 20000, 300 * id, 300, "0P1");
        item.symbol_id = Some(class.into());
        item.qet_type = Some(class.into());
        item.value = value.into();
        item
    };
    let mut doc = SchematicDocument {
        items: vec![
            part(1, "HBOMB", ""),
            part(2, "HBOMB", "25 l/min"),
            part(3, "HACUM", "Principal"),
            part(4, "HACUM", "0,7 l 40 bar"),
            part(5, "HBOMV", ""),
        ],
        ..Default::default()
    };
    let lpm = |item: &SchematicItem| {
        let n = |key| number(item, key).unwrap();
        n(p::ROTATION) * n(DISPLACEMENT) / 1000.0
    };
    let gas = |item: &SchematicItem| [VOLUME, PRECHARGE, p::POLYTROPIC].map(|k| number(item, k));
    assert!(
        (lpm(&doc.items[0]) - 2.112).abs() < 1e-9,
        "uma acabada de colocar"
    );
    doc.pin_grid_version = 8;
    reconnect_moved_pins(&mut doc);
    assert!((lpm(&doc.items[0]) - 10.0).abs() < 1e-3);
    assert!((lpm(&doc.items[1]) - 25.0).abs() < 1e-3);
    assert_eq!(gas(&doc.items[2]), [Some(1.0), Some(3.0), Some(1.0)]);
    assert_eq!(gas(&doc.items[3]), [Some(0.7), Some(4.0), Some(1.0)]);
    assert_eq!(doc.items[2].value, "Principal");
    assert!(
        (lpm(&doc.items[4]) - 2.112).abs() < 1e-9,
        "as novas não mudam"
    );
    // Mudar a rotação leva os outros números consigo, e o valor deixa de dizer o que já não é.
    set(&mut doc.items[1], p::ROTATION, "660");
    assert!((lpm(&doc.items[1]) - 12.5).abs() < 1e-3);
    assert_eq!(doc.items[1].value, "");
}

/// Até à versão 9 o óleo quase não perdia pressão numa direcional, a pilotagem mudava-a a 1,5 bar e
/// as configuráveis de duas e de três vias tinham números nas vias.
#[test]
fn as_direcionais_de_oleo_de_projetos_antigos_trabalham_como_trabalhavam() {
    use rustsimu_core::symbols::params::{number, oil_supply::RESISTANCE, valves as v};
    let part = |id, class: &str, ways: &[&str]| {
        let mut item = SchematicItem::new_symbol(id, 20000, 300 * id, 300, "1V1");
        item.symbol_id = Some(class.into());
        item.qet_type = Some(class.into());
        for (pin, way) in item.pins.iter_mut().zip(ways) {
            *pin = (*way).to_string();
        }
        item
    };
    let mut doc = SchematicDocument {
        items: vec![
            part(1, "HV43C", &["A", "B", "P", "T"]),
            part(
                2,
                "VALV:M=OL;V=3;C=1-2/2-3;I=1;E=EL:PIL;D=MOLA;Q=20",
                &["2", "1", "3", "12"],
            ),
            part(
                3,
                "VALV:M=AR;V=3;C=1-2/2-3;I=1;E=EL:PIL;D=MOLA;Q=360",
                &["2", "1", "3", "12"],
            ),
        ],
        ..Default::default()
    };
    assert_eq!(
        number(&doc.items[0], RESISTANCE),
        Some(0.164),
        "uma acabada de colocar"
    );
    let air = doc.items[2].clone();
    doc.pin_grid_version = 9;
    reconnect_moved_pins(&mut doc);
    assert_eq!(number(&doc.items[0], RESISTANCE), Some(0.0005));
    assert_eq!(number(&doc.items[1], RESISTANCE), Some(0.0005));
    // 1,5 bar em 2 cm² são os 30 N da mola.
    assert_eq!(number(&doc.items[1], v::PILOT_AREA[0]), Some(2.0));
    assert_eq!(number(&doc.items[1], v::SPRING_FORCE), Some(30.0));
    assert_eq!(
        doc.items[1].pins[..4],
        ["A", "P", "T", "12"].map(String::from)
    );
    assert_eq!(doc.items[2], air, "as de ar não mudam");
}

/// Até à versão 10 uma limitadora abria toda em meio bar, sem quase perder pressão, e um pressostato
/// sem histerese escrita soltava 15 % abaixo.
#[test]
fn as_valvulas_de_pressao_de_oleo_de_projetos_antigos_trabalham_como_trabalhavam() {
    use rustsimu_core::symbols::params::flow::{
        CRACKING_PRESSURE, HYSTERESIS, PRESSURE_BAND, SWITCH_PRESSURE,
    };
    use rustsimu_core::symbols::params::{number, oil_supply::RESISTANCE};
    let part = |id, class: &str, value: &str| {
        let mut item = SchematicItem::new_symbol(id, 20000, 300 * id, 300, "1V1");
        item.symbol_id = Some(class.into());
        item.qet_type = Some(class.into());
        item.value = value.into();
        item
    };
    let mut doc = SchematicDocument {
        items: vec![
            part(1, "HLIMP", ""),
            part(2, "HLIMP", "80 bar"),
            part(3, "HRETN", ""),
            part(4, "HPRES", ""),
            part(5, "HPRES", "100 bar"),
        ],
        ..Default::default()
    };
    let near = |item: &SchematicItem, key: &str, expected: f64| {
        let value = number(item, key).unwrap();
        assert!((value - expected).abs() < 1e-9, "{key}: {value}");
    };
    near(&doc.items[0], CRACKING_PRESSURE, 3.0);
    near(&doc.items[2], RESISTANCE, 0.09);
    doc.pin_grid_version = 10;
    reconnect_moved_pins(&mut doc);
    for (item, mpa) in doc.items.iter().zip([5.0, 8.0]) {
        near(item, CRACKING_PRESSURE, mpa);
        near(item, PRESSURE_BAND, 0.05);
        near(item, RESISTANCE, 0.0005);
    }
    near(&doc.items[2], RESISTANCE, 0.0005);
    for (item, mpa) in doc.items[3..].iter().zip([4.0, 10.0]) {
        near(item, SWITCH_PRESSURE, mpa);
        near(item, HYSTERESIS, mpa * 0.15);
    }
    // Abrir outra vez não muda mais nada.
    let once = doc.items.clone();
    reconnect_moved_pins(&mut doc);
    assert_eq!(doc.items, once);
}

/// Até à versão 11 um cilindro, um motor e uma reguladora de óleo diziam no valor as medidas, a
/// pressão que a carga pedia e o caudal. Ficam com elas, também os que nada diziam.
#[test]
fn os_atuadores_e_as_reguladoras_de_oleo_de_projetos_antigos_guardam_o_que_tinham() {
    use rustsimu_core::symbols::params::air::STROKE;
    use rustsimu_core::symbols::params::oil_regulators::{BY_FLOW, REGULATES, SET_FLOW};
    use rustsimu_core::symbols::params::{actuators as p, choice, number, oil_actuators as o};
    let part = |id, class: &str, value: &str| {
        let mut item = SchematicItem::new_symbol(id, 20000, 300 * id, 300, "1A1");
        item.symbol_id = Some(class.into());
        item.qet_type = Some(class.into());
        item.value = value.into();
        item
    };
    let mut doc = SchematicDocument {
        items: vec![
            part(1, "HCILD", ""),
            part(2, "HCILD", "80/50x300 100 bar"),
            part(3, "HMOTO", ""),
            part(4, "HREGB", ""),
            part(5, "HREGU", "2 l/min"),
        ],
        ..Default::default()
    };
    let near = |item: &SchematicItem, key: &str, expected: f64| {
        let value = number(item, key).unwrap();
        let margin = expected.abs() * 1e-4;
        assert!((value - expected).abs() <= margin, "{key}: {value}");
    };
    near(&doc.items[0], p::BORE, 16.0);
    doc.pin_grid_version = 11;
    reconnect_moved_pins(&mut doc);
    // 30 bar em 12,566 cm² são 3769,9 N; 100 em 50,265, 50 265.
    for (item, [bore, rod, stroke, load]) in doc
        .items
        .iter()
        .zip([[40.0, 25.0, 200.0, 3769.9], [80.0, 50.0, 300.0, 50_265.5]])
    {
        near(item, p::BORE, bore);
        near(item, p::ROD_DIAMETER, rod);
        near(item, STROKE, stroke);
        near(item, o::LOAD_OUT, load);
    }
    // 30 bar em 10 cm³ por volta são 4,775 N·m.
    near(&doc.items[2], p::DISPLACEMENT, 0.01);
    near(&doc.items[2], p::EXTERNAL_TORQUE, 4.7746);
    for (item, lpm) in doc.items[3..].iter().zip([5.0, 2.0]) {
        assert_eq!(choice(item, REGULATES), Some(BY_FLOW));
        near(item, SET_FLOW, lpm);
    }
    // Abrir outra vez não muda mais nada.
    let once = doc.items.clone();
    reconnect_moved_pins(&mut doc);
    assert_eq!(doc.items, once);
}
