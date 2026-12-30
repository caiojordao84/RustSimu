//! Botões e interruptores de comando.
//!
//! O circuito é o mais pequeno que mostra o contacto: +24 V, o comando, uma lâmpada e 0 V. O que
//! se espera vem da tabela do contacto, escrita aqui, e não do programa.

use crate::comum::bancada::Bench;
use rustsimu_core::editing::properties::Change;
use rustsimu_core::editing::{place_shape, Shape};
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::Potential;
use rustsimu_core::symbols::params::commands::{BROKEN, SHORTED, START_ON};
use rustsimu_core::text::i18n::AppLanguage;

/// O tempo que se deixa a qualquer circuito destes para assentar.
const SETTLE_MS: u64 = 300;

/// Fonte, comando entre os dois bornes dados e lâmpada, em série. O primeiro borne é o de cima.
fn lamp_circuit(tipo: i32, pins: (&str, &str)) -> Bench {
    lamp_circuit_turned(tipo, pins, 0)
}

fn lamp_circuit_turned(tipo: i32, pins: (&str, &str), orientation: i32) -> Bench {
    let mut b = Bench::new(1);
    for (tipo, tag, at, orientation) in [
        (3008, "-V1", (90, 60), 0),
        (tipo, "-S1", (90, 120), orientation),
        (9008, "-H1", (90, 180), 0),
        (3009, "-V2", (90, 240), 0),
    ] {
        b.put(&LibraryPart::Native(tipo), tag, at, orientation);
    }
    b.wire(("-V1", "+"), ("-S1", pins.0));
    b.wire(("-S1", pins.1), ("-H1", "X1"));
    b.wire(("-H1", "X2"), ("-V2", "-"));
    b
}

/// Se a lâmpada acende e a tensão chega ao borne de saída: as duas coisas têm de concordar.
#[track_caller]
fn conducts(b: &mut Bench, pin: &str) -> bool {
    b.run_ms(SETTLE_MS);
    let arrived = b.supply_at("-S1", pin) == Potential::DcPos;
    assert_eq!(b.active("-H1"), arrived, "a lâmpada e a tensão discordam");
    arrived
}

/// FS460. Fecha enquanto está carregado; começa como o ajuste diz; em curto-circuito conduz
/// sempre e interrompido nunca.
#[test]
fn botao_na() {
    // (acionado ao iniciar, falha, conduz ao iniciar, carregado, largado)
    let table = [
        (false, None, false, true, false),
        (true, None, true, true, false),
        (false, Some(SHORTED), true, true, true),
        (true, Some(SHORTED), true, true, true),
        (false, Some(BROKEN), false, false, false),
        (true, Some(BROKEN), false, false, false),
    ];
    for (start_on, fault, at_start, pressed, released) in table {
        let mut circuit = lamp_circuit(8000, ("13", "14"));
        circuit.change(
            "-S1",
            Change::Param(START_ON, u8::from(start_on).to_string()),
        );
        if let Some(fault) = fault {
            circuit.change("-S1", Change::Fault(fault, true));
        }
        for format in ["toml", "json", "qet"] {
            // Mais devagar, à velocidade normal e mais depressa.
            for tick_ms in [10, 100, 250] {
                let case = format!("{start_on} {fault:?} {format} {tick_ms} ms");
                let mut b = circuit.reopened(format);
                b.tick_ms = tick_ms;
                assert_eq!(conducts(&mut b, "14"), at_start, "início: {case}");
                b.press("-S1");
                assert_eq!(conducts(&mut b, "14"), pressed, "carregado: {case}");
                b.release("-S1");
                assert_eq!(conducts(&mut b, "14"), released, "largado: {case}");
            }
        }
    }
}

/// Alimentado pelo outro borne o contacto faz o mesmo; com um borne solto ou sem fonte, nada acende.
#[test]
fn botao_na_ao_contrario_solto_e_sem_fonte() {
    let mut turned = lamp_circuit_turned(8000, ("14", "13"), 2);
    assert!(!conducts(&mut turned, "13"));
    turned.press("-S1");
    assert!(conducts(&mut turned, "13"));

    // Os fios entram pela ordem do circuito: a fonte, o comando e o retorno.
    for missing in 0..3 {
        let mut b = lamp_circuit(8000, ("13", "14"));
        let doc = b.doc(0);
        let wires: Vec<i32> = (doc.items.iter().filter(|i| i.is_wire()))
            .map(|i| i.id)
            .collect();
        doc.items.retain(|i| i.id != wires[missing]);
        b.press("-S1");
        b.run_ms(SETTLE_MS);
        assert!(!b.active("-H1"), "acendeu sem o fio {missing}");
    }
}

/// Parar e voltar a ligar a simulação repõe o estado inicial, e a mesma TAG anda junta.
#[test]
fn o_estado_ao_iniciar_vale_para_a_mesma_tag() {
    let mut b = lamp_circuit(8000, ("13", "14"));
    b.put(&LibraryPart::Native(8001), "-S1", (180, 120), 0);
    b.change("-S1", Change::Param(START_ON, "1".into()));
    for _ in 0..2 {
        assert!(conducts(&mut b, "14"));
        let twin = b.pages[0].doc.items.iter().find(|i| i.tipo == 8001);
        let twin = twin.unwrap().id;
        assert!(b.pages[0].doc.sim.get(twin).manual_latched);
        b.release("-S1");
        assert!(!conducts(&mut b, "14"));
        b.pages[0].doc.sim.reset();
    }
}

/// A folha com que se aprova o botão no programa: um circuito por cada maneira de ele estar.
fn proof_sheet() -> Bench {
    let mut b = Bench::new(1);
    let block = &mut b.doc(0).title_block;
    block.title = "Prova do botão NA (FS460)".into();
    block.subtitle.clear();
    block.file_ref.clear();
    let ways: [(&str, Option<Change>); 4] = [
        ("Normal", None),
        (
            "Atuado ao iniciar",
            Some(Change::Param(START_ON, "1".into())),
        ),
        ("Curto-circuito", Some(Change::Fault(SHORTED, true))),
        ("Interrompido", Some(Change::Fault(BROKEN, true))),
    ];
    for (n, (title, change)) in ways.into_iter().enumerate() {
        let x = 60 + 60 * n as i32;
        let tags = ["-V", "-S", "-H", "-G"].map(|t| format!("{t}{}", n + 1));
        let [source, button, lamp, ground] = &tags;
        for (tipo, tag, y) in [
            (3008, source, 60),
            (8000, button, 90),
            (9008, lamp, 126),
            (3009, ground, 156),
        ] {
            b.put(&LibraryPart::Native(tipo), tag, (x, y), 0);
        }
        b.wire((source, "+"), (button, "13"));
        b.wire((button, "14"), (lamp, "X1"));
        b.wire((lamp, "X2"), (ground, "-"));
        if let Some(change) = change {
            b.change(button, change);
        }
        let (from, to) = ((x - 24, 36), (x + 24, 48));
        let doc = b.doc(0);
        place_shape(doc, AppLanguage::PtPt, Shape::TextField, from, to);
        doc.items.last_mut().unwrap().trailing_str = title.into();
    }
    b
}

#[test]
fn a_folha_de_prova_mostra_os_quatro_casos() {
    let mut b = proof_sheet();
    b.run_ms(SETTLE_MS);
    let lamps = ["-H1", "-H2", "-H3", "-H4"].map(|lamp| b.active(lamp));
    assert_eq!(lamps, [false, true, true, false]);
}

/// Grava a folha em `.provas/`, para a abrir no programa.
#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_de_prova() {
    crate::ensaio::write_proof("FS460", &proof_sheet().pages);
}
