//! As fontes que vêm de um `.ct` (critério C60): uma amostra mínima por ficha, medida com o
//! voltímetro do próprio ficheiro ao importar e depois de reabrir.
//!
//! A correspondência: `pol1` é a conexão de 0 V (FS408, RS3033), `pol2` a de 24 V (FS409, RS3034)
//! e `Generator` o gerador de funções, pelo número de portas: com duas é o que tem a referência
//! desenhada (FS410, RS3035), com uma é o compacto (FS411, RS3036).

use super::aparelhos::shown;
use super::ensaio::FORMATS;
use super::passivos::close;
use crate::comum::bancada::{near, Bench};
use crate::comum::ct::ct_com;
use rustsimu_core::files::ct::schematic_from_ct_bytes;
use rustsimu_core::model::ProjectPage;
use rustsimu_core::symbols::params::{choice, number};
use std::f64::consts::TAU;

/// Um passo da grelha do ficheiro.
const STEP: i32 = 2048;

/// O texto de um `.ct`, peça a peça.
pub(super) struct Sheet {
    body: String,
    /// As portas de cada peça, que o ficheiro diz no fim.
    gates: String,
    next: usize,
}

impl Sheet {
    pub(super) fn new() -> Self {
        Self {
            body: "PREVIEW 0\n\0\0\0\0ENDPREVIEW\n".into(),
            gates: String::new(),
            next: 0,
        }
    }

    /// Uma peça com estas propriedades e portas. Devolve o número de cada porta.
    pub(super) fn part(
        &mut self,
        class: &str,
        corners: [i32; 4],
        props: &str,
        ports: &[(i32, i32)],
    ) -> usize {
        let [x1, y1, x2, y2] = corners.map(|v| v * STEP);
        self.body += &format!("{class} O{} {x1} {y1} {x2} {y2} 0 0 3\n", self.next);
        for line in props.lines() {
            self.body += &format!(" S {line}\n");
        }
        for (i, (x, y)) in ports.iter().enumerate() {
            let [x, y] = [x, y].map(|v| v * STEP - 5120);
            let (id, x2, y2) = (self.next + 1 + i, x + 10240, y + 10240);
            self.gates += &format!("gate{} # {} {id}\n", i + 1, self.next);
            // A sexta porta de uma válvula proporcional é a do solenoide, com a etiqueta dele.
            let (kind, label) = match (class, i) {
                ("PropValve", 5) => ("UPE", " S label S 1Y1\n"),
                _ if class.starts_with('P') => ("P", ""),
                _ => ("E", ""),
            };
            self.body += &format!("{kind}Connection O{id} {x} {y} {x2} {y2} 0 0 3\n{label}");
        }
        let first = self.next + 1;
        self.next = first + ports.len();
        first
    }

    pub(super) fn open(mut self, wires: &[(usize, usize)]) -> Bench {
        self.body += "0 0 0 # 0 0 0 0 0 0\n";
        self.body += &self.gates;
        for (a, b) in wires {
            self.body += &format!("CON ELine {a} {b}\n S COLOR I 0\n");
        }
        self.body += "ENDCT\n";
        let doc = schematic_from_ct_bytes(&ct_com(self.body.as_bytes())).unwrap();
        Bench::of(vec![ProjectPage::new(0, "Ensaio", doc)])
    }
}

const PROPS: &str = "label S P1";
const METER: [i32; 4] = [96, 96, 104, 111];

/// O voltímetro entre a peça que se ensaia, à esquerda, e o 0 V do ficheiro.
fn against_zero(class: &str, props: &str) -> Bench {
    let mut s = Sheet::new();
    let part = s.part(class, [40, 90, 70, 102], props, &[(70, 96)]);
    let meter = s.part("VMeter", METER, PROPS, &[(100, 96), (100, 111)]);
    let zero = s.part("pol1", [80, 108, 89, 114], "", &[(89, 111)]);
    s.open(&[(part, meter), (zero, meter + 1)])
}

/// O mesmo com as duas portas do gerador, e sem mais nenhuma referência.
fn across(props: &str) -> Bench {
    let mut s = Sheet::new();
    let ports = [(70, 96), (70, 111)];
    let part = s.part("Generator", [40, 92, 70, 115], props, &ports);
    let meter = s.part("VMeter", METER, PROPS, &[(100, 96), (100, 111)]);
    s.open(&[(part, meter), (part + 1, meter + 1)])
}

fn kinds(b: &Bench) -> Vec<i32> {
    let parts = b.pages[0].doc.items.iter().filter(|i| !i.is_wire());
    let mut kinds: Vec<i32> = parts.map(|i| i.tipo).collect();
    kinds.sort_unstable();
    kinds
}

/// Tal como entra e depois de gravado e reaberto em cada formato.
fn as_opened_and_reopened(b: &Bench, check: impl Fn(&str, Bench)) {
    check("importado", Bench::of(b.pages.clone()));
    for format in FORMATS {
        check(format, b.reopened(format));
    }
}

#[test]
fn polos_do_ct() {
    let b = against_zero("pol2", "");
    assert_eq!(kinds(&b), [1119, 3033, 3034]);
    as_opened_and_reopened(&b, |what, mut b| {
        b.run(3);
        close(what, shown(&b, "P1"), 24.0);
        for (tag, volts) in [("+24V", 24.0), ("0V", 0.0)] {
            let (_, id) = b.id_of(tag);
            let item = b.pages[0].doc.items.iter().find(|i| i.id == id).unwrap();
            assert_eq!(number(item, "volts"), Some(volts), "{what} {tag}");
        }
    });
    // O 0 V contra o 0 V: o mesmo potencial, e não um borne solto.
    let b = against_zero("pol1", "");
    assert_eq!(kinds(&b), [1119, 3033, 3033]);
    as_opened_and_reopened(&b, |what, mut b| {
        b.run(3);
        near(what, shown(&b, "P1"), 0.0, 1e-9);
    });
}

/// Cada forma de onda do ficheiro: o número em `FUNCTION`, a nossa e a tensão num instante, com
/// 3 V de amplitude, 5 V de deslocamento e 0,4 Hz.
type Wave = (i32, &'static str, fn(f64) -> f64);
const WAVES: [Wave; 4] = [
    (
        0,
        "square",
        |t| if (0.4 * t).fract() < 0.5 { 8.0 } else { 2.0 },
    ),
    (1, "sine", |t| 5.0 + 3.0 * (TAU * 0.4 * t).sin()),
    (2, "triangle", |t| {
        5.0 + 3.0 * (1.0 - 4.0 * ((0.4 * t).fract() - 0.5).abs())
    }),
    // Constante: só o deslocamento, seja qual for a amplitude.
    (3, "dc", |_| 5.0),
];

/// A tensão entre as pontas do voltímetro neste instante, sem a média do visor.
fn at_the_meter(b: &Bench) -> f64 {
    let (sheet, id) = b.id_of("P1");
    b.pages[sheet].doc.sim.electric.branches[&id][0].volts.dc
}

fn follows(sheet: fn(&str) -> Bench, tipo: i32, others: &[i32]) {
    for (code, wave, volts) in WAVES {
        let props = format!("FREQ F 0.4\nAMP F 3\nYOFFSET F 5\nFUNCTION I {code}\nLOOP I 0");
        let b = sheet(&props);
        assert_eq!(kinds(&b), [&[1119], others, &[tipo]].concat(), "{wave}");
        as_opened_and_reopened(&b, |what, mut b| {
            let sheet = &b.pages[0].doc;
            let part = sheet.items.iter().find(|i| i.tipo == tipo).unwrap();
            assert_eq!(choice(part, "wave"), Some(wave), "{what}");
            assert_eq!(number(part, "hz"), Some(0.4), "{what}");
            // Sem parar em cima de um degrau: 0,07 s de cada vez.
            b.tick_ms = 70;
            for tick in 1..=40 {
                b.run(1);
                let t = 0.07 * f64::from(tick);
                near(
                    &format!("{wave} {what} {t}"),
                    at_the_meter(&b),
                    volts(t),
                    0.04,
                );
            }
        });
    }
    // Do ficheiro não sai mais do que 10 V, para cada lado.
    let mut b = sheet("FREQ F 1\nAMP F 5\nYOFFSET F -14\nFUNCTION I 3");
    b.run(3);
    near("limite", shown(&b, "P1"), -10.0, 0.01);
}

#[test]
fn gerador_de_duas_portas_do_ct() {
    follows(across, 3035, &[]);
}

#[test]
fn gerador_de_uma_porta_do_ct() {
    follows(|props| against_zero("Generator", props), 3036, &[3033]);
}
