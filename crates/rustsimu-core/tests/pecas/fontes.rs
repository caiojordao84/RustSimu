//! Fontes e ligações elétricas, geradores e a folha de prova.

use super::ensaio::{set, write_proof, FORMATS};
use crate::comum::bancada::{near, Bench, LAMP};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::{ProjectPage, SchematicItem};
use rustsimu_core::sim::solver::values::{Element, Meter, Terminals};
use rustsimu_core::symbols::find_symbol_ref;

pub(super) fn join(b: &mut Bench, a: (&str, usize), z: (&str, usize)) {
    let point = |(tag, i): (&str, usize)| {
        let it = b.pages[0]
            .doc
            .items
            .iter()
            .find(|it| it.tag == tag)
            .unwrap();
        find_symbol_ref(it.tipo).unwrap().world_pins(it)[i].2
    };
    let (x, y) = point(a);
    let (u, v) = point(z);
    let doc = b.doc(0);
    for ((x, y), (u, v)) in [((x, y), (x, v)), ((x, v), (u, v))] {
        if (x, y) != (u, v) {
            let id = doc.next_id();
            doc.items
                .push(SchematicItem::new_wire(id, 4000, x, y, u, v));
        }
    }
}

pub(super) fn bipolar(tipo: i32) -> Bench {
    let mut b = Bench::new(1);
    let vertical = matches!(tipo, 3032 | 3035);
    b.native(tipo, "-G1", (96, 72));
    if vertical {
        b.native(LAMP, "-H1", (156, 72));
        join(&mut b, ("-G1", 0), ("-H1", 0));
        join(&mut b, ("-G1", 1), ("-H1", 1));
    } else {
        b.native(LAMP, "-H1", (96, 120));
        join(&mut b, ("-G1", 0), ("-H1", 0));
        join(&mut b, ("-G1", 1), ("-H1", 1));
    }
    b
}

fn sample(b: &mut Bench, seconds: f64) -> f64 {
    let id = b.id_of("-H1").1;
    let branch = Terminals { id, from: 0, to: 1 };
    let read = Meter::default()
        .measure(b.doc(0), &[(branch, Element::Resistor(100.))], seconds)
        .unwrap()[0];
    near(
        "corrente na lâmpada de ensaio",
        read.amps,
        read.volts / 100.,
        1e-9,
    );
    read.volts
}

#[test]
fn fonte_constante() {
    for (fault, setting, expected) in [
        (false, 0., 0.),
        (false, 12., 12.),
        (false, 400., 400.),
        (true, 0., 0.),
        (true, 17., 17.),
        (true, 400., 400.),
    ] {
        let mut b = bipolar(3021);
        if fault {
            b.change("-G1", Change::Fault("wrong_voltage", true));
        }
        set(
            &mut b,
            "-G1",
            if fault { "fault_volts" } else { "volts" },
            setting,
        );
        for format in FORMATS {
            for ms in [10, 100, 250] {
                let mut copy = b.reopened(format);
                copy.tick_ms = ms;
                copy.run(2);
                near(format, sample(&mut copy, 0.001), expected, 1e-9);
                assert_eq!(copy.active("-H1"), expected > 0.);
            }
        }
    }
}

#[test]
fn geradores() {
    let mut pwm = bipolar(3032);
    for (duty, expected) in [(0., [0., 0.]), (50., [5., 0.]), (100., [5., 5.])] {
        set(&mut pwm, "-G1", "duty", duty);
        for (t, v) in [0.25, 0.75].into_iter().zip(expected) {
            near("PWM", sample(&mut pwm, t), v, 1e-8);
        }
    }
    for tipo in [3035, 3036] {
        let mut b = bipolar(tipo);
        for (wave, expected) in [
            ("sine", [5., 0., -5.]),
            ("square", [5., -5., -5.]),
            ("triangle", [0., 5., 0.]),
            ("dc", [5., 5., 5.]),
            ("profile", [0., 5., 0.]),
        ] {
            b.change("-G1", Change::Param("wave", wave.into()));
            for (t, v) in [0.25, 0.5, 0.75].into_iter().zip(expected) {
                near(wave, sample(&mut b, t), v, 1e-8);
            }
        }
        set(&mut b, "-G1", "offset", 2.);
        set(&mut b, "-G1", "high", 4.);
        near("limite", sample(&mut b, 0.5), 4., 1e-8);
    }
}

pub(super) fn plug() -> Bench {
    let mut b = Bench::new(1);
    b.native(3000, "-V1", (96, 54));
    b.native(3001, "-N1", (108, 54));
    b.native(3002, "-PE1", (102, 36));
    b.native(3030, "-X1", (96, 96));
    b.native(LAMP, "-H1", (96, 150));
    for (a, z) in [
        (("-V1", 0), ("-X1", 0)),
        (("-PE1", 0), ("-X1", 1)),
        (("-N1", 0), ("-X1", 2)),
        (("-X1", 3), ("-H1", 0)),
        (("-X1", 5), ("-H1", 1)),
    ] {
        join(&mut b, a, z);
    }
    b
}

#[test]
fn encaixe() {
    let mut b = plug();
    b.run(1);
    assert!(b.active("-H1"));
    b.press("-X1");
    b.run(1);
    assert!(!b.active("-H1"));
    b.press("-X1");
    b.run(1);
    assert!(b.active("-H1"));
    b.change("-X1", Change::Fault("open", true));
    b.run(1);
    assert!(!b.active("-H1"));
}

fn proof() -> Vec<ProjectPage> {
    let mut failed = bipolar(3021);
    failed.change("-G1", Change::Fault("wrong_voltage", true));
    let mut socket = plug();
    let x = socket
        .doc(0)
        .items
        .iter_mut()
        .find(|it| it.tipo == 3030)
        .unwrap();
    *x = find_symbol_ref(3020)
        .unwrap()
        .instantiate(x.id, x.x1, x.y1, 0);
    x.tag = "-X1".into();
    let mut pages = Vec::new();
    for (name, mut b) in [
        ("FS259 · 12 V", bipolar(3021)),
        ("FS259 · falha de tensão", failed),
        ("FS271 · ligar e desligar em X1", plug()),
        ("FS274 · PWM a 1 Hz", bipolar(3032)),
        ("FS410 · senoide", bipolar(3035)),
        ("FS411 · gerador compacto", bipolar(3036)),
        ("FS260 e FS262 · potencial e massa", reference(3022, 3024)),
        ("FS261 · potencial ou borne", reference(3023, 3024)),
        ("FS263 · alternador", reference(3025, 3001)),
        ("FS264 · painel de bornes", panel()),
        ("FS265 · fonte CA/CC", converter(true)),
        ("FS266 · L1 e neutro", reference(3027, 3001)),
        ("FS267 · L2 e neutro", reference(3028, 3001)),
        ("FS268 · L3 e neutro", reference(3029, 3001)),
        ("FS273 · conversor CC/CC", converter(false)),
        ("FS408 e FS409 · 24 V", reference(3034, 3033)),
        ("FS413 a FS415 · derivação", junction()),
        ("FS416 · tomada com proteção", socket),
    ] {
        let id = pages.len() + 1;
        let mut doc = b.pages.remove(0).doc;
        let block = &mut doc.title_block;
        block.title = "Fontes e ligações elétricas".into();
        block.subtitle = name.into();
        block.file_ref = "Prova fontes elétricas.toml".into();
        block.drawn_date.clear();
        block.checked_date.clear();
        block.checked_by.clear();
        rustsimu_core::editing::place_shape(
            &mut doc,
            rustsimu_core::text::i18n::AppLanguage::Pt,
            rustsimu_core::editing::Shape::TextField,
            (42, 9),
            (270, 21),
        );
        doc.items.last_mut().unwrap().trailing_str = name.into();
        pages.push(ProjectPage::new(id, name, doc));
    }
    rustsimu_core::model::title_block::stamp(&mut pages, Some("Prova fontes elétricas.toml"));
    pages
}

#[test]
fn os_sinais_da_folha() {
    let project = Bench::of(proof());
    let lamps = |b: &Bench| {
        b.pages
            .iter()
            .map(|p| {
                let lamp = p.doc.items.iter().find(|i| i.tipo == LAMP).unwrap();
                p.doc.sim.get(lamp.id).active
            })
            .collect::<Vec<_>>()
    };
    for format in FORMATS {
        for ms in [10, 50, 250] {
            let mut b = project.reopened(format);
            b.tick_ms = ms;
            assert_eq!(b.pages.len(), project.pages.len(), "{format}");
            for expected in [
                [true, false, true, true, true, true],
                [true, false, true, false, false, false],
            ] {
                b.run((250 / ms) as usize);
                let actual = lamps(&b);
                assert_eq!(&actual[..6], &expected, "{format} {ms} ms");
                assert!(
                    actual[6..].iter().all(|on| *on),
                    "{format} {ms} ms {actual:?}"
                );
            }
        }
    }
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_de_prova() {
    write_proof("fontes elétricas", &proof());
}

pub(super) fn reference(tipo: i32, ground: i32) -> Bench {
    let mut b = Bench::new(1);
    b.native(tipo, "-G1", (96, 48));
    b.native(LAMP, "-H1", (96, 108));
    b.native(ground, "-V1", (96, 162));
    join(&mut b, ("-G1", usize::from(tipo == 3023)), ("-H1", 0));
    join(&mut b, ("-H1", 1), ("-V1", 0));
    b
}

#[test]
fn potenciais_e_massa() {
    for (tipo, start) in [(3022, 5.), (3033, 0.), (3034, 24.)] {
        let mut b = reference(tipo, 3024);
        for v in [-400., start, 400.] {
            set(&mut b, "-G1", "volts", v);
            for format in FORMATS {
                let mut copy = b.reopened(format);
                for ms in [10, 100, 250] {
                    copy.tick_ms = ms;
                    copy.run(1);
                    near(format, sample(&mut copy, 0.001), v, 1e-10);
                }
            }
        }
    }
    let mut b = reference(3023, 3024);
    b.run(1);
    near("ligado", sample(&mut b, 0.001), 12., 1e-10);
    for key in ["supply", "enabled"] {
        b.change("-G1", Change::Param(key, "0".into()));
        b.run(1);
        near(key, sample(&mut b, 0.001), 0., 1e-10);
        b.change("-G1", Change::Param(key, "1".into()));
    }
    b.change("-G1", Change::Fault("wrong_voltage", true));
    set(&mut b, "-G1", "fault_volts", 23.);
    near("falha", sample(&mut b, 0.001), 23., 1e-10);
}

#[test]
fn fases() {
    for (tipo, peak) in [(3025, 7.), (3027, 230.), (3028, -115.), (3029, -115.)] {
        let mut b = reference(tipo, 3001);
        b.run(1);
        near("5 ms", sample(&mut b, 0.005), peak * 2_f64.sqrt(), 1e-8);
        set(&mut b, "-G1", "rms", 0.);
        near("sem tensão", sample(&mut b, 0.005), 0., 1e-9);
        set(&mut b, "-G1", "rms", 400.);
        set(&mut b, "-G1", "hz", 100.);
        if tipo != 3025 {
            set(&mut b, "-G1", "phase", 360.);
        }
        near("2,5 ms", sample(&mut b, 0.0025), 400. * 2_f64.sqrt(), 1e-8);
    }
}

pub(super) fn converter(ac: bool) -> Bench {
    let mut b = Bench::new(1);
    b.native(if ac { 3027 } else { 3034 }, "-V1", (96, 42));
    b.native(if ac { 3001 } else { 3033 }, "-V2", (102, 42));
    b.native(if ac { 3014 } else { 3031 }, "-G1", (96, 90));
    b.native(LAMP, "-H1", (96, 144));
    join(&mut b, ("-V1", 0), ("-G1", 0));
    join(&mut b, ("-V2", 0), ("-G1", 1));
    let out = if ac { 3 } else { 2 };
    join(&mut b, ("-G1", out), ("-H1", 0));
    join(&mut b, ("-G1", out + 1), ("-H1", 1));
    b
}

#[test]
fn conversao() {
    for (ac, output) in [(false, 5.), (true, 12.)] {
        let mut b = converter(ac);
        b.run(1);
        assert!(b.active("-H1"));
        near("saída", sample(&mut b, 0.001), output, 1e-9);
        if ac {
            for (key, value) in [("min_hz", 51.), ("min_rms", 231.)] {
                set(&mut b, "-G1", key, value);
                b.run(1);
                assert!(!b.active("-H1"));
                set(&mut b, "-G1", key, 10.);
            }
        }
        set(&mut b, "-G1", "volts", 400.);
        b.run(1);
        near("máximo", sample(&mut b, 0.001), 400., 1e-8);
        set(&mut b, "-V1", if ac { "rms" } else { "volts" }, 0.);
        b.run(1);
        assert!(!b.active("-H1"));
        near("sem alimentação", sample(&mut b, 0.001), 0., 1e-9);
    }
}

#[test]
fn avarias_da_tomada() {
    let mut b = plug();
    b.change("-X1", Change::Fault("changed", true));
    for r in [0.001, 100., 1e8] {
        set(&mut b, "-X1", "fault_ohms", r);
        b.run(1);
        near(
            "divisor",
            sample(&mut b, 0.005),
            230. * 2_f64.sqrt() * 100. / (100. + 2. * r),
            1e-6,
        );
    }
    b.change("-X1", Change::Fault("grounded", true));
    b.run(1);
    assert!(!b.active("-H1"));
}

fn panel() -> Bench {
    let mut b = Bench::new(1);
    b.native(3034, "-V1", (96, 42));
    b.native(3033, "-V2", (114, 42));
    b.native(3026, "-X1", (96, 90));
    b.native(LAMP, "-H1", (96, 138));
    for (a, z) in [
        (("-V1", 0), ("-X1", 0)),
        (("-V2", 0), ("-X1", 3)),
        (("-X1", 4), ("-H1", 0)),
        (("-X1", 7), ("-H1", 1)),
    ] {
        join(&mut b, a, z);
    }
    b
}

fn junction() -> Bench {
    let mut b = Bench::new(1);
    b.native(3034, "-V1", (96, 42));
    b.native(3037, "-X1", (96, 78));
    b.native(LAMP, "-H1", (96, 114));
    b.native(LAMP, "-H2", (156, 114));
    b.native(3033, "-V2", (96, 174));
    join(&mut b, ("-V1", 0), ("-H1", 0));
    join(&mut b, ("-H2", 0), ("-X1", 0));
    join(&mut b, ("-H1", 1), ("-V2", 0));
    join(&mut b, ("-H2", 1), ("-V2", 0));
    b
}

#[test]
fn painel_e_derivacao() {
    for format in FORMATS {
        for ms in [10, 100, 250] {
            for (circuit, second) in [(panel(), false), (junction(), true)] {
                let mut b = circuit.reopened(format);
                b.tick_ms = ms;
                b.run(2);
                assert!(b.active("-H1"), "{format}");
                if second {
                    assert!(b.active("-H2"), "{format}");
                }
                near(format, sample(&mut b, 0.001), 24., 1e-8);
                set(&mut b, "-V1", "volts", 0.);
                b.run(1);
                assert!(!b.active("-H1"));
                if second {
                    assert!(!b.active("-H2"));
                }
            }
        }
    }
}

#[test]
fn a_fonte_antiga_conserva_os_24_v() {
    let mut b = converter(true);
    let source = b
        .doc(0)
        .items
        .iter_mut()
        .find(|it| it.tipo == 3014)
        .unwrap();
    source.value = "24VCC".into();
    b.run(1);
    near("fonte antiga", sample(&mut b, 0.001), 24., 1e-8);
    set(&mut b, "-G1", "volts", 12.);
    near("ajuste", sample(&mut b, 0.001), 12., 1e-8);
}

#[test]
fn fontes_incompativeis_no_mesmo_no() {
    use rustsimu_core::sim::solver::values::Error;
    let mut b = reference(3034, 3024);
    b.native(3000, "-L1", (150, 48));
    join(&mut b, ("-L1", 0), ("-G1", 0));
    let branch = Terminals {
        id: b.id_of("-H1").1,
        from: 0,
        to: 1,
    };
    let result = Meter::default().measure(b.doc(0), &[(branch, Element::Resistor(100.))], 0.001);
    assert!(matches!(result, Err(Error::Conflict)));
}

#[test]
fn extremos_dos_geradores() {
    for tipo in [3032, 3035, 3036] {
        let mut b = bipolar(tipo);
        let max = if tipo == 3032 { 10_000. } else { 100_000. };
        for (freq, amp) in [(0.01, 400.), (1., 5.), (max, 0.), (max, 400.)] {
            set(&mut b, "-G1", "hz", freq);
            set(&mut b, "-G1", "amplitude", amp);
            for format in FORMATS {
                let mut copy = b.reopened(format);
                for ms in [10, 50, 250] {
                    copy.tick_ms = ms;
                    copy.run(1);
                    near(format, sample(&mut copy, 0.25 / freq), amp, 1e-8);
                    let trough = if tipo == 3032 { 0. } else { -amp };
                    near(format, sample(&mut copy, 0.75 / freq), trough, 1e-8);
                }
            }
        }
        if tipo != 3032 {
            for (offset, low, high, expected) in [
                (-400., -400., 400., -400.),
                (400., -400., 400., 400.),
                (0., 400., 400., 400.),
                (0., -400., -400., -400.),
            ] {
                for (key, value) in [("low", low), ("high", high), ("offset", offset)] {
                    set(&mut b, "-G1", key, value);
                }
                near("limites", sample(&mut b, 1. / max), expected, 1e-8);
            }
        }
    }
}

#[test]
fn limites_das_fases_e_conversores() {
    for tipo in [3025, 3027, 3028, 3029] {
        let mut b = reference(tipo, 3001);
        let range = if tipo == 3025 {
            [0.01, 1000.]
        } else {
            [1., 100.]
        };
        for hz in range {
            set(&mut b, "-G1", "hz", hz);
            set(&mut b, "-G1", "rms", 400.);
            if tipo != 3025 {
                set(&mut b, "-G1", "phase", if hz == 1. { 0. } else { 360. });
            }
            for format in FORMATS {
                let mut copy = b.reopened(format);
                for ms in [10, 50, 250] {
                    copy.tick_ms = ms;
                    copy.run(1);
                    near(
                        format,
                        sample(&mut copy, 0.25 / hz),
                        400. * 2_f64.sqrt(),
                        1e-8,
                    );
                    near(
                        format,
                        sample(&mut copy, 0.75 / hz),
                        -400. * 2_f64.sqrt(),
                        1e-8,
                    );
                }
            }
        }
    }
    for format in FORMATS {
        for ms in [10, 50, 250] {
            for ac in [true, false] {
                let mut b = converter(ac).reopened(format);
                b.tick_ms = ms;
                if ac {
                    for (rms, hz, on) in [(400., 10., false), (10., 100., false), (10., 10., true)]
                    {
                        set(&mut b, "-G1", "min_rms", rms);
                        set(&mut b, "-G1", "min_hz", hz);
                        b.run(1);
                        assert_eq!(b.active("-H1"), on);
                    }
                }
                for v in [if ac { 0. } else { 0.1 }, 400.] {
                    set(&mut b, "-G1", "volts", v);
                    b.run(1);
                    near(format, sample(&mut b, 0.001), v, 1e-8);
                }
            }
        }
    }
}

#[test]
fn ligacoes_e_protecao() {
    use rustsimu_core::model::Potential;
    for format in FORMATS {
        for ms in [10, 50, 250] {
            let mut b = plug().reopened(format);
            b.tick_ms = ms;
            b.run(1);
            assert_eq!(b.supply_at("-PE1", "PE"), Potential::PE);
            assert_eq!(b.supply_at("-N1", "N"), Potential::N);
            b.press("-X1");
            b.run(1);
            assert!(!b.active("-H1"));
            b.press("-X1");
            b.run(1);
            assert!(b.active("-H1"));
            let mut b = reference(3023, 3024).reopened(format);
            b.tick_ms = ms;
            for fault in [true, false] {
                b.change("-G1", Change::Fault("wrong_voltage", fault));
                for v in [0., 12., 400.] {
                    set(
                        &mut b,
                        "-G1",
                        if fault { "fault_volts" } else { "volts" },
                        v,
                    );
                    b.run(1);
                    near(format, sample(&mut b, 0.001), v, 1e-8);
                }
            }
        }
    }
}
