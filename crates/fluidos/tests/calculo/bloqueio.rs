//! Retenções, estranguladores, o contador, os temporizadores e o sensor de anel, contra contas
//! feitas à parte.
//!
//! Os tempos vêm de integrar o caudal da ISO 6358 noutro programa, em passos de 20 µs.

use crate::tratamento::{deposito, perto, tempo, DEPOSITO};
use fluidos::contrato::{Acionamento, EstadoCarretel};
use fluidos::motor::{valvula_3_2_nc, Assento, Dispositivo, Mola, MotorFluidos, Piloto, Porta};

const PILOTO: u32 = 12;
const REARME: u32 = 10;

/// Uma fonte larga no nó `no`, que também serve de piloto.
pub(super) fn fonte(m: &mut MotorFluidos, no: u32, kpa: f64) {
    let id = 100 + no;
    if !m.dispositivos.iter().any(|d| d.id() == id) {
        m.dispositivos.push(Dispositivo::Fonte { id, no });
    }
    m.set_fonte_config(id, kpa, 5000.0);
}

/// Uma retenção de 1 para 2, com uma fonte em 1 e um depósito de 1 l em 2, com o que já lá está.
fn retencao(lpm: f64, assento: Assento, fonte_kpa: f64, no_deposito: f64) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    fonte(&mut m, 1, fonte_kpa);
    m.dispositivos.push(Dispositivo::Retencao {
        id: 2,
        entrada: 1,
        saida: 2,
        nominal_lpm: lpm,
        assento,
    });
    deposito(&mut m, 2, 1.0);
    for no in [2, DEPOSITO] {
        m.pre_cargas.insert(no, no_deposito);
    }
    m
}

fn mola(abre_kpa: f64, faixa_kpa: f64) -> Option<Mola> {
    Some(Mola {
        abre_kpa,
        faixa_kpa,
    })
}

fn piloto(razao: f64, abre: bool) -> Option<Piloto> {
    Some(Piloto {
        no: PILOTO,
        razao,
        abre,
    })
}

fn no_deposito(m: &MotorFluidos) -> f64 {
    m.manometrica_kpa(DEPOSITO)
}

#[test]
fn a_mola_de_uma_retencao_fica_com_a_pressao_dela() {
    for (faixa, ate, esperado) in [
        (50.0, 300.0, 0.8149),
        (50.0, 480.0, 1.4765),
        (1000.0, 200.0, 1.3686),
    ] {
        let assento = Assento {
            mola: mola(100.0, faixa),
            piloto: None,
        };
        let mut m = retencao(136.0, assento, 600.0, 0.0);
        let t = tempo(&mut m, DEPOSITO, ate);
        perto("encher", t, esperado, esperado * 0.02);
        m.passo_dt(60.0);
        // Aos poucos, aproxima-se de 6 bar menos o que a mola pede.
        perto("no fim", no_deposito(&m), 500.0, 3.0 + faixa / 100.0);
        // Ao contrário não passa nada, por muita pressão que haja.
        let cheio = no_deposito(&m);
        fonte(&mut m, 1, 0.0);
        m.passo_dt(5.0);
        perto("segura", no_deposito(&m), cheio, 0.01);
    }
    // Abaixo da mola, nem abre.
    let assento = Assento {
        mola: mola(100.0, 50.0),
        piloto: None,
    };
    let mut m = retencao(136.0, assento, 95.0, 0.0);
    m.passo_dt(10.0);
    perto("fechada", no_deposito(&m), 0.0, 1e-6);
}

/// O piloto levanta a esfera quando a pressão dele, vezes a razão das áreas, vence a diferença
/// entre as vias: 600 / 3,3 = 181,8 kPa.
#[test]
fn o_piloto_que_abre_deixa_o_ar_voltar_para_tras() {
    let assento = Assento {
        mola: None,
        piloto: piloto(3.3, true),
    };
    let mut m = retencao(108.0, assento, 0.0, 600.0);
    fonte(&mut m, PILOTO, 175.0);
    m.passo_dt(5.0);
    perto("ainda fechada", no_deposito(&m), 600.0, 0.1);
    fonte(&mut m, PILOTO, 250.0);
    let t = tempo(&mut m, DEPOSITO, 100.0);
    perto("esvaziar", t, 2.9643, 0.06);
    // Para a frente abre sem piloto.
    let mut m = retencao(108.0, assento, 600.0, 0.0);
    fonte(&mut m, PILOTO, 0.0);
    m.passo_dt(20.0);
    perto("para a frente", no_deposito(&m), 600.0, 2.0);
    // Com a mola, o piloto também a vence a ela: (600 + 100) / 3,3 = 212 kPa.
    let assento = Assento {
        mola: mola(100.0, 50.0),
        ..assento
    };
    for (kpa, segura) in [(205.0, true), (235.0, false)] {
        let mut m = retencao(108.0, assento, 0.0, 600.0);
        fonte(&mut m, PILOTO, kpa);
        m.passo_dt(20.0);
        assert_eq!(
            no_deposito(&m) > 599.0,
            segura,
            "{kpa}: {}",
            no_deposito(&m)
        );
    }
}

#[test]
fn o_piloto_que_fecha_segura_a_esfera() {
    for (razao, mola, kpa, fim) in [
        (3.3, None, 0.0, 600.0),
        // 3,3 × 100 = 330: fecha com 270 no depósito.
        (3.3, None, 100.0, 270.0),
        (3.3, None, 200.0, 0.0),
        (1.0, None, 200.0, 400.0),
        (3.3, mola(100.0, 50.0), 100.0, 170.0),
    ] {
        let assento = Assento {
            mola,
            piloto: piloto(razao, false),
        };
        let mut m = retencao(108.0, assento, 600.0, 0.0);
        fonte(&mut m, PILOTO, kpa);
        m.passo_dt(120.0);
        perto("no fim", no_deposito(&m), fim, 3.0);
    }
    let assento = Assento {
        mola: None,
        piloto: piloto(3.3, false),
    };
    let mut m = retencao(108.0, assento, 600.0, 0.0);
    fonte(&mut m, PILOTO, 100.0);
    let t = tempo(&mut m, DEPOSITO, 200.0);
    perto("encher", t, 0.6744, 0.015);
}

#[test]
fn um_estrangulador_demora_o_mesmo_nos_dois_sentidos() {
    for (abertura, esperado) in [(100.0, 2.038), (50.0, 4.076)] {
        for (a, b) in [(1, 2), (2, 1)] {
            let mut m = MotorFluidos::novo();
            fonte(&mut m, 1, 600.0);
            m.dispositivos.push(Dispositivo::Estrangulamento {
                id: 2,
                a,
                b,
                abertura,
                nominal_lpm: 100.0,
            });
            deposito(&mut m, 2, 1.0);
            let t = tempo(&mut m, DEPOSITO, 500.0);
            perto("encher", t, esperado, esperado * 0.02);
        }
    }
}

#[test]
fn o_contador_desconta_impulsos_e_fica_em_zero_ate_ao_rearme() {
    let mut m = MotorFluidos::novo();
    fonte(&mut m, 1, 600.0);
    fonte(&mut m, PILOTO, 0.0);
    fonte(&mut m, REARME, 0.0);
    m.dispositivos.push(Dispositivo::Contador {
        id: 5,
        valvula: valvula_3_2_nc(EstadoCarretel::Repouso, vec![Acionamento::Piloto]),
        portas: [("1", 1), ("2", 2), ("3", 3)]
            .map(|(nome, no)| Porta::nova(nome, no))
            .into(),
        sinal: PILOTO,
        rearme: REARME,
        a_mao: false,
        contagem: 3,
        faltam: 3,
        com_sinal: false,
    });
    deposito(&mut m, 2, 0.05);
    let faltam = |m: &MotorFluidos| {
        let mut todos = m.dispositivos.iter();
        todos.find_map(|d| match d {
            Dispositivo::Contador { faltam, .. } => Some(*faltam),
            _ => None,
        })
    };
    let pulso = |m: &mut MotorFluidos, no: u32| {
        fonte(m, no, 400.0);
        m.passo_dt(0.5);
        fonte(m, no, 0.0);
        m.passo_dt(0.5);
    };
    for (restam, saida) in [(2, 0.0), (1, 0.0), (0, 600.0), (0, 600.0)] {
        pulso(&mut m, PILOTO);
        assert_eq!(faltam(&m), Some(restam));
        m.passo_dt(2.0);
        perto("saída", no_deposito(&m), saida, 2.0);
    }
    pulso(&mut m, REARME);
    assert_eq!(faltam(&m), Some(3));
    m.passo_dt(2.0);
    perto("depois do rearme", no_deposito(&m), 0.0, 2.0);
    // Um impulso fraco não conta, e um que não acaba conta uma vez.
    fonte(&mut m, PILOTO, 140.0);
    m.passo_dt(1.0);
    assert_eq!(faltam(&m), Some(3));
    fonte(&mut m, PILOTO, 160.0);
    m.passo_dt(1.0);
    fonte(&mut m, PILOTO, 120.0);
    m.passo_dt(1.0);
    fonte(&mut m, PILOTO, 160.0);
    m.passo_dt(1.0);
    assert_eq!(faltam(&m), Some(2));
}

/// Livre, quase todo o ar sai pelo anel; tapado, quase toda a pressão chega ao sinal.
#[test]
fn o_sensor_de_anel_da_sinal_com_um_objeto() {
    for (ocupado, minimo, maximo) in [(false, 0.0, 0.5), (true, 19.0, 20.0)] {
        let mut m = MotorFluidos::novo();
        fonte(&mut m, 1, 20.0);
        m.dispositivos.push(Dispositivo::SensorDeAnel {
            id: 2,
            alimentacao: 1,
            sinal: 2,
            ocupado,
        });
        deposito(&mut m, 2, 0.01);
        m.passo_dt(5.0);
        let sinal = no_deposito(&m);
        assert!((minimo..=maximo).contains(&sinal), "{ocupado}: {sinal}");
    }
}
