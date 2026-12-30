//! A folha de prova dos motores de contínua e universais, da bancada e da ligação de eixos, e o
//! exemplo «Arranque Livre e Rotor Bloqueado».

use super::ensaio::{lead, set, write_proof, FORMATS};
use super::folha_da_rede::{check, page, proof, Page};
use super::maquinas::{amps, linked, motor, pick, rpm, with_bench, DC_PLATE, SERIES_PLATE};
use crate::comum::bancada::{example, near, Bench};
use rustsimu_core::files::io::save_project;
use rustsimu_core::model::ProjectPage;
use rustsimu_core::sim::commands::readings;
use rustsimu_core::text::i18n::AppLanguage;

const MAGNET: i32 = 1006;
const SEPARATE: i32 = 1007;
const UNIVERSAL: i32 = 1013;
const UNIVERSAL_SEPARATE: i32 = 1014;
const SERIES: i32 = 1015;
const SHUNT: i32 = 1016;
const BATTERY: i32 = 3021;
const FUSE: i32 = 5005;
const EARTH: i32 = 3002;

/// O motor com a bancada a travar com este binário (N·m).
fn braked(tipo: i32, volts: f64, ac: bool, torque: f64) -> Bench {
    let mut b = with_bench(motor(tipo, volts, ac), tipo, "brake");
    set(&mut b, "-B1", "torque", torque);
    b
}

fn blocked() -> Bench {
    with_bench(motor(MAGNET, 220.0, false), MAGNET, "speed")
}

fn generator() -> Bench {
    let mut b = blocked();
    set(&mut b, "-B1", "rpm", 2600.0);
    b
}

fn small() -> Bench {
    let mut b = motor(MAGNET, 24.0, false);
    pick(&mut b, "-M1", "model", "no_load");
    b
}

fn all() -> Vec<Page> {
    let rated = DC_PLATE.torque();
    let universal = 200.0 / (3000.0 * std::f64::consts::TAU / 60.0);
    let pages = vec![
        page(
            "FS346 · ímanes permanentes, sem carga",
            motor(MAGNET, 220.0, false),
            &[(
                "-M1",
                "a rodar · 2200 1/min · 0 N·m · 220 V · 300 mA · 66 W · η 0.0 %",
            )],
        ),
        page(
            "FS346 · com a carga da placa: 2000 1/min e 1,8 A",
            braked(MAGNET, 220.0, false, rated),
            &[(
                "-M1",
                "a rodar · 2000 1/min · 1.432 N·m · 220 V · 1.8 A · 396 W · η 75.8 %",
            )],
        ),
        page(
            "FS346 · rotor travado: 16,8 A e nenhum trabalho",
            blocked(),
            &[(
                "-M1",
                "parado · 0 1/min · 15.76 N·m · 220 V · 16.8 A · 3.696 kW · η 0.0 %",
            )],
        ),
        page(
            "FS346 · empurrado a 2600 1/min, devolve corrente à fonte",
            generator(),
            &[("-B1", "a rodar · 2600 1/min · -2.865 N·m · -780 W")],
        ),
        page(
            "FS417 · o motor simples de 24 V: 75 1/min em vazio",
            small(),
            &[],
        ),
        page(
            "FS347 · campo separado, com a carga da placa",
            braked(SEPARATE, 220.0, false, rated),
            &[(
                "-M1",
                "a rodar · 2000 1/min · 1.432 N·m · 220 V · 1.8 A · 462 W · η 64.9 %",
            )],
        ),
        page(
            "FS348 · série, com a carga da placa",
            braked(SERIES, 220.0, false, SERIES_PLATE.torque()),
            &[(
                "-M1",
                "a rodar · 2000 1/min · 1.432 N·m · 220 V · 1.9 A · 418 W · η 71.8 %",
            )],
        ),
        page(
            "FS348 · série, sem carga: 3400 1/min",
            motor(SERIES, 220.0, false),
            &[],
        ),
        page(
            "FS349 · derivação, com a carga da placa: a corrente leva a do campo",
            braked(SHUNT, 220.0, false, rated),
            &[(
                "-M1",
                "a rodar · 2000 1/min · 1.432 N·m · 220 V · 2.1 A · 462 W · η 64.9 %",
            )],
        ),
        page(
            "FS344 · universal em alternada, com a carga da placa",
            braked(UNIVERSAL, 230.0, true, universal),
            &[],
        ),
        page(
            "FS344 · o mesmo em contínua: 140 V bastam",
            braked(UNIVERSAL, 230.0 / 1.643, false, universal),
            &[(
                "-M1",
                "a rodar · 3000 1/min · 636.6 mN·m · 140 V · 3 A · 420 W · η 47.6 %",
            )],
        ),
        page(
            "FS345 · campo separado ligado em série, com termóstato",
            braked(UNIVERSAL_SEPARATE, 230.0, true, universal),
            &[],
        ),
        page(
            "FS584 · dois eixos ligados: -M2, sem tensão, roda arrastado",
            linked(),
            &[],
        ),
        page(
            "FS584 · duas bancadas pedem rotações diferentes ao mesmo eixo",
            super::maquinas::conflict(),
            &[],
        ),
    ];
    pages.into_iter().map(|p| p.after(60)).collect()
}

#[test]
fn cada_pagina_le_o_que_diz() {
    check(all());
}

#[test]
#[ignore = "só a pedido: grava a folha de prova"]
fn escreve_a_folha_das_maquinas() {
    let file = "Prova motores de contínua e universais.toml";
    let pages = proof("Motores de contínua e universais", file, all());
    write_proof("motores de contínua e universais", &pages);
}

const EXAMPLE: &str = "../../Projetos/Arranque Livre e Rotor Bloqueado.toml";

/// Uma folha do exemplo: a fonte, o fusível, o motor e a bancada, com as TAGs acabadas em `n`.
fn sheet_of(n: usize, name: &str, control: &str) -> ProjectPage {
    let mut b = Bench::new(1);
    let tags = ["-G", "-F", "-M", "-B"].map(|t| format!("{t}{n}"));
    let [g, f, m, load] = tags.each_ref().map(String::as_str);
    b.native(BATTERY, g, (150, 54));
    set(&mut b, g, "volts", 220.0);
    b.native(FUSE, f, (150, 66));
    b.set_value(f, "2 A");
    b.native(MAGNET, m, (150, 102));
    b.native(EARTH, "", (174, 96));
    b.native(1017, load, (144, 111));
    pick(&mut b, load, "control", control);
    b.wire((g, "+"), (f, "1"));
    b.wire((f, "2"), (m, "+"));
    b.wire((g, "-"), (m, "-"));
    lead(&mut b, (m, "PE"), ("", "PE"), 96);
    let mut doc = b.pages.remove(0).doc;
    doc.items
        .retain(|i| !i.is_wire() || (i.x1, i.y1) != (i.x2, i.y2));
    doc.title_block.title = "Arranque livre e rotor bloqueado".into();
    doc.title_block.subtitle = name.into();
    ProjectPage::new(n, name, doc)
}

#[test]
#[ignore = "só a pedido: grava o exemplo"]
fn escreve_o_exemplo_do_rotor_bloqueado() {
    let mut pages = vec![
        sheet_of(1, "Arranque livre", "brake"),
        sheet_of(2, "Rotor bloqueado", "speed"),
    ];
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(EXAMPLE);
    rustsimu_core::model::title_block::stamp(&mut pages, None);
    save_project(&path, &pages, 0).unwrap();
}

/// O que o painel mostra de uma peça, em qualquer folha.
fn shown_on(b: &Bench, tag: &str) -> String {
    let doc = &b.pages[b.id_of(tag).0].doc;
    let mut all = readings(AppLanguage::PtPt, doc, 100).into_iter();
    all.find(|r| r.tag == tag)
        .map(|r| r.value)
        .unwrap_or_default()
}

/// O mesmo motor duas vezes: livre, arranca e o fusível de 2 A aguenta; travado, funde.
#[test]
fn exemplo_do_rotor_bloqueado() {
    let start = example(EXAMPLE);
    let warnings = rustsimu_core::project::checks::inspect(Default::default(), &start.pages);
    assert_eq!(warnings.len(), 0, "a verificação não encontra nada");
    for format in FORMATS {
        let mut b = start.reopened(format);
        b.tick_ms = 10;
        for tag in ["-F1", "-F2"] {
            b.press(tag);
            b.release(tag);
        }
        b.run_ms(20);
        let shown = shown_on(&b, "-M2");
        assert!(shown.contains("16.79 A"), "{format}: {shown}");
        b.run_ms(5000);
        assert!(shown_on(&b, "-M1").contains("2200 1/min"), "{format}");
        assert!(
            !shown_on(&b, "-M2").contains("16.79 A"),
            "{format}: o fusível fundiu"
        );
        near(format, rpm(&b), 2200.0, 1.0);
        near(format, amps(&b), 0.3, 0.001);
    }
}
