//! Reguladoras, temporizadores e cilindros de ar: o que já se corrigiu e tem de continuar certo.
//!
//! Ainda não provam nenhuma ficha: faltam-lhes os outros ajustes, que entram com cada peça. As
//! pressões esperadas são o menor de dois números, e os tempos vêm de uma integração feita à parte.

use crate::comum::bancada::{near, Bench};
use crate::ensaio::{fluid, set};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::symbols::params::actuators::{BORE, MASS, ROD_DIAMETER};
use rustsimu_core::symbols::params::air::{OPENING, PISTON_POSITION, STROKE};

fn set_kpa(b: &mut Bench, tag: &str, kpa: u32) {
    b.change(
        tag,
        Change::Pressure(format!("{}", f64::from(kpa) / 1000.0)),
    );
}

/// Fonte, um botão que lhe corta e descarrega o ar, a peça e um cilindro simples.
fn regulated(class: &str, supply: u32, set: u32) -> Bench {
    let mut b = Bench::new(1);
    fluid(&mut b, "PPE1", "0Z1", (60, 240));
    fluid(&mut b, "PVWM1", "0S1", (60, 180));
    fluid(&mut b, class, "0Z2", (150, 120));
    fluid(&mut b, "PAL1", "1A1", (300, 60));
    b.tube(("0Z1", "1"), ("0S1", "1"), false);
    b.tube(("0S1", "2"), ("0Z2", "1"), false);
    b.tube(("0Z2", "2"), ("1A1", "1"), false);
    set_kpa(&mut b, "0Z1", supply);
    set_kpa(&mut b, "0Z2", set);
    b
}

#[test]
fn a_reguladora_entrega_o_menor_da_entrada_e_do_ajuste() {
    for class in ["PRV", "PPE2", "PVP1"] {
        for (supply, set) in [(600, 350), (600, 600), (300, 500), (600, 0), (0, 500)] {
            let case = format!("{class} {supply} {set}");
            let mut b = regulated(class, supply, set);
            b.run_ms(1000);
            assert_eq!(b.kpa_at("0Z2", "2"), 0.0, "{case}: sem ar à entrada");
            b.press("0S1");
            b.run_ms(4000);
            assert_eq!(b.kpa_at("0Z2", "1"), f64::from(supply), "{case}: entrada");
            let out = supply.min(set);
            assert_eq!(b.kpa_at("0Z2", "2"), f64::from(out), "{case}: saída");
            assert_eq!(b.position("1A1"), f64::from(u8::from(out > 0)), "{case}");
            // A entrada descarrega pelo botão, e a saída por ela.
            b.release("0S1");
            b.run_ms(4000);
            assert_eq!(b.kpa_at("0Z2", "2"), 0.0, "{case}: depois de largar");
            assert_eq!(b.position("1A1"), 0.0, "{case}: a mola recua");
        }
    }
}

#[test]
fn a_reguladora_nao_alimenta_a_entrada() {
    for class in ["PRV", "PPE2", "PVP1"] {
        let mut b = Bench::new(1);
        fluid(&mut b, class, "0Z2", (150, 120));
        fluid(&mut b, "PPE1", "0Z1", (300, 240));
        fluid(&mut b, "PAL1", "1A1", (60, 330));
        // Abaixo da pressão da fonte, o ar saía pelo alívio.
        set_kpa(&mut b, "0Z2", 600);
        b.tube(("0Z1", "1"), ("0Z2", "2"), false);
        b.tube(("0Z2", "1"), ("1A1", "1"), false);
        b.run_ms(2000);
        assert_eq!(b.kpa_at("0Z2", "2"), 600.0, "{class}");
        assert_eq!(b.kpa_at("0Z2", "1"), 0.0, "{class}: ar ao contrário");
        assert_eq!(b.position("1A1"), 0.0, "{class}");
    }
}

/// Fonte, botão, reguladora de caudal e cilindro: devolve o tempo do avanço e o do recuo (ms).
fn throttled(opening: &str) -> [Option<u64>; 2] {
    let mut b = Bench::new(1);
    fluid(&mut b, "PPE1", "0Z1", (60, 240));
    fluid(&mut b, "PVWM1", "0S1", (60, 180));
    fluid(&mut b, "PVS4", "1V1", (120, 120));
    fluid(&mut b, "PAL1", "1A1", (300, 60));
    b.tube(("0Z1", "1"), ("0S1", "1"), false);
    b.tube(("0S1", "2"), ("1V1", "1"), false);
    b.tube(("1V1", "2"), ("1A1", "1"), false);
    b.set_value("1V1", opening);
    // O cilindro com que se fez a conta.
    for (key, value) in [(BORE, 32.0), (ROD_DIAMETER, 12.0), (MASS, 0.01)] {
        set(&mut b, "1A1", key, value);
    }
    b.tick_ms = 50;
    let time = |b: &mut Bench, to: f64| {
        let ticks = (0..400).find(|_| {
            b.run(1);
            b.position("1A1") == to
        });
        ticks.map(|t| (t + 1) * 50)
    };
    b.press("0S1");
    let out = time(&mut b, 1.0);
    // No fim do curso a câmara ainda acaba de encher.
    b.run_ms(4000);
    b.release("0S1");
    [out, time(&mut b, 0.0)]
}

#[test]
fn a_reguladora_de_caudal_so_trava_num_sentido_e_fecha_com_zero() {
    let ([Some(full), Some(back)], [Some(slow), Some(back_slow)]) =
        (throttled("100 %"), throttled("10 %"))
    else {
        panic!("o cilindro não fez o curso");
    };
    // Calculados à parte, com a válvula de 60 l/min em série e a mola do cilindro.
    near("avanço a 100 %", full as f64, 470.0, 50.0);
    near("avanço a 10 %", slow as f64, 1704.0, 60.0);
    near("recuo a 100 %", back as f64, 2494.0, 80.0);
    near("recuo a 10 %", back_slow as f64, 2595.0, 80.0);
    assert_eq!(throttled("0 %")[0], None, "fechada não deixa avançar");
}

/// O tempo que a saída leva a mudar, em milissegundos, com o piloto ligado de uma vez.
fn delay(class: &str, opening: f64) -> Option<f64> {
    let mut b = Bench::new(1);
    fluid(&mut b, "PPE1", "0Z1", (210, 300));
    fluid(&mut b, "PPE1", "0Z2", (60, 300));
    fluid(&mut b, "PVWM1", "0S1", (60, 210));
    fluid(&mut b, class, "1V1", (210, 150));
    fluid(&mut b, "PAL1", "1A1", (300, 60));
    b.tube(("0Z1", "1"), ("1V1", "1"), false);
    b.tube(("0Z2", "1"), ("0S1", "1"), false);
    b.tube(("0S1", "2"), ("1V1", "12"), false);
    b.tube(("1V1", "2"), ("1A1", "1"), false);
    b.change("1V1", Change::Param(OPENING, opening.to_string()));
    b.tick_ms = 20;
    b.run_ms(2000);
    let rest = if class == "PVG3" { 600.0 } else { 0.0 };
    assert_eq!(b.kpa_at("1V1", "2"), rest, "{class} em repouso");
    b.press("0S1");
    let ticks = (0..500).find(|_| {
        b.run(1);
        (b.kpa_at("1V1", "2") - rest).abs() > 5.0
    })?;
    // Largado o piloto, volta logo ao repouso.
    b.release("0S1");
    b.run_ms(4000);
    assert_eq!(b.kpa_at("1V1", "2"), rest, "{class} de volta");
    Some((ticks + 1) as f64 * 20.0)
}

#[test]
fn o_temporizador_de_ar_demora_o_que_o_deposito_demora_a_encher() {
    for class in ["PVG2", "PVG3"] {
        for (opening, expected) in [(100.0, 111.0), (5.0, 2217.0), (2.0, 5542.0)] {
            let measured = delay(class, opening).expect(class);
            near(&format!("{class} a {opening} %"), measured, expected, 80.0);
        }
        assert_eq!(delay(class, 0.0), None, "{class} fechado nunca comuta");
    }
}

#[test]
fn o_cilindro_comeca_onde_o_ajuste_diz() {
    for class in ["PAL1", "PAL2"] {
        for (position, stroke, expected) in [(0, 200, 0.0), (225, 450, 0.5), (900, 450, 1.0)] {
            let mut b = Bench::new(1);
            fluid(&mut b, class, "1A1", (150, 120));
            b.change("1A1", Change::Param(STROKE, stroke.to_string()));
            b.change("1A1", Change::Param(PISTON_POSITION, position.to_string()));
            for format in ["toml", "json", "qet"] {
                let mut b = b.reopened(format);
                b.tick_ms = 1;
                b.run(1);
                let case = format!("{class} {position}/{stroke} {format}");
                near(&case, b.position("1A1"), expected, 0.01);
            }
        }
    }
}
