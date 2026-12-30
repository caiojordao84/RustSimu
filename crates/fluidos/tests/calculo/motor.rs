//! O cálculo do ar: válvulas, cilindros, portas lógicas e fins de curso.

use crate::{acionada, cilindro_32, motor_de_ar, Leituras};
use fluidos::contrato::{Acionamento, CursoCilindro, EstadoCarretel, NoFluido, Valvula};
use fluidos::motor::{
    valvula_3_2_nc, valvula_5_2, valvula_5_3, Alivio, Assento, Carretel, Centro53, Dispositivo,
    Ejecao, Haste, Lado, MotorFluidos, Porta, RETENCAO_LPM,
};

/// Circuito didático: fonte —(1)— 5/2 —(2/4)— cilindro; escapes 3 e 5.
///
/// Nós: 10=fonte/P, 20=via2 (retorno), 40=via4 (avanço), 30=esc3, 50=esc5.
fn circuito_5_2_cilindro(estado: EstadoCarretel) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    for n in [10u32, 20, 30, 40, 50] {
        m.garante_no(n);
    }
    m.dispositivos.push(Dispositivo::Fonte { id: 1, no: 10 });
    m.dispositivos.push(Dispositivo::Escape { id: 2, no: 30 });
    m.dispositivos.push(Dispositivo::Escape { id: 3, no: 50 });
    m.dispositivos.push(Dispositivo::Direcional {
        id: 4,
        valvula: valvula_5_2(estado, vec![Acionamento::Manual]),
        portas: vec![
            Porta::nova("1", 10),
            Porta::nova("2", 20),
            Porta::nova("3", 30),
            Porta::nova("4", 40),
            Porta::nova("5", 50),
        ],
        carretel: None,
    });
    m.dispositivos.push(cilindro_32(5, 40, Some(20)));
    m
}

/// Liga um pressostato a um nó: um borne solto está aberto à atmosfera, e assim fica tapado.
fn tapa(m: &mut MotorFluidos, no: u32) {
    m.dispositivos.push(Dispositivo::Pressostato {
        id: 900 + no,
        no_ar: no,
        contra: None,
        comuta: crate::QUALQUER_PRESSAO,
        contato_fechado: false,
    });
}

/// Se o valor está à volta do que a conta à parte dá.
fn perto(o_que: &str, medido: f32, esperado: f32, margem: f32) {
    let erro = (medido - esperado).abs();
    assert!(erro <= margem, "{o_que}: {medido}, devia ser {esperado}");
}

fn set_carretel(m: &mut MotorFluidos, id: u32, estado: EstadoCarretel) {
    for d in &mut m.dispositivos {
        if let Dispositivo::Direcional { id: i, valvula, .. } = d {
            if *i == id {
                valvula.estado = estado;
            }
        }
    }
}

#[test]
fn cinco_dois_em_repouso_isola_avanco() {
    let mut m = circuito_5_2_cilindro(EstadoCarretel::Repouso);
    m.passo();
    // Repouso: 1–2 e 4–5 → retorno pressurizado, avanço no escape.
    assert_eq!(m.no(20), NoFluido::Suprimento);
    assert_eq!(m.no(40), NoFluido::Escape);
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
}

#[test]
fn cinco_dois_acionada_avanca_e_soltar_recolhe() {
    let mut m = circuito_5_2_cilindro(EstadoCarretel::Repouso);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));

    set_carretel(&mut m, 4, EstadoCarretel::Acionado);
    m.passo();
    // Acionado: 1–4 e 2–3 → avanço pressurizado, retorno no escape.
    assert_eq!(m.no(40), NoFluido::Suprimento);
    assert_eq!(m.no(20), NoFluido::Escape);
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));

    set_carretel(&mut m, 4, EstadoCarretel::Repouso);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
}

#[test]
fn pvs1_ou_quatro_combinacoes() {
    // Nós: 1=A, 2=B, 3=saída. Fontes opcionais em A/B.
    let casos = [
        (false, false, NoFluido::SemPressao),
        (true, false, NoFluido::Suprimento),
        (false, true, NoFluido::Suprimento),
        (true, true, NoFluido::Suprimento),
    ];
    for (fa, fb, esperado) in casos {
        let mut m = MotorFluidos::novo();
        for n in [1u32, 2, 3] {
            m.garante_no(n);
        }
        if fa {
            m.dispositivos.push(Dispositivo::Fonte { id: 10, no: 1 });
        }
        if fb {
            m.dispositivos.push(Dispositivo::Fonte { id: 11, no: 2 });
        }
        m.dispositivos.push(Dispositivo::Alternancia {
            id: 1,
            a: 1,
            b: 2,
            saida: 3,
        });
        for n in [1, 2, 3] {
            tapa(&mut m, n);
        }
        m.passo();
        assert_eq!(m.no(3), esperado, "PVS1 A={fa} B={fb}");
    }
}

#[test]
fn pvs3_e_quatro_combinacoes() {
    let casos = [
        (false, false, NoFluido::SemPressao),
        (true, false, NoFluido::SemPressao),
        (false, true, NoFluido::SemPressao),
        (true, true, NoFluido::Suprimento),
    ];
    for (fa, fb, esperado) in casos {
        let mut m = MotorFluidos::novo();
        for n in [1u32, 2, 3] {
            m.garante_no(n);
        }
        if fa {
            m.dispositivos.push(Dispositivo::Fonte { id: 10, no: 1 });
        }
        if fb {
            m.dispositivos.push(Dispositivo::Fonte { id: 11, no: 2 });
        }
        m.dispositivos.push(Dispositivo::DuasPressoes {
            id: 1,
            a: 1,
            b: 2,
            saida: 3,
        });
        for n in [1, 2, 3] {
            tapa(&mut m, n);
        }
        m.passo();
        assert_eq!(m.no(3), esperado, "PVS3 A={fa} B={fb}");
    }
}

/// Uma 3/2 fechada com mola, que a haste do cilindro 5 aciona numa das pontas. As vias 1, 2 e 3
/// ficam em `no` e nos dois seguintes.
fn fim_de_curso(id: u32, avancado: bool, no: u32) -> Dispositivo {
    let mut carretel = Carretel::default();
    carretel.direito.mola_n = 20.0;
    carretel.esquerdo = Lado {
        haste: Some(Haste {
            cilindro: 5,
            avancado,
            so_a_passar: false,
            forca_n: 100.0,
        }),
        ..Lado::default()
    };
    Dispositivo::Direcional {
        id,
        valvula: valvula_3_2_nc(EstadoCarretel::Repouso, vec![Acionamento::Mecanico]),
        portas: (0..3)
            .map(|k| Porta::nova((k + 1).to_string(), no + k))
            .collect(),
        carretel: Some(Box::new(carretel)),
    }
}

#[test]
fn fim_de_curso_so_no_curso_correspondente() {
    // Cilindro id=5; FC avanço id=6 (ativo em Avancado); FC retorno id=7.
    let mut m = circuito_5_2_cilindro(EstadoCarretel::Repouso);
    // Nós extras para as 3/2 dos fins de curso (não precisam alimentar o cilindro).
    for n in [60u32, 61, 62, 70, 71, 72] {
        m.garante_no(n);
    }
    m.dispositivos.push(Dispositivo::Fonte { id: 20, no: 60 });
    m.dispositivos.push(Dispositivo::Escape { id: 21, no: 62 });
    m.dispositivos.push(Dispositivo::Fonte { id: 22, no: 70 });
    m.dispositivos.push(Dispositivo::Escape { id: 23, no: 72 });

    for (id, avancado, no) in [(6, true, 60), (7, false, 70)] {
        m.dispositivos.push(fim_de_curso(id, avancado, no));
    }

    tapa(&mut m, 61);
    tapa(&mut m, 71);

    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
    assert!(!acionada(&m, 6));
    assert!(acionada(&m, 7));
    // FC retorno acionado: 1–2 → nó 71 recebe suprimento.
    assert_eq!(m.no(71), NoFluido::Suprimento);
    // FC avanço em repouso: 2–3 → nó 61 no escape.
    assert_eq!(m.no(61), NoFluido::Escape);

    set_carretel(&mut m, 4, EstadoCarretel::Acionado);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    assert!(acionada(&m, 6));
    assert!(!acionada(&m, 7));
    assert_eq!(m.no(61), NoFluido::Suprimento);
    assert_eq!(m.no(71), NoFluido::Escape);
}

#[test]
fn cilindro_simples_mola_recolhe() {
    let mut m = MotorFluidos::novo();
    m.garante_no(1);
    m.dispositivos.push(Dispositivo::Fonte { id: 1, no: 1 });
    m.dispositivos.push(cilindro_32(2, 1, None));
    m.passo();
    assert_eq!(m.curso_cilindro(2), Some(CursoCilindro::Avancado));

    // Remove a fonte → mola.
    m.dispositivos
        .retain(|d| !matches!(d, Dispositivo::Fonte { .. }));
    m.passo();
    assert_eq!(m.curso_cilindro(2), Some(CursoCilindro::Recolhido));
}

#[test]
fn curso_continuo_avanca_em_varios_ticks() {
    let mut m = circuito_5_2_cilindro(EstadoCarretel::Acionado);
    let mut prev = 0u16;
    let mut viu_intermediario = false;
    for _ in 0..40 {
        m.passo_dt(0.05);
        let p = m.pistao(5).expect("pistao").pos_pm;
        if p > 50 && p < 950 {
            viu_intermediario = true;
        }
        assert!(p >= prev, "posição não deve recuar sob avanço contínuo");
        prev = p;
        if p >= 950 {
            break;
        }
    }
    assert!(viu_intermediario, "deve atravessar posições intermediárias");
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    assert!(m.pistao(5).unwrap().no_avancado());
}

#[test]
fn p72_retencao_unidirecional() {
    use fluidos::motor::Dispositivo;
    let mut m = MotorFluidos::novo();
    m.garante_no(1);
    m.garante_no(2);
    m.dispositivos.push(Dispositivo::Fonte { id: 1, no: 1 });
    m.dispositivos.push(Dispositivo::Retencao {
        id: 2,
        entrada: 1,
        saida: 2,
        nominal_lpm: RETENCAO_LPM,
        assento: Assento::default(),
    });
    tapa(&mut m, 2);
    m.passo();
    assert_eq!(m.no(2), NoFluido::Suprimento);

    // Inverso: fonte na saída não alimenta a entrada.
    let mut m2 = MotorFluidos::novo();
    m2.garante_no(1);
    m2.garante_no(2);
    m2.dispositivos.push(Dispositivo::Fonte { id: 1, no: 2 });
    m2.dispositivos.push(Dispositivo::Retencao {
        id: 2,
        entrada: 1,
        saida: 2,
        nominal_lpm: RETENCAO_LPM,
        assento: Assento::default(),
    });
    tapa(&mut m2, 1);
    m2.passo();
    assert_eq!(m2.no(1), NoFluido::SemPressao);
}

#[test]
fn p72_temporizador_nf_abre_apos_atraso() {
    use fluidos::contrato::{Acionamento, EstadoCarretel};
    use fluidos::motor::{valvula_3_2_nc, Dispositivo, Porta};
    let mut m = MotorFluidos::novo();
    for n in [10u32, 20, 30] {
        m.garante_no(n);
    }
    m.dispositivos.push(Dispositivo::Fonte { id: 1, no: 10 });
    m.dispositivos.push(Dispositivo::Escape { id: 9, no: 30 });
    m.dispositivos.push(Dispositivo::Temporizador {
        id: 2,
        valvula: valvula_3_2_nc(EstadoCarretel::Repouso, vec![Acionamento::Piloto]),
        portas: vec![
            Porta {
                nome: "1".into(),
                no: 10,
            },
            Porta {
                nome: "2".into(),
                no: 20,
            },
            Porta {
                nome: "3".into(),
                no: 30,
            },
        ],
        normalmente_aberto: false,
        atraso_ms: 200,
        acumulado_ms: 0.0,
        sinal: 10,
    });
    tapa(&mut m, 20);
    m.passo_dt(0.05);
    assert_ne!(m.no(20), NoFluido::Suprimento, "ainda fechado");
    for _ in 0..6 {
        m.passo_dt(0.05);
    }
    assert_eq!(m.no(20), NoFluido::Suprimento, "abriu após atraso");
}

#[test]
fn p72_bomba_vacuo_e_motor() {
    use fluidos::motor::Dispositivo;
    let mut m = MotorFluidos::novo();
    m.garante_no(1);
    m.dispositivos
        .push(Dispositivo::BombaVacuo { id: 1, no: 1 });
    m.passo();
    assert_eq!(m.no(1), NoFluido::Escape);

    let mut m2 = MotorFluidos::novo();
    m2.garante_no(1);
    m2.garante_no(2);
    m2.dispositivos.push(Dispositivo::Fonte { id: 1, no: 1 });
    m2.dispositivos.push(motor_de_ar(2, 1, 2));
    m2.passo();
    assert_eq!(m2.no(2), NoFluido::Escape, "descarrega pela via solta");
    assert_eq!(m2.motor_girando(2), Some(true));
    assert!(m2.caudal_lpm(2, 1) > 1.0);
    assert_eq!(m2.caudal_lpm(2, 1), -m2.caudal_lpm(2, 2));
}

#[test]
fn par2_precisa_de_alimentacao_e_descarga() {
    for (a, b) in [(1, 2), (2, 1)] {
        let mut m = MotorFluidos::novo();
        m.dispositivos.push(motor_de_ar(1, a, b));
        m.dispositivos.push(Dispositivo::Fonte { id: 2, no: 1 });
        m.passo();
        assert_eq!(m.motor_girando(1), Some(true), "saída livre");
        m.set_fonte_config(2, 600.0, 0.0);
        // Ainda gasta o ar que ficou no tubo.
        m.passo_dt(10.0);
        assert_eq!(m.motor_girando(1), Some(false), "sem vazão");
        m.set_fonte_config(2, 600.0, 1000.0);
        m.dispositivos.push(Dispositivo::Fonte { id: 3, no: 2 });
        m.passo();
        assert_eq!(m.motor_girando(1), Some(false), "duas vias sob pressão");
        m.dispositivos.pop();
        m.tubos.push((2, 3));
        m.passo();
        assert_eq!(m.motor_girando(1), Some(false), "saída bloqueada");
        m.dispositivos.push(Dispositivo::Escape { id: 4, no: 3 });
        m.passo();
        assert_eq!(m.motor_girando(1), Some(true), "escape ligado");
        assert_eq!(m.pressao_kpa(1), 600);
        assert_eq!(m.no(2), NoFluido::Escape);
        assert_eq!(m.pressao_kpa(2), 0);
    }
}

#[test]
fn ejetor_aspira_em_2_com_ar_em_1_e_escape_em_3() {
    let mut m = MotorFluidos::novo();
    m.dispositivos.push(Dispositivo::Ejetor {
        id: 1,
        alimentacao: 1,
        succao: 2,
        escape: 3,
        ejecao: Ejecao::default(),
    });
    m.dispositivos.push(Dispositivo::Fonte { id: 2, no: 10 });
    m.dispositivos.push(Dispositivo::Retencao {
        id: 3,
        entrada: 10,
        saida: 11,
        nominal_lpm: RETENCAO_LPM,
        assento: Assento::default(),
    });
    m.tubos.extend([(11, 1), (2, 20)]);
    m.passo();
    // O ejetor gasta ar: a retenção que o alimenta perde perto de 1 kPa.
    perto("alimentação", m.manometrica_kpa(1) as f32, 599.0, 1.0);
    perto("consumo", m.caudal_lpm(1, 1) as f32, 11.6, 0.1);
    perto("vácuo", m.manometrica_kpa(20) as f32, -85.0, 0.1);
    assert_eq!(m.pressao_kpa(2), 0);
    assert_eq!(m.no(3), NoFluido::Escape);
    assert_eq!(m.nos_vacuo, [2, 20].into());

    // O bocal esvazia o trecho entre a retenção e o ejetor ao cortar a alimentação.
    m.set_fonte_config(2, 0.0, 1000.0);
    m.passo();
    assert_eq!(m.pressao_kpa(1), 0);
    assert!(m.nos_vacuo.is_empty());

    // Com a sucção aberta à atmosfera não se estabelece vácuo.
    m.set_fonte_config(2, 600.0, 1000.0);
    m.dispositivos.push(Dispositivo::Escape { id: 4, no: 20 });
    m.passo();
    perto("alimentação", m.manometrica_kpa(1) as f32, 599.0, 1.0);
    assert!(m.nos_vacuo.is_empty());
}

fn troca_valvula(m: &mut MotorFluidos, nova: Valvula) {
    for d in &mut m.dispositivos {
        if let Dispositivo::Direcional { valvula, .. } = d {
            *valvula = nova.clone();
        }
    }
}

/// Segundos até o cilindro chegar a `alvo` (milésimos do curso).
fn tempo_ate(m: &mut MotorFluidos, alvo: u16) -> f32 {
    for n in 1..=3000 {
        m.passo_dt(0.01);
        if m.pistao(5).unwrap().pos_pm == alvo {
            return n as f32 / 100.0;
        }
    }
    panic!("não chegou a {alvo}");
}

/// Cilindro com uma reguladora entre a válvula (40) e a câmara de avanço (41).
fn com_reguladora(a: u32, b: u32) -> MotorFluidos {
    let mut m = circuito_5_2_cilindro(EstadoCarretel::Acionado);
    for d in &mut m.dispositivos {
        if let Dispositivo::Atuador { vias, .. } = d {
            vias[0] = Some(41);
        }
    }
    m.dispositivos.push(Dispositivo::Estrangulamento {
        id: 6,
        a,
        b,
        abertura: 25.0,
        nominal_lpm: 85.0,
    });
    m.dispositivos.push(Dispositivo::Retencao {
        id: 6,
        entrada: b,
        saida: a,
        nominal_lpm: 110.0,
        assento: Assento::default(),
    });
    m
}

/// Os tempos vêm de integrar à parte o ar das duas câmaras, em passos de 2 µs: válvula de 60 l/min,
/// cilindro de 32 × 200 mm a 1 m/s com 6 bar, e tubos de 10 ml.
#[test]
fn o_curso_demora_o_que_o_ar_demora_a_entrar_e_a_sair() {
    let mut m = circuito_5_2_cilindro(EstadoCarretel::Acionado);
    perto(
        "avanço, da câmara vazia",
        tempo_ate(&mut m, 1000),
        0.404,
        0.015,
    );
    m.passo_dt(5.0);
    set_carretel(&mut m, 4, EstadoCarretel::Repouso);
    // Para recuar, primeiro tem de sair o ar que o segurava.
    perto("recuo", tempo_ate(&mut m, 0), 0.996, 0.025);
}

#[test]
fn reguladora_abranda_so_o_sentido_que_regula() {
    // Um quarto da abertura: 85 l/min × 25 %. Regulada à entrada e virada ao contrário.
    for (a, b, avanco, recuo) in [(40, 41, 0.703, 1.066), (41, 40, 0.431, 2.388)] {
        let mut m = com_reguladora(a, b);
        perto("avanço", tempo_ate(&mut m, 1000), avanco, 0.02);
        m.passo_dt(5.0);
        set_carretel(&mut m, 4, EstadoCarretel::Repouso);
        perto("recuo", tempo_ate(&mut m, 0), recuo, 0.04);
    }
}

#[test]
fn cinco_tres_para_a_meio_consoante_o_centro() {
    for centro in [Centro53::Fechado, Centro53::Escape, Centro53::Pressao] {
        let mut m = circuito_5_2_cilindro(EstadoCarretel::Repouso);
        m.passo_dt(2.0);
        troca_valvula(&mut m, valvula_5_3(EstadoCarretel::Acionado, centro));
        while m.pistao(5).unwrap().pos_pm < 300 {
            m.passo_dt(0.01);
        }
        set_carretel(&mut m, 4, EstadoCarretel::Centro);
        m.passo_dt(1.0);
        let parado = m.pistao(5).unwrap().pos_pm;
        let presas = [40, 20].map(|n| m.manometrica_kpa(n));
        m.passo_dt(1.0);
        let depois = m.pistao(5).unwrap().pos_pm;
        match centro {
            Centro53::Fechado => {
                // Desliza até as forças se equilibrarem, e fica com o ar das duas câmaras preso.
                assert!((300..700).contains(&parado), "{parado}");
                assert_eq!(depois, parado);
                for (n, antes) in [(40, presas[0]), (20, presas[1])] {
                    perto("presa", m.manometrica_kpa(n) as f32, antes as f32, 0.01);
                }
                let forca = presas[0] - presas[1] * 0.859;
                assert!(presas[0] > 100.0 && forca.abs() < 16.0, "{presas:?}");
            }
            Centro53::Escape => {
                assert_eq!(depois, parado);
                assert_eq!(m.no(40), NoFluido::Escape);
                assert_eq!(m.no(20), NoFluido::Escape);
            }
            Centro53::Pressao => {
                // Com a mesma pressão dos dois lados, a área da haste empurra para fora.
                assert_eq!(depois, 1000);
                assert_eq!(m.no(20), NoFluido::Suprimento);
            }
        }
    }
}

#[test]
fn retencao_segura_o_ar_quando_a_fonte_falha() {
    let mut m = MotorFluidos::novo();
    m.dispositivos = vec![
        Dispositivo::Fonte { id: 1, no: 10 },
        Dispositivo::Retencao {
            id: 2,
            entrada: 10,
            saida: 11,
            nominal_lpm: RETENCAO_LPM,
            assento: Assento::default(),
        },
        Dispositivo::Pressostato {
            id: 3,
            no_ar: 12,
            contra: None,
            comuta: crate::QUALQUER_PRESSAO,
            contato_fechado: false,
        },
    ];
    m.tubos.push((11, 12));
    m.passo_dt(0.04);
    assert_eq!(m.pressao_kpa(12), 600);
    m.set_fonte_config(1, 0.0, 1000.0);
    for _ in 0..10 {
        m.passo_dt(0.04);
    }
    assert_eq!(m.pressao_kpa(12), 600);
    assert_eq!(m.contato_fechado(3), Some(true));
    m.dispositivos.push(Dispositivo::Escape { id: 4, no: 12 });
    m.passo_dt(0.04);
    assert_eq!(m.pressao_kpa(12), 0);
    assert_eq!(m.contato_fechado(3), Some(false));
}

/// Fonte a `entrada_kpa` no nó 1, reguladora de 1 para 2 e um cilindro simples em 2.
fn circuito_regulado(entrada_kpa: u32, ajuste_kpa: u32) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    m.dispositivos.push(Dispositivo::Fonte { id: 1, no: 1 });
    m.set_fonte_config(1, entrada_kpa.into(), 1000.0);
    m.dispositivos.push(Dispositivo::Regulador {
        id: 2,
        entrada: 1,
        saida: 2,
        ajuste_kpa,
        faixa_kpa: 50.0,
        nominal_lpm: 300.0,
        alivio: Alivio::Atmosfera,
    });
    m.dispositivos.push(cilindro_32(3, 2, None));
    m
}

#[test]
fn o_regulador_limita_a_pressao_e_alivia_o_excesso() {
    for (entrada, ajuste, sai) in [(600, 400, 400), (300, 400, 300), (600, 0, 0)] {
        let mut m = circuito_regulado(entrada, ajuste);
        m.passo();
        assert_eq!(m.pressao_kpa(2), sai, "{entrada} {ajuste}");
        assert_eq!(m.pressao_kpa(1), entrada);
    }
    let mut m = circuito_regulado(600, 400);
    m.passo();
    for (novo, sai) in [(200, 200), (0, 0), (500, 500)] {
        for d in &mut m.dispositivos {
            if let Dispositivo::Regulador { ajuste_kpa, .. } = d {
                *ajuste_kpa = novo;
            }
        }
        m.passo();
        assert_eq!(m.pressao_kpa(2), sai, "baixar o ajuste baixa a saída");
    }
}

/// Cortada a entrada, a saída guarda o ar que tem; aberta à atmosfera, perde-o por ela.
#[test]
fn o_regulador_guarda_a_saida_ate_a_entrada_escapar() {
    let mut m = circuito_regulado(600, 400);
    m.passo();
    m.passo();
    assert_eq!(m.curso_cilindro(3), Some(CursoCilindro::Avancado));
    m.dispositivos.remove(0);
    tapa(&mut m, 1);
    m.passo();
    assert_eq!(m.pressao_kpa(2), 400);
    assert_eq!(m.pressao_kpa(1), 600, "cada lado com o seu ar");
    m.dispositivos.push(Dispositivo::Escape { id: 9, no: 1 });
    m.passo();
    m.passo();
    assert_eq!(m.no(2), NoFluido::Escape);
    assert_eq!(m.curso_cilindro(3), Some(CursoCilindro::Recolhido));
}

#[test]
fn escape_rapido_descarrega_ao_pe_do_cilindro() {
    // Fonte ou atmosfera em 1, um depósito tapado em 2.
    let mut m = MotorFluidos::novo();
    m.dispositivos = vec![
        Dispositivo::Fonte { id: 1, no: 1 },
        Dispositivo::EscapeRapido {
            id: 2,
            entrada: 1,
            saida: 2,
            escape: 3,
            nominais_lpm: [300.0, 550.0],
        },
    ];
    tapa(&mut m, 2);
    m.passo();
    assert_eq!(m.pressao_kpa(2), 600);
    assert_eq!(m.no(3), NoFluido::Escape);
    m.dispositivos[0] = Dispositivo::Escape { id: 1, no: 1 };
    m.passo_dt(0.01);
    assert!(m.caudal_lpm(2, 2) >= 0.0 && m.caudal_lpm(2, 1) == 0.0);
    m.passo();
    assert_eq!(m.no(2), NoFluido::Escape);
}

/// Uma via de escape com um tubo até um estrangulador descarrega por ele, e não logo ali.
#[test]
fn o_escape_de_uma_valvula_pode_levar_a_um_estrangulador() {
    let avanco = |abertura: Option<f64>| {
        let mut m = circuito_5_2_cilindro(EstadoCarretel::Repouso);
        m.passo_dt(5.0);
        // As vias de escape são da própria válvula.
        for d in &mut m.dispositivos {
            if let Dispositivo::Escape { id, .. } = d {
                *id = 4;
            }
        }
        if let Some(abertura) = abertura {
            m.tubos.push((30, 31));
            m.dispositivos.push(Dispositivo::Estrangulamento {
                id: 6,
                a: 31,
                b: 32,
                abertura,
                nominal_lpm: 85.0,
            });
        }
        set_carretel(&mut m, 4, EstadoCarretel::Acionado);
        m.passo_dt(1.0);
        m.pistao(5).unwrap().pos_pm
    };
    assert_eq!(avanco(None), 1000);
    assert!((50..900).contains(&avanco(Some(10.0))), "sai devagar");
    // Fechado, anda até o ar da haste e do tubo ficarem a (600 − 14,9) / 0,859 kPa: 17,4 % do curso.
    let fechado = avanco(Some(0.0));
    assert!((170..178).contains(&fechado), "{fechado}");
}

/// Encher 1 l de 0 para 6 bar leva 6 l de ar livre, por mais que se demore.
#[test]
fn o_medidor_de_vazao_soma_o_ar_que_passou() {
    for passos in [30, 3000] {
        let mut m = MotorFluidos::novo();
        m.dispositivos = vec![
            Dispositivo::Fonte { id: 1, no: 1 },
            Dispositivo::Estrangulamento {
                id: 2,
                a: 1,
                b: 2,
                abertura: 100.0,
                nominal_lpm: 2000.0,
            },
        ];
        m.set_fonte_config(1, 600.0, 5000.0);
        m.litros.insert(2, 1.0);
        m.totais.insert(2, 0.0);
        for _ in 0..passos {
            m.passo_dt(3.0 / passos as f32);
        }
        perto("litros", m.totais[&2] as f32, 6.0, 0.05);
    }
}
