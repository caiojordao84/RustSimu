//! Os atuadores de óleo contra contas feitas à mão: velocidades, forças, atritos, amortecimento,
//! dois cilindros frente a frente e o que gira entre batentes.

use std::f64::consts::{PI, TAU};

use fluidos::motor::MotorFluidos;
use fluidos::oleo::{AmortecimentoOleo, AtuadorOleo, PassagemOleo, PecaOleo};
use fluidos::rede::{Comando, Regra};

const T: u32 = 1;
const A: u32 = 2;
const B: u32 = 3;
const C: u32 = 4;
const D: u32 = 5;
const DENTRO: [u32; 2] = [12, 13];

/// Ø 16/10 mm: 2,0106 e 1,2252 cm².
const AREAS: [f64; 2] = [PI * 2.56 / 4.0, PI * 1.56 / 4.0];

#[track_caller]
fn perto(o_que: &str, medido: f64, esperado: f64, margem: f64) {
    assert!(
        (medido - esperado).abs() <= margem,
        "{o_que}: {medido}, e devia ser {esperado} ± {margem}"
    );
}

/// O das fichas: 200 mm, 0,3 kg, 65 N para sair, 55 N a andar e 215 N·s/m.
fn da_ficha() -> AtuadorOleo {
    AtuadorOleo {
        viscoso: 2.15,
        seco_n: 55.0,
        partida_n: 65.0,
        massa_kg: 0.3,
        ..AtuadorOleo::cilindro(AREAS, 20.0)
    }
}

fn bomba(id: u32, no: u32, lpm: f64) -> PecaOleo {
    PecaOleo::Bomba {
        id,
        succao: T,
        pressao: no,
        lpm,
        maxima_kpa: 40_000.0,
        ligada: true,
        sobrepressao: false,
        regulacao: None,
    }
}

/// Uma limitadora que quase não passa do ajuste (bar).
fn limitadora(no: u32, bar: f64) -> PecaOleo {
    PecaOleo::Passagens {
        id: 200 + no,
        passagens: vec![PassagemOleo {
            de: no,
            para: T,
            resistencia: 1e-6,
            regra: Regra::Livre,
            comando: Some(Comando {
                pesos: vec![(no, 1.0)],
                limiar_kpa: bar * 100.0,
                faixa_kpa: 1.0,
            }),
        }],
    }
}

/// O atuador 20, com as vias nestes nós, e uma pressão segura (bar) em cada um dos outros.
fn circuito(atuador: AtuadorOleo, vias: &[u32], pressoes: &[(u32, f64)]) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    let vias = vias.iter().copied().map(Some).collect();
    m.oleo = vec![
        PecaOleo::Reservatorio { id: 1, no: T },
        PecaOleo::atuador(20, vias, atuador),
    ];
    for &(no, bar) in pressoes {
        m.oleo.push(bomba(100 + no, no, 60.0));
        m.oleo.push(limitadora(no, bar));
    }
    m
}

fn posicao(m: &MotorFluidos) -> f64 {
    let p = m.pistao(20).unwrap();
    f64::from(p.pos_pm) / 1e3 + f64::from(p.resto_ppm) / 1e6
}

fn bar(m: &MotorFluidos, no: u32) -> f64 {
    m.oleo_kpa(no) / 100.0
}

fn passa(m: &mut MotorFluidos, segundos: f64) {
    for _ in 0..(segundos / 0.001).round() as usize {
        m.passo_dt(0.001);
    }
}

#[test]
fn a_velocidade_e_a_da_bomba_e_a_pressao_a_que_os_atritos_pedem() {
    // 6 l/min são 100 cm³/s: 49,74 cm/s em 2,0106 cm². Os atritos: 55 + 2,15 · 49,74 = 161,9 N.
    let mut m = circuito(da_ficha(), &[A, T], &[]);
    m.oleo.push(bomba(10, A, 6.0));
    passa(&mut m, 0.1);
    let antes = posicao(&m);
    passa(&mut m, 0.2);
    perto("andou", (posicao(&m) - antes) * 20.0, 0.2 * 49.736, 0.01);
    perto("pressão", bar(&m, A), 161.93 / 2.0106 / 10.0, 0.03);
}

#[test]
fn so_sai_do_lugar_com_a_forca_de_partida() {
    // 65 N em 2,0106 cm² são 3,23 bar.
    for (com, anda) in [(3.0, false), (3.5, true)] {
        let mut m = circuito(da_ficha(), &[A, T], &[(A, com)]);
        passa(&mut m, 1.0);
        assert_eq!(posicao(&m) > 0.01, anda, "{com} bar: {}", posicao(&m));
    }
    // A andar, só tem de vencer os 55 N: 2,74 bar.
    for (com, anda) in [(2.6, false), (2.95, true)] {
        let mut m = circuito(da_ficha(), &[A, T], &[(A, 3.6)]);
        passa(&mut m, 0.3);
        assert!(m.pistao(20).unwrap().vel_pm_s > 0);
        m.oleo.pop();
        m.oleo.push(limitadora(A, com));
        passa(&mut m, 0.5);
        assert_eq!(m.pistao(20).unwrap().vel_pm_s > 0, anda, "{com} bar");
    }
}

#[test]
fn na_vertical_leva_o_peso_e_a_mola_recolhe_o() {
    // 50 kg são 490,5 N, 24,4 bar, mais 3,2 para sair.
    for (com, anda) in [(27.0, false), (28.5, true)] {
        let pesado = AtuadorOleo {
            massa_kg: 50.0,
            ..da_ficha()
        };
        let mut m = circuito(pesado.inclinado(90.0), &[A, T], &[(A, com)]);
        passa(&mut m, 1.0);
        assert_eq!(posicao(&m) > 0.01, anda, "{com} bar");
    }
    // Uma mola de 4 a 10 bar: com 9,74 bar, menos os 2,74 do atrito, para em (7 − 4) / 6.
    let com_mola = AtuadorOleo {
        faces_cm2: vec![AREAS[0]],
        mola_n: [40.0, 100.0].map(|n| n * AREAS[0]),
        ..da_ficha()
    };
    let mut m = circuito(com_mola, &[A], &[(A, 9.74)]);
    passa(&mut m, 4.0);
    perto("mola", posicao(&m), 0.5, 0.01);
}

#[test]
fn a_fuga_interna_deixa_passar_conforme_a_diferenca() {
    // Encostado ao fim, 50 bar com 0,035 l/(min·bar): 1,75 l/min.
    let roto = AtuadorOleo {
        fuga_lpm_bar: 0.035,
        ..da_ficha()
    };
    let mut m = circuito(roto.clone(), &[A, T], &[(A, 50.0)]);
    passa(&mut m, 2.0);
    perto("fim", posicao(&m), 1.0, 0.0);
    let passa_nele: f64 = (m.caudais.iter().filter(|c| c.id == 20))
        .map(|c| c.lpm)
        .sum();
    perto("fuga", passa_nele, 0.035 * bar(&m, A), 0.001);
    perto("fuga", passa_nele, 1.75, 0.02);
    // Num de simples efeito foge para fora.
    let um_lado = AtuadorOleo {
        faces_cm2: vec![AREAS[0]],
        ..roto
    };
    let mut m = circuito(um_lado, &[A], &[(A, 50.0)]);
    passa(&mut m, 2.0);
    let foge = m.caudais.iter().find(|c| c.id == 20).unwrap();
    perto("para fora", foge.lpm, 1.75, 0.02);
}

/// O equilíbrio no amortecimento: 60 bar de um lado, os atritos, e do outro a pressão que a agulha
/// pede para deixar sair o óleo da câmara. A agulha toda aberta deixa 1 m/s com 10 bar.
fn velocidade_no_amortecimento(abertura: f64) -> f64 {
    let (mut menos, mut mais) = (0.0, 500.0);
    for _ in 0..60 {
        let v = (menos + mais) / 2.0;
        let camara_bar = 10.0 * (v / (100.0 * abertura)).powi(2);
        let sobra = 60.0 * 10.0 * AREAS[0] - 55.0 - 2.15 * v - camara_bar * 10.0 * AREAS[1];
        if sobra > 0.0 {
            menos = v;
        } else {
            mais = v;
        }
    }
    menos
}

#[test]
fn o_amortecimento_trava_nos_ultimos_milimetros() {
    for (abertura, segundos) in [(0.1, 0.01), (0.02, 0.05)] {
        let amortecido = AtuadorOleo {
            amortecimento: Some(AmortecimentoOleo {
                comprimento_cm: 1.0,
                lados: [true; 2],
                abertura,
            }),
            ..da_ficha()
        };
        let mut m = circuito(amortecido, &[A, T], &[(A, 60.0)]);
        let PecaOleo::Atuador { camaras, .. } = &mut m.oleo[1] else {
            unreachable!()
        };
        *camaras = DENTRO.map(Some).to_vec();
        while posicao(&m) < 0.955 {
            m.passo_dt(0.0005);
        }
        // O óleo preso recebe o choque e devolve-o: assenta em centésimos.
        passa(&mut m, 0.009);
        let antes = posicao(&m);
        passa(&mut m, segundos);
        let v = (posicao(&m) - antes) * 20.0 / segundos;
        let esperado = velocidade_no_amortecimento(abertura);
        perto(&format!("com {abertura}"), v, esperado, esperado * 0.03);
        passa(&mut m, 2.0);
        perto("chega", posicao(&m), 1.0, 0.0);
    }
}

#[test]
fn dois_cilindros_frente_a_frente_somam_as_quatro_forcas() {
    let par = || AtuadorOleo {
        viscoso: 2.15,
        seco_n: 55.0,
        partida_n: 65.0,
        massa_kg: 0.6,
        ..AtuadorOleo::frente_a_frente(AREAS, 20.0)
    };
    // As vias: A1, B1, A2, B2. Com a mesma pressão nos dois lados não anda.
    for (de_um, do_outro, anda) in [
        (50.0, 50.0, false),
        (50.0, 48.0, false),
        (50.0, 45.0, true),
        (45.0, 50.0, false),
    ] {
        let mut m = circuito(par(), &[A, T, D, T], &[(A, de_um), (D, do_outro)]);
        passa(&mut m, 1.0);
        assert_eq!(posicao(&m) > 0.01, anda, "{de_um} contra {do_outro}");
    }
    // B1 fechada segura o avanço: 60 bar · 2,0106 = pB · 1,2252, menos o que o atrito segura.
    let mut m = circuito(par(), &[A, B, T, T], &[(A, 60.0)]);
    passa(&mut m, 1.0);
    assert!(posicao(&m) < 0.02);
    let forca = 10.0 * (60.0 * AREAS[0] - bar(&m, B) * AREAS[1]);
    assert!(forca.abs() < 65.5, "sobram {forca} N");
    // A segunda haste ajuda: B2 empurra para o mesmo lado que A1.
    let mut m = circuito(par(), &[T, T, T, C], &[(C, 60.0)]);
    passa(&mut m, 1.0);
    perto("por B2", posicao(&m), 1.0, 0.0);
}

#[test]
fn o_rotativo_gira_com_o_caudal_e_faz_o_binario_da_pressao() {
    // 0,1 l por volta a 6 l/min: uma volta por segundo, e meia volta em 0,5 s.
    let gira = AtuadorOleo::rotativo(100.0, 180.0, 0.1, 1e-4, 20.0);
    let mut m = circuito(gira, &[A, T], &[]);
    m.oleo.push(bomba(10, A, 6.0));
    passa(&mut m, 0.1);
    let antes = posicao(&m);
    passa(&mut m, 0.2);
    perto("ângulo", (posicao(&m) - antes) * 180.0, 72.0, 0.2);
    // 20 N·m mais 0,1 · 2π, em 0,1 l por volta: 20,628 · 2π / 1e-4 = 12,96 bar.
    let esperado = (20.0 + 0.1 * TAU) * TAU / 1e-4 / 1e5;
    perto("pressão", bar(&m, A), esperado, 0.05);
    passa(&mut m, 0.4);
    perto("batente", posicao(&m), 1.0, 0.0);
}

#[test]
fn um_medidor_conta_o_oleo_e_as_voltas() {
    let mut m = circuito(da_ficha(), &[B, T], &[]);
    m.oleo.pop();
    m.oleo.push(PecaOleo::Rotativa {
        id: 30,
        lados: [A, T],
        cilindrada_cm3: 8.2,
        atrito: 0.0108,
        inercia: 1e-4,
        externo: 0.0,
        freio: 0.0,
        acoplada: None,
        velocidade: 0.0,
    });
    m.oleo.push(bomba(10, A, 6.0));
    m.totais.insert(30, 0.0);
    passa(&mut m, 2.0);
    perto("litros", m.totais[&30], 0.2, 0.002);
    // 200 cm³ a 8,2 por volta.
    perto("voltas", m.voltas_dadas[&30], 200.0 / 8.2, 0.2);
}

#[test]
fn da_o_mesmo_a_qualquer_ritmo() {
    let corre = |dt: f32| {
        let amortecido = AtuadorOleo {
            amortecimento: Some(AmortecimentoOleo {
                comprimento_cm: 1.0,
                lados: [true; 2],
                abertura: 0.05,
            }),
            ..da_ficha()
        };
        let mut m = circuito(amortecido, &[A, T], &[(A, 60.0)]);
        let PecaOleo::Atuador { camaras, .. } = &mut m.oleo[1] else {
            unreachable!()
        };
        *camaras = DENTRO.map(Some).to_vec();
        let mut segundos = 0.0;
        while posicao(&m) < 1.0 && segundos < 10.0 {
            m.passo_dt(dt);
            segundos += f64::from(dt);
        }
        segundos
    };
    let certo = corre(0.001);
    for dt in [0.01, 0.05, 0.1] {
        let demora = corre(dt);
        assert!(
            demora >= certo - 0.02 && demora <= certo + f64::from(dt) + 0.02,
            "em passos de {dt}: {demora}, e de um milésimo {certo}"
        );
    }
}
