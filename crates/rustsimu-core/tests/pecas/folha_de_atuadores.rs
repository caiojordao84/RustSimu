//! A folha de prova dos atuadores e dos medidores de ar (FS096 a FS120), com as peças da outra.

use crate::comum::bancada::{near, Bench};
use crate::folha_de_prova::{case, cell, way, Case, End, Way};
use rustsimu_core::model::ProjectPage;
use rustsimu_core::symbols::pneu::symbols::leitura_manometro;
use End::{Lever, Nozzle};

const BAR_6: End = Lever(600.0);
/// Uma alavanca para avançar e outra para recuar.
const CYLINDER: &[Way] = &[way("1", -3, 9, BAR_6), way("2", 18, 9, BAR_6)];
const ROTARY: &[Way] = &[way("1", -6, 9, BAR_6), way("2", 15, 9, BAR_6)];
const MOTOR: &[Way] = &[way("1", -15, -6, BAR_6), way("2", 6, 15, BAR_6)];
const METER: &[Way] = &[way("1", -9, 0, BAR_6), way("2", 21, 0, Nozzle)];

/// O que está em cada folha, seis por folha. Os músculos levam as alavancas mais abaixo.
const SHEETS: [&[Case]; 4] = [
    &[
        case("PALC", CYLINDER),
        case("PAL1", &[way("1", 0, 9, BAR_6)]),
        case("PALM", &[way("2", 0, 9, BAR_6)]),
        case("PAL2", CYLINDER),
        case("PAL2P", CYLINDER),
        case("PALG", CYLINDER),
    ],
    &[
        case("PALGP", CYLINDER),
        case(
            "PALMP",
            &[
                way("1", -9, 9, BAR_6),
                way("2", 12, 9, BAR_6),
                way("3", 33, 9, BAR_6),
            ],
        ),
        case("PALSM", CYLINDER),
        case("PALS", CYLINDER),
        case("PALSA", CYLINDER),
        case("PARO", ROTARY),
    ],
    &[
        case("PAR2", MOTOR),
        case("PAR3", MOTOR),
        case("PAROC", ROTARY),
        case("PVAZ", METER),
        case("PVAZD", METER),
        case(
            "PMAND",
            &[way("1", -9, 0, BAR_6), way("2", 21, 0, Lever(400.0))],
        ),
    ],
    &[
        case("PMUS1", &[way("1", -12, 0, BAR_6)]),
        case(
            "PMUS2",
            &[
                way("1", -12, 0, BAR_6).below(33),
                way("2", 6, 21, BAR_6).below(33),
                way("3", 27, 21, BAR_6).below(33),
            ],
        ),
        case(
            "PMUS3",
            &[
                way("1", -12, 0, BAR_6).below(33),
                way("2", 6, 21, BAR_6).below(33),
                way("3", 27, 21, BAR_6).below(33),
                way("4", -30, -21, BAR_6).below(33),
                way("5", 48, -21, BAR_6).below(33),
            ],
        ),
        case("152841", &[way("1", 0, 9, BAR_6)]),
        case("PIND", &[way("1", 0, 9, BAR_6)]),
    ],
];

fn proof_sheets() -> Vec<ProjectPage> {
    let mut pages = Vec::new();
    for (sheet, cases) in SHEETS.iter().enumerate() {
        let mut b = Bench::new(1);
        for (i, case) in cases.iter().enumerate() {
            let (column, row) = (i as i32 % 3, i as i32 / 3);
            let lower = if sheet == 3 { 111 } else { 99 };
            let at = (54 + 105 * column, 51 + lower * row);
            cell(&mut b, case, 6 * sheet + i + 1, at);
        }
        let mut page = b.pages.remove(0);
        page.id = sheet + 1;
        page.name = format!("Folha {}", sheet + 1);
        let block = &mut page.doc.title_block;
        block.title = "Atuadores e medida".into();
        block.subtitle = "FS096 a FS120".into();
        block.file_ref = String::new();
        pages.push(page);
    }
    pages
}

/// Grava a folha em `.provas/`, para a abrir no programa.
#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_de_prova() {
    crate::ensaio::write_proof("atuadores e medida", &proof_sheets());
}

/// Liga só estas alavancas da peça `n`.
fn only(b: &mut Bench, n: usize, case: &Case, on: &[&str]) {
    for way in case.ways.iter().filter(|w| matches!(w.end, Lever(_))) {
        b.switch(&case.hand(n, way.port), on.contains(&way.port));
    }
}

#[test]
fn a_folha_de_prova_move_os_18_atuadores_e_le_os_5_medidores() {
    for (sheet, page) in proof_sheets().into_iter().enumerate() {
        let mut b = Bench::of(vec![page]);
        let cases = || (6 * sheet + 1..).zip(SHEETS[sheet]);
        // Primeiro as que avançam, depois as que recuam: o que fica em cada peça nos dois casos.
        let steps = |class: &str| -> [(&'static [&'static str], f64); 2] {
            match class {
                "PAL1" | "PMUS1" => [(&["1"], 1.0), (&[], 0.0)],
                "PALM" => [(&[], 1.0), (&["2"], 0.0)],
                "PALMP" => [(&["1"], 0.5), (&["3"], 0.0)],
                "PMUS2" => [(&["1", "3"], 1.0), (&["2"], 0.0)],
                "PMUS3" => [(&["1", "3", "5"], 1.0), (&["2", "4"], 0.0)],
                _ => [(&["1"], 1.0), (&["2"], 0.0)],
            }
        };
        for step in 0..2 {
            for (n, case) in cases() {
                only(&mut b, n, case, steps(case.class)[step].0);
            }
            b.run_ms(4000);
            for (n, case) in cases() {
                let tag = case.part(n);
                let reads = || leitura_manometro(case.class, b.stroke(&tag));
                let first = step == 0;
                match case.class {
                    "PAR2" | "PAR3" => {
                        let id = b.id_of(&tag).1;
                        let way = b.pages[0].doc.sim.get(id).motor_dir;
                        assert_eq!(way, if first { 1 } else { -1 }, "{tag}");
                    }
                    "152841" => assert_eq!(reads(), if first { "0.60" } else { "0.00" }),
                    "PMAND" => assert_eq!(reads(), if first { "0.60" } else { "-0.40" }),
                    "PIND" | "PVAZ" | "PVAZD" => assert_eq!(b.active(&tag), first, "{tag}"),
                    // Um músculo sem cilindros não chega ao fim: a borracha segura-o.
                    class => {
                        let margin = if class == "PMUS1" && first { 0.1 } else { 0.0 };
                        let x = steps(class)[step].1;
                        near(&format!("{class} {tag}"), b.position(&tag), x, margin);
                    }
                }
            }
        }
    }
}
