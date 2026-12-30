//! As reguladoras de pressão, os compensadores e os pressostatos de ar (FS067 a FS078).
//!
//! Os tempos vêm de uma conta feita à parte: a mesma cadeia de resistências (ISO 6358) e volumes,
//! integrada em passos de 1 µs. Cada linha das tabelas guarda-se e reabre-se antes de se medir.

use crate::comum::bancada::{near, Bench, CONTACT_NO, LAMP};
use crate::ensaio::{
    at_any_speed, end_of, fluid, never_fills, pipe, regulate, rig, set, settles, takes, timed, End,
    FORMATS, PART, TANK,
};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::SchematicItem;
use rustsimu_core::sim::commands::{is_drive_part, readings};
use rustsimu_core::symbols::params::air::NOMINAL_FLOW;
use rustsimu_core::symbols::params::flow as f;
use rustsimu_core::symbols::params::supply::{PRESSURE, REGULATOR_FLOW};
use rustsimu_core::text::i18n::AppLanguage;
use End::{Air, Out, Tank};

fn reading(b: &Bench) -> String {
    let all = readings(AppLanguage::PtPt, &b.pages[0].doc, 100);
    let found = all.into_iter().find(|r| r.tag == PART);
    found.expect("leitura da peça").value
}

fn regulated(class: &str, supply: f64, litres: f64, start: f64) -> Bench {
    rig(class, &[("1", Air(supply)), ("2", Out(litres, start))])
}

/// Se a peça tem a janela com que se regula em marcha.
fn adjustable(b: &Bench) -> bool {
    let (_, id) = b.id_of(PART);
    let items = &b.pages[0].doc.items;
    is_drive_part(items.iter().find(|i| i.id == id).unwrap())
}

/// O que todas as reguladoras cumprem.
fn regulator(class: &str) {
    let build = |litres: f64| regulated(class, 600.0, litres, 0.0);
    // O menor da entrada e do ajuste, e o que está à saída não passa para a entrada.
    for (supply, wanted, out) in [
        (2000.0, 0.0, 0.0),
        (2000.0, 0.4, 400.0),
        (2000.0, 2.0, 2000.0),
        (300.0, 0.4, 300.0),
        (0.0, 0.4, 0.0),
    ] {
        let mut b = regulated(class, supply, 0.4, 0.0);
        set(&mut b, PART, PRESSURE, wanted);
        settles(&format!("{class} {supply} para {wanted}"), &b, out);
    }
    let table = [
        (0.01, 1.0, 300.0, 0.3770),
        (0.05, 1.0, 300.0, 0.3770),
        (1.0, 1.0, 200.0, 0.8550),
    ];
    timed(class, f::PRESSURE_BAND, &table, build);
    let table = [
        (0.1, 0.001, 50.0, 2.0013),
        (300.0, 1.0, 300.0, 0.3770),
        (5000.0, 20.0, 200.0, 0.4892),
    ];
    timed(class, REGULATOR_FLOW, &table, build);
    holds_the_pressure(class);
    at_any_speed(class, 300, || build(1.0));

    let mut b = build(5.0);
    b.run_ms(100);
    assert_eq!(state(&b), 0, "{class} a encher");
    b.run_ms(8000);
    assert_eq!(state(&b), 1, "{class} fechada");
    assert_eq!(reading(&b), "0,40 MPa");
}

/// O desenho que se vê, sem o ponteiro do manómetro.
fn state(b: &Bench) -> u64 {
    b.stroke(PART) & 1
}

/// Com o consumo a mudar, a pressão da saída fica onde o caudal da mola iguala o que sai.
fn holds_the_pressure(class: &str) {
    let mut b = regulated(class, 600.0, 0.4, 0.0);
    // A válvula abre para uma via 2 solta: o caudal nominal dela é o consumo.
    fluid(&mut b, "PVWM1", "8S1", (900, 200));
    pipe(&mut b, (TANK, "1"), ("8S1", "1"), 228);
    b.run_ms(3000);
    near("sem consumo", b.kpa_in(TANK), 400.0, 2.0);
    for (consumption, held) in [
        (50.0, 392.82),
        (100.0, 386.0),
        (200.0, 373.28),
        (50.0, 392.82),
    ] {
        set(&mut b, "8S1", NOMINAL_FLOW, consumption);
        b.press("8S1");
        b.run_ms(3000);
        let case = format!("{class} com {consumption} l/min");
        near(&case, b.kpa_in(TANK), held, 1.5);
        b.release("8S1");
        b.run_ms(3000);
        near("outra vez parada", b.kpa_in(TANK), 400.0, 2.0);
    }
}

/// Só com duas vias, o que há a mais na saída não tem por onde sair.
fn two_ways(class: &str) {
    regulator(class);
    let b = regulated(class, 600.0, 1.0, 700.0);
    settles(&format!("{class} não alivia"), &b, 700.0 / 1.01);
}

/// Com a via 3, a pressão a mais sai por ela.
fn three_ways(class: &str) {
    regulator(class);
    let above = |litres| regulated(class, 600.0, litres, 700.0);
    settles(&format!("{class} alivia"), &above(1.0), 400.0);
    let table = [
        (0.01, 1.0, 450.0, 0.3140),
        (0.05, 1.0, 450.0, 0.3140),
        (1.0, 1.0, 600.0, 0.4414),
    ];
    timed(class, f::PRESSURE_BAND, &table, above);
    let table = [(300.0, 1.0, 450.0, 0.3140), (5000.0, 20.0, 500.0, 0.4245)];
    timed(class, REGULATOR_FLOW, &table, above);
    let mut b = regulated(class, 600.0, 0.01, 1500.0);
    set(&mut b, PART, REGULATOR_FLOW, 0.1);
    b.tick_ms = 50;
    b.run_ms(17_700);
    near("alívio mínimo", b.kpa_in(TANK), 500.0, 5.0);
    let mut b = above(5.0);
    b.run_ms(200);
    assert_eq!(b.stroke(PART), 2, "{class} a aliviar");
}

/// Com o parafuso, a referência muda enquanto trabalha; numa fixa não há janela.
fn by_hand(class: &str, vents: bool) {
    let mut b = regulated(class, 600.0, 0.4, 0.0);
    assert!(adjustable(&b), "{class} regula-se em marcha");
    b.run_ms(3000);
    for wanted in [0.55, 0.25, 0.505] {
        let before = b.kpa_in(TANK);
        regulate(&mut b, wanted);
        b.run_ms(4000);
        let expected = if vents {
            wanted * 1000.0
        } else {
            before.max(wanted * 1000.0)
        };
        near(
            &format!("{class} a {wanted} MPa"),
            b.kpa_in(TANK),
            expected,
            2.0,
        );
    }
}

fn fixed(class: &str) {
    assert!(!adjustable(&regulated(class, 600.0, 0.4, 0.0)), "{class}");
}

/// FS067.
#[test]
fn reguladora_de_duas_vias_fixa() {
    two_ways("PVR2F");
    fixed("PVR2F");
}

/// FS068.
#[test]
fn reguladora_de_duas_vias() {
    two_ways("PVR2");
    by_hand("PVR2", false);
}

/// FS069. O manómetro mostra a pressão da saída, e não a do ajuste.
#[test]
fn reguladora_com_manometro() {
    two_ways("PVRM");
    by_hand("PVRM", false);
    for (supply, shown) in [(0.0, "0,00 MPa"), (300.0, "0,30 MPa"), (600.0, "0,40 MPa")] {
        let mut b = regulated("PVRM", supply, 0.4, 0.0);
        b.run_ms(4000);
        assert_eq!(reading(&b), shown);
    }
}

/// FS070.
#[test]
fn reguladora_de_tres_vias_fixa() {
    three_ways("PVR3F");
    fixed("PVR3F");
}

/// FS071.
#[test]
fn reguladora_de_tres_vias() {
    three_ways("PVP1");
    by_hand("PVP1", true);
}

/// Um compensador com 6 bar na via 1 e estas pressões nas pilotagens 3 e 4, que já lá estão
/// quando o ar chega.
fn piloted(class: &str, against: f64, with: f64, litres: f64) -> Bench {
    let ends = [
        ("1", Air(600.0)),
        ("2", Out(litres, 0.0)),
        ("3", Tank(1000.0, against)),
        ("4", Tank(1000.0, with)),
    ];
    rig(class, &ends)
}

/// O que conta é a diferença entre as vias 3 e 4: abaixo do ajuste fica aberto o de fecho, e acima
/// dele o de abertura.
fn compensator(class: &str, opens: bool) {
    // Quanto se passa do ajuste para o lado que abre.
    let side = if opens { 1.0 } else { -1.0 };
    // `(ajuste, contra, a favor, passa)`: nos dois extremos e no inicial, de um lado e do outro.
    for (wanted, against, with, above) in [
        (0.0, 100.0, 0.0, true),
        (0.0, 0.0, 100.0, false),
        (0.4, 500.0, 0.0, true),
        (0.4, 300.0, 0.0, false),
        (0.4, 700.0, 200.0, true),
        (0.4, 500.0, 200.0, false),
        (2.0, 1900.0, 0.0, false),
    ] {
        let mut b = piloted(class, against, with, 0.4);
        set(&mut b, PART, f::NOMINAL_PRESSURE, wanted);
        let out = if above == opens { 600.0 } else { 0.0 };
        settles(&format!("{class} {wanted}: {against} e {with}"), &b, out);
        b.run_ms(2000);
        assert_eq!(b.stroke(PART), u64::from(above), "{class} {wanted}");
    }
    // A meio da faixa passa metade, e a um décimo dela um décimo dos 300 l/min.
    for (band, beyond, litres, expected) in [
        (0.01, 5.0, 1.0, 1.0320),
        (0.05, 25.0, 1.0, 1.0320),
        (1.0, 100.0, 0.4, 2.0903),
    ] {
        let mut b = piloted(class, 400.0 + side * beyond, 0.0, litres);
        set(&mut b, PART, f::PRESSURE_BAND, band);
        takes(&format!("{class}, faixa {band}"), &b, 400.0, expected);
    }
    let open = 400.0 + side * 200.0;
    let table = [
        (0.1, 0.001, 50.0, 2.0013),
        (300.0, 2.0, 400.0, 1.0277),
        (5000.0, 20.0, 400.0, 0.9699),
    ];
    timed(class, NOMINAL_FLOW, &table, |l| {
        piloted(class, open, 0.0, l)
    });
    at_any_speed(class, 500, || piloted(class, open, 0.0, 2.0));
    never_fills(class, &{
        let mut b = piloted(class, open, 0.0, 0.4);
        set(&mut b, &end_of("1"), PRESSURE, 0.0);
        b
    });
}

/// A referência muda-se em marcha: com 4 bar a mais numa via, passa de aberto a fechado.
fn compensator_by_hand(class: &str, opens: bool) {
    let mut b = piloted(class, 400.0, 0.0, 0.4);
    assert!(adjustable(&b));
    let (shut, open) = if opens { (0.5, 0.3) } else { (0.3, 0.5) };
    regulate(&mut b, shut);
    b.run_ms(3000);
    near("fechado", b.kpa_in(TANK), 0.0, 2.0);
    regulate(&mut b, open);
    b.run_ms(3000);
    near("aberto", b.kpa_in(TANK), 600.0, 2.0);
}

/// Com a via 3 na saída, segura-a no ajuste, como uma reguladora.
fn holds_its_outlet(class: &str) {
    for (supply, out) in [(300.0, 300.0), (600.0, 400.0), (1000.0, 400.0)] {
        let mut b = regulated(class, supply, 0.4, 0.0);
        pipe(&mut b, (PART, "3"), (PART, "2"), 210);
        settles(&format!("{class} como reguladora, {supply}"), &b, out);
    }
}

/// Com a via 3 na entrada, só deixa passar depois de ela chegar ao ajuste, como uma de sequência.
fn waits_for_its_inlet(class: &str) {
    for (supply, passes) in [(300.0, false), (395.0, false), (600.0, true)] {
        let mut b = regulated(class, supply, 0.4, 0.0);
        pipe(&mut b, (PART, "3"), (PART, "1"), 420);
        let out = if passes { supply } else { 0.0 };
        settles(&format!("{class} de sequência, {supply}"), &b, out);
    }
}

/// FS072.
#[test]
fn compensador_de_fecho_fixo() {
    compensator("PCOF", false);
    holds_its_outlet("PCOF");
    fixed("PCOF");
}

/// FS073.
#[test]
fn compensador_de_fecho() {
    compensator("PCOFV", false);
    holds_its_outlet("PCOFV");
    compensator_by_hand("PCOFV", false);
}

/// FS074.
#[test]
fn compensador_de_abertura_fixo() {
    compensator("PCOA", true);
    waits_for_its_inlet("PCOA");
    fixed("PCOA");
}

/// FS075.
#[test]
fn compensador_de_abertura() {
    compensator("PCOAV", true);
    waits_for_its_inlet("PCOAV");
    compensator_by_hand("PCOAV", true);
}

/// Um pressostato, a fonte dele, e uma lâmpada em cada contacto: o da peça e um auxiliar com a
/// mesma TAG.
fn switched(class: &str, contact: [&str; 2]) -> Bench {
    let mut b = rig(class, &[("1", Air(0.0))]);
    b.branch(1200, (CONTACT_NO, PART), (LAMP, "8H1"));
    b.native(3008, "8G1", (1500, 240));
    b.native(LAMP, "8H2", (1560, 240));
    b.native(3009, "8G2", (1620, 240));
    let first = |b: &Bench, tag: &str, n: usize| {
        let items = &b.pages[0].doc.items;
        let item = items.iter().find(|i| i.tag == tag).unwrap();
        rustsimu_core::sim::graph::item_pin_points(item)[n]
    };
    let ends = [
        (b.port(PART, contact[0]), first(&b, "8G1", 0), 210),
        (b.port(PART, contact[1]), first(&b, "8H2", 0), 216),
        (first(&b, "8H2", 1), first(&b, "8G2", 0), 270),
    ];
    for (from, to, y) in ends {
        for (a, z) in [
            (from, (from.0, y)),
            ((from.0, y), (to.0, y)),
            ((to.0, y), to),
        ] {
            let doc = b.doc(0);
            let id = doc.next_id();
            let wire = SchematicItem::new_wire(id, 4000, a.0, a.1, z.0, z.1);
            doc.items.push(wire);
        }
    }
    b
}

/// Passa por estas pressões, uma a seguir à outra: `(kPa, fechado)`.
#[track_caller]
fn sweep(b: &Bench, port: &str, steps: &[(f64, bool)]) {
    for format in FORMATS {
        for tick in [10, 100] {
            let mut b = b.reopened(format);
            b.tick_ms = tick;
            for &(kpa, closed) in steps {
                set(&mut b, &end_of(port), PRESSURE, kpa / 1000.0);
                b.run_ms(1000);
                let case = format!("{kpa} kPa, {format}, {tick} ms");
                assert_eq!(b.active(PART), closed, "{case}");
                assert_eq!(b.active("8H1"), closed, "{case}: o da mesma TAG");
                assert_eq!(b.active("8H2"), closed, "{case}: o da peça");
            }
        }
    }
}

fn tuned(class: &str, contact: [&str; 2], at: f64, hysteresis: f64) -> Bench {
    let mut b = switched(class, contact);
    set(&mut b, PART, f::SWITCH_PRESSURE, at);
    set(&mut b, PART, f::HYSTERESIS, hysteresis);
    b
}

/// A subir fecha no ajuste; a descer abre no ajuste menos a histerese.
fn on_pressure(build: impl Fn(f64, f64) -> Bench) {
    let b = build(-0.1, 0.0);
    sweep(&b, "1", &[(-100.0, true), (0.0, true)]);
    let b = build(0.3, 0.0);
    sweep(
        &b,
        "1",
        &[(0.0, false), (297.0, false), (303.0, true), (297.0, false)],
    );
    let b = build(2.0, 0.0);
    sweep(&b, "1", &[(1997.0, false), (2000.0, true), (1997.0, false)]);
    let b = build(0.3, 0.1);
    sweep(
        &b,
        "1",
        &[
            (297.0, false),
            (303.0, true),
            (203.0, true),
            (197.0, false),
            (297.0, false),
        ],
    );
    let b = build(2.0, 1.0);
    sweep(
        &b,
        "1",
        &[
            (1997.0, false),
            (2000.0, true),
            (1003.0, true),
            (997.0, false),
        ],
    );
}

/// Ao contrário: fecha quando a pressão desce ao ajuste.
fn on_vacuum(build: impl Fn(f64, f64) -> Bench) {
    let b = build(-0.1, 0.0);
    sweep(&b, "1", &[(-97.0, false), (-100.0, true), (-97.0, false)]);
    let b = build(-0.04, 0.0);
    sweep(
        &b,
        "1",
        &[(0.0, false), (-37.0, false), (-43.0, true), (-37.0, false)],
    );
    let b = build(-0.04, 0.03);
    sweep(
        &b,
        "1",
        &[
            (-37.0, false),
            (-43.0, true),
            (-13.0, true),
            (-7.0, false),
            (-37.0, false),
        ],
    );
    let b = build(0.3, 1.0);
    sweep(
        &b,
        "1",
        &[
            (303.0, false),
            (297.0, true),
            (1297.0, true),
            (1303.0, false),
        ],
    );
}

/// Os dois são o mesmo aparelho, com o tipo trocado.
fn both_kinds(class: &str) {
    for kind in ["pressure", f::VACUUM] {
        let build = |at, hysteresis| {
            let mut b = tuned(class, ["13", "14"], at, hysteresis);
            b.change(PART, Change::Param(f::SWITCH_KIND, kind.into()));
            b
        };
        if kind == f::VACUUM {
            on_vacuum(build);
        } else {
            on_pressure(build);
        }
    }
}

/// FS076.
#[test]
fn pressostato() {
    both_kinds("PSW1");
    // Acabado de colocar, comuta a 3 bar.
    let start = switched("PSW1", ["13", "14"]);
    sweep(&start, "1", &[(297.0, false), (303.0, true)]);
    let mut b = start;
    set(&mut b, &end_of("1"), PRESSURE, 0.5);
    b.run_ms(1000);
    assert_eq!(reading(&b), "0,50 MPa, contacto fechado");
}

/// FS077.
#[test]
fn vacuostato() {
    both_kinds("PVCS");
    let start = switched("PVCS", ["13", "14"]);
    sweep(&start, "1", &[(0.0, false), (-37.0, false), (-43.0, true)]);
    // Com um gerador de vácuo em vez da fonte.
    let mut b = Bench::new(1);
    fluid(&mut b, "PVCS", PART, (300, 300));
    fluid(&mut b, "PAV1", "1Z1", (120, 300));
    fluid(&mut b, "PPE1", "0Z1", (60, 480));
    pipe(&mut b, ("0Z1", "1"), ("1Z1", "1"), 420);
    pipe(&mut b, ("1Z1", "2"), (PART, "1"), 390);
    b.run_ms(3000);
    assert!(b.active(PART), "{}", b.gauge_at(PART, "1"));
    set(&mut b, "0Z1", PRESSURE, 0.0);
    b.run_ms(3000);
    assert!(!b.active(PART), "sem ar não há vácuo");
}

/// FS078. Compara as duas vias: fecha quando a 1 passa a 2 no valor do ajuste.
#[test]
fn conversor_de_pressao() {
    let build = |at, hysteresis| tuned("PEW", ["A1", "A2"], at, hysteresis);
    // Com a via 2 solta, conta a pressão da via 1.
    on_pressure(|at, hysteresis| build(at.max(-0.1), hysteresis));
    let against = |at: f64, hysteresis: f64, other: f64| {
        let mut b = build(at, hysteresis);
        fluid(&mut b, "PPE1", "7Z1", (900, 60));
        pipe(&mut b, ("7Z1", "1"), (PART, "2"), 222);
        set(&mut b, "7Z1", PRESSURE, other / 1000.0);
        b
    };
    let b = against(0.3, 0.0, 200.0);
    sweep(
        &b,
        "1",
        &[
            (303.0, false),
            (497.0, false),
            (503.0, true),
            (497.0, false),
        ],
    );
    let b = against(0.3, 0.1, 200.0);
    sweep(&b, "1", &[(503.0, true), (403.0, true), (397.0, false)]);
    // Abaixo de zero, deixa a via 2 ir à frente até esse valor.
    let b = against(-0.5, 0.0, 1000.0);
    sweep(&b, "1", &[(497.0, false), (503.0, true)]);
    let b = against(-2.0, 0.0, 2000.0);
    sweep(&b, "1", &[(0.0, true)]);
}
