//! O que a rede de óleo tem de permitir às válvulas: queda, piloto, redução, compensação e divisão.
//!
//! Os números esperados vêm de resolver as mesmas leis à parte, por bisseção, em bar e l/min.

use crate::cilindros_oleo::DadosCilindro;
use crate::oleo::limitadora_entre;
use fluidos::contrato::EstadoCarretel;
use fluidos::motor::MotorFluidos;
use fluidos::oleo::{PassagemOleo, PecaOleo};
use fluidos::rede::{condutancia_oleo, Comando, Gas, Rede, Regra};

const T: u32 = 1;
const P: u32 = 2;
const X: u32 = 3;
const M: u32 = 4;
const A: u32 = 5;
const B: u32 = 6;
const N: u32 = 7;

fn perto(o_que: &str, medido: f64, esperado: f64, margem: f64) {
    let erro = (medido - esperado).abs();
    assert!(
        erro <= margem,
        "{o_que}: {medido}, e devia ser {esperado} ± {margem}"
    );
}

/// Uma bomba que dá `lpm` ao nó `no`.
fn bomba(id: u32, no: u32, lpm: u32) -> PecaOleo {
    PecaOleo::Bomba {
        id,
        succao: T,
        pressao: no,
        lpm: f64::from(lpm),
        maxima_kpa: 40_000.0,
        ligada: true,
        sobrepressao: false,
        regulacao: None,
    }
}

/// Segura a pressão de um nó: a de uma alimentação ou a de uma carga.
fn segura(id: u32, no: u32, bar: u32) -> PecaOleo {
    limitadora_entre(id, [no, T], f64::from(bar) * 100.0)
}

fn passagem(de: u32, para: u32, resistencia: f64) -> PassagemOleo {
    PassagemOleo {
        de,
        para,
        resistencia,
        regra: Regra::Livre,
        comando: None,
    }
}

/// O comando em bar.
fn aberta_por(p: PassagemOleo, pesos: &[(u32, f64)], limiar: f64, faixa: f64) -> PassagemOleo {
    PassagemOleo {
        comando: Some(Comando {
            pesos: pesos.to_vec(),
            limiar_kpa: limiar * 100.0,
            faixa_kpa: faixa * 100.0,
        }),
        ..p
    }
}

fn valvula(id: u32, passagens: Vec<PassagemOleo>) -> PecaOleo {
    PecaOleo::Passagens { id, passagens }
}

fn circuito(pecas: Vec<PecaOleo>) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    m.oleo = pecas;
    m.oleo.push(PecaOleo::Reservatorio { id: 1, no: T });
    m
}

fn assenta(m: &mut MotorFluidos) {
    for _ in 0..20 {
        m.passo_dt(0.05);
    }
}

fn bar(m: &MotorFluidos, no: u32) -> f64 {
    (m.pressoes_oleo[&no] - 100.0) / 100.0
}

#[test]
fn a_queda_e_a_resistencia_vezes_o_quadrado_do_caudal() {
    for (resistencia, lpm) in [(0.1, 10), (0.1, 20), (0.19, 5), (0.001, 60)] {
        let mut m = circuito(vec![
            bomba(10, P, lpm),
            valvula(11, vec![passagem(P, T, resistencia)]),
        ]);
        assenta(&mut m);
        let queda = resistencia * f64::from(lpm * lpm);
        perto("queda", bar(&m, P), queda, queda * 0.002 + 0.006);
        perto("caudal", m.caudal_lpm(11, P), f64::from(lpm), 0.01);
    }
}

#[test]
fn um_piloto_com_mais_area_abre_a_retencao_com_menos_pressao() {
    // Relação 3,3: com 100 bar presos em B, o piloto abre-a acima de 100 / 3,3 = 30,3 bar.
    for (piloto, abre) in [(20, false), (29, false), (32, true), (40, true)] {
        let mut m = circuito(vec![
            bomba(10, X, 1),
            segura(11, X, piloto),
            valvula(
                12,
                vec![
                    PassagemOleo {
                        regra: Regra::Retencao { abre_kpa: 0.0 },
                        ..passagem(A, B, 0.093)
                    },
                    aberta_por(passagem(B, A, 0.093), &[(X, 3.3), (B, -1.0)], 0.0, 1.0),
                ],
            ),
            valvula(13, vec![passagem(A, T, 0.001)]),
        ]);
        m.pressoes_oleo.insert(B, 10_100.0);
        // O piloto leva um instante a subir.
        assenta(&mut m);
        if abre {
            assert!(bar(&m, B) < 2.0, "{piloto} bar: B ficou a {}", bar(&m, B));
        } else {
            perto("preso", bar(&m, B), 100.0, 0.01);
        }
    }
}

#[test]
fn uma_redutora_segura_a_pressao_com_a_alimentacao_e_o_consumo_a_mudar() {
    // Ajuste de 20 bar, faixa de 2, resistência de 0,1; o consumo sai por um orifício.
    for (entrada, consumo, saida, lpm) in [
        (50, 1.0, 19.494, 4.415),
        (80, 1.0, 19.639, 4.432),
        (50, 0.5, 19.291, 6.211),
        (15, 1.0, 13.636, 3.693),
    ] {
        let mut m = circuito(vec![
            bomba(10, P, 20),
            segura(11, P, entrada),
            valvula(
                12,
                vec![aberta_por(passagem(P, A, 0.1), &[(A, -1.0)], -20.0, 2.0)],
            ),
            valvula(13, vec![passagem(A, T, consumo)]),
        ]);
        assenta(&mut m);
        perto("saída", bar(&m, A), saida, 0.05);
        perto("caudal", m.caudal_lpm(13, A), lpm, 0.01);
    }
}

/// Um orifício de 0,24 com um compensador de 6 bar à frente: 5 l/min.
#[test]
fn um_compensador_segura_o_caudal_com_a_carga_a_mudar() {
    for (entrada, carga, lpm) in [
        (100, 20, 4.934),
        (100, 60, 4.903),
        (60, 20, 4.903),
        // Sem pressão que chegue para os dois, dá o que pode.
        (100, 97, 2.357),
    ] {
        let mut m = circuito(vec![
            bomba(10, P, 20),
            segura(11, P, entrada),
            valvula(
                12,
                vec![
                    aberta_por(passagem(P, M, 0.3), &[(M, -1.0), (A, 1.0)], -6.0, 0.5),
                    passagem(M, A, 0.24),
                ],
            ),
            segura(13, A, carga),
        ]);
        assenta(&mut m);
        perto(
            &format!("{entrada}/{carga}"),
            m.caudal_lpm(12, P),
            lpm,
            0.02,
        );
    }
}

fn cilindro(id: u32, a: u32, carga_kpa: u32) -> PecaOleo {
    let dados = DadosCilindro {
        carga_kpa,
        ..DadosCilindro::default()
    };
    dados.duplo(id, a, T)
}

/// Dois orifícios iguais, e depois duas passagens que abrem do lado que leva menos óleo.
fn divisor() -> PecaOleo {
    valvula(
        12,
        vec![
            passagem(P, M, 0.375),
            passagem(P, N, 0.375),
            aberta_por(passagem(M, A, 0.537), &[(M, 1.0), (N, -1.0)], -0.5, 1.0),
            aberta_por(passagem(N, B, 0.537), &[(N, 1.0), (M, -1.0)], -0.5, 1.0),
        ],
    )
}

#[test]
fn com_o_divisor_dois_cilindros_desiguais_andam_a_par() {
    let mut m = circuito(vec![
        bomba(10, P, 10),
        divisor(),
        cilindro(20, A, 1000),
        cilindro(21, B, 4000),
    ]);
    for _ in 0..100 {
        m.passo_dt(0.01);
    }
    // A conta dá 4,933 l/min ao da carga leve e 5,067 ao outro, ou o contrário.
    let [leve, pesado] = [20, 21].map(|id| f64::from(m.pistao(id).unwrap().pos_pm));
    assert!(leve > 300.0, "andaram: {leve}");
    perto("a par", leve / pesado, 1.0, 0.035);
}

#[test]
fn sem_o_divisor_o_da_carga_leve_vai_primeiro() {
    let mut m = circuito(vec![
        bomba(10, P, 10),
        valvula(12, vec![passagem(P, A, 0.01), passagem(P, B, 0.01)]),
        cilindro(20, A, 1000),
        cilindro(21, B, 4000),
    ]);
    for _ in 0..100 {
        m.passo_dt(0.01);
    }
    assert_eq!(m.pistao(21).unwrap().pos_pm, 0);
    assert!(m.pistao(20).unwrap().pos_pm > 600);
}

/// A limitadora abre pela diferença entre P e T: a contrapressão do retorno soma-se.
#[test]
fn a_contrapressao_no_dreno_soma_se_ao_ajuste() {
    let mut m = circuito(vec![
        bomba(10, P, 10),
        limitadora_entre(11, [P, X], 5000.0),
        valvula(12, vec![passagem(X, T, 0.2)]),
    ]);
    assenta(&mut m);
    perto("dreno", bar(&m, X), 20.0, 0.05);
    perto("alívio", bar(&m, P), 70.0, 0.1);
}

/// Numa sequência, o segundo circuito só recebe óleo depois de o primeiro chegar ao ajuste.
#[test]
fn uma_sequencia_espera_pelo_fim_do_primeiro_cilindro() {
    let mut m = circuito(vec![
        bomba(10, P, 10),
        segura(11, P, 80),
        valvula(
            12,
            vec![aberta_por(passagem(P, A, 0.01), &[(P, 1.0)], 40.0, 7.0)],
        ),
        cilindro(20, P, 2000),
        cilindro(21, A, 1000),
    ]);
    let mut juntos = 0;
    for _ in 0..500 {
        m.passo_dt(0.01);
        let [um, dois] = [20, 21].map(|id| m.pistao(id).unwrap().pos_pm);
        juntos += i32::from(dois > 0 && um < 1000);
    }
    assert_eq!(juntos, 0);
    assert_eq!(m.pistao(21).unwrap().pos_pm, 1000);
}

#[test]
fn um_circuito_da_o_mesmo_a_qualquer_ritmo() {
    let corre = |dt: f32, vezes: u32| {
        let mut m = circuito(vec![
            bomba(10, P, 10),
            segura(11, P, 80),
            divisor(),
            cilindro(20, A, 1000),
            cilindro(21, B, 4000),
        ]);
        for _ in 0..vezes {
            m.passo_dt(dt);
        }
        [20, 21].map(|id| f64::from(m.pistao(id).unwrap().pos_pm))
    };
    let certo = corre(0.002, 500);
    for (dt, vezes) in [(0.01, 100), (0.05, 20), (0.1, 10), (0.25, 4)] {
        for (medido, certo) in corre(dt, vezes).into_iter().zip(certo) {
            perto(&format!("em passos de {dt}"), medido, certo, 5.0);
        }
    }
}

#[test]
fn o_gas_de_um_acumulador_segue_o_expoente() {
    // De 30 a 50 bar: 1 − (31/51)^(1/n) litros.
    for (expoente, litros) in [(1.0, 0.39216), (1.4, 0.29925)] {
        let gas = Gas {
            litros: 1.0,
            pre_carga_kpa: 3100.0,
            expoente,
        };
        perto("óleo", gas.oleo(5100.0).0, litros, 1e-5);
        perto("pressão", gas.kpa(litros), 5100.0, 0.1);
        assert_eq!(gas.oleo(3000.0).0, 0.0);

        // Cheio por uma bomba de 6 l/min, demora o que o volume manda.
        let mut rede = Rede::de_oleo();
        let tanque = rede.atmosfera();
        let dentro = rede.volume(3100.0, 0.001);
        rede.volumes[dentro].gas = Some(gas);
        let regra = Regra::Deslocamento {
            lpm: 6.0,
            maxima_kpa: 40_000.0,
        };
        rede.liga(tanque, dentro, 0.0, regra);
        rede.passo(litros / 0.1);
        perto("a encher", rede.volumes[dentro].kpa, 5100.0, 2.0);
    }
}

/// Uma carga que puxa mais do que a bomba dá não inventa óleo: abre-se um vazio e volta a encher.
#[test]
fn o_oleo_que_falta_nao_aparece() {
    let mut rede = Rede::de_oleo();
    let tanque = rede.atmosfera();
    let tubo = rede.volume(1100.0, 0.02);
    let puxa = Regra::Deslocamento {
        lpm: 6.0,
        maxima_kpa: 1000.0,
    };
    rede.liga(tubo, tanque, 0.0, puxa);
    rede.passo(2.0);
    assert!(rede.volumes[tubo].kpa < 1.0, "vazio");
    rede.liga(tanque, tubo, condutancia_oleo(0.1), Regra::Livre);
    rede.ramos.remove(0);
    rede.passo(1.0);
    perto("cheio", rede.volumes[tubo].kpa, 100.0, 0.5);
}

#[test]
fn o_repouso_de_uma_direcional_nao_mexe_num_circuito_parado() {
    use fluidos::motor::Porta;
    use fluidos::oleo::valvula_4_2;
    let portas = [("P", P), ("T", T), ("A", A), ("B", B)];
    let mut m = circuito(vec![PecaOleo::Direcional {
        id: 12,
        valvula: valvula_4_2(EstadoCarretel::Repouso),
        portas: portas.map(|(nome, no)| Porta::nova(nome, no)).to_vec(),
        resistencia: fluidos::oleo::RESISTENCIA,
        carretel: None,
    }]);
    assenta(&mut m);
    for no in [P, A, B] {
        perto("parado", bar(&m, no), 0.0, 1e-6);
    }
}

/// Relação de 3 e ajuste de 100 bar: cada bar no piloto tira 3 à pressão que segura a carga.
#[test]
fn um_contrabalanco_segura_a_carga_ate_o_piloto_o_aliviar() {
    for (piloto, preso) in [(0, 100.63), (20, 40.99), (30, 11.84), (40, 10.0)] {
        let mut m = circuito(vec![
            bomba(10, B, 10),
            valvula(
                12,
                vec![aberta_por(
                    passagem(B, T, 0.1),
                    &[(B, 1.0), (X, 3.0)],
                    100.0,
                    2.0,
                )],
            ),
        ]);
        if piloto > 0 {
            m.oleo.extend([bomba(14, X, 1), segura(11, X, piloto)]);
        }
        assenta(&mut m);
        perto(&format!("piloto a {piloto}"), bar(&m, B), preso, 0.05);
    }
}

/// O compensador deita para o reservatório o que a bomba dá a mais, e segura P 14 bar acima da
/// carga: o orifício de 0,3 deixa passar o mesmo com qualquer uma.
#[test]
fn o_sensor_de_carga_segura_a_bomba_um_pouco_acima_da_carga() {
    for (carga, entrada, lpm) in [
        (20, 34.224, 6.886),
        (60, 74.152, 6.868),
        (120, 134.113, 6.859),
    ] {
        let mut m = circuito(vec![
            bomba(10, P, 20),
            valvula(
                12,
                vec![aberta_por(
                    passagem(P, T, 0.01),
                    &[(P, 1.0), (A, -1.0)],
                    14.0,
                    1.0,
                )],
            ),
            valvula(13, vec![passagem(P, A, 0.3)]),
            segura(15, A, carga),
        ]);
        assenta(&mut m);
        perto(&format!("P com {carga}"), bar(&m, P), entrada, 0.05);
        perto(
            &format!("caudal com {carga}"),
            m.caudal_lpm(13, P),
            lpm,
            0.02,
        );
    }
}

/// Com a limitadora regulada acima do que a bomba dá, quem manda é a bomba, logo no primeiro passo.
#[test]
fn a_pressao_nunca_passa_a_maxima_da_bomba() {
    for (limitadora_kpa, passo) in [(3000.0, 0.001), (3000.0, 0.1), (20_000.0, 0.01)] {
        let mut m = fluidos::motor::MotorFluidos::novo();
        m.oleo = vec![
            PecaOleo::Reservatorio { id: 10, no: 1 },
            PecaOleo::Bomba {
                id: 11,
                succao: 1,
                pressao: 2,
                lpm: 6.0,
                maxima_kpa: 2500.0,
                ligada: true,
                sobrepressao: false,
                regulacao: None,
            },
            crate::oleo::limitadora_entre(12, [2, 1], limitadora_kpa),
        ];
        for n in 0..200 {
            m.passo_dt(passo);
            let kpa = m.oleo_kpa(2);
            assert!(kpa <= 2501.0, "{kpa} kPa no passo {n} de {passo} s");
        }
        let kpa = m.oleo_kpa(2);
        assert!((2400.0..=2501.0).contains(&kpa), "assenta em {kpa} kPa");
    }
}
