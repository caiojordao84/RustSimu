//! Uma peça de cada vez, num `.ct` escrito aqui: que peça nossa é, e com que ajustes.

use super::*;
use rustsimu_core::files::conversion::simulates;
use rustsimu_core::files::ct::dropped_objects;

/// Uma peça sozinha num `.ct`, com as propriedades dadas e uma porta por ponto.
fn so_uma_peca(tipo: &str, props: &str, portas: &[(i32, i32)]) -> SchematicItem {
    let mut corpo =
        format!("PREVIEW 0\n\0\0\0\0ENDPREVIEW\n{tipo} O0 61440 61440 79872 92160 0 0 61443\n");
    for linha in props.lines() {
        corpo += &format!(" S {linha}\n");
    }
    for (n, (x, y)) in portas.iter().enumerate() {
        let (id, x, y) = (n + 1, 67584 + x * 2048, 49152 + y * 2048);
        let (x2, y2) = (x + 10240, y + 10240);
        corpo += &format!("Connection O{id} {x} {y} {x2} {y2} 0 0 51203\n");
    }
    corpo += "ENDCT\n";
    let doc = importa(&ct_com(corpo.as_bytes()));
    let mut pecas = doc.items.into_iter().filter(|i| !i.is_wire());
    let peca = pecas
        .next()
        .unwrap_or_else(|| panic!("{tipo} ficou de fora"));
    assert!(simulates(&peca), "{tipo} não entra na simulação");
    peca
}

/// O que cada peça traz no ficheiro chega aos ajustes da nossa.
#[test]
fn os_ajustes_do_ct_chegam_a_peca() {
    use rustsimu_core::symbols::params::{air, flow, number, supply};
    let duas = [(0, 0), (0, 15)];
    let regula = |tipo| so_uma_peca(tipo, "P_SOLL F 3.5", &duas).pneu_pressure_kpa();
    assert_eq!(["PPE2", "PRV", "PVP1"].map(regula), [350; 3]);
    let fechada = so_uma_peca("PPE2", "P_SOLL F 0", &duas);
    assert_eq!(fechada.pneu_pressure_kpa(), 0);

    let unidade = so_uma_peca("PRV", "P_SOLL F 5\nNN_FLOW F 300", &duas);
    assert_eq!(number(&unidade, supply::REGULATOR_FLOW), Some(300.0));
    let deposito = so_uma_peca("AccPneu2", "VOL F 2.5", &duas);
    assert_eq!(
        deposito.symbol_id.as_deref(),
        Some("ADEP1"),
        "sem tubo na 2"
    );
    assert_eq!(number(&deposito, air::VOLUME), Some(2.5));

    let abertura = |v: &str| so_uma_peca("PVS4", &format!("LEVEL F {v}"), &duas).value;
    assert_eq!(["50", "0", "12.5"].map(abertura), ["50 %", "0 %", "12.5 %"]);

    let dupla = so_uma_peca("PVS4", "NN_FLOW F 45\nR_H_R F 65", &duas);
    let caudais = [air::NOMINAL_FLOW, flow::RETURN_FLOW].map(|k| number(&dupla, k));
    assert_eq!(caudais, [45.0, 65.0].map(Some));
    let pressostato = so_uma_peca("PSW1", "P_SOLL F 5", &duas[..1]);
    assert_eq!(number(&pressostato, flow::SWITCH_PRESSURE), Some(0.5));

    for tipo in ["PVG2", "PVG3"] {
        let peca = so_uma_peca(tipo, "LEVEL F 1.7\nNN_FLOW F 12\nVOL F 0.02", &duas);
        let li = [air::OPENING, air::NOMINAL_FLOW, air::VOLUME].map(|k| number(&peca, k));
        assert_eq!(li, [1.7, 12.0, 0.02].map(Some), "{tipo}");
    }

    let rele = |tipo| {
        let peca = so_uma_peca(tipo, "DELAY_TIME F 30\nlabel S K5", &duas);
        let ms = rustsimu_core::sim::timers::timer_preset_ms(&peca.pins, &peca.value);
        (peca.tipo, ms)
    };
    assert_eq!(rele("E_K008"), (9004, 30_000));
    assert_eq!(rele("E_K007"), (9005, 30_000));
    let contador = so_uma_peca("E_P010", "J F 10\nN F 10\nlabel S P6", &duas);
    assert_eq!((contador.tipo, contador.value.as_str()), (9016, "10"));
}

/// As que entram por uma peça nossa de outro nome: cada porta do ficheiro no borne que lhe
/// corresponde, com os ajustes.
#[test]
fn as_pecas_de_ar_com_outro_nome_entram_nas_nossas() {
    use rustsimu_core::symbols::params::{air, flow, number};
    let retencao = [(0, 0), (0, 18), (12, 18)];
    let contador = [(0, 0), (42, 6), (27, -6), (27, 12)];
    let temporizador = [(0, 0), (0, -18), (6, -3)];
    type Ajustes<'a> = &'a [(&'a str, f64)];
    type Portas<'a> = &'a [(i32, i32)];
    let casos: [(&str, &str, Portas, &str, Ajustes); 4] = [
        (
            "CheckValvePilotOperatedP",
            "NN_FLOW F 90\nM F 5",
            &retencao,
            "PRETA",
            &[(flow::AREA_RATIO, 5.0), (air::NOMINAL_FLOW, 90.0)],
        ),
        (
            "DV_P1",
            "LEVEL F 5\nNN_FLOW F 90",
            &[(0, 0), (21, 0)],
            "PEST",
            &[(air::OPENING, 5.0), (air::NOMINAL_FLOW, 90.0)],
        ),
        (
            "TimerClosedP",
            "NN_FLOW F 45\nDELAY_TIME F 4.5",
            &temporizador,
            "PTNF",
            &[(flow::DELAY, 4.5), (air::NOMINAL_FLOW, 45.0)],
        ),
        (
            "PAZ1",
            "N F 4\nNN_FLOW F 45",
            &contador,
            "PCNT",
            &[(flow::COUNT, 4.0), (air::NOMINAL_FLOW, 45.0)],
        ),
    ];
    for (tipo, props, portas, nossa, ajustes) in casos {
        let peca = so_uma_peca(tipo, props, portas);
        assert_eq!(peca.symbol_id.as_deref(), Some(nossa), "{tipo}");
        for &(chave, valor) in ajustes {
            assert_eq!(number(&peca, chave), Some(valor), "{tipo} {chave}");
        }
    }
}

/// As comutadas, os módulos de passo e o sequenciador trazem no ficheiro as portas por outra ordem
/// e noutros sítios: a peça só fica direita com cada porta no borne do nome dela.
#[test]
fn os_blocos_do_ct_ligam_cada_porta_ao_borne_certo() {
    use rustsimu_core::symbols::params::{air, flow, number};
    let comutada = [(0, 0), (-8, 11), (0, 11)];
    let passo = [
        (0, 0),
        (-16, 11),
        (7, 11),
        (-16, 16),
        (7, 16),
        (-16, 17),
        (7, 17),
        (-16, 19),
        (7, 19),
        (-14, 22),
    ];
    for (tipo, lido, ajuste) in [("PVG1", "4.5", 4.5), ("PVG1V", "-0.4", -0.04)] {
        let props = format!("P_SOLL F {lido}\nNN_FLOW F 80");
        let peca = so_uma_peca(tipo, &props, &comutada);
        assert_eq!(
            (peca.symbol_id.as_deref(), peca.orientation),
            (Some(tipo), 0)
        );
        assert_eq!(number(&peca, flow::SWITCH_PRESSURE), Some(ajuste), "{tipo}");
        assert_eq!(number(&peca, air::NOMINAL_FLOW), Some(80.0), "{tipo}");
    }
    for tipo in ["PG1", "PG2"] {
        let peca = so_uma_peca(tipo, "NN_FLOW F 45", &passo);
        assert_eq!(
            (peca.symbol_id.as_deref(), peca.orientation),
            (Some(tipo), 0)
        );
        assert_eq!(number(&peca, air::NOMINAL_FLOW), Some(45.0), "{tipo}");
    }
    // As saídas em cima, as confirmações em baixo e os comandos à esquerda.
    let saidas = (0..12).map(|n| (3 * n, 0));
    let confirmacoes = (0..12).map(|n| (3 * n, 18));
    let comandos = [4, 8, 11, 14].map(|y| (-3, y));
    let portas: Vec<_> = saidas.chain(confirmacoes).chain(comandos).collect();
    let peca = so_uma_peca("QuickStepper", "", &portas);
    assert_eq!(
        (peca.symbol_id.as_deref(), peca.orientation),
        (Some("PSEQ"), 0)
    );
}

#[test]
fn os_detetores_e_o_comutador_do_ct_sao_os_nossos() {
    let tres = [(0, 0), (0, 24), (15, 12)];
    for (tipo, nosso) in [
        ("E_B001", 7512),
        ("E_B002", 7500),
        ("E_B003", 7506),
        ("E_B008", 7550),
        ("PressureSwitchE", 7577),
    ] {
        let peca = so_uma_peca(tipo, "label S 1B1", &tres);
        assert_eq!((peca.tipo, peca.tag.as_str()), (nosso, "1B1"), "{tipo}");
        assert_eq!(&peca.pins[..3], ["+", "-", "Q"], "{tipo}");
    }
    let peca = so_uma_peca("E_S003", "label S K1", &[(0, 0), (-3, 15), (3, 15)]);
    assert_eq!(peca.tipo, 7003);
    assert_eq!(&peca.pins[..3], ["11", "12", "14"]);
}

#[test]
fn os_cilindros_do_ct_comecam_onde_o_ficheiro_diz() {
    let duas = [(0, 0), (15, 0)];
    for (tipo, nosso) in [
        ("CylDGPPAB", "PALC"),
        ("CylDPZPA", "PALG"),
        ("CylDGPPPVAB", "PALS"),
    ] {
        let comeca = |posicao: &str| {
            let props = format!("S F {posicao}\nS_RESET F {posicao}\nHUB F 450");
            let peca = so_uma_peca(tipo, &props, &duas);
            assert_eq!(peca.symbol_id.as_deref(), Some(nosso), "{tipo}");
            inicio_pm(&peca)
        };
        assert_eq!(["0", "50", "225", "450"].map(comeca), [0, 111, 500, 1000]);
    }
}

/// O carro, os êmbolos e o amortecimento escolhem a peça; as áreas dão os diâmetros. Um êmbolo de
/// 20 mm tem 3,1416 cm², e com a haste de 8 mm sobram 2,6389 do outro lado.
#[test]
fn os_cilindros_do_ct_trazem_as_medidas_deles() {
    use rustsimu_core::symbols::params::{actuators as p, air, choice, number};
    let duas = [(0, 0), (15, 0)];
    let uma = "A_K F 3.14159\nA_R F 2.63894\nHUB F 100\nMASS F 5\nALPHA F 90";
    let trava = "DAMPING_ADJ_L B T\nDAMPING_ADJ_R B T";
    let carro = "A_K F 4.90874\nA_R F 4.90874\nSLEDGE B T";
    let gemeas = "PISTON_COUNT I 2\nA_K F 6.28319\nA_R F 5.27788\nMASS F 0";
    for (tipo, props, nosso, embolo, haste, massa) in [
        (
            "CylDGPPAB",
            format!("{uma}\n{trava}"),
            "PAL2",
            20.0,
            Some(8.0),
            5.0,
        ),
        ("CylDGPPAB", uma.into(), "PALC", 20.0, Some(8.0), 5.0),
        ("CylDGPPAB", carro.into(), "PALS", 25.0, None, 0.3),
        (
            "CylDGPPAB",
            format!("{carro}\n{trava}"),
            "PALSA",
            25.0,
            None,
            0.3,
        ),
        ("CylDPZPA", gemeas.into(), "PALG", 20.0, Some(8.0), 0.01),
        (
            "CylDGPPPVAB",
            format!("{carro}\n{trava}"),
            "PALSA",
            25.0,
            None,
            0.3,
        ),
    ] {
        let peca = so_uma_peca(tipo, &props, &duas);
        assert_eq!(peca.symbol_id.as_deref(), Some(nosso), "{tipo} {props}");
        let le = |chave| number(&peca, chave);
        assert_eq!(
            [le(p::BORE), le(p::ROD_DIAMETER), le(p::MASS)],
            [Some(embolo), haste, Some(massa)],
            "{tipo} {props}"
        );
        if nosso == "PALC" {
            assert_eq!(choice(&peca, p::CUSHION), Some("none"));
            assert_eq!(
                (le(air::STROKE), le(p::MOUNTING_ANGLE)),
                (Some(100.0), Some(90.0))
            );
        }
    }
}

/// Um projeto da 0.0.3 com o detetor do `.ct`, que só trazia dois nomes de borne: passa a ser o
/// nosso ao abrir, com os fios nos mesmos bornes.
#[test]
fn um_detetor_importado_antes_passa_a_ser_o_nosso() {
    let mut doc = SchematicDocument::default();
    let mut item = SchematicItem::new_wire(1, 20000, 90, 90, 90, 90);
    item.symbol_id = Some("E_B001".into());
    item.qet_type = item.symbol_id.clone();
    item.pins[..2].clone_from_slice(&["13".into(), "14".into()]);
    item.tag = "1B1".into();
    let antes = item_pin_points(&item);
    assert_eq!(antes.len(), 3);
    doc.items.push(item);
    for (n, &(x, y)) in antes.iter().enumerate() {
        let fio = SchematicItem::new_wire(n as i32 + 2, 4003, x, y, x + 60, y);
        doc.items.push(fio);
    }
    assert_eq!(rustsimu_core::files::sovereign::normalize(&mut doc), 1);
    let peca = &doc.items[0];
    assert_eq!((peca.tipo, peca.tag.as_str()), (7512, "1B1"));
    for (n, ponto) in item_pin_points(peca).into_iter().enumerate() {
        let ligado = |w: &SchematicItem| (w.x1, w.y1) == ponto || (w.x2, w.y2) == ponto;
        assert!(doc.items[1..].iter().any(ligado), "borne {n} sem fio");
    }
}

#[test]
fn pecas_eletricas_do_fluidsim_viram_as_nossas_ao_abrir() {
    // Projeto antigo com uma bobina do FluidSIM guardada como peça externa.
    let dict = rustsimu_core::symbols::dictionary::global_concept_dictionary();
    let concept = dict.get_by_fluidsim_class("E_S011").unwrap();
    let mut doc = SchematicDocument::default();
    let mut item = SchematicItem::new_wire(1, 20000, 90, 90, 90, 90);
    item.symbol_id = Some("E_S011".into());
    item.qet_type = Some("E_S011".into());
    for (i, p) in concept.canonical_pins.iter().enumerate() {
        item.pins[i] = p.clone();
    }
    item.tag = "S1".into();
    doc.items.push(item);
    assert_eq!(rustsimu_core::files::sovereign::normalize(&mut doc), 1);
    assert_eq!(doc.items[0].tipo, 8000);
    assert_eq!(doc.items[0].tag, "S1");
}

/// Um `.ct` com um botão só, escrito aqui.
#[test]
fn um_botao_do_ct_entra_como_o_nosso() {
    let corpo = b"PREVIEW 0\n\0\0\0\0ENDPREVIEW\n\
        E_S011 O0 61440 61440 79872 92160 0 0 61443\n S label S S1\n\
        EConnection O1 67584 49152 77824 59392 0 0 51203\n\
        EConnection O2 67584 86016 77824 96256 0 0 51203\nENDCT\n";
    let doc = importa(&ct_com(corpo));
    let [botao] = &doc.items[..] else {
        panic!("{:?}", doc.items);
    };
    assert_eq!((botao.tipo, botao.tag.as_str()), (8000, "S1"));
    assert_eq!(&botao.pins[..2], ["13", "14"]);
    assert!(botao.params.is_empty());
}

/// O voltímetro do ficheiro entra como o nosso, que mede.
#[test]
fn um_voltimetro_do_ct_entra_como_o_nosso() {
    let corpo = b"PREVIEW 0\n\0\0\0\0ENDPREVIEW\n\
        VMeter O0 61440 61440 79872 92160 0 0 61443\nENDCT\n";
    let doc = importa(&ct_com(corpo));
    let [aparelho] = &doc.items[..] else {
        panic!("{:?}", doc.items);
    };
    assert_eq!(aparelho.tipo, 1119);
    assert_eq!(&aparelho.pins[..2], ["+", "-"]);
    assert!(simulates(aparelho));
}

/// O relatório pergunta à simulação: uma peça que só se desenha não conta como convertida, e um
/// grupo não é uma peça que falte.
#[test]
fn o_relatorio_separa_o_que_nao_simula() {
    let peca = |classe: &str| {
        let mut item = SchematicItem::new_wire(1, 20000, 0, 0, 0, 0);
        item.symbol_id = Some(classe.into());
        simulates(&item)
    };
    for classe in ["Generator", "VMeter", "LoopController", "PSG2", "PVS5"] {
        assert!(!peca(classe), "{classe} ainda não simula");
    }
    for classe in [
        "PPE1", "PPE2", "PVP1", "PAL2", "PVG1", "PG1", "152841", "R_SCHALT",
    ] {
        assert!(peca(classe), "{classe} simula");
    }
    let fora = |tipo: &str, props: &str| {
        let corpo = format!(
            "PREVIEW 0\n\0\0\0\0ENDPREVIEW\n{tipo} O0 61440 61440 79872 92160 0 0 61443\n{props}ENDCT\n"
        );
        dropped_objects(Default::default(), &ct_com(corpo.as_bytes())).len()
    };
    assert_eq!((fora("group", ""), fora("AndD1", "")), (0, 1));
    // O gerador entra, mas não com os pontos de um perfil desenhado no ficheiro.
    let perfil = " S PROFILE S 0 0;9 1;\n";
    assert_eq!((fora("Generator", ""), fora("Generator", perfil)), (0, 1));
}
