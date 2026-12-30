//! O que dá óleo: bombas que se regulam, a movida a ar, máquinas no mesmo veio e a temperatura.
//!
//! Os números esperados vêm de resolver as mesmas leis à parte, por bisseção, em bar e l/min.

use fluidos::motor::{Comando, Dispositivo, MotorFluidos};
use fluidos::oleo::{DadosBombaDeAr, PassagemOleo, PecaOleo, PistaoOleo, Regulacao, AMBIENTE_C};
use fluidos::rede::Regra;

const T: u32 = 1;
const P: u32 = 2;
const A: u32 = 3;
const H: u32 = 4;
const AR: u32 = 20;
const CAMARA: u32 = 21;
const RESPIRO: u32 = 22;

#[track_caller]
fn perto(o_que: &str, medido: f64, esperado: f64, margem: f64) {
    let erro = (medido - esperado).abs();
    assert!(
        erro <= margem,
        "{o_que}: {medido}, e devia ser {esperado} ± {margem}"
    );
}

fn bomba(lpm: f64, maxima_bar: f64, regulacao: Option<Regulacao>) -> PecaOleo {
    PecaOleo::Bomba {
        id: 10,
        succao: T,
        pressao: P,
        lpm,
        maxima_kpa: maxima_bar * 100.0,
        ligada: true,
        sobrepressao: false,
        regulacao,
    }
}

fn passagem(id: u32, de: u32, para: u32, resistencia: f64) -> PecaOleo {
    let regra = Regra::Livre;
    let comando = None;
    let passagens = vec![PassagemOleo {
        de,
        para,
        resistencia,
        regra,
        comando,
    }];
    PecaOleo::Passagens { id, passagens }
}

/// Uma limitadora com a faixa e a resistência dela (bar).
fn limitadora(id: u32, no: u32, abre: f64, faixa: f64, resistencia: f64) -> PecaOleo {
    PecaOleo::Passagens {
        id,
        passagens: vec![PassagemOleo {
            de: no,
            para: T,
            resistencia,
            regra: Regra::Livre,
            comando: Some(comando(&[(no, 1.0)], abre, faixa)),
        }],
    }
}

/// Em bar.
fn comando(pesos: &[(u32, f64)], limiar: f64, faixa: f64) -> Comando<u32> {
    Comando {
        pesos: pesos.to_vec(),
        limiar_kpa: limiar * 100.0,
        faixa_kpa: faixa * 100.0,
    }
}

fn circuito(pecas: Vec<PecaOleo>) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    m.oleo = pecas;
    m.oleo.push(PecaOleo::Reservatorio { id: 1, no: T });
    m
}

fn passa(m: &mut MotorFluidos, segundos: f64) {
    for _ in 0..(segundos / 0.05).round() as usize {
        m.passo_dt(0.05);
    }
}

fn bar(m: &MotorFluidos, no: u32) -> f64 {
    m.oleo_kpa(no) / 100.0
}

#[test]
fn a_fuga_e_a_limitadora_repartem_o_que_a_bomba_da() {
    // 1450 rpm de 1,6 cm³ são 2,32 l/min; a fuga leva 0,002 l/min por bar.
    let mut m = circuito(vec![
        bomba(2.32, 400.0, None),
        PecaOleo::Fuga {
            id: 11,
            de: P,
            para: T,
            lpm_bar: 0.002,
        },
        limitadora(12, P, 60.0, 10.0, 0.1),
    ]);
    passa(&mut m, 1.0);
    perto("P", bar(&m, P), 60.893, 0.02);
    perto("fuga", m.caudal_lpm(11, P), 0.1218, 0.001);
    perto("limitadora", m.caudal_lpm(12, P), 2.198, 0.003);
}

fn com_sensor_de_carga(resistencia: f64, atraso_s: f64) -> MotorFluidos {
    let regula = Regulacao {
        comandos: vec![
            comando(&[(A, 1.0), (P, -1.0)], -10.5, 1.0),
            comando(&[(P, -1.0)], -60.0, 1.0),
        ],
        atraso_s,
        parte: 0.0,
    };
    circuito(vec![
        bomba(5.1, 66.0, Some(regula)),
        PecaOleo::Fuga {
            id: 13,
            de: P,
            para: T,
            lpm_bar: 1e-4,
        },
        passagem(11, P, A, resistencia),
        limitadora(12, A, 40.0, 0.01, 1e-6),
    ])
}

#[test]
fn a_bomba_com_sensor_de_carga_da_o_que_a_passagem_pede() {
    let mut m = com_sensor_de_carga(4.5, 0.02);
    passa(&mut m, 2.0);
    perto("P", bar(&m, P), 50.202, 0.03);
    perto("caudal", m.caudal_lpm(11, P), 1.5056, 0.01);
    // Uma passagem larga pede mais do que ela tem: fica na cilindrada toda.
    let mut m = com_sensor_de_carga(0.1, 0.02);
    passa(&mut m, 2.0);
    perto("caudal", m.caudal_lpm(11, P), 5.1, 0.03);
}

#[test]
fn das_duas_reguladoras_manda_a_que_mais_fecha() {
    let mut m = com_sensor_de_carga(1.0, 0.02);
    // Sem saída, a carga sobe até ao corte.
    m.oleo.retain(|p| p.id() != 12);
    passa(&mut m, 5.0);
    perto("P", bar(&m, P), 60.0, 0.1);
}

#[test]
fn a_cilindrada_demora_a_mudar() {
    // Depois de t, falta exp(-t / 0,2 s) do caminho.
    let mut m = com_sensor_de_carga(0.1, 0.2);
    for _ in 0..40 {
        m.passo_dt(0.005);
    }
    let Some(PecaOleo::Bomba {
        regulacao: Some(r), ..
    }) = m.peca_oleo(10)
    else {
        panic!("sem bomba");
    };
    perto("parte", r.parte, 1.0 - (-1.0_f64).exp(), 0.01);
}

/// Uma bomba de 0,5 cm³ em 50 mm, com 28 vezes a área do lado do ar.
fn movida_a_ar(ar_kpa: u32, pecas: Vec<PecaOleo>) -> MotorFluidos {
    let mut m = circuito(pecas);
    m.oleo.push(PecaOleo::BombaDeAr {
        id: 30,
        succao: T,
        pressao: P,
        dados: DadosBombaDeAr {
            cilindrada_cm3: 0.5,
            curso_cm: 5.0,
            relacao: 28.0,
            rutura_kpa: 16_000.0,
        },
        ar: [CAMARA, RESPIRO],
        ar_kpa: 0.0,
        pistao: PistaoOleo::default(),
        camara_kpa: 100.0,
        rompida: false,
    });
    m.dispositivos = vec![
        Dispositivo::Fonte { id: 31, no: AR },
        Dispositivo::Deposito {
            id: 30,
            vias: vec![AR],
            interior: CAMARA,
        },
        Dispositivo::Escape {
            id: 30,
            no: RESPIRO,
        },
    ];
    m.fontes_config.insert(31, (f64::from(ar_kpa), 1000.0));
    m
}

fn bomba_de_ar(m: &MotorFluidos) -> (f64, bool) {
    match m.peca_oleo(30) {
        Some(PecaOleo::BombaDeAr {
            pistao, rompida, ..
        }) => (pistao.posicao, *rompida),
        _ => panic!("sem bomba de ar"),
    }
}

#[test]
fn o_ar_empurra_o_oleo_na_relacao_das_areas() {
    // Encravada a meio: 28 × (300 − 20 − 10·x) kPa.
    let mut m = movida_a_ar(300, vec![]);
    passa(&mut m, 2.0);
    let (x, rompida) = bomba_de_ar(&m);
    assert!(x > 0.1 && x < 1.0 && !rompida, "{x}");
    perto("P", bar(&m, P), 28.0 * (2.8 - 0.1 * x), 0.5);
    // Sem o ar, a mola recolhe-a, e a retenção segura o óleo que já saiu.
    let preso = bar(&m, P);
    m.fontes_config.insert(31, (0.0, 1000.0));
    passa(&mut m, 2.0);
    perto("recolhida", bomba_de_ar(&m).0, 0.0, 0.001);
    perto("P", bar(&m, P), preso, 0.3);
}

#[test]
fn com_ar_a_mais_o_disco_rebenta() {
    let mut m = movida_a_ar(700, vec![]);
    for _ in 0..40 {
        m.fontes_config.insert(31, (700.0, 1000.0));
        passa(&mut m, 0.5);
        m.fontes_config.insert(31, (0.0, 1000.0));
        passa(&mut m, 0.5);
    }
    assert!(bomba_de_ar(&m).1);
    assert!(bar(&m, P) <= 161.0, "{}", bar(&m, P));
}

#[test]
fn duas_maquinas_no_mesmo_veio_multiplicam_a_pressao() {
    // 3 partes de 4 vão para o retorno e uma para a saída: 4 vezes a pressão.
    let mut m = circuito(vec![
        bomba(10.0, 400.0, None),
        limitadora(11, P, 50.0, 0.5, 0.0005),
        PecaOleo::Rotativa {
            id: 12,
            lados: [P, T],
            cilindrada_cm3: 3.0,
            atrito: 1e-4,
            inercia: 1e-6,
            externo: 0.0,
            freio: 0.0,
            acoplada: Some(([P, H], 1.0)),
            velocidade: 0.0,
        },
    ]);
    passa(&mut m, 3.0);
    perto("H", bar(&m, H), 4.0 * bar(&m, P), 0.5);
    perto("P", bar(&m, P), 50.0, 0.6);
}

#[test]
fn o_oleo_aquece_onde_perde_pressao_e_o_permutador_arrefece_o() {
    // 100 bar perdidos são 1e7 / (870 · 2000) = 5,75 °C.
    let permutador = |temperatura, aquece| PecaOleo::Permutador {
        id: 12,
        entrada: A,
        saida: T,
        resistencia: 0.001,
        temperatura,
        aquece,
    };
    let mut m = circuito(vec![
        bomba(10.0, 400.0, None),
        passagem(11, P, A, 1.0),
        permutador(80.0, false),
    ]);
    passa(&mut m, 5.0);
    let no_reservatorio = m.temperaturas_oleo[&T];
    perto(
        "subida",
        m.temperaturas_oleo[&A] - no_reservatorio,
        5.75,
        0.05,
    );
    // 10 l/min com mais 5,75 °C, em 5 s, num reservatório de 20 l.
    perto("reservatório", no_reservatorio - AMBIENTE_C, 0.235, 0.02);

    let mut m = circuito(vec![bomba(10.0, 400.0, None), permutador(45.0, true)]);
    m.oleo[1] = PecaOleo::Permutador {
        id: 12,
        entrada: P,
        saida: A,
        resistencia: 0.001,
        temperatura: 45.0,
        aquece: true,
    };
    m.oleo.push(passagem(13, A, T, 0.001));
    passa(&mut m, 5.0);
    perto("aquecido", m.temperaturas_oleo[&A], 45.0, 0.1);
}
