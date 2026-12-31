//! O carretel que abre aos poucos ligado a outras peças: o que deixa passar, quando lá chega e o que
//! fica preso ao centro.
//!
//! Os números esperados vêm das fórmulas escritas à mão: em óleo, a queda é R·(q/abertura)².

use fluidos::contrato::NoFluido;
use fluidos::motor::{Dispositivo, MotorFluidos};
use fluidos::oleo::PecaOleo;
use fluidos::rede::{
    condutancia, condutancia_oleo, Aresta, CarretelContinuo, Perfil, Ranhura, Regra,
};

const T: u32 = 1;
const P: u32 = 2;
const A: u32 = 3;
const B: u32 = 4;
const VALVULA: u32 = 20;

fn perto(o_que: &str, medido: f64, esperado: f64, margem: f64) {
    let erro = (medido - esperado).abs();
    assert!(
        erro <= margem,
        "{o_que}: {medido}, e devia ser {esperado} ± {margem}"
    );
}

fn aresta(cheia: f64, ranhura: Ranhura) -> Aresta {
    Aresta {
        de: 0,
        para: 0,
        positiva: true,
        perfil: Perfil {
            sobreposicao: 0.0,
            ranhura,
        },
        cheia,
        fuga: 0.0,
        regra: Regra::Livre,
    }
}

/// Uma bomba de 10 l/min em P, uma 4/3 com 0,1 bar·min²/l² por aresta, e A ligada ao reservatório.
fn de_oleo(ranhura: Ranhura) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    let igual = aresta(condutancia_oleo(0.1), ranhura);
    m.oleo = vec![
        PecaOleo::Reservatorio { id: 1, no: T },
        PecaOleo::Bomba {
            id: 10,
            succao: T,
            pressao: P,
            lpm: 10.0,
            maxima_kpa: 20_000.0,
            ligada: true,
            sobrepressao: false,
            regulacao: None,
        },
        PecaOleo::Proporcional {
            id: VALVULA,
            vias: vec![P, T, A, B],
            carretel: Box::new(CarretelContinuo::quatro_tres(0.005, igual)),
        },
    ];
    m.tubos = vec![(A, T)];
    m
}

fn pede(m: &mut MotorFluidos, pedido: f64) {
    for c in m.carreteis_continuos_mut(VALVULA) {
        c.pedido = pedido;
    }
}

fn posicao(m: &MotorFluidos) -> f64 {
    m.carreteis_continuos(VALVULA).next().unwrap().posicao()
}

fn assenta(m: &mut MotorFluidos) {
    for _ in 0..20 {
        m.passo_dt(0.05);
    }
}

#[test]
fn a_queda_segue_a_abertura_do_carretel() {
    for (ranhura, pedido, abertura) in [
        (Ranhura::Retangular, 1.0, 1.0),
        (Ranhura::Retangular, 0.5, 0.5),
        (Ranhura::Triangular, 0.8, 0.64),
    ] {
        let mut m = de_oleo(ranhura);
        pede(&mut m, pedido);
        assenta(&mut m);
        perto("posição", posicao(&m), pedido, 1e-3);
        let queda = 0.1 * (10.0_f64 / abertura).powi(2);
        perto("queda", m.oleo_kpa(P) / 100.0, queda, 0.005 * queda);
        perto("caudal", m.caudal_lpm(VALVULA, P), 10.0, 0.05);
    }
}

#[test]
fn ao_centro_nao_passa_nada_e_do_outro_lado_a_descarrega() {
    let mut m = de_oleo(Ranhura::Retangular);
    assenta(&mut m);
    // A bomba fica na pressão máxima dela: a válvula fechada não lhe tira o óleo do reservatório.
    perto("fechada", m.caudal_lpm(VALVULA, P), 0.0, 1e-9);
    perto("máxima", m.oleo_kpa(P), 20_000.0, 250.0);
    pede(&mut m, -0.5);
    assenta(&mut m);
    // O óleo vai para B, que está tapado.
    perto("em B", m.oleo_kpa(B), m.oleo_kpa(P), 1.0);
    assert!(m.oleo_kpa(B) > 15_000.0);
}

#[test]
fn a_posicao_nao_depende_do_passo() {
    // Ao fim de um tempo dela, faz 1 − 1/e do caminho.
    let esperado = 1.0 - (-1.0_f64).exp();
    for vezes in [1, 5, 50] {
        for ar in [false, true] {
            let mut m = if ar {
                de_ar()
            } else {
                de_oleo(Ranhura::Retangular)
            };
            pede(&mut m, 1.0);
            for _ in 0..vezes {
                m.passo_dt(0.005 / vezes as f32);
            }
            perto("posição", posicao(&m), esperado, 1e-5);
        }
    }
    let mut m = de_oleo(Ranhura::Retangular);
    for c in m.carreteis_continuos_mut(VALVULA) {
        c.preso = true;
    }
    pede(&mut m, 1.0);
    m.passo_dt(0.05);
    assert_eq!(posicao(&m), 0.0);
}

/// Uma fonte de 6 bar em 1, uma 5/3 de 773 l/min e a via 4 aberta à atmosfera.
fn de_ar() -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    let igual = aresta(condutancia(773.0), Ranhura::Retangular);
    m.set_fonte_config(10, 600.0, 5000.0);
    m.dispositivos = vec![
        Dispositivo::Fonte { id: 10, no: 1 },
        Dispositivo::Proporcional {
            id: VALVULA,
            vias: vec![1, 2, 3, 4, 5],
            carretel: Box::new(CarretelContinuo::cinco_tres(0.005, igual)),
        },
        Dispositivo::Escape { id: 30, no: 4 },
        Dispositivo::Escape { id: 31, no: 3 },
        Dispositivo::Escape { id: 32, no: 5 },
    ];
    m
}

#[test]
fn o_ar_que_passa_e_a_parte_aberta() {
    let passa = |pedido: f64| {
        let mut m = de_ar();
        pede(&mut m, pedido);
        assenta(&mut m);
        m.caudal_lpm(VALVULA, 1)
    };
    let toda = passa(1.0);
    // 773 l/min são de 6 para 5 bar; para a atmosfera o ar vai à velocidade do som, e passa mais.
    assert!(toda > 1000.0, "{toda}");
    perto("metade", passa(0.5), toda / 2.0, 0.005 * toda);
    perto("ao centro", passa(0.0), 0.0, 1e-9);
}

#[test]
fn ao_centro_uma_camara_guarda_a_pressao_e_do_outro_lado_descarrega() {
    let mut m = de_ar();
    // Um tubo tapado na via 2, que enche com o pedido negativo.
    m.tubos = vec![(2, 40)];
    pede(&mut m, -1.0);
    assenta(&mut m);
    perto("cheia", m.manometrica_kpa(2), 600.0, 5.0);
    pede(&mut m, 0.0);
    assenta(&mut m);
    perto("guardada", m.manometrica_kpa(2), 600.0, 5.0);
    assert_ne!(m.no(2), NoFluido::Escape);
    pede(&mut m, 1.0);
    assenta(&mut m);
    perto("descarregada", m.manometrica_kpa(2), 0.0, 1.0);
}
