//! O bloqueio, o caudal, o contador, os temporizadores e o sensor de anel (FS048 a FS066).
//!
//! Os tempos vêm de uma conta feita à parte: a mesma cadeia de resistências (ISO 6358) e volumes,
//! integrada em passos de 1 µs. Cada linha das tabelas guarda-se e reabre-se antes de se medir.

use crate::comum::bancada::{near, Bench};
use crate::ensaio::{
    at_any_speed, end_of, fluid, never_fills, pipe, regulate, rig, set, settles, takes, timed, End,
    FORMATS, PART, TANK,
};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::sim::commands::{readings, DriveView};
use rustsimu_core::symbols::params::air::{NOMINAL_FLOW, OPENING};
use rustsimu_core::symbols::params::flow as f;
use rustsimu_core::text::i18n::AppLanguage;
use End::{Air, Empty, Out, Tank};

/// Uma fonte de 6 bar numa via e o reservatório que se mede noutra.
fn fill(class: &str, from: &str, to: &str, litres: f64) -> Bench {
    rig(class, &[(from, Air(600.0)), (to, Out(litres, 0.0))])
}

/// O reservatório começa a 6 bar e esvazia-se por esta via para outro enorme.
fn drain(class: &str, from: &str, to: &str, litres: f64) -> Bench {
    rig(class, &[(from, Out(litres, 600.0)), (to, Empty)])
}

/// O que a peça mostra na folha.
#[track_caller]
fn looks(b: &Bench, state: u64) {
    assert_eq!(b.stroke(PART), state, "o que se vê na folha");
}

fn reading(b: &Bench) -> String {
    let all = readings(AppLanguage::PtPt, &b.pages[0].doc, 100);
    let found = all.into_iter().find(|r| r.tag == PART);
    found.expect("leitura da peça").value
}

/// O que as que passam livres num sentido demoram com o caudal no mínimo, no inicial e no máximo.
const THIN: (f64, f64, f64, f64) = (0.1, 0.001, 50.0, 2.0013);
const WIDE: (f64, f64, f64, f64) = (5000.0, 20.0, 400.0, 0.9699);

/// FS048. Passa a entrada com mais pressão e tapa a outra.
#[test]
fn alternancia() {
    let table = [THIN, (500.0, 5.0, 400.0, 1.5376), WIDE];
    for from in ["1", "2"] {
        timed("PVS1", NOMINAL_FLOW, &table, |l| fill("PVS1", from, "3", l));
    }
    for (a, b, out) in [
        (0.0, 0.0, 0.0),
        (600.0, 0.0, 600.0),
        (0.0, 600.0, 600.0),
        (600.0, 600.0, 600.0),
        (600.0, 300.0, 600.0),
        (300.0, 600.0, 600.0),
    ] {
        let ends = [("1", Air(a)), ("2", Air(b)), ("3", Out(0.4, 0.0))];
        settles(&format!("{a} OU {b}"), &rig("PVS1", &ends), out);
    }
    // O outro ramal fica isolado, e a esfera vai para o lado dele.
    for (from, other, state) in [("1", "2", 0), ("2", "1", 1)] {
        let ends = [
            (from, Air(600.0)),
            (other, Tank(0.4, 0.0)),
            ("3", Out(0.4, 0.0)),
        ];
        let mut b = rig("PVS1", &ends);
        b.run_ms(3000);
        near("isolado", b.kpa_in(&end_of(other)), 0.0, 0.0);
        looks(&b, state);
        // Cortado o ar, a saída descarrega por onde entrou.
        set(&mut b, &end_of(from), "pressure", 0.0);
        b.run_ms(3000);
    }
    at_any_speed("PVS1", 500, || fill("PVS1", "1", "3", 5.0));
}

/// FS049. Enche o cilindro por 1 → 2 e descarrega-o ali mesmo pela via 3.
#[test]
fn escape_rapido() {
    let table = [THIN, (300.0, 2.0, 400.0, 1.0277), WIDE];
    timed("PVS2", NOMINAL_FLOW, &table, |l| fill("PVS2", "1", "2", l));
    // Sem ar na via 1, o que está em 2 sai pela 3, que dá para a atmosfera.
    let table = [
        (0.1, 0.01, 200.0, 14.6319),
        (550.0, 5.0, 100.0, 2.9251),
        (5000.0, 20.0, 100.0, 1.7039),
    ];
    for (flow, litres, kpa, expected) in table {
        let mut b = rig("PVS2", &[("1", Tank(0.4, 0.0)), ("2", Out(litres, 600.0))]);
        set(&mut b, PART, f::EXHAUST_FLOW, flow);
        if expected > 10.0 {
            b.tick_ms = 50;
            b.run_ms((expected * 1000.0) as u64);
            near("escape mínimo", b.kpa_in(TANK), kpa, 3.0);
        } else {
            takes(&format!("escape de {flow}"), &b, kpa, expected);
        }
        near("a via 1 não recebe", b.kpa_in(&end_of("1")), 0.0, 0.0);
    }
    // Alimentado, o escape fica fechado; cortada a alimentação, abre.
    let mut b = fill("PVS2", "1", "2", 1.0);
    b.run_ms(3000);
    near("cheio", b.kpa_in(TANK), 600.0, 2.0);
    near("sem fuga", b.lpm_at(PART, "1"), 0.0, 2.0);
    looks(&b, 0);
    let mut b = rig("PVS2", &[("1", Tank(0.4, 0.0)), ("2", Out(5.0, 600.0))]);
    b.run_ms(200);
    looks(&b, 1);
    at_any_speed("PVS2", 500, || fill("PVS2", "1", "2", 5.0));
}

/// FS050. Só dá ar com pressão nas duas entradas, e passa a mais baixa.
#[test]
fn duas_pressoes() {
    let both = |litres: f64| {
        let ends = [
            ("1", Air(600.0)),
            ("2", Air(600.0)),
            ("3", Out(litres, 0.0)),
        ];
        rig("PVS3", &ends)
    };
    for (a, b, out, state) in [
        (0.0, 0.0, 0.0, 0),
        (600.0, 0.0, 0.0, 1),
        (0.0, 600.0, 0.0, 2),
        (600.0, 600.0, 600.0, 0),
        (600.0, 300.0, 300.0, 1),
        (300.0, 600.0, 300.0, 2),
    ] {
        let ends = [("1", Air(a)), ("2", Air(b)), ("3", Out(0.4, 0.0))];
        let mut case = rig("PVS3", &ends);
        settles(&format!("{a} E {b}"), &case, out);
        case.run_ms(3000);
        looks(&case, state);
    }
    // Pela entrada com menos pressão, medida contra outra acima dela.
    for (flow, litres, kpa, expected) in [THIN, (550.0, 5.0, 400.0, 1.3988), WIDE] {
        for (low, high) in [("1", "2"), ("2", "1")] {
            let ends = [
                (low, Air(600.0)),
                (high, Air(800.0)),
                ("3", Out(litres, 0.0)),
            ];
            let mut b = rig("PVS3", &ends);
            set(&mut b, PART, NOMINAL_FLOW, flow);
            takes(&format!("PVS3 {flow} por {low}"), &b, kpa, expected);
        }
    }
    at_any_speed("PVS3", 500, || both(5.0));
}

/// O que todas as retenções fazem sem piloto: passam de 1 para 2 com o caudal delas e, ao
/// contrário, nada.
fn check_valve(class: &str, start: (f64, f64, f64, f64)) {
    let table = [THIN, start, WIDE];
    let spring = class.ends_with('M');
    let build = |litres| {
        let mut b = fill(class, "1", "2", litres);
        if spring {
            set(&mut b, PART, f::CRACKING_PRESSURE, 0.0);
            set(&mut b, PART, f::PRESSURE_BAND, 0.01);
        }
        b
    };
    timed(class, NOMINAL_FLOW, &table, build);
    // Fechada: o ar reparte-se só pelo tubo do lado dela.
    settles(
        &format!("{class} ao contrário"),
        &drain(class, "2", "1", 0.4),
        600.0 * 0.4 / 0.41,
    );
    let mut b = build(0.4);
    b.run_ms(300);
    looks(&b, 1);
    let mut b = drain(class, "2", "1", 0.4);
    b.run_ms(300);
    looks(&b, 0);
    at_any_speed(class, 500, || build(2.0));
}

/// A mola: a pressão que se perde nela, e a faixa em que abre.
fn spring(class: &str, flow: f64, bands: [f64; 3], strong: f64) {
    for (crack, supply, out) in [
        (0.0, 600.0, 600.0),
        (0.1, 600.0, 500.0),
        (1.5, 2000.0, 500.0),
        (2.0, 2000.0, 0.0),
    ] {
        let mut b = rig(class, &[("1", Air(supply)), ("2", Out(0.4, 0.0))]);
        set(&mut b, PART, f::CRACKING_PRESSURE, crack);
        settles(&format!("{class}, mola de {crack} MPa"), &b, out);
    }
    let [narrow, start, wide] = bands;
    let table = [
        (0.01, 1.0, 300.0, narrow),
        (0.05, 1.0, 300.0, start),
        (1.0, 1.0, 200.0, wide),
    ];
    let build = |l| {
        let mut b = fill(class, "1", "2", l);
        set(&mut b, PART, NOMINAL_FLOW, flow);
        b
    };
    timed(class, f::PRESSURE_BAND, &table, build);
    let mut b = rig(class, &[("1", Air(2000.0)), ("2", Out(0.4, 0.0))]);
    set(&mut b, PART, f::CRACKING_PRESSURE, 1.5);
    takes(&format!("{class}, mola forte"), &b, 300.0, strong);
}

/// FS051.
#[test]
fn retencao() {
    check_valve("PRET", (136.0, 1.0, 400.0, 1.1378));
}

/// FS052.
#[test]
fn retencao_com_mola() {
    check_valve("PRETM", (136.0, 1.0, 400.0, 1.1378));
    spring("PRETM", 136.0, [0.8270, 0.8271, 1.3885], 0.1305);
}

/// Com ar no piloto 12, o reservatório da via 2 esvazia-se pela 1.
fn pilot_opens(class: &str, crack: f64) {
    let piloted = |ratio: f64, tank: f64, pilot: f64, litres: f64| {
        let ends = [("2", Out(litres, tank)), ("1", Empty), ("12", Air(pilot))];
        let mut b = rig(class, &ends);
        set(&mut b, PART, f::AREA_RATIO, ratio);
        b
    };
    // Abre quando a força do piloto vence a pressão na esfera e a mola. O reservatório de 0,4 l
    // reparte-se primeiro pelo tubo de 10 ml.
    for (ratio, tank) in [(0.1, 100.0), (3.3, 600.0), (10.0, 600.0)] {
        let in_part = tank * 0.4 / 0.41;
        let needed = (in_part + crack) / ratio;
        let shut = piloted(ratio, tank, needed * 0.95, 0.4);
        settles(&format!("{class} {ratio} fechada"), &shut, in_part);
        let open = piloted(ratio, tank, needed * 1.08, 0.4);
        settles(&format!("{class} {ratio} aberta"), &open, 0.0);
    }
    let table = [(108.0, 1.0, 100.0, 2.9757), (5000.0, 20.0, 100.0, 2.0534)];
    timed(class, NOMINAL_FLOW, &table, |l| {
        piloted(3.3, 600.0, 600.0, l)
    });
    let mut b = piloted(3.3, 600.0, 600.0, 1.0);
    b.run_ms(300);
    looks(&b, 1);
}

/// Com ar no piloto 10, deixa de passar quando a diferença entre 1 e 2 já não vence o piloto.
fn pilot_closes(class: &str, crack: f64) {
    for (ratio, pilot) in [
        (0.1, 1000.0),
        (3.3, 0.0),
        (3.3, 100.0),
        (3.3, 200.0),
        (10.0, 40.0),
    ] {
        let ends = [("1", Air(600.0)), ("2", Out(0.4, 0.0)), ("10", Air(pilot))];
        let mut b = rig(class, &ends);
        set(&mut b, PART, f::AREA_RATIO, ratio);
        let out = (600.0 - crack - ratio * pilot).max(0.0);
        settles(&format!("{class} {ratio} com {pilot} kPa"), &b, out);
    }
    let ends = [("1", Air(600.0)), ("2", Out(0.4, 0.0)), ("10", Air(600.0))];
    let mut b = rig(class, &ends);
    b.run_ms(1000);
    looks(&b, 0);
}

/// FS053.
#[test]
fn retencao_pilotada_para_abrir() {
    check_valve("PRETA", (108.0, 1.0, 400.0, 1.4318));
    pilot_opens("PRETA", 0.0);
}

/// FS054.
#[test]
fn retencao_pilotada_para_abrir_com_mola() {
    check_valve("PRETAM", (108.0, 1.0, 400.0, 1.4318));
    spring("PRETAM", 108.0, [1.0404, 1.0405, 1.7468], 0.1589);
    pilot_opens("PRETAM", 100.0);
}

/// FS055.
#[test]
fn retencao_pilotada_para_fechar() {
    check_valve("PRETF", (108.0, 1.0, 400.0, 1.4318));
    pilot_closes("PRETF", 0.0);
}

/// FS056.
#[test]
fn retencao_pilotada_para_fechar_com_mola() {
    check_valve("PRETFM", (108.0, 1.0, 400.0, 1.4318));
    spring("PRETFM", 108.0, [1.0404, 1.0405, 1.7468], 0.1589);
    pilot_closes("PRETFM", 100.0);
}

/// Uma passagem estreita, igual nos dois sentidos.
fn narrowing(class: &str) {
    let table = [THIN, (100.0, 1.0, 400.0, 1.5460), WIDE];
    timed(class, NOMINAL_FLOW, &table, |l| fill(class, "1", "2", l));
    let table = [(100.0, 1.0, 100.0, 3.2137), (5000.0, 20.0, 100.0, 2.0534)];
    timed(class, NOMINAL_FLOW, &table, |l| drain(class, "2", "1", l));
    never_fills(class, &rig(class, &[("1", Air(0.0)), ("2", Out(0.4, 0.0))]));
    at_any_speed(class, 500, || fill(class, "1", "2", 1.0));
}

/// A abertura, na folha parada e com a mão durante a simulação.
fn opening(class: &str) {
    never_opened(class, OPENING, fill(class, "1", "2", 0.4));
    let table = [(50.0, 0.4, 400.0, 1.2556), (100.0, 0.4, 400.0, 0.6297)];
    timed(class, OPENING, &table, |l| fill(class, "1", "2", l));
    let table = [(50.0, 0.4, 100.0, 2.5821), (100.0, 1.0, 100.0, 3.2137)];
    timed(class, OPENING, &table, |l| drain(class, "2", "1", l));
    by_hand(class, 1.2556);
}

#[track_caller]
fn never_opened(class: &str, key: &'static str, mut b: Bench) {
    set(&mut b, PART, key, 0.0);
    never_fills(&format!("{class} fechada"), &b);
}

/// Aos 50 % da janela dela, o tempo é o mesmo que com 50 % nas propriedades; fechada, para.
fn by_hand(class: &str, half: f64) {
    let mut b = fill(class, "1", "2", 0.4);
    regulate(&mut b, 50.0);
    crate::ensaio::times(&format!("{class} à mão"), &mut b, 400.0, half);
    regulate(&mut b, 0.0);
    let before = b.kpa_in(TANK);
    b.run_ms(1000);
    near("fechada à mão", b.kpa_in(TANK), before, 2.0);
    near("não passa", b.lpm_at(PART, "1"), 0.0, 0.5);
}

/// FS057.
#[test]
fn bocal() {
    narrowing("PBOC");
}

/// FS058.
#[test]
fn estranguladora() {
    narrowing("PEST");
    opening("PEST");
}

/// FS059.
#[test]
fn orificio() {
    narrowing("PORI");
}

/// FS060.
#[test]
fn orificio_variavel() {
    narrowing("PORV");
    opening("PORV");
}

/// Uma reguladora de caudal entre `from` e `to`: aperta num sentido e passa livre no outro.
fn throttle_check(class: &str, [from, to]: [&str; 2], keys: [&'static str; 3]) {
    let [opening, flow, back] = keys;
    never_opened(class, opening, fill(class, from, to, 0.4));
    let table = [(50.0, 0.4, 400.0, 1.4766), (100.0, 1.0, 400.0, 1.8181)];
    timed(class, opening, &table, |l| fill(class, from, to, l));
    let table = [THIN, (85.0, 1.0, 400.0, 1.8181), WIDE];
    timed(class, flow, &table, |l| fill(class, from, to, l));
    // Ao contrário somam-se o estrangulador e a retenção: 110 l/min mais 85 a 0, 50 ou 100 %.
    let table = [
        (0.0, 1.0, 100.0, 2.9216),
        (50.0, 1.0, 100.0, 2.1079),
        (100.0, 1.0, 100.0, 1.6488),
    ];
    timed(class, opening, &table, |l| drain(class, to, from, l));
    // Só a retenção, com o estrangulador fechado.
    let mut b = drain(class, to, from, 20.0);
    set(&mut b, PART, opening, 0.0);
    set(&mut b, PART, back, 5000.0);
    takes(&format!("{class} retorno largo"), &b, 100.0, 2.0534);
    let mut b = drain(class, to, from, 0.01);
    set(&mut b, PART, opening, 0.0);
    set(&mut b, PART, back, 0.1);
    b.run_ms(14_632);
    near("retorno estreito", b.kpa_in(TANK), 200.0, 3.0);
    at_any_speed(class, 500, || fill(class, from, to, 1.0));
}

/// FS061.
#[test]
fn reguladora_de_caudal() {
    let ways = ["1", "2"];
    throttle_check("PVS4", ways, [OPENING, NOMINAL_FLOW, f::RETURN_FLOW]);
    by_hand("PVS4", 1.4766);
    let mut b = fill("PVS4", "1", "2", 0.4);
    b.run_ms(200);
    looks(&b, 0);
    let mut b = drain("PVS4", "2", "1", 0.4);
    b.run_ms(200);
    looks(&b, 1);

    // Travada fechada, volta só pelo estrangulador: 85 l/min, ou 42,5 a meio.
    let mut b = drain("PVS4", "2", "1", 1.0);
    b.change(PART, Change::Fault(f::STUCK_CLOSED, true));
    set(&mut b, PART, OPENING, 0.0);
    b.run_ms(3000);
    near("travada fechada", b.kpa_in(TANK), 600.0 / 1.01, 2.0);
    looks(&b, 0);
    // Travada aberta, também não aperta: enche com 110 l/min mesmo fechada.
    let mut b = fill("PVS4", "1", "2", 1.0);
    set(&mut b, PART, OPENING, 0.0);
    b.change(PART, Change::Fault(f::STUCK_OPEN, true));
    takes("travada aberta", &b, 400.0, 1.4058);
    b.run_ms(200);
    looks(&b, 1);
    // Uma avaria tira a outra.
    b.change(PART, Change::Fault(f::STUCK_CLOSED, true));
    never_fills("só uma avaria de cada vez", &b);
}

/// FS062. Duas reguladoras de caudal numa peça, sem nada em comum.
#[test]
fn reguladora_de_caudal_dupla() {
    let first = [OPENING, NOMINAL_FLOW, f::RETURN_FLOW];
    let second = [f::SECOND_OPENING, f::SECOND_FLOW, f::SECOND_RETURN_FLOW];
    throttle_check("PVS4D", ["1.1", "2.1"], first);
    throttle_check("PVS4D", ["1.2", "2.2"], second);

    let ends = [
        ("1.1", Air(600.0)),
        ("2.1", Out(1.0, 0.0)),
        ("1.2", Empty),
        ("2.2", Tank(1.0, 600.0)),
    ];
    let mut b = rig("PVS4D", &ends);
    b.tick_ms = 10;
    b.run_ms(1000);
    // Uma enche apertada enquanto a outra esvazia livre.
    near("a encher", b.kpa_in(TANK), 229.6, 4.0);
    near("a esvaziar", b.kpa_in("9Z202"), 225.1, 4.0);
    looks(&b, 2);

    // Na janela dela escolhe-se qual das duas se regula, e a outra fica como estava.
    let (_, id) = b.id_of(PART);
    let mut b = rig("PVS4D", &ends);
    rustsimu_core::sim::set_drive_direction(b.doc(0), id, 1);
    regulate(&mut b, 25.0);
    rustsimu_core::sim::set_drive_direction(b.doc(0), id, 0);
    let doc = &b.pages[0].doc;
    let item = doc.items.iter().find(|i| i.id == id).unwrap();
    let mut state = doc.sim.get(id);
    assert_eq!(DriveView::of(item, &state).setpoint, 100.0);
    state.switch_pos = 1;
    assert_eq!(DriveView::of(item, &state).setpoint, 25.0);
    regulate(&mut b, 0.0);
    b.run_ms(1000);
    near("a primeira fechou", b.kpa_in(TANK), 0.0, 0.0);
}

/// Um botão de ar que dá impulsos a uma via da peça.
fn pulses(b: &mut Bench, port: &str, n: i32) -> String {
    let (source, button) = (format!("8Z{n}"), format!("8S{n}"));
    let x = 60 + 90 * n;
    fluid(b, "PPE1", &source, (x, 480));
    fluid(b, "PVWM1", &button, (x, 420));
    pipe(b, (&source, "1"), (&button, "1"), 456);
    let lane = if n == 0 { 210 } else { 390 };
    pipe(b, (&button, "2"), (PART, port), lane);
    button
}

fn pulse(b: &mut Bench, button: &str) {
    b.press(button);
    b.run_ms(500);
    b.release(button);
    b.run_ms(500);
}

/// FS063. Desconta um a cada impulso em 12; a zero abre 1 → 2, até o rearme pela via 10 ou à mão.
#[test]
fn contador() {
    let build = |count: f64| {
        let mut b = fill("PCNT", "1", "2", 0.1);
        set(&mut b, PART, f::COUNT, count);
        let count_by = pulses(&mut b, "12", 0);
        let reset_by = pulses(&mut b, "10", 1);
        (b, count_by, reset_by)
    };
    for format in FORMATS {
        let (b, signal, reset) = build(3.0);
        let mut b = b.reopened(format);
        b.run_ms(500);
        for left in [3, 2, 1] {
            assert_eq!(reading(&b), format!("Faltam {left}"));
            near("fechado", b.kpa_in(TANK), 0.0, 0.0);
            assert!(!b.active(PART));
            pulse(&mut b, &signal);
        }
        b.run_ms(1000);
        assert_eq!(reading(&b), "Contagem completa");
        near("abriu", b.kpa_in(TANK), 600.0, 2.0);
        assert!(b.active(PART));
        // Mais impulsos não mudam nada.
        pulse(&mut b, &signal);
        near("continua", b.kpa_in(TANK), 600.0, 2.0);
        pulse(&mut b, &reset);
        b.run_ms(2000);
        assert_eq!(reading(&b), "Faltam 3");
        near("descarregou pela via 3", b.kpa_in(TANK), 0.0, 1.0);
        // Um impulso comprido conta um só, e à mão também se rearma.
        b.press(&signal);
        b.run_ms(3000);
        assert_eq!(reading(&b), "Faltam 2");
        b.release(&signal);
        b.press(PART);
        b.run_ms(300);
        b.release(PART);
        assert_eq!(reading(&b), "Faltam 3");
    }
    // Uma contagem de zero está logo completa, e a maior desconta como as outras.
    let (mut b, ..) = build(0.0);
    b.run_ms(2000);
    near("zero", b.kpa_in(TANK), 600.0, 2.0);
    let (mut b, signal, _) = build(9999.0);
    b.run_ms(500);
    assert_eq!(reading(&b), "Faltam 9999");
    pulse(&mut b, &signal);
    pulse(&mut b, &signal);
    assert_eq!(reading(&b), "Faltam 9997");

    let table = [THIN, (60.0, 0.4, 400.0, 1.0470), WIDE];
    timed("PCNT", NOMINAL_FLOW, &table, |l| {
        let mut b = fill("PCNT", "1", "2", l);
        set(&mut b, PART, f::COUNT, 0.0);
        b
    });
    // A três velocidades conta os mesmos.
    for tick in [10, 50, 100] {
        let (mut b, signal, _) = build(5.0);
        b.tick_ms = tick;
        b.run_ms(500);
        (0..3).for_each(|_| pulse(&mut b, &signal));
        assert_eq!(reading(&b), "Faltam 2", "{tick} ms");
    }
}

/// O tempo até a saída mudar, contado desde o sinal.
fn delay(b: &mut Bench, limit: f64, changed: impl Fn(&Bench) -> bool) -> f64 {
    let ticks = (1..(limit * 1000.0) as u64 / b.tick_ms).find(|_| {
        b.run(1);
        changed(b)
    });
    ticks.map_or(f64::INFINITY, |t| (t * b.tick_ms) as f64 / 1000.0)
}

const DELAYS: [(f64, u64); 5] = [(0.1, 10), (3.0, 10), (3.0, 50), (3.0, 100), (100.0, 100)];

/// FS064. Com ar na via 1 conta o tempo e só depois abre 1 → 2.
#[test]
fn temporizador_nf() {
    for (seconds, tick) in DELAYS {
        for format in FORMATS {
            let mut b = fill("PTNF", "1", "2", 0.1);
            set(&mut b, PART, f::DELAY, seconds);
            let mut b = b.reopened(format);
            b.tick_ms = tick;
            let measured = delay(&mut b, seconds + 5.0, |b| b.kpa_in(TANK) > 5.0);
            near(
                &format!("{seconds} s"),
                measured,
                seconds,
                0.05 + 2.0 * tick as f64 / 1000.0,
            );
        }
    }
    let table = [THIN, (50.0, 0.4, 400.0, 1.2556), WIDE];
    for (flow, litres, kpa, expected) in table {
        let mut b = fill("PTNF", "1", "2", litres);
        set(&mut b, PART, f::DELAY, 0.1);
        set(&mut b, PART, NOMINAL_FLOW, flow);
        takes(&format!("PTNF {flow}"), &b, kpa, expected + 0.1);
    }
    // Faltando o ar a meio, recomeça do zero; e sem ele a saída descarrega pela via 3.
    let mut b = Bench::new(1);
    fluid(&mut b, "PTNF", PART, (300, 300));
    let button = pulses(&mut b, "1", 1);
    fluid(&mut b, "ADEP1", TANK, (600, 60));
    pipe(&mut b, (PART, "2"), (TANK, "1"), 210);
    set(&mut b, TANK, "volume", 0.1);
    b.press(&button);
    b.run_ms(2000);
    assert_eq!(reading(&b), "2,0 de 3,0 s");
    b.release(&button);
    b.run_ms(1000);
    b.press(&button);
    b.run_ms(2500);
    near("recomeçou", b.kpa_in(TANK), 0.0, 0.0);
    b.run_ms(3000);
    near("abriu", b.kpa_in(TANK), 600.0, 2.0);
    b.release(&button);
    b.run_ms(3000);
    near("descarregou", b.kpa_in(TANK), 0.0, 1.0);
}

/// FS065. Passa 1 → 2 até o ar no piloto 10 durar o tempo pedido.
#[test]
fn temporizador_na() {
    let build = |litres| {
        let mut b = fill("PTNA", "1", "2", litres);
        let button = pulses(&mut b, "10", 0);
        (b, button)
    };
    let table = [THIN, (50.0, 0.4, 400.0, 1.2556), WIDE];
    timed("PTNA", NOMINAL_FLOW, &table, |l| fill("PTNA", "1", "2", l));
    for (seconds, tick) in DELAYS {
        for format in FORMATS {
            let (mut b, button) = build(0.1);
            set(&mut b, PART, f::DELAY, seconds);
            let mut b = b.reopened(format);
            b.tick_ms = tick;
            b.run_ms(2000);
            near("aberto", b.kpa_in(TANK), 600.0, 2.0);
            b.press(&button);
            let measured = delay(&mut b, seconds + 5.0, |b| b.kpa_in(TANK) < 595.0);
            near(
                &format!("{seconds} s"),
                measured,
                seconds,
                0.1 + 2.0 * tick as f64 / 1000.0,
            );
            b.run_ms(3000);
            near("fechado", b.kpa_in(TANK), 0.0, 1.0);
            b.release(&button);
            b.run_ms(3000);
            near("voltou", b.kpa_in(TANK), 600.0, 2.0);
        }
    }
    let (mut b, button) = build(0.1);
    b.run_ms(2000);
    b.press(&button);
    b.run_ms(2000);
    b.release(&button);
    b.run_ms(1000);
    b.press(&button);
    b.run_ms(2500);
    near("recomeçou", b.kpa_in(TANK), 600.0, 2.0);
    b.run_ms(3000);
    near("fechou", b.kpa_in(TANK), 0.0, 1.0);
}

/// FS066. Alimentado a baixa pressão, só dá sinal com um objeto a tapar o jato.
#[test]
fn sensor_de_anel() {
    let build = |kpa: f64, there: bool| {
        let mut b = rig("PANE", &[("1", Air(kpa)), ("2", Out(0.1, 0.0))]);
        b.change(
            PART,
            Change::Param(f::OCCUPIED, u8::from(there).to_string()),
        );
        b
    };
    // O jato de 10 l/min contra o anel de 100, livre, ou de 1, tapado.
    for (supply, free, blocked) in [
        (10.0, 0.10, 9.91),
        (100.0, 1.27, 99.36),
        (150.0, 2.12, 149.15),
    ] {
        for format in FORMATS {
            for (there, expected) in [(false, free), (true, blocked)] {
                let mut b = build(supply, there).reopened(format);
                b.run_ms(5000);
                near(
                    &format!("{supply} kPa"),
                    b.gauge_at(PART, "2"),
                    expected,
                    0.2,
                );
                assert_eq!(b.active(PART), there);
                looks(&b, u64::from(there));
                // Com o rato põe-se e tira-se o objeto.
                b.press(PART);
                b.release(PART);
                b.run_ms(8000);
                let other = if there { free } else { blocked };
                near("ao contrário", b.gauge_at(PART, "2"), other, 0.2);
            }
        }
    }
    let mut b = build(0.0, true);
    b.run_ms(2000);
    near("sem alimentação", b.gauge_at(PART, "2"), 0.0, 0.0);
    at_any_speed("PANE", 500, || build(100.0, true));
    // O sinal é fraco: chega a um amplificador, que dá o ar todo.
    let mut b = build(20.0, false);
    fluid(&mut b, "AAMP", "2V1", (60, 300));
    fluid(&mut b, "PPE1", "8Z1", (30, 480));
    fluid(&mut b, "ADEP1", "8Z2", (30, 60));
    pipe(&mut b, ("8Z1", "1"), ("2V1", "1.1"), 420);
    pipe(&mut b, ("8Z2", "1"), ("2V1", "2.1"), 180);
    pipe(&mut b, (TANK, "1"), ("2V1", "12.1"), 192);
    b.run_ms(3000);
    near("sem objeto", b.kpa_in("8Z2"), 0.0, 1.0);
    b.press(PART);
    b.release(PART);
    b.run_ms(4000);
    near("com objeto", b.kpa_in("8Z2"), 600.0, 2.0);
}
