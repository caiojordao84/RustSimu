//! Reguladoras, compensadores e pressostatos, contra contas feitas à parte.
//!
//! Os tempos e as pressões em regime vêm da mesma conta de `bloqueio.rs`.

use crate::bloqueio::fonte;
use crate::tratamento::{consumo, deposito, perto, tempo, DEPOSITO};
use fluidos::motor::{Alivio, Comutacao, Dispositivo, MotorFluidos};

const CONTRA: u32 = 3;
const COM: u32 = 4;

fn reguladora(ajuste_kpa: u32, faixa_kpa: f64) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    fonte(&mut m, 1, 600.0);
    m.dispositivos.push(Dispositivo::Regulador {
        id: 2,
        entrada: 1,
        saida: 2,
        ajuste_kpa,
        faixa_kpa,
        nominal_lpm: 300.0,
        alivio: Alivio::Nenhum,
    });
    deposito(&mut m, 2, 1.0);
    m
}

#[test]
fn a_faixa_diz_quanto_a_reguladora_demora_a_abrir() {
    for (faixa, ate, esperado) in [
        (50.0, 300.0, 0.3694),
        (50.0, 395.0, 0.6042),
        (1000.0, 200.0, 0.8421),
    ] {
        let mut m = reguladora(400, faixa);
        let t = tempo(&mut m, DEPOSITO, ate);
        perto("encher", t, esperado, 0.01 + esperado * 0.015);
        m.passo_dt(60.0);
        perto("no fim", m.manometrica_kpa(DEPOSITO), 400.0, 2.0);
    }
}

/// O critério da família: a reguladora segura a pressão com o consumo a mudar.
#[test]
fn a_reguladora_segura_a_pressao_com_o_consumo_a_mudar() {
    let mut m = reguladora(400, 50.0);
    for (lpm, esperado) in [(50.0, 392.82), (200.0, 373.28), (100.0, 386.0)] {
        consumo(&mut m, 2, lpm);
        m.passo_dt(20.0);
        perto("em regime", m.manometrica_kpa(2), esperado, 0.5);
    }
}

/// Um compensador entre 1 e 2, com os pilotos a estas pressões.
fn compensador(abre: bool, contra: f64, com: f64) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    fonte(&mut m, 1, 600.0);
    fonte(&mut m, CONTRA, contra);
    fonte(&mut m, COM, com);
    m.dispositivos.push(Dispositivo::Compensador {
        id: 2,
        a: 1,
        b: 2,
        pilotos: [CONTRA, COM],
        abre,
        ajuste_kpa: 400.0,
        faixa_kpa: 50.0,
        nominal_lpm: 300.0,
    });
    deposito(&mut m, 2, 1.0);
    m
}

#[test]
fn o_compensador_segue_a_diferenca_dos_pilotos() {
    // (abre, contra, com, abertura)
    for (abre, contra, com, abertura) in [
        (false, 0.0, 0.0, 1.0),
        (false, 375.0, 0.0, 0.5),
        (false, 410.0, 0.0, 0.0),
        (false, 600.0, 250.0, 1.0),
        (true, 0.0, 0.0, 0.0),
        (true, 390.0, 0.0, 0.0),
        (true, 425.0, 0.0, 0.5),
        (true, 600.0, 150.0, 1.0),
        (true, 600.0, 250.0, 0.0),
    ] {
        let mut m = compensador(abre, contra, com);
        // Com as pressões dos pilotos já assentes, vê-se quanto passa para a atmosfera.
        m.dispositivos.retain(|d| d.id() != 9);
        m.dispositivos.push(Dispositivo::Escape { id: 8, no: 2 });
        m.passo_dt(1.0);
        // 300 l/min nominais, com o caudal no máximo: 0,0023597 por kPa absoluto.
        let cheio = 300.0 * 0.0023597 * 700.0;
        let passa = m.caudal_lpm(2, 1);
        perto("caudal", passa, cheio * abertura, 1.0);
    }
}

/// Com o piloto ligado à saída, o que fecha é uma reguladora de pressão.
#[test]
fn ligado_a_saida_o_compensador_regula() {
    let mut m = compensador(false, 0.0, 0.0);
    m.dispositivos.retain(|d| d.id() != 100 + CONTRA);
    m.tubos.push((2, CONTRA));
    let t = tempo(&mut m, DEPOSITO, 300.0);
    perto("encher", t, 0.3694, 0.02);
    m.passo_dt(30.0);
    perto("no fim", m.manometrica_kpa(DEPOSITO), 400.0, 1.0);
}

/// Com o piloto ligado à entrada, o que abre é uma válvula de sequência.
#[test]
fn ligado_a_entrada_o_compensador_e_uma_sequencia() {
    let mut m = compensador(true, 0.0, 0.0);
    m.dispositivos.retain(|d| d.id() != 100 + CONTRA);
    m.tubos.push((1, CONTRA));
    fonte(&mut m, 1, 390.0);
    m.passo_dt(5.0);
    perto("espera", m.manometrica_kpa(DEPOSITO), 0.0, 1e-6);
    fonte(&mut m, 1, 600.0);
    m.passo_dt(10.0);
    perto("passa", m.manometrica_kpa(DEPOSITO), 600.0, 1.0);
}

#[test]
fn o_pressostato_atua_no_ajuste_e_volta_com_a_histerese() {
    // (ajuste, histerese, vacuostato, contra, as pressões por ordem e como ele fica)
    type Caso = (f64, f64, bool, Option<f64>, &'static [(f64, bool)]);
    let casos: [Caso; 5] = [
        (
            300.0,
            0.0,
            false,
            None,
            &[(298.0, false), (302.0, true), (298.0, false)],
        ),
        (
            300.0,
            100.0,
            false,
            None,
            &[
                (250.0, false),
                (310.0, true),
                (210.0, true),
                (190.0, false),
                (290.0, false),
            ],
        ),
        (
            -40.0,
            0.0,
            true,
            None,
            &[(0.0, false), (-38.0, false), (-42.0, true), (-38.0, false)],
        ),
        (
            -40.0,
            20.0,
            true,
            None,
            &[(-42.0, true), (-22.0, true), (-18.0, false), (-38.0, false)],
        ),
        // Só conta a diferença.
        (
            300.0,
            0.0,
            false,
            Some(200.0),
            &[(490.0, false), (510.0, true), (400.0, false)],
        ),
    ];
    for (kpa, histerese_kpa, abaixo, contra, passos) in casos {
        let mut m = MotorFluidos::novo();
        fonte(&mut m, 1, 0.0);
        if let Some(outra) = contra {
            fonte(&mut m, 2, outra);
        }
        m.dispositivos.push(Dispositivo::Pressostato {
            id: 5,
            no_ar: 1,
            contra: contra.map(|_| 2),
            comuta: Comutacao {
                kpa,
                histerese_kpa,
                abaixo,
            },
            contato_fechado: false,
        });
        for &(pressao, fechado) in passos {
            fonte(&mut m, 1, pressao);
            m.passo_dt(1.0);
            let agora = m.contato_fechado(5);
            assert_eq!(agora, Some(fechado), "{kpa} ± {histerese_kpa}: {pressao}");
        }
    }
}

/// Uma reguladora sem alívio segura o que a carga lhe empurra; a de três vias deita-o fora.
#[test]
fn o_alivio_deita_fora_o_que_passa_do_ajuste() {
    for (alivio, fim) in [
        (Alivio::Nenhum, 700.0),
        (Alivio::Atmosfera, 400.0),
        (Alivio::Via(3), 400.0),
    ] {
        let mut m = MotorFluidos::novo();
        fonte(&mut m, 1, 800.0);
        m.dispositivos.push(Dispositivo::Regulador {
            id: 2,
            entrada: 1,
            saida: 2,
            ajuste_kpa: 400,
            faixa_kpa: 50.0,
            nominal_lpm: 300.0,
            alivio,
        });
        deposito(&mut m, 2, 1.0);
        for no in [2, DEPOSITO] {
            m.pre_cargas.insert(no, 700.0);
        }
        if alivio != Alivio::Nenhum {
            let t = tempo(&mut m, DEPOSITO, 450.0);
            perto("aliviar", t, 0.3176, 0.01);
            let t = tempo(&mut m, DEPOSITO, 410.0);
            perto("o resto", t, 0.4476 - 0.3176, 0.01);
        }
        m.passo_dt(30.0);
        perto("no fim", m.manometrica_kpa(DEPOSITO), fim, 1.0);
    }
}
