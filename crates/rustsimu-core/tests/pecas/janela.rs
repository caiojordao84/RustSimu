//! O que a janela de um aparelho mostra e o que os botões dela mudam: as leituras, o gráfico, o ecrã
//! do osciloscópio, os cursores e a tabela que se guarda.

use super::aparelhos::{choose, meter, wired, RESISTOR, SOURCE};
use super::ensaio::set;
use crate::comum::bancada::{near, Bench};
use rustsimu_core::model::SchematicItem;
use rustsimu_core::sim::instruments::{panel, screen};
use rustsimu_core::text::i18n::AppLanguage::{En, Pt};

const SIZE: screen::Size = (1000.0, 400.0);

fn item(b: &Bench) -> SchematicItem {
    let (sheet, id) = b.id_of("-P1");
    let items = &b.pages[sheet].doc.items;
    items.iter().find(|i| i.id == id).unwrap().clone()
}

/// Os pontos de uma curva como ela se escreve: `M x y L x y …`.
fn points(path: &str) -> Vec<(f64, f64)> {
    let numbers: Vec<f64> = (path.split([' ', 'M', 'L']))
        .filter(|t| !t.is_empty())
        .map(|t| t.parse().unwrap())
        .collect();
    numbers.chunks(2).map(|p| (p[0], p[1])).collect()
}

fn values(tiles: &[panel::Tile]) -> Vec<(&str, &str)> {
    let each = tiles.iter().map(|t| (t.name.as_str(), t.value.as_str()));
    each.collect()
}

/// 1 kHz, 2 V de pico e 1 V a mais, com 0,2 ms e 1 V por divisão.
fn on_scope() -> Bench {
    let mut b = wired(
        &[(3036, "-G1", ""), (1113, "-P1", "")],
        &[("-G1:OUT", "-P1:CH1+"), ("-G1:COM", "-P1:CH1-")],
    );
    set(&mut b, "-G1", "amplitude", 2.0);
    set(&mut b, "-G1", "offset", 1.0);
    set(&mut b, "-G1", "hz", 1000.0);
    choose(&mut b, "-P1", "seconds_div", "0.0002");
    choose(&mut b, "-P1", "volts_div", "1");
    set(&mut b, "-P1", "level", 1.0);
    b.run(5);
    b
}

#[test]
fn ecra_do_osciloscopio() {
    let mut b = on_scope();
    let drawn = |b: &Bench| screen::screen(&item(b), &meter(b, "-P1"), SIZE).unwrap();
    // Oito divisões em 400: cada volt são 50, e o zero fica ao meio.
    let first = drawn(&b);
    let curve = points(&first.curves[0]);
    let highest = curve.iter().map(|p| p.1).fold(f64::INFINITY, f64::min);
    let lowest = curve.iter().map(|p| p.1).fold(0.0, f64::max);
    near("3 V", highest, 200.0 - 150.0, 0.6);
    near("-1 V", lowest, 200.0 + 50.0, 0.6);
    near("a largura toda", curve[curve.len() - 1].0, 1000.0, 0.2);
    assert_eq!((first.zeros[0], first.level), (200.0, 150.0));
    near("o disparo ao meio", first.fired.unwrap(), 500.0, 1.0);
    assert!(first.curves[1].is_empty(), "o canal 2 está solto");
    // No disparo, a onda passa pelo nível a subir.
    let at = curve.iter().position(|p| p.0 >= 500.0).unwrap();
    near("o nível", curve[at].1, 150.0, 2.0);
    assert!(curve[at + 20].1 < curve[at].1);
    // Uma divisão para cima, e o dobro dos volts por divisão.
    set(&mut b, "-P1", "shift", 1.0);
    choose(&mut b, "-P1", "volts_div", "2");
    let moved = drawn(&b);
    assert_eq!((moved.zeros[0], moved.level), (150.0, 125.0));
    // Mudar a escala não apaga o traço.
    let same = points(&moved.curves[0]);
    near(
        "3 V a 2 V/div",
        same.iter().map(|p| p.1).fold(400.0, f64::min),
        75.0,
        0.6,
    );
}

#[test]
fn cursores_e_leituras() {
    let b = on_scope();
    let (item, meter) = (item(&b), meter(&b, "-P1"));
    let all = panel::tiles(Pt, &item, &meter);
    let read = values(&all);
    assert!(read.contains(&("Pico a pico", "4 V")), "{read:?}");
    assert!(read.contains(&("Frequência", "1 kHz")), "{read:?}");
    assert!(all.iter().all(|t| t.channel == Some(0)));
    // O disparo está a meio: um quarto de período à frente é o máximo, e três quartos o mínimo.
    let at = [0.5 + 0.125, 0.5 + 0.375];
    let read = screen::cursors(&item, &meter, at).unwrap();
    near("meio período", read.apart, 0.5e-3, 1e-9);
    let [high, low] = read.volts[0].unwrap();
    near("o máximo", high, 3.0, 0.01);
    near("o mínimo", low, -1.0, 0.01);
    assert_eq!(read.volts[1], None);
    let tiles = panel::cursor_tiles(Pt, &item, &meter, at);
    assert_eq!(values(&tiles)[..2], [("Δt", "500 µs"), ("1/Δt", "2 kHz")]);
}

#[test]
fn botoes_do_osciloscopio() {
    let mut b = on_scope();
    let turned = |b: &Bench, key: &str, up: bool| panel::turned(&item(b), key, up);
    assert_eq!(turned(&b, "volts_div", true).as_deref(), Some("2"));
    assert_eq!(turned(&b, "volts_div", false).as_deref(), Some("0.5"));
    // O nível anda um quinto de divisão, e volta ao zero certo.
    for _ in 0..5 {
        let next = turned(&b, "level", false).unwrap();
        choose(&mut b, "-P1", "level", &next);
    }
    assert_eq!(
        rustsimu_core::symbols::params::number(&item(&b), "level"),
        Some(0.0)
    );
    choose(&mut b, "-P1", "volts_div", "0.001");
    choose(&mut b, "-P1", "volts_div_2", "200");
    set(&mut b, "-P1", "shift", 4.0);
    choose(&mut b, "-P1", "common", "1");
    let knobs = panel::knobs(Pt, &item(&b));
    let ends = |key: &str| {
        let knob = knobs.iter().find(|k| k.key == key).unwrap();
        (knob.less, knob.more)
    };
    assert_eq!(ends("volts_div"), (false, true));
    assert_eq!(ends("volts_div_2"), (true, false));
    assert_eq!(ends("shift"), (true, false));
    assert_eq!(ends("common"), (true, false));
    assert!(knobs
        .iter()
        .all(|k| k.key != "rate" && k.key != "input_ohms"));
}

fn on_voltmeter() -> Bench {
    wired(
        &[(SOURCE, "-G1", "10"), (1119, "-P1", "")],
        &[("-G1:+", "-P1:+"), ("-G1:-", "-P1:-")],
    )
}

#[test]
fn grafico_dos_ultimos_segundos() {
    let mut b = on_voltmeter();
    b.tick_ms = 100;
    let chart = |b: &Bench, seconds: f64| screen::chart(&meter(b, "-P1"), seconds, SIZE);
    assert_eq!(chart(&b, 10.0), None);
    // Três segundos a 10 V e um a 20 V: a média dos quatro é 12,5 V.
    b.run(31);
    choose(&mut b, "-G1", "volts", "20");
    b.run(10);
    let all = chart(&b, 10.0).unwrap();
    near("o mínimo", all.least, 10.0, 0.01);
    near("o máximo", all.most, 20.0, 0.01);
    near("a média", all.mean, 12.5, 0.02);
    assert!(all.top > all.most && all.bottom < all.least && all.zero.is_none());
    let curve = points(&all.curve);
    near("começa há quatro segundos", curve[0].0, 600.0, 1.0);
    near("acaba agora", curve[curve.len() - 1].0, 1000.0, 0.1);
    // Uma janela mais curta só vê o fim, e uma reta fica a meio.
    let last = chart(&b, 0.5).unwrap();
    near("só o fim", last.least, 20.0, 0.02);
    near("a meio", points(&last.curve)[0].1, 200.0, 1.0);
}

#[test]
fn tabela_que_se_guarda() {
    let mut b = on_voltmeter();
    b.tick_ms = 100;
    assert_eq!(panel::csv(Pt, &item(&b), &meter(&b, "-P1"), 60.0), None);
    b.run(3);
    let made = panel::csv(Pt, &item(&b), &meter(&b, "-P1"), 60.0).unwrap();
    assert_eq!(
        made,
        "\u{feff}t (s);Medição (V)\r\n-0,2;10\r\n-0,1;10\r\n0;10\r\n"
    );
    let b = on_scope();
    let made = panel::csv(En, &item(&b), &meter(&b, "-P1"), 60.0).unwrap();
    let lines: Vec<&str> = made.trim_end().split("\r\n").collect();
    assert_eq!(lines[0], "\u{feff}t (s);Channel 1 (V);Channel 2 (V)");
    assert_eq!(lines.len(), 1002);
    // A primeira amostra está meio ecrã antes do disparo.
    let first: f64 = lines[1].split(';').next().unwrap().parse().unwrap();
    near("o início", first, -1e-3, 2.1e-6);
}

/// O seletor muda com a simulação a correr, e a resistência não tem gráfico enquanto não mede.
#[test]
fn posicoes_do_seletor() {
    let mut b = wired(
        &[(RESISTOR, "-R1", "1 kΩ"), (1084, "-P1", "")],
        &[("-R1:R1", "-P1:V/Ω"), ("-R1:R2", "-P1:COM")],
    );
    let all = panel::positions(&item(&b)).unwrap();
    assert_eq!((all.options.len(), all.now), (9, 1));
    b.run(3);
    choose(&mut b, "-P1", all.key, all.options[3].0);
    b.run(5);
    let read = panel::tiles(Pt, &item(&b), &meter(&b, "-P1"));
    assert_eq!(values(&read), [("Medição", "1 kΩ")]);
}
