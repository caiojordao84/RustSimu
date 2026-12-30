//! As válvulas que a pressão comuta, o temporizador com reservatório, o sequenciador e o bloco
//! redundante, contra contas feitas à parte.

use fluidos::contrato::EstadoCarretel::{Acionado, Repouso};
use fluidos::contrato::{NoFluido, Valvula};
use fluidos::motor::{
    valvula_3_2_na, valvula_3_2_nc, valvula_5_2, Assento, Carretel, Comando, Dispositivo,
    MotorFluidos, Porta, Sequencia,
};

fn portas(nomes: &[(&str, u32)]) -> Vec<Porta> {
    nomes.iter().map(|&(n, no)| Porta::nova(n, no)).collect()
}

fn fonte(m: &mut MotorFluidos, no: u32, kpa: f64) {
    m.dispositivos.push(Dispositivo::Fonte { id: 100 + no, no });
    m.set_fonte_config(100 + no, kpa, 5000.0);
}

fn poe(m: &mut MotorFluidos, no: u32, kpa: f64) {
    m.set_fonte_config(100 + no, kpa, 5000.0);
}

/// Alimentação em 1, saída tapada em 2, escape em 3 e o sinal em 12.
fn comutada(pesos: f64, limiar_kpa: f64, servo: bool) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    m.dispositivos = vec![
        Dispositivo::Escape { id: 1, no: 3 },
        Dispositivo::Comutada {
            id: 1,
            valvula: valvula_3_2_nc(Repouso, Vec::new()),
            portas: portas(&[("1", 1), ("2", 2), ("3", 3)]),
            sinal: Comando {
                pesos: vec![(12, pesos)],
                limiar_kpa,
                faixa_kpa: 5.0,
            },
            servo: servo.then_some(1),
            nominal_lpm: 100.0,
        },
    ];
    m.litros.insert(2, 0.01);
    fonte(&mut m, 1, 600.0);
    fonte(&mut m, 12, 0.0);
    m
}

#[test]
fn comuta_no_ajuste_e_volta_quando_o_sinal_desce() {
    let mut m = comutada(1.0, 300.0, true);
    for (sinal, saida) in [
        (0.0, 0),
        (299.0, 0),
        (301.0, 600),
        (297.0, 600),
        (294.0, 0),
        (299.0, 0),
    ] {
        poe(&mut m, 12, sinal);
        m.passo_dt(2.0);
        assert_eq!(m.pressao_kpa(2), saida, "{sinal}");
    }
    // Sem ar na via 1 não há com que mover a gaveta.
    poe(&mut m, 12, 400.0);
    poe(&mut m, 1, 0.0);
    m.passo_dt(2.0);
    assert_eq!(m.no(2), NoFluido::Escape, "a saída descarrega pela 3");
}

#[test]
fn a_de_vacuo_comuta_com_menos_pressao() {
    let mut m = comutada(-1.0, 25.0, true);
    for (sinal, saida) in [(0.0, 0), (-24.0, 0), (-26.0, 600), (-21.0, 600), (-19.0, 0)] {
        poe(&mut m, 12, sinal);
        m.passo_dt(2.0);
        assert_eq!(m.pressao_kpa(2), saida, "{sinal}");
    }
}

/// O sinal enche um reservatório por um estrangulador, e esvazia-o por uma retenção.
fn com_reservatorio(abertura: f64, litros: f64, sinal: f64) -> MotorFluidos {
    let mut m = comutada(1.0, 300.0, false);
    if let Some(Dispositivo::Comutada {
        valvula,
        sinal: comando,
        ..
    }) = m.dispositivos.get_mut(1)
    {
        *valvula = valvula_3_2_na(Repouso, Vec::new());
        comando.pesos = vec![(50, 1.0)];
    }
    m.litros.insert(50, litros);
    m.dispositivos.push(Dispositivo::Estrangulamento {
        id: 1,
        a: 12,
        b: 50,
        abertura,
        nominal_lpm: 10.0,
    });
    m.dispositivos.push(Dispositivo::Retencao {
        id: 1,
        entrada: 50,
        saida: 12,
        nominal_lpm: 100.0,
        assento: Assento::default(),
    });
    m.passo_dt(1.0);
    poe(&mut m, 12, sinal);
    m
}

/// Os tempos esperados vêm de integrar o caudal da ISO 6358 à parte.
#[test]
fn o_tempo_e_o_de_encher_o_reservatorio() {
    for (abertura, litros, sinal, segundos) in [
        (100.0, 0.01, 600.0, 0.111),
        (5.0, 0.01, 600.0, 2.217),
        (10.0, 0.05, 600.0, 5.542),
        (10.0, 0.01, 400.0, 1.670),
    ] {
        let mut m = com_reservatorio(abertura, litros, sinal);
        assert_eq!(m.pressao_kpa(2), 600, "normalmente aberta");
        let passos = (1..5000).find(|_| {
            m.passo_dt(0.002);
            m.pressao_kpa(2) < 590
        });
        let medido = passos.expect("comutou") as f64 * 0.002;
        // Mais o passo do cálculo, que é de 10 ms no máximo.
        let folga = segundos * 0.01 + 0.012;
        assert!(
            (medido - segundos).abs() < folga,
            "{abertura} % {litros} l: {medido}, esperado {segundos}"
        );
        // Ao tirar o sinal, a retenção esvazia o reservatório e a válvula volta logo.
        poe(&mut m, 12, 0.0);
        m.passo_dt(1.0);
        assert_eq!(m.pressao_kpa(2), 600);
    }
    let mut fechado = com_reservatorio(0.0, 0.01, 600.0);
    fechado.passo_dt(20.0);
    assert_eq!(fechado.pressao_kpa(2), 600, "fechado nunca comuta");
}

const P: u32 = 1;
const MANUAL: u32 = 2;
const AUTOMATICO: u32 = 3;
const REARME: u32 = 4;

fn sequenciador() -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    let passos = (0..12).map(|n| [10 + n, 30 + n]).collect();
    m.dispositivos.push(Dispositivo::Sequenciador {
        id: 1,
        sequencia: Sequencia {
            alimentacao: P,
            passos,
            manual: MANUAL,
            automatico: AUTOMATICO,
            rearme: REARME,
            passo: 0,
            com_manual: false,
        },
    });
    for (no, kpa) in [(P, 600.0), (MANUAL, 0.0), (AUTOMATICO, 0.0), (REARME, 0.0)] {
        fonte(&mut m, no, kpa);
    }
    for n in 0..12 {
        fonte(&mut m, 30 + n, 0.0);
    }
    m
}

/// Os passos (de 1 a 12) com ar na saída.
fn com_ar(m: &MotorFluidos) -> Vec<u32> {
    let cheio = |n: &u32| m.pressao_kpa(9 + n) > 500;
    (1..=12).filter(cheio).collect()
}

#[test]
fn o_sequenciador_avanca_com_a_confirmacao_do_passo_em_que_esta() {
    let mut m = sequenciador();
    m.passo_dt(1.0);
    assert_eq!(com_ar(&m), [1]);
    // Sem AUTO, a confirmação não conta; com AUTO, só conta a do passo atual.
    poe(&mut m, 30, 600.0);
    m.passo_dt(1.0);
    assert_eq!(com_ar(&m), [1]);
    poe(&mut m, 30, 0.0);
    poe(&mut m, 34, 600.0);
    poe(&mut m, AUTOMATICO, 600.0);
    m.passo_dt(1.0);
    assert_eq!(com_ar(&m), [1]);
    poe(&mut m, 34, 0.0);
    for n in 0..12 {
        poe(&mut m, 30 + n, 600.0);
        m.passo_dt(1.0);
        assert_eq!(com_ar(&m), [(n + 1) % 12 + 1]);
        poe(&mut m, 30 + n, 0.0);
        m.passo_dt(0.1);
    }
}

#[test]
fn cada_impulso_no_manual_avanca_um_passo_e_o_rearme_volta_ao_primeiro() {
    let mut m = sequenciador();
    for passo in 2..=5 {
        poe(&mut m, MANUAL, 600.0);
        m.passo_dt(1.0);
        assert_eq!(com_ar(&m), [passo], "um impulso comprido conta um");
        poe(&mut m, MANUAL, 0.0);
        m.passo_dt(1.0);
        assert_eq!(com_ar(&m), [passo]);
    }
    poe(&mut m, REARME, 600.0);
    m.passo_dt(1.0);
    assert_eq!(com_ar(&m), [1]);
    poe(&mut m, P, 0.0);
    m.passo_dt(1.0);
    assert!(com_ar(&m).is_empty(), "sem alimentação");
}

#[test]
fn um_bloco_redundante_so_atua_com_as_duas_gavetas() {
    let mut m = MotorFluidos::novo();
    for _ in 0..2 {
        let mut gaveta = Carretel::default();
        gaveta.direito.mola_n = 20.0;
        m.dispositivos.push(Dispositivo::Direcional {
            id: 1,
            valvula: Valvula::nova(Repouso, Vec::new(), Vec::new()),
            portas: Vec::new(),
            carretel: Some(Box::new(gaveta)),
        });
    }
    let ligadas = [("1", 1), ("2", 2), ("3", 3), ("4", 4), ("5", 5)];
    m.dispositivos.push(Dispositivo::Redundante {
        id: 1,
        valvula: valvula_5_2(Repouso, Vec::new()),
        portas: portas(&ligadas),
        nominal_lpm: 950.0,
    });
    for no in [3, 5] {
        m.dispositivos.push(Dispositivo::Escape { id: 1, no });
    }
    m.litros.extend([(2, 0.1), (4, 0.1)]);
    fonte(&mut m, 1, 600.0);
    for (forcas, em_2, em_4) in [
        ([0.0, 0.0], 600, 0),
        ([70.0, 0.0], 600, 0),
        ([0.0, 70.0], 600, 0),
        ([70.0, 70.0], 0, 600),
        ([70.0, 0.0], 600, 0),
    ] {
        let mut gavetas = forcas.into_iter();
        for d in &mut m.dispositivos {
            if let Dispositivo::Direcional {
                carretel: Some(c), ..
            } = d
            {
                c.esquerdo.comando_n = gavetas.next().unwrap();
            }
        }
        m.passo_dt(3.0);
        let lidas = [m.pressao_kpa(2), m.pressao_kpa(4)];
        assert_eq!(lidas, [em_2, em_4], "{forcas:?}");
    }
    assert!(m.dispositivos.iter().any(
        |d| matches!(d, Dispositivo::Direcional { valvula, .. } if valvula.estado == Acionado)
    ));
}
