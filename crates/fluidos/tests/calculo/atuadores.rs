//! Cilindros e músculos contra contas feitas à parte: as forças em equilíbrio resolvem-se à mão, e
//! os tempos vêm de integrar o ar e o movimento em passos de 0,4 µs.

use std::f64::consts::PI;

use fluidos::contrato::EstadoPistao;
use fluidos::motor::{Atuador, Cilindro, Dispositivo, Medidas, MotorFluidos, Musculo, Posicoes};

#[track_caller]
fn perto(o_que: &str, medido: f64, esperado: f64, folga: f64) {
    assert!(
        (medido - esperado).abs() <= folga,
        "{o_que}: {medido}, esperado {esperado}"
    );
}

fn posicao(m: &MotorFluidos) -> f64 {
    f64::from(m.pistao(5).unwrap().pos_pm) / 1000.0
}

/// Põe pressão (kPa) num nó; sem ela, abre-o à atmosfera.
fn pressao(m: &mut MotorFluidos, no: u32, kpa: Option<f64>) {
    m.dispositivos.retain(|d| d.id() != 100 + no);
    m.set_fonte_config(100 + no, kpa.unwrap_or(0.0), 5000.0);
    let id = 100 + no;
    m.dispositivos.push(match kpa {
        Some(_) => Dispositivo::Fonte { id, no },
        None => Dispositivo::Escape { id, no },
    });
}

/// O atuador 5, com a via `n` no nó `n + 1` e todas abertas à atmosfera.
fn sozinho(atuador: Atuador, vias: u32, comeca: u16) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    m.dispositivos.push(Dispositivo::Atuador {
        id: 5,
        vias: (1..=vias).map(Some).collect(),
        camaras: Vec::new(),
        atuador: Box::new(atuador),
        pistao: EstadoPistao {
            pos_pm: comeca,
            ..EstadoPistao::recolhido()
        },
    });
    for no in 1..=vias {
        pressao(&mut m, no, None);
    }
    m
}

fn duplo(medidas: Medidas) -> MotorFluidos {
    sozinho(Atuador::Cilindro(medidas.cilindro()), 2, 0)
}

#[test]
fn as_areas_vem_dos_diametros() {
    let simples = Medidas::default();
    let passante = Medidas {
        hastes_mm: [8.0, 8.0],
        ..simples
    };
    let gemeo = Medidas {
        embolos: 2.0,
        ..simples
    };
    let sem_haste = Medidas {
        hastes_mm: [0.0, 0.0],
        ..simples
    };
    for (medidas, [a, b]) in [
        (simples, [PI, 0.84 * PI]),
        (passante, [0.84 * PI, 0.84 * PI]),
        (gemeo, [2.0 * PI, 1.68 * PI]),
        (sem_haste, [PI, PI]),
    ] {
        let areas = medidas.areas_cm2();
        perto("avanço", areas[0], a, 1e-4);
        perto("retorno", areas[1], b, 1e-4);
    }
}

#[test]
fn com_a_pressao_de_referencia_chega_a_velocidade_de_referencia() {
    let mut m = duplo(Medidas {
        curso_mm: 1000.0,
        ..Medidas::default()
    });
    pressao(&mut m, 1, Some(600.0));
    m.passo_dt(0.2);
    let antes = posicao(&m);
    m.passo_dt(0.4);
    perto("m em 0,4 s", posicao(&m) - antes, 0.4, 0.01);
}

/// Com a pressão toda desde o princípio, a massa ganha velocidade com a constante `m / b`.
#[test]
fn a_massa_demora_a_ganhar_velocidade() {
    let mut m = duplo(Medidas {
        massa_kg: 12.0,
        // Sem o que cresce com o quadrado: 120 N a 1 m/s é tudo o que trava.
        referencia_kpa: 1.0,
        ..Medidas::default()
    });
    pressao(&mut m, 1, Some(600.0));
    m.pre_cargas.insert(1, 600.0);
    for _ in 0..100 {
        m.passo_dt(0.001);
    }
    // F = 60 π − 12 = 176,5 N; 147,1 cm/s; τ = 0,1 s; x = v (t − τ (1 − 1/e)).
    let esperado = (60.0 * PI - 12.0) / 1.2 * 0.1 * (-1.0_f64).exp() / 20.0;
    perto("ao fim de 0,1 s", posicao(&m), esperado, 0.003);
}

#[test]
fn a_carga_na_vertical_so_sobe_com_a_pressao_que_a_vence() {
    let medidas = Medidas {
        massa_kg: 10.0,
        angulo_graus: 90.0,
        ..Medidas::default()
    };
    // (10 × 9,81 + 12) / (0,1 π) = 350,5 kPa.
    for (kpa, sobe) in [(345.0, false), (356.0, true)] {
        let mut m = duplo(medidas);
        pressao(&mut m, 1, Some(kpa));
        m.passo_dt(10.0);
        assert_eq!(posicao(&m) > 0.0, sobe, "{kpa}");
    }
    // De cabeça para baixo cai sozinha.
    let mut m = duplo(Medidas {
        angulo_graus: 270.0,
        ..medidas
    });
    m.passo_dt(5.0);
    assert_eq!(posicao(&m), 1.0);
}

#[test]
fn a_mola_para_o_embolo_onde_iguala_o_ar() {
    let medidas = Medidas::default();
    // Recolhe: 12 / (0,1 π) = 38,2 kPa de atrito, e 75 da mola a meio.
    let recolhe = medidas.cilindro().recolhe_com_mola([50.0, 100.0]);
    let mut m = sozinho(Atuador::Cilindro(recolhe), 2, 0);
    pressao(&mut m, 1, Some(113.2));
    m.passo_dt(10.0);
    perto("a meio", posicao(&m), 0.5, 0.01);
    pressao(&mut m, 1, None);
    m.passo_dt(5.0);
    assert_eq!(posicao(&m), 0.0, "sem ar, volta");

    // Avança: 12 / (0,1 × 2,6389) = 45,5 kPa de atrito, do lado da haste.
    let avanca = medidas.cilindro().avanca_com_mola([50.0, 100.0]);
    let mut m = sozinho(Atuador::Cilindro(avanca), 2, 1000);
    m.passo_dt(1.0);
    assert_eq!(posicao(&m), 1.0, "em repouso está avançado");
    pressao(&mut m, 2, Some(120.5));
    m.passo_dt(10.0);
    perto("a meio", posicao(&m), 0.5, 0.01);
    pressao(&mut m, 2, None);
    m.passo_dt(5.0);
    assert_eq!(posicao(&m), 1.0, "sem ar, volta a avançar");
}

/// Fonte de 6 bar, uma passagem de `lpm` para cada câmara, e tubos de 10 ml.
fn entre_passagens(cilindro: Cilindro, lpm: f64) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    let passagem = |id, a, b| Dispositivo::Estrangulamento {
        id,
        a,
        b,
        abertura: 100.0,
        nominal_lpm: lpm,
    };
    m.dispositivos = vec![
        Dispositivo::Fonte { id: 1, no: 1 },
        passagem(2, 1, 2),
        Dispositivo::Atuador {
            id: 5,
            vias: vec![Some(2), Some(3)],
            camaras: vec![Some(12), Some(13)],
            atuador: Box::new(Atuador::Cilindro(cilindro)),
            pistao: EstadoPistao::recolhido(),
        },
        passagem(3, 3, 4),
    ];
    m.set_fonte_config(1, 600.0, 5000.0);
    m
}

fn tempos(m: &mut MotorFluidos, alvos: &[u16]) -> Vec<f64> {
    let mut t = 0.0;
    (alvos.iter())
        .map(|&alvo| {
            while m.pistao(5).unwrap().pos_pm < alvo {
                m.passo_dt(0.0005);
                t += 0.0005;
                assert!(t < 5.0, "não chegou a {alvo}");
            }
            t
        })
        .collect()
}

#[test]
fn o_amortecimento_trava_nos_ultimos_milimetros() {
    let cilindro = Medidas::default().cilindro();
    for (lpm, m_s, esperado) in [
        (60.0, None, [0.1566, 0.2805, 0.2944]),
        (60.0, Some(0.1), [0.1566, 0.2805, 0.3073]),
        (60.0, Some(0.02), [0.1566, 0.2805, 0.3626]),
        (500.0, None, [0.1049, 0.1957, 0.2058]),
        (500.0, Some(0.02), [0.1049, 0.1957, 0.2355]),
    ] {
        let peca = match m_s {
            Some(m_s) => cilindro.clone().amortecido(10.0, [true; 2], m_s),
            None => cilindro.clone(),
        };
        let mut m = entre_passagens(peca, lpm);
        for (medido, esperado) in tempos(&mut m, &[500, 950, 1000]).iter().zip(esperado) {
            perto(&format!("{lpm} {m_s:?}"), *medido, esperado, 0.006);
        }
    }
}

#[test]
fn com_a_agulha_fechada_nao_chega_ao_fim() {
    let cilindro = (Medidas::default().cilindro()).amortecido(10.0, [false, true], 0.0);
    let mut m = entre_passagens(cilindro, 500.0);
    m.passo_dt(5.0);
    assert!((0.95..1.0).contains(&posicao(&m)), "{}", posicao(&m));
}

#[test]
fn as_fugas_gastam_ar_conforme_a_pressao() {
    // 2 l/min por bar com 7 bar absolutos são 14 l/min, enquanto sair pelo menos ao triplo.
    let mut cilindro = Medidas::default().cilindro();
    cilindro.vazamentos.interno = 2.0;
    let mut m = sozinho(Atuador::Cilindro(cilindro.clone()), 2, 1000);
    pressao(&mut m, 1, Some(600.0));
    m.passo_dt(2.0);
    perto("entra em 1", m.caudal_lpm(5, 1), 14.0, 0.1);
    perto("sai em 2", m.caudal_lpm(5, 2), -14.0, 0.1);

    cilindro.vazamentos.interno = 0.0;
    cilindro.vazamentos.via_b = 3.0;
    let mut m = sozinho(Atuador::Cilindro(cilindro), 2, 0);
    pressao(&mut m, 2, Some(400.0));
    m.passo_dt(2.0);
    perto("nada em 1", m.caudal_lpm(5, 1), 0.0, 0.01);
    perto("entra em 2", m.caudal_lpm(5, 2), 15.0, 0.1);
}

#[test]
fn varias_posicoes_para_no_meio_e_no_fim() {
    let novo = |comeca| {
        let atuador = Posicoes {
            cilindro: Medidas::default().cilindro(),
            intermediaria_cm: 8.0,
        };
        sozinho(Atuador::Posicoes(atuador), 3, comeca)
    };
    let mut m = novo(0);
    // Ar em 1: o de trás empurra o da haste até ao fim do curso dele, 80 de 200 mm.
    pressao(&mut m, 1, Some(600.0));
    m.passo_dt(3.0);
    perto("no meio", posicao(&m), 0.4, 0.001);
    // Com 1 e 3, a área toda de um lado vence a do anel do outro: não sai de lá.
    pressao(&mut m, 3, Some(600.0));
    m.passo_dt(3.0);
    perto("preso no meio", posicao(&m), 0.4, 0.001);
    pressao(&mut m, 3, None);
    pressao(&mut m, 2, Some(600.0));
    m.passo_dt(3.0);
    assert_eq!(posicao(&m), 1.0);
    // De volta com 1 e 3, para outra vez no meio, agora encostado pelo outro lado.
    pressao(&mut m, 2, None);
    pressao(&mut m, 3, Some(600.0));
    m.passo_dt(3.0);
    perto("de volta ao meio", posicao(&m), 0.4, 0.001);
    pressao(&mut m, 1, None);
    m.passo_dt(3.0);
    assert_eq!(posicao(&m), 0.0);
    // Também com as duas pressões ao mesmo tempo, e já avançado.
    let mut m = novo(1000);
    pressao(&mut m, 1, Some(600.0));
    pressao(&mut m, 3, Some(600.0));
    m.passo_dt(3.0);
    perto("encostam", posicao(&m), 0.4, 0.001);
}

fn musculo(carga_n: f64) -> Musculo {
    Musculo {
        diametro_mm: 20.0,
        comprimento_mm: 250.0,
        forca_n: 1500.0,
        massa_kg: 0.0,
        carga_n,
        atrito_n: [0.0; 2],
        cilindros: 0,
        cilindro: Medidas::default().cilindro(),
    }
}

/// Encurta até a força da malha igualar a carga e a borracha: `p/6 · F · ((1 − ε)² − 0,5625) /
/// 0,4375 = carga + F · (10 + 10 x) / 600`, com `x = ε / 0,25`.
#[test]
fn o_musculo_encurta_ate_a_forca_igualar_a_carga() {
    for (kpa, carga) in [
        (400.0, 500.0),
        (600.0, 0.0),
        (600.0, 1200.0),
        (200.0, 300.0),
    ] {
        let sobra = |e: f64| {
            let malha = kpa / 600.0 * 1500.0 * ((1.0 - e) * (1.0 - e) - 0.5625) / 0.4375;
            malha - carga - 1500.0 * (10.0 + 40.0 * e) / 600.0
        };
        let (mut menor, mut maior) = (0.0, 0.25);
        for _ in 0..60 {
            let meio = (menor + maior) / 2.0;
            if sobra(meio) > 0.0 {
                menor = meio;
            } else {
                maior = meio;
            }
        }
        let mut m = sozinho(Atuador::Musculo(musculo(carga)), 1, 0);
        pressao(&mut m, 1, Some(kpa));
        m.passo_dt(10.0);
        perto(&format!("{kpa} {carga}"), posicao(&m), menor / 0.25, 0.002);
        pressao(&mut m, 1, None);
        m.passo_dt(10.0);
        assert_eq!(posicao(&m), 0.0, "sem ar estica-se");
    }
    let mut m = sozinho(Atuador::Musculo(musculo(1600.0)), 1, 0);
    pressao(&mut m, 1, Some(600.0));
    m.passo_dt(5.0);
    assert_eq!(posicao(&m), 0.0, "carga a mais");
}

#[test]
fn um_musculo_com_cilindros_soma_as_forcas() {
    let com = |cilindros, curso_mm: f64| {
        let cilindro = Medidas {
            curso_mm,
            ..Medidas::default()
        };
        Musculo {
            cilindros,
            cilindro: cilindro.cilindro(),
            ..musculo(0.0)
        }
    };
    // O curso é o mais curto dos dois: um quarto de 250 mm, ou os 40 mm do cilindro.
    perto("do músculo", com(1, 200.0).curso_cm(), 6.25, 1e-9);
    perto("do cilindro", com(2, 40.0).curso_cm(), 4.0, 1e-9);
    // Dois cilindros com 600 kPa a esticar fazem 377 N, mais 24 de atrito e 25 da borracha: o
    // músculo só os vence a partir de 426 / 1500 × 600 = 170,4 kPa.
    for (kpa, encurta) in [(167.0, false), (174.0, true)] {
        let mut m = sozinho(Atuador::Musculo(com(2, 200.0)), 5, 0);
        pressao(&mut m, 2, Some(600.0));
        pressao(&mut m, 4, Some(600.0));
        m.passo_dt(2.0);
        pressao(&mut m, 1, Some(kpa));
        m.passo_dt(5.0);
        assert_eq!(posicao(&m) > 0.0, encurta, "{kpa}");
    }
    // Só com ar do lado das hastes, os cilindros encurtam-no sozinhos.
    let mut m = sozinho(Atuador::Musculo(com(1, 200.0)), 3, 0);
    pressao(&mut m, 3, Some(600.0));
    m.passo_dt(5.0);
    assert_eq!(posicao(&m), 1.0);
}
