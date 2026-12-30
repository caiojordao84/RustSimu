//! Os fusíveis (FS281, os de vários polos e os seccionadores com cartucho): quanto tempo aguentam cada corrente, com cada ajuste
//! no mínimo, no valor inicial e no máximo, e só o polo que fundiu se abre.
//!
//! O tempo esperado sai da reta entre os dois pontos da ficha, em escala logarítmica.

use super::ensaio::{set, FORMATS};
use super::folha_da_rede::{ladder, part, BOTH};
use super::passivos::{close, pole, text};
use crate::comum::bancada::{near, Bench};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::config::is_fuse_switch;

const SOURCE: i32 = 3021;
const PLUG: i32 = 3022;
const GROUND: i32 = 3024;
const RESISTOR: i32 = 1050;
const TOP: i32 = 54;
const BOTTOM: i32 = 150;

/// A curva de um fusível: corrente nominal (A), segundos a 10 × e múltiplo que funde numa hora.
#[derive(Debug, Clone, Copy)]
struct Curve {
    rated: f64,
    ten: f64,
    hour: f64,
}

const MEDIUM: Curve = Curve {
    rated: 5.0,
    ten: 0.02,
    hour: 1.5,
};

impl Curve {
    /// Os segundos até fundir com `times` vezes a corrente nominal.
    fn seconds(&self, times: f64) -> f64 {
        if times > 10.0 {
            // O calor não tem tempo de sair: I²t constante.
            return self.ten * 100.0 / (times * times);
        }
        // A reta que passa por (hora, 3600 s) e por (10, `ten`).
        let along = (times / self.hour).ln() / (10.0 / self.hour).ln();
        3600.0 * (self.ten / 3600.0).powf(along)
    }

    /// As vezes a corrente nominal que fundem ao fim de `seconds`.
    fn times(&self, seconds: f64) -> f64 {
        if seconds < self.ten {
            return 10.0 * (self.ten / seconds).sqrt();
        }
        let along = (seconds / 3600.0).ln() / (self.ten / 3600.0).ln();
        self.hour * (10.0 / self.hour).powf(along)
    }
}

/// 100 V, a carga e o fusível em série.
fn fused_by(tipo: i32) -> Bench {
    let mut b = ladder(
        &[
            part(SOURCE, "-G1", "100", (72, 90), BOTH),
            part(RESISTOR, "-R1", "", (132, 66), &[TOP, 102]),
            part(tipo, "-F1", "", (132, 108), &[102, BOTTOM]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 78, 132)],
    );
    set(&mut b, "-R1", "max_watts", 1e5);
    b
}

fn fused() -> Bench {
    fused_by(5000)
}

/// Fecha a peça, se for um seccionador.
fn close_switch(b: &mut Bench) {
    let (sheet, id) = b.id_of("-F1");
    let item = b.pages[sheet].doc.items.iter().find(|i| i.id == id);
    if is_fuse_switch(item.unwrap().tipo) {
        b.press("-F1");
        b.release("-F1");
    }
}

/// Reaberto em cada formato, fechado e corrido `ms`, a três ritmos.
fn everywhere(b: &Bench, ms: u64, check: impl Fn(&str, &Bench)) {
    for format in FORMATS {
        for tick in [10, 50, 100] {
            let mut copy = b.reopened(format);
            copy.tick_ms = tick;
            close_switch(&mut copy);
            copy.run((ms / tick) as usize);
            check(&format!("{format} a {tick} ms"), &copy);
        }
    }
}

/// Escolhe a carga para passarem `amps`, com os 10 mΩ do elo.
fn load(b: &mut Bench, amps: f64) {
    set(b, "-R1", "ohms", 100.0 / amps - 0.01);
}

fn melted(b: &Bench) -> bool {
    pole(b, "-R1").amps.dc.abs() < 1e-9
}

/// O fusível passa `amps` durante `seconds` e depois abre: nem um passo antes, nem dois depois.
fn melts(what: &str, b: &Bench, amps: f64, seconds: f64) {
    for format in FORMATS {
        for tick in [10, 50, 100] {
            let mut b = b.reopened(format);
            b.tick_ms = tick;
            load(&mut b, amps);
            close_switch(&mut b);
            let what = format!("{what}, {format} a {tick} ms");
            let step = tick as f64 / 1000.0;
            let whole = (seconds / step).ceil() as usize;
            b.run(1);
            if seconds > 2.0 * step {
                close(&what, pole(&b, "-R1").amps.dc, amps);
                b.run(whole - 2);
                assert!(!melted(&b), "{what}: fundiu cedo");
            }
            b.run(3);
            assert!(melted(&b), "{what}: não fundiu em {seconds} s");
            // Aberto fica com a tensão toda.
            near(&what, pole(&b, "-R1").volts.dc, 0.0, 1e-6);
        }
    }
}

fn holds(what: &str, b: &Bench, amps: f64) {
    let mut b = b.reopened("toml");
    b.tick_ms = 100;
    load(&mut b, amps);
    close_switch(&mut b);
    b.run(300);
    close(what, pole(&b, "-R1").amps.dc, amps);
}

#[test]
fn fusivel() {
    curves_of(5000);
}

#[test]
fn cartucho_de_seccionador() {
    curves_of(5005);
}

fn curves_of(tipo: i32) {
    let start = fused_by(tipo);
    let curve = |b: &mut Bench, c: Curve| {
        set(b, "-F1", "rated_amps", c.rated);
        set(b, "-F1", "seconds_at_ten", c.ten);
        set(b, "-F1", "hour_multiple", c.hour);
    };
    // Os pontos da ficha.
    near("a 10 ×", MEDIUM.seconds(10.0), 0.02, 1e-12);
    near("a 1,5 ×", MEDIUM.seconds(1.5), 3600.0, 1e-6);
    near("a 20 ×", MEDIUM.seconds(20.0), 0.005, 1e-12);
    let check = |c: Curve| {
        let mut b = start.reopened("toml");
        curve(&mut b, c);
        for seconds in [0.35, 3.0] {
            let amps = c.times(seconds) * c.rated;
            melts(&format!("{c:?}, {amps} A"), &b, amps, seconds);
        }
        let below = 0.98 * c.hour * c.rated;
        holds(&format!("{c:?}, {below} A"), &b, below);
    };
    check(MEDIUM);
    for rated in [0.01, 1000.0] {
        check(Curve { rated, ..MEDIUM });
    }
    for ten in [1e-4, 10.0] {
        check(Curve { ten, ..MEDIUM });
    }
    for hour in [1.21, 9.9] {
        check(Curve { hour, ..MEDIUM });
    }
    // Muito acima da curva funde no primeiro passo.
    melts("a 100 ×", &start, 500.0, 2e-4);
    // Sem valor escrito são 5 A, e o que se escreve na peça é a corrente nominal.
    let mut b = start.reopened("toml");
    b.set_value("-F1", "2 A");
    let two = Curve {
        rated: 2.0,
        ..MEDIUM
    };
    melts("2 A", &b, 2.0 * two.times(1.0), 1.0);
}

#[test]
fn curvas_de_atuacao() {
    for (name, ten) in [
        ("ff", 0.002),
        ("f", 0.008),
        ("m", 0.02),
        ("t", 0.1),
        ("tt", 1.0),
    ] {
        let mut b = fused();
        // Muda-se um tempo à mão e volta-se a escolher: ficam os da curva.
        set(&mut b, "-F1", "seconds_at_ten", 5.0);
        b.change("-F1", Change::Param("fuse_curve", name.into()));
        let c = Curve { ten, ..MEDIUM };
        melts(name, &b, 5.0 * c.times(1.5), 1.5);
    }
}

/// Metade da vida gasta, depois a carga baixa e o elo arrefece, com 60 s de constante de tempo.
#[test]
fn o_elo_arrefece() {
    for (rest, left) in [(0.0, 0.5), (60.0, 1.0 - 0.5 * (-1f64).exp()), (600.0, 1.0)] {
        let mut b = fused();
        b.tick_ms = 50;
        let amps = 5.0 * MEDIUM.times(2.0);
        load(&mut b, amps);
        b.run(20);
        load(&mut b, 1.0);
        b.run((rest * 20.0) as usize);
        load(&mut b, amps);
        let ticks = (2.0 * left * 20.0) as usize;
        b.run(ticks - 2);
        assert!(!melted(&b), "{rest} s: fundiu cedo");
        b.run(4);
        assert!(melted(&b), "{rest} s: não fundiu");
    }
}

#[test]
fn resistencia_e_avarias_do_fusivel() {
    faults_of(5000);
    faults_of(5005);
}

fn faults_of(tipo: i32) {
    let start = fused_by(tipo);
    for ohms in [1e-4, 0.01, 100.0] {
        let mut b = start.reopened("toml");
        set(&mut b, "-F1", "link_ohms", ohms);
        set(&mut b, "-R1", "ohms", 100.0);
        everywhere(&b, 300, |how, b| {
            let amps = 100.0 / (100.0 + ohms);
            close(how, pole(b, "-R1").amps.dc, amps);
        });
    }
    for ohms in [0.001, 750.0, 1e8] {
        let mut b = start.reopened("toml");
        set(&mut b, "-R1", "ohms", 100.0);
        b.change("-F1", Change::Fault("poor_contact", true));
        set(&mut b, "-F1", "fault_ohms", ohms);
        everywhere(&b, 300, |how, b| {
            close(how, pole(b, "-R1").amps.dc, 100.0 / (100.0 + ohms));
        });
    }
    let mut b = start.reopened("toml");
    b.change("-F1", Change::Fault("open", true));
    everywhere(&b, 300, |how, b| assert!(melted(b), "{how}"));
    // Acima da nominal avisa antes de fundir.
    for (amps, over) in [(4.9, false), (6.0, true)] {
        let mut b = start.reopened("toml");
        load(&mut b, amps);
        everywhere(&b, 300, |how, b| {
            let warned = text(b, "-F1").contains("corrente acima da nominal");
            assert_eq!(warned, over, "{how}, {amps} A");
        });
    }
}

/// Fundido, só volta a passar corrente depois de o trocar. Com a mesma carga, funde outra vez.
#[test]
fn fusivel_trocado() {
    let mut b = fused();
    load(&mut b, 200.0);
    b.run(2);
    assert!(melted(&b));
    load(&mut b, 1.0);
    b.run(5);
    assert!(melted(&b), "não se cura sozinho");
    b.press("-F1");
    b.release("-F1");
    b.run(2);
    close("trocado", pole(&b, "-R1").amps.dc, 1.0);
    load(&mut b, 200.0);
    b.run(2);
    assert!(melted(&b));
}

const FEEDS: [&str; 4] = ["-G1", "-G2", "-G3", "-G4"];
const LOADS: [&str; 4] = ["-R1", "-R2", "-R3", "-R4"];
const AT: [(i32, i32); 4] = [(132, 0), (138, 0), (144, 0), (150, 0)];

/// Cada polo com a sua fonte e a sua carga.
fn poles(tipo: i32, count: usize) -> Bench {
    let ends: &'static [i32] = match count {
        1 => &[66, 102],
        2 => &[66, 66, 102, 102],
        3 => &[66, 66, 66, 102, 102, 102],
        _ => &[66, 66, 66, 66, 102, 102, 102, 102],
    };
    let mut parts = vec![part(tipo, "-F1", "", (132, 72), ends)];
    for i in 0..count {
        parts.push(part(PLUG, FEEDS[i], "", (AT[i].0, 48), &[66]));
        parts.push(part(
            RESISTOR,
            LOADS[i],
            "20 Ω",
            (AT[i].0, 108),
            &[102, BOTTOM],
        ));
    }
    parts.push(part(GROUND, "-M1", "", (132, 156), &[BOTTOM]));
    ladder(&parts, &[(BOTTOM, 132, AT[count - 1].0)])
}

/// Em cada peça de vários polos funde só o polo com corrente a mais, e o neutro nunca.
fn each_pole(tipo: i32, count: usize, fused: usize) {
    let mut start = poles(tipo, count);
    for tag in &FEEDS[..count] {
        set(&mut start, tag, "volts", 100.0);
    }
    for (blown, over) in LOADS[..count].iter().enumerate() {
        let mut b = start.reopened("toml");
        let amps = 5.0 * MEDIUM.times(1.0);
        set(&mut b, over, "ohms", 100.0 / amps - 0.01);
        everywhere(&b, 1300, |how, b| {
            for (i, tag) in LOADS[..count].iter().enumerate() {
                let what = format!("{tipo}, {how}, {tag} com o polo {blown} a mais");
                let expected = match i == blown {
                    true if i < fused => 0.0,
                    true => amps,
                    false => 100.0 / 20.01,
                };
                // O neutro é uma barra, sem elo.
                near(&what, pole(b, tag).amps.dc, expected, 0.01 * amps);
            }
        });
    }
}

#[test]
fn fusiveis_de_varios_polos() {
    each_pole(5001, 2, 1);
    each_pole(5002, 2, 2);
    each_pole(5003, 3, 3);
    each_pole(5004, 4, 3);
}

#[test]
fn seccionadores_de_varios_polos() {
    each_pole(5005, 1, 1);
    each_pole(5006, 2, 1);
    each_pole(5007, 2, 2);
    each_pole(5008, 3, 3);
    each_pole(5009, 4, 3);
}

/// Aberto à mão não passa corrente, e fundir não o abre. Só se troca o cartucho com ele aberto.
#[test]
fn seccionador_aberto_fechado_e_fundido() {
    for (tipo, count) in [(5005, 1), (5006, 2), (5007, 2), (5008, 3), (5009, 4)] {
        let mut start = poles(tipo, count);
        for tag in &FEEDS[..count] {
            set(&mut start, tag, "volts", 100.0);
        }
        let amps = |b: &Bench| pole(b, "-R1").amps.dc;
        let mask = |b: &Bench| {
            let (sheet, id) = b.id_of("-F1");
            b.pages[sheet].doc.sim.get(id).blown_poles
        };
        for format in FORMATS {
            let mut b = start.reopened(format);
            b.run(5);
            for tag in &LOADS[..count] {
                near("aberto", pole(&b, tag).amps.dc, 0.0, 1e-9);
            }
            close_switch(&mut b);
            b.run(3);
            for tag in &LOADS[..count] {
                near("fechado", pole(&b, tag).amps.dc, 100.0 / 20.01, 0.05);
            }
            set(&mut b, "-R1", "ohms", 0.5);
            b.run(3);
            assert!(b.active("-F1"), "{tipo}: fundir não o abre");
            assert_eq!(mask(&b), 1, "{tipo}: só o primeiro");
            near("fundido", amps(&b), 0.0, 1e-9);
            set(&mut b, "-R1", "ohms", 20.0);
            b.run(3);
            near("continua fundido", amps(&b), 0.0, 1e-9);
            // Abrir e fechar: cartucho novo.
            close_switch(&mut b);
            b.run(1);
            assert!(!b.active("-F1"), "{tipo}: aberto para trocar");
            close_switch(&mut b);
            b.run(3);
            near("trocado", amps(&b), 100.0 / 20.01, 0.05);
        }
    }
}

/// Em alternada conta o valor eficaz.
#[test]
fn fusivel_em_alternada() {
    let mut b = ladder(
        &[
            part(3027, "-L1", "", (72, 48), &[TOP]),
            part(3001, "-N1", "", (72, 156), &[BOTTOM]),
            part(RESISTOR, "-R1", "", (132, 66), &[TOP, 102]),
            part(5000, "-F1", "", (132, 108), &[102, BOTTOM]),
        ],
        &[(TOP, 72, 132), (BOTTOM, 72, 132)],
    );
    let ohms = 230.0 / (5.0 * MEDIUM.times(1.0)) - 0.01;
    set(&mut b, "-R1", "ohms", ohms);
    for (ms, blown) in [(900, false), (1200, true)] {
        everywhere(&b, ms, |how, b| {
            let off = pole(b, "-R1").shown_amps() < 1e-9;
            assert_eq!(off, blown, "{how}, {ms} ms");
        });
    }
}
