//! Motores de ar e atuadores rotativos, contra contas feitas à mão: o binário é a pressão vezes o
//! volume por radiano, e a velocidade a que o atrito o iguala.

use std::f64::consts::TAU;

use fluidos::contrato::EstadoPistao;
use fluidos::motor::{Atuador, Cilindro, Dispositivo, MotorDeAr, MotorFluidos};

#[track_caller]
fn perto(o_que: &str, medido: f64, esperado: f64, folga: f64) {
    assert!(
        (medido - esperado).abs() <= folga,
        "{o_que}: {medido}, esperado {esperado}"
    );
}

/// O motor 5 com 1 e 2, e uma fonte forte na via `entra`.
fn motor(motor: MotorDeAr, escape: Option<u32>, entra: u32, kpa: f64) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    m.dispositivos = vec![
        Dispositivo::Fonte { id: 1, no: entra },
        Dispositivo::Motor {
            id: 5,
            a: 1,
            b: 2,
            escape,
            motor,
        },
    ];
    m.set_fonte_config(1, kpa, 5000.0);
    m
}

const DA_FICHA: MotorDeAr = MotorDeAr {
    litros_volta: 0.1,
    atrito: 3.0,
    inercia: 0.0001,
    externo: 0.0,
    freia: false,
};

#[test]
fn o_motor_gira_ao_ritmo_em_que_o_atrito_iguala_o_binario() {
    // 600 × 0,1 / 2π = 9,549 N·m; / 3 = 3,183 rad/s = 30,40 rpm; × 0,1 l × 7 = 21,28 l/min.
    for (entra, sinal) in [(1, 1.0), (2, -1.0)] {
        let mut m = motor(DA_FICHA, None, entra, 600.0);
        m.passo_dt(1.0);
        perto("rpm", m.motor_rpm(5).unwrap(), sinal * 30.40, 0.02);
        perto("entra", m.caudal_lpm(5, entra), 21.28, 0.03);
        perto("sai", m.caudal_lpm(5, 3 - entra), -21.28, 0.03);
        perto("voltas", m.voltas_dadas[&5], sinal * 30.40 / 60.0, 0.01);
    }
}

#[test]
fn o_binario_de_fora_abranda_para_ou_inverte() {
    // (9,549 − 5) / 3 = 1,516 rad/s = 14,48 rpm; com 12, −0,817 rad/s = −7,80 rpm.
    for (externo, freia, rpm) in [
        (5.0, false, 14.48),
        (12.0, false, -7.80),
        (5.0, true, 14.48),
        (12.0, true, 0.0),
    ] {
        let peca = MotorDeAr {
            externo,
            freia,
            ..DA_FICHA
        };
        let mut m = motor(peca, None, 1, 600.0);
        m.passo_dt(1.0);
        perto(&format!("{externo}"), m.motor_rpm(5).unwrap(), rpm, 0.03);
    }
}

#[test]
fn a_inercia_demora_o_arranque() {
    // τ = 3 / 3 = 1 s: ao fim dela está a 63,2 % de 30,40 rpm.
    let peca = MotorDeAr {
        inercia: 3.0,
        ..DA_FICHA
    };
    let mut m = motor(peca, None, 1, 600.0);
    for _ in 0..1000 {
        m.passo_dt(0.001);
    }
    perto("rpm", m.motor_rpm(5).unwrap(), 30.40 * 0.632, 0.1);
}

#[test]
fn o_motor_com_escape_faz_o_que_diz_a_placa() {
    let placa = MotorDeAr::da_placa(300.0, 975.0, 0.62, 2.0);
    // Parado faz 1,24 N·m: 1,24 / 300 × 2π = 0,02597 l por volta.
    perto("l por volta", placa.litros_volta, 0.02597, 1e-5);
    for (externo, rpm) in [(0.0, 1950.0), (0.62, 975.0), (1.3, 0.0)] {
        let peca = MotorDeAr {
            externo,
            freia: true,
            inercia: 0.002,
            ..placa
        };
        let mut m = motor(peca, Some(3), 1, 300.0);
        m.passo_dt(3.0);
        perto(&format!("{externo}"), m.motor_rpm(5).unwrap(), rpm, 3.0);
        // Cada volta leva 0,02597 l a 4 bar absolutos: quatro quintos saem por 3.
        let lpm = rpm * 0.02597 * 4.0;
        perto("entra", m.caudal_lpm(5, 1), lpm, 0.5);
        perto("escape", m.caudal_lpm(5, 3), -0.8 * lpm, 0.5);
        perto("a outra via", m.caudal_lpm(5, 2), -0.2 * lpm, 0.5);
    }
}

fn rotativo(cilindro: Cilindro, kpa: f64) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    m.dispositivos = vec![
        Dispositivo::Fonte { id: 1, no: 1 },
        Dispositivo::Atuador {
            id: 5,
            vias: vec![Some(1), Some(2)],
            camaras: Vec::new(),
            atuador: Box::new(Atuador::Cilindro(cilindro)),
            pistao: EstadoPistao::recolhido(),
        },
    ];
    m.set_fonte_config(1, kpa, 5000.0);
    m
}

fn graus(m: &MotorFluidos, todo: f64) -> f64 {
    f64::from(m.pistao(5).unwrap().pos_pm) / 1000.0 * todo
}

#[test]
fn o_rotativo_so_vence_o_binario_que_o_ar_faz() {
    // 0,1 l por volta com 6 bar são 9,549 N·m.
    for (externo, gira) in [(9.4, true), (9.7, false)] {
        let mut m = rotativo(Cilindro::rotativo(0.1, 180.0, 0.1, 0.0001, externo), 600.0);
        m.passo_dt(20.0);
        assert_eq!(graus(&m, 180.0) > 0.0, gira, "{externo}");
    }
    // Atrito de 3: 3,183 rad/s; num segundo, 182 graus de 270.
    let mut m = rotativo(Cilindro::rotativo(0.1, 270.0, 3.0, 0.0001, 0.0), 600.0);
    m.passo_dt(1.0);
    perto("graus", graus(&m, 270.0), 3.183_f64.to_degrees(), 2.0);
}

#[test]
fn o_peso_no_braco_para_onde_iguala_o_ar() {
    // 2 N·m com 6 bar; 1 kg a 0,1 m são 0,981 N·m com o braço na horizontal.
    let volta = 2.0 / 600.0 * TAU;
    let com = |inicio| {
        Cilindro::rotativo(volta, 180.0, 1.0, 0.0001, 0.0).com_braco(1.0, 0.1, Some(inicio))
    };
    // Da esquerda, só arranca acima de 0,981 / 2 × 600 = 294,3 kPa.
    for (kpa, sobe) in [(290.0, false), (300.0, true)] {
        let mut m = rotativo(com(0.0), kpa);
        m.passo_dt(20.0);
        assert_eq!(graus(&m, 180.0) > 0.0, sobe, "{kpa}");
    }
    // De baixo, com metade desse binário, para a 30 graus.
    let mut m = rotativo(com(270.0), 147.15);
    m.passo_dt(20.0);
    perto("graus", graus(&m, 180.0), 30.0, 0.3);
    // Com o eixo na vertical o peso não conta.
    let deitado = Cilindro::rotativo(volta, 180.0, 1.0, 0.0001, 0.0).com_braco(1.0, 0.1, None);
    let mut m = rotativo(deitado, 100.0);
    m.passo_dt(20.0);
    assert_eq!(graus(&m, 180.0), 180.0);
}
