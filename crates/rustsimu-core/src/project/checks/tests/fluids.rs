//! A verificação do ar e do óleo: o que tem de receber pressão, os escapes e as misturas.

use super::*;

#[test]
fn as_vias_de_ar_contam_menos_os_escapes() {
    let mut d = Drawing::default();
    let source = d.fluid("PPE1", (60, 140), "");
    let valve = d.fluid("PVWE4", (60, 100), "-1V1");
    let cylinder = d.fluid("PAL2", (60, 40), "-1A1");
    d.join((source, "1"), (valve, "1"));
    d.join((valve, "4"), (cylinder, "1"));
    let electric = coils(&["-1Y1"]);
    let open = "Por ligar: 2".to_string();
    assert_eq!(
        found(&[&d, &electric]),
        [
            (Kind::OpenPins, cylinder, open.clone()),
            (Kind::OpenPins, valve, open),
        ]
    );
    d.join((valve, "2"), (cylinder, "2"));
    assert_eq!(found(&[&d, &electric]), []);
}

#[test]
fn um_solenoide_precisa_de_uma_bobina_em_alguma_folha() {
    let mut d = Drawing::default();
    let source = d.fluid("PPE1", (60, 140), "");
    let valve = d.fluid("PVWE5", (60, 100), "-1V1");
    let cylinder = d.fluid("PAL2", (60, 40), "-1A1");
    d.join((source, "1"), (valve, "1"));
    d.join((valve, "4"), (cylinder, "1"));
    d.join((valve, "2"), (cylinder, "2"));
    let idle = |names: &str| {
        let text = format!("Nenhuma bobina com a TAG {names}");
        vec![(Kind::IdleSolenoid, valve, text)]
    };
    assert_eq!(d.found(), idle("-1Y1A, -1Y1B"));
    assert_eq!(found(&[&d, &coils(&["-1Y1A"])]), idle("-1Y1B"));
    assert_eq!(found(&[&d, &coils(&["-1Y1A", "-1Y1B"])]), []);
    // A bobina escrita nas propriedades vale mais do que o nome do costume.
    d.item(valve).set_fluid_links("-Y7", "");
    assert_eq!(found(&[&d, &coils(&["-1Y1A", "-1Y1B"])]), idle("-Y7"));
    assert_eq!(found(&[&d, &coils(&["-Y7", "-1Y1B"])]), []);
    d.item(valve).set_fluid_links("", "");
    d.item(valve).tag = "-X9".into();
    let none = "Sem bobina escolhida".to_string();
    assert_eq!(d.found(), [(Kind::IdleSolenoid, valve, none)]);
}

#[test]
fn um_atuador_com_eletrovalvula_precisa_de_ar_e_de_comando() {
    let mut d = Drawing::default();
    let source = d.fluid("PPE1", (60, 140), "");
    let actuator = d.put(10500, (60, 60), "-A1");
    d.join((source, "1"), (actuator, "1"));
    let idle = "Por ligar: Y1+, Y1-".to_string();
    assert_eq!(d.found(), [(Kind::IdleSolenoid, actuator, idle)]);
    // Um solenoide ligado por fios é uma carga como as outras.
    let plus = d.put(PLUS, (20, 20), "-X");
    d.join((plus, "+"), (actuator, "Y1+"));
    let minus = d.put(MINUS, (120, 20), "-X");
    d.join((minus, "-"), (actuator, "Y1-"));
    assert_eq!(d.found(), []);
    d.item(minus).tipo = PLUS;
    d.item(minus).pins[0] = "+".into();
    let half = "Só chega: +".to_string();
    assert_eq!(d.found(), [(Kind::Unfed, actuator, half)]);
}

#[test]
fn um_ramal_sem_fonte_da_um_so_aviso() {
    let mut d = Drawing::default();
    // Duas válvulas de mão com a alimentação em comum, cada uma com o seu cilindro.
    let mut valves = [0; 2];
    for (k, valve) in valves.iter_mut().enumerate() {
        let x = 60 + 90 * k as i32;
        *valve = d.fluid("PVWM8", (x, 100), "-1V1");
        let cylinder = d.fluid("PAL2", (x, 40), "-1A1");
        d.join((*valve, "4"), (cylinder, "1"));
        d.join((*valve, "2"), (cylinder, "2"));
        d.name(*valve, "1", "AR");
    }
    let cut = "Não chega ar à via 1 · 4 peças".to_string();
    assert_eq!(d.found(), [(Kind::Unfed, valves[0], cut)]);
    // O ar pode vir de outra folha, e através de uma válvula fechada em repouso.
    let mut other = Drawing::default();
    let source = other.fluid("PPE1", (60, 140), "");
    let gate = other.fluid("PVWM1", (60, 100), "-0V1");
    other.join((source, "1"), (gate, "1"));
    other.name(gate, "2", "ar");
    assert_eq!(found(&[&d, &other]), []);
    // Um tubo que falta já tem o aviso dele.
    other.0.items.retain(|i| i.id != source);
    let found = found(&[&d, &other]);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].0, Kind::LooseWire);
}

/// Uma bomba com o reservatório e uma válvula 4/3 de óleo: `[bomba, reservatório, válvula]`.
fn oil_unit(d: &mut Drawing) -> [i32; 3] {
    let pump = d.fluid("HBOMB", (60, 180), "-P1");
    let tank = d.fluid("HTANQ", (60, 220), "-T1");
    let valve = d.fluid("HV43C", (60, 120), "-1V1");
    d.item(valve).set_fluid_links("-Y1", "-Y2");
    d.join((pump, "S"), (tank, "T"));
    d.join((pump, "P"), (valve, "P"));
    let back = d.fluid("HTANQ", (120, 220), "-T2");
    d.join((valve, "T"), (back, "T"));
    [pump, tank, valve]
}

#[test]
fn uma_retencao_ao_contrario_corta_um_lado_do_cilindro() {
    let electric = coils(&["-Y1", "-Y2"]);
    let circuit = |from: &str, to: &str| {
        let mut d = Drawing::default();
        let [.., valve] = oil_unit(&mut d);
        let check = d.fluid("HRETN", (20, 80), "-1V2");
        let cylinder = d.fluid("HCILD", (60, 20), "-1A1");
        d.join((valve, "A"), (check, from));
        d.join((check, to), (cylinder, "A"));
        d.join((valve, "B"), (cylinder, "B"));
        (found(&[&d, &electric]), cylinder)
    };
    assert_eq!(circuit("1", "2").0, []);
    let (wrong, cylinder) = circuit("2", "1");
    let blocked = "Não chega óleo à via A".to_string();
    assert_eq!(wrong, [(Kind::Unfed, cylinder, blocked)]);
}

#[test]
fn o_retorno_de_um_cilindro_nao_precisa_de_receber_nada() {
    let electric = coils(&["-Y1", "-Y2"]);
    let mut d = Drawing::default();
    let [pump, tank, valve] = oil_unit(&mut d);
    let cylinder = d.fluid("HCILD", (60, 20), "-1A1");
    d.join((valve, "A"), (cylinder, "A"));
    d.join((valve, "B"), (valve, "A"));
    // Desce pelo peso: o outro lado vai sempre ao reservatório, por uma válvula de mão.
    let gate = d.fluid(
        "VALV:M=OL;V=2;C=1-2/;I=1;E=MAN:ALV;D=MOLA;Q=360",
        (150, 100),
        "-1V2",
    );
    let back = d.fluid("HTANQ", (180, 220), "-T3");
    d.join((cylinder, "B"), (gate, "A"));
    d.join((gate, "P"), (back, "T"));
    assert_eq!(found(&[&d, &electric]), []);

    // A bomba que não aspira do reservatório também é um ramal sem óleo.
    d.item(tank).symbol_id = Some("HMANO".into());
    let dry = "Não chega óleo à via S".to_string();
    assert_eq!(found(&[&d, &electric]), [(Kind::Unfed, pump, dry)]);
}

#[test]
fn a_pressao_nao_pode_ir_direta_ao_escape() {
    let mut d = Drawing::default();
    let source = d.fluid("PPE1", (60, 140), "-0Z1");
    let valve = d.fluid("PVWM8", (60, 100), "-1V1");
    let cylinder = d.fluid("PAL2", (60, 40), "-1A1");
    d.join((source, "1"), (valve, "1"));
    d.join((valve, "4"), (cylinder, "1"));
    d.join((valve, "2"), (cylinder, "2"));
    assert_eq!(d.found(), []);
    d.join((source, "1"), (valve, "3"));
    let direct = "No mesmo tubo: -0Z1 1, -1V1 3".to_string();
    assert_eq!(d.found(), [(Kind::Vented, source, direct)]);
    d.0.items.pop();
    // Só quando a válvula está atuada, mas é o mesmo erro.
    d.join((valve, "4"), (valve, "5"));
    let through = "No mesmo tubo: -1V1 4, -1V1 5".to_string();
    assert_eq!(d.found(), [(Kind::Vented, valve, through)]);

    // No óleo, a válvula de centro aberto manda a bomba para o reservatório de propósito.
    let electric = coils(&["-Y1", "-Y2"]);
    let mut d = Drawing::default();
    let [pump, _, valve] = oil_unit(&mut d);
    let motor = d.fluid("HMOTO", (60, 20), "-1M1");
    d.join((valve, "A"), (motor, "A"));
    d.join((valve, "B"), (motor, "B"));
    assert_eq!(found(&[&d, &electric]), []);
    let near = d.fluid("HTANQ", (150, 180), "-T9");
    d.join((pump, "P"), (near, "T"));
    let direct = "No mesmo tubo: -P1 P, -T9 T".to_string();
    assert_eq!(found(&[&d, &electric]), [(Kind::Vented, pump, direct)]);
}

#[test]
fn o_rolete_de_uma_valvula_nao_e_uma_via() {
    let circuit = |class: &str| {
        let mut d = Drawing::default();
        let source = d.fluid("PPE1", (60, 140), "");
        let valve = d.fluid(class, (60, 100), "-1S1");
        let cylinder = d.fluid("PAL1", (60, 40), "-1A1");
        d.join((source, "1"), (valve, "1"));
        d.join((valve, "2"), (cylinder, "1"));
        (d, valve)
    };
    assert_eq!(circuit("PVWM3").0.found(), []);
    // O piloto, sim.
    let (mut d, valve) = circuit("PVWP1");
    let open = "Por ligar: 12".to_string();
    assert_eq!(d.found(), [(Kind::OpenPins, valve, open)]);
    let gauge = d.fluid("152841", (20, 160), "-1P1");
    d.join((valve, "12"), (gauge, "1"));
    let dry = "Não chega ar à via 12".to_string();
    assert_eq!(d.found(), [(Kind::Unfed, valve, dry)]);
}

/// Uma reguladora não é uma fonte: deixa passar o ar, e sem ele há aviso.
#[test]
fn uma_reguladora_precisa_de_uma_fonte() {
    for class in ["PRV", "PVP1", "PPE2"] {
        // Uma válvula de mão alimenta a reguladora; o que muda é haver fonte antes dela.
        let kinds = |supplied: bool| -> Vec<Kind> {
            let mut d = Drawing::default();
            let gate = d.fluid("PVWM1", (60, 240), "-0V1");
            let regulator = d.fluid(class, (60, 140), "-0Z1");
            let cylinder = d.fluid("PAL1", (60, 40), "-1A1");
            d.join((gate, "2"), (regulator, "1"));
            d.join((regulator, "2"), (cylinder, "1"));
            // Sem fonte, o tubo acaba num manómetro.
            let end = if supplied { "PPE1" } else { "152841" };
            let end = d.fluid(end, (60, 300), "-0P1");
            d.join((end, "1"), (gate, "1"));
            d.found().into_iter().map(|f| f.0).collect()
        };
        assert_eq!(kinds(true), [], "{class}");
        assert_eq!(kinds(false), [Kind::Unfed], "{class}");
    }
}

#[test]
fn ar_e_oleo_no_mesmo_tubo() {
    let mut d = Drawing::default();
    let source = d.fluid("PPE1", (60, 140), "-0Z1");
    let cylinder = d.fluid("HCILS", (60, 40), "-1A1");
    d.join((source, "1"), (cylinder, "A"));
    let both = "No mesmo tubo: -0Z1 1, -1A1 A".to_string();
    assert_eq!(d.found(), [(Kind::Mixed, source, both)]);
}

#[test]
fn uma_ventosa_precisa_de_um_gerador_de_vacuo() {
    let mut d = Drawing::default();
    let source = d.fluid("PPE1", (60, 140), "-0Z1");
    let ejector = d.fluid("PAV1", (60, 80), "-1Z1");
    let cup = d.fluid("PAV1S", (120, 80), "-1U1");
    d.join((source, "1"), (ejector, "1"));
    d.join((ejector, "2"), (cup, "1"));
    assert_eq!(d.found(), []);
    d.item(ejector).symbol_id = Some("PVS1".into());
    d.0.items.pop();
    d.join((cup, "1"), (cup, "1"));
    let gauge = d.fluid("152841", (120, 120), "-1P1");
    d.join((cup, "1"), (gauge, "1"));
    let found = d.found();
    let dry = "Não chega vácuo à via 1".to_string();
    assert!(found.contains(&(Kind::Unfed, cup, dry)), "{found:?}");
}

/// Cada peça de bloqueio, de caudal e de pressão bem ligada não dá aviso nenhum; as vias que se
/// podem deixar soltas, também não.
#[test]
fn as_pecas_de_bloqueio_bem_ligadas_nao_dao_avisos() {
    let one = [("1", true), ("2", false)];
    let and_or = [("1", true), ("2", true), ("3", false)];
    let piloted = |pilot| [("1", true), ("2", false), (pilot, true)];
    let double = [("1.1", true), ("2.1", false), ("1.2", true), ("2.2", false)];
    type Ports<'a> = &'a [(&'a str, bool)];
    let cases: [(&[&str], Ports); 7] = [
        (
            &[
                "PVS2", "PRET", "PRETM", "PBOC", "PEST", "PORI", "PORV", "PVS4", "PTNF", "PANE",
                "PVR2F", "PVR2", "PVRM", "PVR3F", "PVP1", "PCOF", "PCOFV", "PCOA", "PCOAV",
            ],
            &one,
        ),
        (&["PVS1", "PVS3"], &and_or),
        (&["PRETA", "PRETAM"], &piloted("12")),
        (&["PRETF", "PRETFM", "PTNA"], &piloted("10")),
        (&["PVS4D"], &double),
        (&["PCNT"], &piloted("12")),
        (
            &["PCNT", "PCNT"],
            &[("1", true), ("2", false), ("12", true), ("10", true)],
        ),
    ];
    for (classes, ports) in cases {
        for class in classes {
            let circuit = |supplied: bool| {
                let mut d = Drawing::default();
                let part = d.fluid(class, (300, 300), "-1V1");
                for (n, (port, inlet)) in (0..).zip(ports) {
                    let end = match (inlet, supplied) {
                        (true, true) => "PPE1",
                        (true, false) => "152841",
                        _ => "PAL1",
                    };
                    let end = d.fluid(end, (60 + 90 * n, 600), &format!("-{n}A1"));
                    d.join((end, "1"), (part, port));
                }
                d.found()
            };
            assert_eq!(circuit(true), [], "{class}");
            let dry = circuit(false);
            assert!(dry.iter().any(|f| f.0 == Kind::Unfed), "{class}: {dry:?}");
        }
    }
    // Um bocal sopra para a sala.
    let mut d = Drawing::default();
    let source = d.fluid("PPE1", (60, 600), "-0Z1");
    let nozzle = d.fluid("PBOC", (300, 300), "-1V1");
    d.join((source, "1"), (nozzle, "1"));
    assert_eq!(d.found(), []);
    // Um piloto por ligar, sim.
    for (class, pilot) in [
        ("PRETA", "12"),
        ("PRETF", "10"),
        ("PCNT", "12"),
        ("PTNA", "10"),
    ] {
        let mut d = Drawing::default();
        let part = d.fluid(class, (300, 300), "-1V1");
        let source = d.fluid("PPE1", (60, 600), "-0Z1");
        let end = d.fluid("PAL1", (150, 600), "-1A1");
        d.join((source, "1"), (part, "1"));
        d.join((end, "1"), (part, "2"));
        let open = format!("Por ligar: {pilot}");
        assert_eq!(d.found(), [(Kind::OpenPins, part, open)], "{class}");
    }
}

/// Os blocos bem ligados não dão aviso nenhum; à comutada por vácuo falta vácuo, e não ar.
#[test]
fn os_blocos_bem_ligados_nao_dao_avisos() {
    type Ports<'a> = &'a [(&'a str, &'a str)];
    let cases: [(&str, Ports); 13] = [
        ("PAVL", &[("1", "PPE1"), ("2", "PAV1S")]),
        ("PAVS", &[("1", "PPE1"), ("2", "PAV1S")]),
        ("PVEF", &[("1", "PAV1"), ("2", "PAV1S")]),
        ("PVG1", &[("1", "PPE1"), ("12", "PPE1"), ("2", "PAL1")]),
        ("PVG1V", &[("1", "PPE1"), ("12", "PAV1"), ("2", "PAL1")]),
        ("PVG2", &[("1", "PPE1"), ("12", "PPE1"), ("2", "PAL1")]),
        ("PVG3", &[("1", "PPE1"), ("12", "PPE1"), ("2", "PAL1")]),
        ("PG1", &[("P", "PPE1"), ("A", "PAL1")]),
        ("PG2", &[("P", "PPE1"), ("A", "PAL1")]),
        ("PSEQ", &[("P", "PPE1"), ("A1", "PAL1"), ("X1", "PPE1")]),
        ("PBIM", &[("11", "PPE1"), ("12", "PPE1"), ("2", "PAL1")]),
        ("PSEG5", &[("1", "PPE1"), ("4", "PAL1"), ("2", "PAL1")]),
        ("PSEG3", &[("1", "PPE1"), ("2", "PAL1")]),
    ];
    for (class, ports) in cases {
        let circuit = |supplied: bool| {
            let mut d = Drawing::default();
            let part = d.fluid(class, (300, 300), "-1V1");
            for (n, (port, end)) in (0..).zip(ports) {
                let end = if supplied || *end == "PAL1" || *end == "PAV1S" {
                    end
                } else {
                    "152841"
                };
                let at = (60 + 90 * n, 600);
                let id = d.fluid(end, at, &format!("-{n}Z1"));
                if end == "PAV1" {
                    let source = d.fluid("PPE1", (at.0, 700), &format!("-{n}Z2"));
                    d.join((source, "1"), (id, "1"));
                }
                d.join((id, if end == "PAV1" { "2" } else { "1" }), (part, port));
            }
            if class.starts_with("PSEG") {
                for (n, side) in (0..).zip(["A", "B"]) {
                    let x = 700 + 60 * n;
                    let plus = d.put(PLUS, (x, 20), "-X");
                    let coil = d.put(9003, (x, 100), &format!("-1Y1{side}"));
                    let minus = d.put(MINUS, (x, 140), "-X");
                    d.join((plus, "+"), (coil, "A1"));
                    d.join((coil, "A2"), (minus, "-"));
                }
            }
            d.found()
        };
        assert_eq!(circuit(true), [], "{class}");
        let dry = circuit(false);
        assert!(dry.iter().any(|f| f.0 == Kind::Unfed), "{class}: {dry:?}");
    }
    let mut d = Drawing::default();
    let part = d.fluid("PVG1V", (300, 300), "-1V1");
    let ends = [("PPE1", "1"), ("152841", "12"), ("PAL1", "2")];
    for (n, (end, port)) in (0..).zip(ends) {
        let end = d.fluid(end, (60 + 90 * n, 600), &format!("-{n}Z1"));
        d.join((end, "1"), (part, port));
    }
    let found = d.found();
    let dry = "Não chega vácuo à via 12".to_string();
    assert!(found.contains(&(Kind::Unfed, part, dry)), "{found:?}");
}

#[test]
fn a_um_vacuostato_falta_vacuo_e_a_um_pressostato_ar() {
    for (class, missing) in [("PVCS", "vácuo"), ("PSW1", "ar"), ("PEW", "ar")] {
        let circuit = |part: &str, port: &str| {
            let mut d = Drawing::default();
            let switch = d.fluid(class, (300, 80), "-1B1");
            let end = d.fluid(part, (60, 80), "-1Z1");
            d.join((end, port), (switch, "1"));
            (d.found(), switch)
        };
        let (dry, switch) = circuit("152841", "1");
        let detail = format!("Não chega {missing} à via 1");
        assert!(dry.contains(&(Kind::Unfed, switch, detail)), "{dry:?}");
        for (part, port) in [("PPE1", "1"), ("PAV1", "2")] {
            let (fed, _) = circuit(part, port);
            assert!(fed.iter().all(|f| f.0 != Kind::Unfed), "{class}: {fed:?}");
        }
    }
}
