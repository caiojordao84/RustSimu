//! Fontes, compressores, reservatórios e o tratamento do ar (FS001 a FS020).
//!
//! Os tempos vêm de uma conta feita à parte: a mesma cadeia de resistências (ISO 6358) e volumes,
//! integrada em passos de 1 µs. Cada linha das tabelas guarda-se e reabre-se antes de se medir.

use crate::comum::bancada::{near, Bench};
use crate::ensaio::{fluid, lay, never_fills, seconds, set, settles, takes, times, FORMATS};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::editing::{place_shape, Shape};
use rustsimu_core::library::LibraryPart;
use rustsimu_core::model::{ProjectPage, TUBO};
use rustsimu_core::sim::commands::SimTest;
use rustsimu_core::sim::set_drive_setpoint;
use rustsimu_core::symbols::params::air::{NOMINAL_FLOW, VOLUME};
use rustsimu_core::symbols::params::supply::{
    CLOGGED, CLOGGED_FLOW, FILTER_FLOW, MAX_FLOW, PRECHARGE, PRESSURE, REGULATOR_FLOW, VALVE_FLOW,
};
use rustsimu_core::text::i18n::AppLanguage;

/// A válvula de partida só passa com a alavanca ligada.
fn lever_on(b: &mut Bench, class: &str) {
    if class == "AARPR" {
        b.switch("0Z2", true);
    }
}

fn clog(b: &mut Bench, tag: &str, flow: f64) {
    b.change(tag, Change::Fault(CLOGGED, true));
    set(b, tag, CLOGGED_FLOW, flow);
}

/// Uma fonte de 6 bar que dá muito ar, a peça e um reservatório a seguir a ela.
fn chain(class: &str, litres: f64) -> Bench {
    let mut b = Bench::new(1);
    fluid(&mut b, "PPE1", "0Z1", (60, 240));
    fluid(&mut b, class, "0Z2", (150, 120));
    fluid(&mut b, "ADEP1", "0Z3", (300, 60));
    b.tube(("0Z1", "1"), ("0Z2", "1"), false);
    b.tube(("0Z2", "2"), ("0Z3", "1"), false);
    set(&mut b, "0Z1", MAX_FLOW, 5000.0);
    set(&mut b, "0Z3", VOLUME, litres);
    b
}

/// A peça que dá o ar, logo seguida do reservatório.
fn supplied(class: &str, port: &str, litres: f64) -> Bench {
    let mut b = Bench::new(1);
    fluid(&mut b, class, "0Z1", (60, 240));
    fluid(&mut b, "ADEP1", "0Z3", (150, 60));
    b.tube(("0Z1", port), ("0Z3", "1"), false);
    set(&mut b, "0Z3", VOLUME, litres);
    b
}

/// O que é igual numa fonte e num compressor: até que pressão vai, com que vazão e que volume tem.
fn supply_settings(class: &str, port: &str) {
    for (mpa, kpa) in [(0.0, 0.0), (0.6, 600.0), (2.0, 2000.0)] {
        let mut b = supplied(class, port, 0.4);
        set(&mut b, "0Z1", PRESSURE, mpa);
        settles(&format!("{class} a {mpa} MPa"), &b, kpa);
    }
    // (vazão, volume da peça, volume do reservatório, até, tempo)
    let table = [
        (100.0, 0.1, 5.0, 100.0, 3.066),
        (1000.0, 0.1, 5.0, 500.0, 1.533),
        (5000.0, 0.1, 20.0, 500.0, 1.208),
        (1000.0, 0.001, 5.0, 500.0, 1.503),
        (1000.0, 1000.0, 0.4, 10.0, 6.0025),
    ];
    for (flow, own, litres, kpa, expected) in table {
        let mut b = supplied(class, port, litres);
        set(&mut b, "0Z1", MAX_FLOW, flow);
        set(&mut b, "0Z1", VOLUME, own);
        let case = format!("{class} {flow} l/min, {own} l");
        takes(&case, &b, kpa, expected);
    }
    let mut b = supplied(class, port, 0.4);
    set(&mut b, "0Z1", MAX_FLOW, 0.0);
    never_fills(&format!("{class} sem vazão"), &b);
}

/// FS001. Dá ar até à pressão do ajuste, com a vazão do ajuste; abaixo de zero, aspira.
#[test]
fn fonte_de_ar() {
    supply_settings("PPE1", "1");
    let mut b = supplied("PPE1", "1", 0.4);
    set(&mut b, "0Z1", PRESSURE, -0.1);
    // A leitura não desce de zero, mas o tubo sabe que está em vácuo.
    b.run_ms(5000);
    near("vácuo", b.gauge_at("0Z1", "1"), -100.0, 2.0);
}

/// FS002. Comprime até à pressão, para e volta a arrancar quando ela cai um décimo; só aspira o
/// que houver à entrada, e parado não deixa o ar voltar.
#[test]
fn compressor() {
    supply_settings("ACOMP", "2");
    compressor_cycle("ACOMP");
}

fn compressor_cycle(class: &str) {
    let mut b = supplied(class, "2", 1.0);
    fluid(&mut b, "PVWM1", "0S1", (300, 150));
    b.tube(("0Z3", "1"), ("0S1", "1"), false);
    // A válvula abre para uma via 2 solta.
    b.run_ms(1000);
    near("cheio", b.kpa_in("0Z3"), 600.0, 2.0);
    assert!(!b.active("0Z1"), "{class} para");
    set(&mut b, "0Z1", MAX_FLOW, 200.0);
    b.press("0S1");
    b.tick_ms = 10;
    b.run_until("arrancar", 1000, |b| b.active("0Z1"));
    near("arranca", b.kpa_in("0Z3"), 540.0, 4.0);
    b.release("0S1");
    b.run_ms(3000);
    near("volta a encher", b.kpa_in("0Z3"), 600.0, 2.0);
    assert!(!b.active("0Z1"));

    // A aspirar de um reservatório fechado: o ar livre que lá estava passa todo.
    let mut b = supplied(class, "2", 5.0);
    fluid(&mut b, "ADEP1", "0Z4", (300, 240));
    b.tube(("0Z1", "1"), ("0Z4", "1"), false);
    b.run_ms(5000);
    // 0,41 l à entrada, a dividir por 5,11 l à saída.
    near("só o que havia", b.kpa_in("0Z3"), 8.0, 1.0);

    // Parado, com pressão à saída.
    let mut b = supplied(class, "2", 5.0);
    set(&mut b, "0Z1", PRESSURE, 0.0);
    set(&mut b, "0Z3", PRECHARGE, 0.3);
    b.run_ms(5000);
    near("não volta", b.kpa_in("0Z3"), 300.0 * 5.0 / 5.11, 1.0);
}

/// FS003. Como o outro, e a vazão muda-se enquanto trabalha.
#[test]
fn compressor_de_vazao_variavel() {
    supply_settings("ACOMV", "2");
    compressor_cycle("ACOMV");
    // Metade da vazão demora o dobro, e a mais do que o máximo dá o máximo.
    for (wanted, expected) in [(500, Some(3.066)), (9000, Some(1.533)), (0, None)] {
        let mut b = supplied("ACOMV", "2", 5.0);
        let (sheet, id) = b.id_of("0Z1");
        set_drive_setpoint(&mut b.pages[sheet].doc, id, wanted * 10);
        b.tick_ms = 10;
        let measured = seconds(&mut b, "0Z3", 500.0);
        assert_eq!(measured.is_some(), expected.is_some(), "{wanted} l/min");
        if let (Some(measured), Some(expected)) = (measured, expected) {
            near(&format!("{wanted} l/min"), measured, expected, 0.05);
        }
    }
}

/// O que é igual nas unidades com filtro e reguladora: `[filtro, reguladora, válvula]`.
fn unit_settings(class: &str, table: &[([f64; 3], f64, f64, f64)]) {
    let unit = |flows: [f64; 3], litres: f64| {
        let mut b = chain(class, litres);
        let keys = [FILTER_FLOW, REGULATOR_FLOW, VALVE_FLOW];
        let used = if class == "AARPR" { 3 } else { 2 };
        for (key, flow) in keys.into_iter().zip(flows).take(used) {
            set(&mut b, "0Z2", key, flow);
        }
        lever_on(&mut b, class);
        b
    };
    for &(flows, litres, kpa, expected) in table {
        let mut b = unit(flows, litres);
        times_on(&format!("{class} {flows:?}"), &b, class, kpa, expected);
        // O filtro entupido com o mesmo caudal dá o mesmo.
        clog(&mut b, "0Z2", flows[0]);
        set(&mut b, "0Z2", FILTER_FLOW, 5000.0);
        times_on(
            &format!("{class} entupido {flows:?}"),
            &b,
            class,
            kpa,
            expected,
        );
    }
    let mut b = unit([1000.0, 750.0, 500.0], 0.4);
    clog(&mut b, "0Z2", 0.0);
    b.run_ms(5000);
    near("todo tapado", b.kpa_in("0Z3"), 0.0, 0.0);

    // O menor da alimentação e do ajuste.
    for (supply, wanted, kpa) in [
        (2.0, 0.0, 0.0),
        (2.0, 0.4, 400.0),
        (2.0, 2.0, 2000.0),
        (0.3, 0.4, 300.0),
    ] {
        let mut b = unit([1000.0, 750.0, 500.0], 0.4);
        set(&mut b, "0Z1", PRESSURE, supply);
        set(&mut b, "0Z2", PRESSURE, wanted);
        for format in FORMATS {
            let mut b = b.reopened(format);
            lever_on(&mut b, class);
            b.run_ms(10_000);
            near(
                &format!("{class} {supply} {wanted}"),
                b.kpa_in("0Z3"),
                kpa,
                3.0,
            );
        }
    }

    // Com um consumo a abrir e a fechar, a saída fica na faixa da reguladora.
    let mut b = unit([1000.0, 750.0, 500.0], 0.4);
    fluid(&mut b, "PVWM1", "0S1", (420, 150));
    b.tube(("0Z3", "1"), ("0S1", "1"), false);
    b.run_ms(4000);
    near("parado", b.kpa_in("0Z3"), 400.0, 2.0);
    b.press("0S1");
    b.run_ms(2000);
    let working = b.kpa_in("0Z3");
    assert!((350.0..400.0).contains(&working), "{class}: {working}");
    b.release("0S1");
    b.run_ms(4000);
    near("outra vez", b.kpa_in("0Z3"), 400.0, 2.0);
}

#[track_caller]
fn times_on(what: &str, b: &Bench, class: &str, kpa: f64, expected: f64) {
    let mut b = b.reopened("json");
    lever_on(&mut b, class);
    times(what, &mut b, kpa, expected);
}

const UNIT: &[([f64; 3], f64, f64, f64)] = &[
    ([1000.0, 750.0, 0.0], 5.0, 200.0, 0.586),
    ([1000.0, 5000.0, 0.0], 5.0, 200.0, 0.373),
    ([5000.0, 750.0, 0.0], 5.0, 200.0, 0.496),
    ([10.0, 750.0, 0.0], 0.4, 200.0, 3.063),
    ([1000.0, 0.1, 0.0], 0.001, 50.0, 2.000),
    ([0.1, 750.0, 0.0], 0.001, 50.0, 3.814),
];

/// A água que fica num copo por onde passa o ar que enche 100 l até 6 bar: 600 l de ar livre, a
/// 25 °C, que a 6 bar só levam 3,281 dos 16,1 g por m³.
const WATER_ML: f64 = 0.6 * (16.1 - 3.281);

/// Enche os 100 l através da peça.
fn wet(class: &str) -> Bench {
    let mut b = chain(class, 100.0);
    // O filtro fica com os 1000 l/min dele: a fonte dá mais, e mantém os 6 bar à entrada.
    for key in [REGULATOR_FLOW, VALVE_FLOW] {
        set(&mut b, "0Z2", key, 5000.0);
    }
    if ["PRV", "PPE2", "AARPR"].contains(&class) {
        set(&mut b, "0Z2", PRESSURE, 0.6);
    }
    lever_on(&mut b, class);
    b.run_ms(60_000);
    near(class, b.kpa_in("0Z3"), 600.0, 2.0);
    b
}

/// O dreno à mão: a água só sai com ele aberto, e depois dela sai o ar.
fn manual_drain(class: &str) {
    let mut b = wet(class);
    near(
        &format!("{class}: no copo"),
        b.water_in("0Z2"),
        WATER_ML,
        0.15,
    );
    b.run_ms(1000);
    near("fechado", b.water_in("0Z2"), WATER_ML, 0.15);
    b.press("0Z2");
    b.run_ms(1000);
    // Saem 5 ml por segundo.
    near("a sair", b.water_in("0Z2"), WATER_ML - 5.0, 0.2);
    b.run_ms(2000);
    near("vazio", b.water_in("0Z2"), 0.0, 0.0);
    // 100 l/min nominais dão 165 de 7 para 1 bar absolutos.
    near("sai ar", b.lpm_at("0Z1", "1"), -165.2, 3.0);
    b.release("0Z2");
    b.run_ms(2000);
    near("fechou", b.lpm_at("0Z1", "1"), 0.0, 3.0);
}

/// FS004. Filtra, regula e larga a água pelo dreno.
#[test]
fn unidade_de_conservacao_simplificada() {
    unit_settings("PPE2", UNIT);
    manual_drain("PPE2");
}

/// FS005. A mesma função, desenhada por inteiro.
#[test]
fn unidade_de_conservacao() {
    unit_settings("PRV", UNIT);
    manual_drain("PRV");
}

/// FS006. Enche a rede devagar, pela reguladora de pouco caudal, e desligada esvazia-a pela via 3.
#[test]
fn valvula_de_partida() {
    let table = [
        ([1000.0, 110.0, 500.0], 5.0, 200.0, 3.356),
        ([1000.0, 5000.0, 500.0], 5.0, 200.0, 1.062),
        ([1000.0, 5000.0, 5000.0], 5.0, 200.0, 0.376),
        ([5000.0, 5000.0, 5000.0], 5.0, 200.0, 0.159),
        ([10.0, 110.0, 500.0], 0.4, 200.0, 3.139),
        ([1000.0, 0.1, 500.0], 0.001, 50.0, 3.815),
        ([1000.0, 110.0, 0.1], 0.001, 50.0, 2.804),
        ([0.1, 110.0, 500.0], 0.001, 50.0, 5.629),
    ];
    unit_settings("AARPR", &table);

    let mut b = chain("AARPR", 5.0);
    b.run_ms(3000);
    near("desligada não passa", b.kpa_in("0Z3"), 0.0, 0.0);
    // A alavanca fica onde se põe.
    b.press("0Z2");
    b.release("0Z2");
    b.run_ms(20_000);
    near("ligada", b.kpa_in("0Z3"), 400.0, 2.0);
    // A gaveta desenhada vai até ao fim, e a peça mostra-se ligada.
    let (sheet, id) = b.id_of("0Z2");
    let shown = b.pages[sheet].doc.sim.get(id);
    assert_eq!((shown.active, shown.timer_elapsed_ms), (true, 1000));
    b.press("0Z2");
    b.release("0Z2");
    times("esvazia pela via 3", &mut b, 100.0, 2.355);
    near("a fonte fica", b.kpa_at("0Z1", "1"), 600.0, 2.0);

    // O dreno tem o seu botão no painel, e a alavanca não mexe nele.
    let mut b = wet("AARPR");
    near("no copo", b.water_in("0Z2"), WATER_ML, 0.15);
    let (sheet, id) = b.id_of("0Z2");
    let doc = &mut b.pages[sheet].doc;
    let item = doc.items.iter().find(|i| i.id == id).unwrap();
    assert_eq!(SimTest::of(item), Some(SimTest::Drain));
    assert!(SimTest::Drain.run(doc, id));
    assert!(!SimTest::Drain.run(doc, id), "já estava vazio");
    near("esvaziado", b.water_in("0Z2"), 0.0, 0.0);
}

/// FS007. Leva o ar às saídas com tubo e fecha as outras.
#[test]
fn distribuidor() {
    let build = |ports: &[i32]| {
        let mut b = Bench::new(1);
        fluid(&mut b, "PPE1", "0Z1", (60, 240));
        fluid(&mut b, "ACOLE", "0Z2", (150, 120));
        b.tube(("0Z1", "1"), ("0Z2", "1"), false);
        for k in ports {
            let tag = format!("0Z1{k}");
            // As de baixo para baixo e as de cima para cima: nenhum tubo passa por outra saída.
            let (x, y, turn) = match k {
                1..=4 => (150 + 6 * k, 30, 0),
                _ => (150 + 6 * (k - 4), 210, 2),
            };
            b.put(&LibraryPart::Fluid("ADEP1".into()), &tag, (x, y), turn);
            b.tube(("0Z2", &format!("2.{k}")), (&tag, "1"), false);
        }
        b
    };
    for k in 1..=8 {
        for format in FORMATS {
            let mut b = build(&[k]).reopened(format);
            b.run_ms(3000);
            near(
                &format!("saída {k}"),
                b.kpa_in(&format!("0Z1{k}")),
                600.0,
                2.0,
            );
            // As sete soltas não deixam fugir nada.
            near("sem fuga", b.lpm_at("0Z1", "1"), 0.0, 3.0);
            assert_eq!(b.stroke("0Z2"), 1 << (k - 1), "engates abertos");
        }
    }
    let mut b = build(&[2, 3, 6]);
    b.run_ms(3000);
    for k in [2, 3, 6] {
        near("várias", b.kpa_in(&format!("0Z1{k}")), 600.0, 2.0);
    }
    assert_eq!(b.stroke("0Z2"), 0b10_0110);
}

/// Enche um reservatório por um filtro, com os três volumes da ficha.
fn volumes(class: &str, table: [(f64, f64, f64, f64); 3]) {
    for (litres, flow, kpa, expected) in table {
        let mut b = Bench::new(1);
        fluid(&mut b, "PPE1", "0Z1", (60, 240));
        fluid(&mut b, "AFILT", "0Z2", (150, 120));
        fluid(&mut b, class, "0Z3", (300, 60));
        b.tube(("0Z1", "1"), ("0Z2", "1"), false);
        b.tube(("0Z2", "2"), ("0Z3", "1"), false);
        if class == "ADEP2" {
            fluid(&mut b, "ADEP1", "0Z4", (420, 60));
            b.tube(("0Z3", "2"), ("0Z4", "1"), false);
            set(&mut b, "0Z4", VOLUME, 0.001);
        }
        set(&mut b, "0Z1", MAX_FLOW, 5000.0);
        set(&mut b, "0Z2", NOMINAL_FLOW, flow);
        set(&mut b, "0Z3", VOLUME, litres);
        takes(&format!("{class} de {litres} l"), &b, kpa, expected);
    }
}

/// FS008. Demora a encher o que o volume manda, e começa com a pressão pedida.
#[test]
fn reservatorio() {
    volumes(
        "ADEP1",
        [
            (0.001, 0.1, 100.0, 3.997),
            (0.4, 100.0, 500.0, 0.839),
            (1000.0, 5000.0, 10.0, 1.207),
        ],
    );
    // Dois iguais ligados: o ar de um reparte-se pelos dois e pelo tubo.
    for mpa in [0.0, 0.5, 2.0] {
        for format in FORMATS {
            let mut b = Bench::new(1);
            fluid(&mut b, "ADEP1", "0Z3", (60, 120));
            fluid(&mut b, "ADEP1", "0Z4", (150, 120));
            b.tube(("0Z3", "1"), ("0Z4", "1"), false);
            set(&mut b, "0Z3", PRECHARGE, mpa);
            let mut b = b.reopened(format);
            b.run_ms(3000);
            let half = mpa * 1000.0 * 0.4 / 0.81;
            near(&format!("{mpa} MPa"), b.kpa_in("0Z3"), half, 1.0);
            near(&format!("{mpa} MPa"), b.kpa_in("0Z4"), half, 1.0);
        }
    }
}

/// FS009. O ar passa por ele, e começa sempre vazio.
#[test]
fn reservatorio_de_passagem() {
    volumes(
        "ADEP2",
        [
            (0.001, 0.1, 100.0, 7.995),
            (0.4, 100.0, 500.0, 0.861),
            (1000.0, 5000.0, 10.0, 1.207),
        ],
    );
    let mut b = chain("ADEP2", 0.4);
    b.run_ms(100);
    assert!(b.kpa_in("0Z2") > 0.0, "a encher");
    b.run_ms(3000);
    near("nele", b.kpa_in("0Z2"), 600.0, 2.0);
    near("a seguir a ele", b.kpa_in("0Z3"), 600.0, 2.0);
}

/// O que todas as peças de uma só passagem têm: o caudal nominal.
fn passage(class: &str) {
    for (flow, litres, kpa, expected) in [
        (0.1, 0.001, 100.0, 3.997),
        (1000.0, 5.0, 400.0, 0.776),
        (5000.0, 20.0, 400.0, 0.970),
    ] {
        let mut b = chain(class, litres);
        set(&mut b, "0Z2", NOMINAL_FLOW, flow);
        takes(&format!("{class} {flow} l/min"), &b, kpa, expected);
    }
    // Sem ar à entrada não sai nada.
    let mut b = chain(class, 0.4);
    set(&mut b, "0Z1", PRESSURE, 0.0);
    never_fills(class, &b);
    // A três velocidades o resultado é o mesmo.
    let read = [10, 50, 100].map(|tick| {
        let mut b = chain(class, 5.0);
        b.tick_ms = tick;
        b.run_ms(500);
        b.kpa_in("0Z3")
    });
    for kpa in read {
        near(&format!("{class}, outro passo"), kpa, read[0], 0.01);
    }
}

fn clogged(class: &str) {
    for (flow, litres, kpa, expected) in [(10.0, 0.4, 100.0, 1.493), (5000.0, 20.0, 400.0, 0.970)] {
        let mut b = chain(class, litres);
        clog(&mut b, "0Z2", flow);
        takes(
            &format!("{class} entupido, {flow} l/min"),
            &b,
            kpa,
            expected,
        );
    }
    let mut b = chain(class, 0.4);
    clog(&mut b, "0Z2", 0.0);
    never_fills(class, &b);
}

/// O dreno que se abre sozinho aos 5 ml e fecha quando sobra meio.
fn automatic_drain(class: &str) {
    let mut b = chain(class, 100.0);
    b.tick_ms = 50;
    let mut top = 0.0_f64;
    let mut opened = 0;
    let mut was = false;
    for _ in 0..1800 {
        b.run(1);
        top = top.max(b.water_in("0Z2"));
        let open = b.active("0Z2");
        opened += i32::from(open && !was);
        was = open;
    }
    assert_eq!(opened, 1, "{class}: abre uma vez");
    near("no máximo", top, 5.0, 0.2);
    // Abre aos 5 ml, com 1355 l/min a passar: enquanto saem 5 ml/s ainda entram 0,29.
    let left = WATER_ML - 4.5 * 5.0 / (5.0 - 0.29);
    near("no fim", b.water_in("0Z2"), left, 0.1);
    near("sem fuga", b.lpm_at("0Z1", "1"), 0.0, 3.0);
}

/// FS010.
#[test]
fn filtro() {
    passage("AFILT");
    clogged("AFILT");
}

/// FS011.
#[test]
fn filtro_com_dreno_manual() {
    passage("AFILM");
    clogged("AFILM");
    manual_drain("AFILM");
}

/// FS012.
#[test]
fn filtro_com_dreno_automatico() {
    passage("AFILA");
    clogged("AFILA");
    automatic_drain("AFILA");
}

/// FS013.
#[test]
fn separador_com_dreno_manual() {
    passage("APURM");
    manual_drain("APURM");
}

/// FS014.
#[test]
fn separador_com_dreno_automatico() {
    passage("APURA");
    automatic_drain("APURA");
}

/// FS015. O óleo só segue enquanto passa ar.
#[test]
fn lubrificador() {
    passage("ALUBR");
    let mut b = chain("ALUBR", 20.0);
    b.run_ms(500);
    assert!(b.active("0Z2"), "a lubrificar");
    near("à entrada", b.air_at("0Z2", "1").oleo, 0.0, 0.0);
    near("à saída", b.air_at("0Z2", "2").oleo, 50.0, 0.5);
    b.run_ms(30_000);
    assert!(!b.active("0Z2"), "sem ar a passar não gasta óleo");
}

/// FS016. Do ar quente de um compressor sai ar a 35 °C.
#[test]
fn resfriador() {
    passage("AARRF");
    let mut b = supplied("ACOMP", "2", 20.0);
    b.doc(0).items.retain(|i| !i.is_wire());
    fluid(&mut b, "AARRF", "0Z2", (90, 150));
    b.tube(("0Z1", "2"), ("0Z2", "1"), false);
    b.tube(("0Z2", "2"), ("0Z3", "1"), false);
    b.run_ms(5000);
    // De 1 para 5 bar absolutos, um compressor chega aos 117 °C.
    assert!(b.air_at("0Z2", "1").temperatura > 90.0, "chega quente");
    near("sai", b.air_at("0Z2", "2").temperatura, 35.0, 0.3);
}

/// FS017. A 6 bar e com o orvalho a 3 °C, o ar só leva 0,849 g de água por m³ de ar livre.
#[test]
fn secador() {
    passage("ASECA");
    let mut b = chain("ASECA", 20.0);
    b.run_ms(500);
    near("húmido", b.air_at("0Z2", "1").agua, 16.1, 0.01);
    near("seco", b.air_at("0Z2", "2").agua, 0.849, 0.01);
}

/// FS018, FS019 e FS020: as vias, os tubos e as derivações são ferramentas da folha.
#[test]
fn conexao_tubo_e_derivacao() {
    use rustsimu_core::export::{export_to_dxf, export_to_svg, ExportOptions};
    // Um tubo a direito de uma fonte a um reservatório, outro que nasce a meio dele, e um terceiro
    // que só o cruza.
    let mut b = Bench::new(1);
    fluid(&mut b, "PPE1", "0Z1", (60, 240));
    for (tag, at) in [("0Z3", (180, 120)), ("0Z4", (120, 60)), ("0Z5", (150, 60))] {
        fluid(&mut b, "ADEP1", tag, at);
    }
    let lines = [
        [60, 240, 60, 150],
        [60, 150, 180, 150],
        [180, 150, 180, 120],
        [120, 150, 120, 60],
        [150, 180, 150, 60],
    ];
    for [x1, y1, x2, y2] in lines {
        lay(&mut b, &[(x1, y1), (x2, y2)]);
    }
    for format in FORMATS {
        let mut b = b.reopened(format);
        let tubes = b.doc(0).items.iter().filter(|i| i.is_wire());
        assert_eq!(tubes.filter(|i| i.tipo == TUBO).count(), 5, "{format}");
        b.run_ms(3000);
        for (tag, kpa) in [("0Z3", 600.0), ("0Z4", 600.0), ("0Z5", 0.0)] {
            near(&format!("{tag} {format}"), b.kpa_in(tag), kpa, 2.0);
        }
        near("na via", b.kpa_at("0Z1", "1"), 600.0, 2.0);
        // Uma via sem tubo de uma fonte fecha-se: nada passa.
        near("cheios", b.lpm_at("0Z1", "1"), 0.0, 3.0);
    }
    let whole = b.doc(0).clone();
    let mut bare = whole.clone();
    bare.items.retain(|i| !i.is_wire());
    let options = ExportOptions::default();
    let svg = [&whole, &bare].map(|d| export_to_svg(d, None, options).len());
    let dxf = [&whole, &bare].map(|d| export_to_dxf(d, None, options).len());
    assert!(svg[0] > svg[1] && dxf[0] > dxf[1], "os tubos exportam-se");
}

/// As 17 peças da família, cada uma entre uma fonte e um reservatório, em duas folhas.
fn proof_sheets() -> Vec<ProjectPage> {
    let classes = [
        "PPE1", "ACOMP", "ACOMV", "PPE2", "PRV", "AARPR", "ACOLE", "ADEP1", "ADEP2", "AFILT",
        "AFILM", "AFILA", "APURM", "APURA", "ALUBR", "AARRF", "ASECA",
    ];
    let mut pages = Vec::new();
    for (sheet, classes) in classes.chunks(9).enumerate() {
        let mut b = Bench::new(1);
        for (n, class) in classes.iter().enumerate() {
            let (x, y) = (24 + (n as i32 % 3) * 102, 54 + (n as i32 / 3) * 57);
            let tags = [1, 2, 3].map(|k| format!("{}Z{}", n + 1, k + 3 * sheet));
            let part = LibraryPart::Fluid((*class).into());
            let title = part.name(AppLanguage::PtPt);
            let doc = b.doc(0);
            let (from, to) = ((x - 6, y - 36), (x + 78, y - 27));
            place_shape(doc, AppLanguage::PtPt, Shape::TextField, from, to);
            doc.items.last_mut().unwrap().trailing_str = title;
            proof_case(&mut b, class, &tags, (x, y));
        }
        let mut page = b.pages.remove(0);
        page.id = sheet + 1;
        page.name = format!("Folha {}", sheet + 1);
        let block = &mut page.doc.title_block;
        block.title = "Alimentação e tratamento do ar".into();
        block.subtitle = "FS001 a FS017".into();
        block.file_ref = String::new();
        pages.push(page);
    }
    pages
}

fn proof_case(b: &mut Bench, class: &str, tags: &[String; 3], (x, y): (i32, i32)) {
    let [source, part, end_tank] = tags;
    let own_supply = ["PPE1", "ACOMP", "ACOMV"].contains(&class);
    fluid(
        b,
        if own_supply { class } else { "PPE1" },
        source,
        (x, y + 9),
    );
    // O do distribuidor fica acima das saídas de cima.
    let tank = (x + 66, if class == "ACOLE" { y - 12 } else { y - 3 });
    if own_supply {
        lay(b, &[(x, y + 9), (x, y), (x + 66, y), tank]);
    } else if class != "ADEP1" {
        fluid(b, class, part, (x + 18, y));
        let end = match class {
            "PRV" => (x + 36, y),
            "AARPR" => (x + 48, y),
            "ACOLE" => (x + 42, y - 9),
            _ => (x + 30, y),
        };
        lay(b, &[(x, y + 9), (x, y), (x + 18, y)]);
        lay(b, &[end, (x + 66, end.1), tank]);
    } else {
        lay(b, &[(x, y + 9), (x, y), (x + 66, y), tank]);
    }
    fluid(b, "ADEP1", end_tank, tank);
    set(b, end_tank, VOLUME, 20.0);
}

/// Grava a folha em `.provas/`, para a abrir no programa.
#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_de_prova() {
    crate::ensaio::write_proof("alimentação e tratamento", &proof_sheets());
}

#[test]
fn a_folha_de_prova_enche_os_17_reservatorios() {
    for (sheet, page) in proof_sheets().into_iter().enumerate() {
        let mut b = Bench::of(vec![page]);
        if sheet == 0 {
            b.switch("6Z2", true);
        }
        b.run_ms(40_000);
        let last = if sheet == 0 { 9 } else { 8 };
        for n in 1..=last {
            let regulated = sheet == 0 && (4..=6).contains(&n);
            let expected = if regulated { 400.0 } else { 600.0 };
            let tank = format!("{n}Z{}", 3 + 3 * sheet);
            near(&tank, b.kpa_in(&tank), expected, 3.0);
        }
    }
}
