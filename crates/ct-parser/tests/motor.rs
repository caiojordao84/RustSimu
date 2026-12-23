//! P3 — motor de ar: 5/2, cilindro, PVS1/PVS3, fim de curso.

use ct_parser::contrato::{Acionamento, CursoCilindro, EstadoCarretel, NoFluido};
use ct_parser::motor::{
    valvula_3_2_nc, valvula_5_2, ComandoEletrico, Dispositivo, MotorFluidos, Porta,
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
        comando: ComandoEletrico::Nenhum,
    });
    m.dispositivos.push(Dispositivo::CilindroDuplo {
        id: 5,
        avanco: 40,
        retorno: 20,
        pistao: ct_parser::contrato::EstadoPistao::recolhido(),
    });
    m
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
        m.passo();
        assert_eq!(m.no(3), esperado, "PVS3 A={fa} B={fb}");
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

    m.dispositivos.push(Dispositivo::FimDeCurso {
        id: 6,
        cilindro: 5,
        ativo_em: CursoCilindro::Avancado,
        ativo: false,
        valvula: valvula_3_2_nc(EstadoCarretel::Repouso, vec![Acionamento::Mecanico]),
        portas: vec![
            Porta::nova("1", 60),
            Porta::nova("2", 61),
            Porta::nova("3", 62),
        ],
    });
    m.dispositivos.push(Dispositivo::FimDeCurso {
        id: 7,
        cilindro: 5,
        ativo_em: CursoCilindro::Recolhido,
        ativo: false,
        valvula: valvula_3_2_nc(EstadoCarretel::Repouso, vec![Acionamento::Mecanico]),
        portas: vec![
            Porta::nova("1", 70),
            Porta::nova("2", 71),
            Porta::nova("3", 72),
        ],
    });

    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
    assert_eq!(m.fim_de_curso_ativo(6), Some(false));
    assert_eq!(m.fim_de_curso_ativo(7), Some(true));
    // FC retorno acionado: 1–2 → nó 71 recebe suprimento.
    assert_eq!(m.no(71), NoFluido::Suprimento);
    // FC avanço em repouso: 2–3 → nó 61 no escape.
    assert_eq!(m.no(61), NoFluido::Escape);

    set_carretel(&mut m, 4, EstadoCarretel::Acionado);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    assert_eq!(m.fim_de_curso_ativo(6), Some(true));
    assert_eq!(m.fim_de_curso_ativo(7), Some(false));
    assert_eq!(m.no(61), NoFluido::Suprimento);
    assert_eq!(m.no(71), NoFluido::Escape);
}

#[test]
fn cilindro_simples_mola_recolhe() {
    let mut m = MotorFluidos::novo();
    m.garante_no(1);
    m.dispositivos.push(Dispositivo::Fonte { id: 1, no: 1 });
    m.dispositivos.push(Dispositivo::CilindroSimples {
        id: 2,
        camara: 1,
        pistao: ct_parser::contrato::EstadoPistao::recolhido(),
    });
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
    use ct_parser::motor::Dispositivo;
    let mut m = MotorFluidos::novo();
    m.garante_no(1);
    m.garante_no(2);
    m.dispositivos.push(Dispositivo::Fonte { id: 1, no: 1 });
    m.dispositivos.push(Dispositivo::Retencao {
        id: 2,
        entrada: 1,
        saida: 2,
    });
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
    });
    m2.passo();
    assert_eq!(m2.no(1), NoFluido::SemPressao);
}

#[test]
fn p72_temporizador_nf_abre_apos_atraso() {
    use ct_parser::contrato::{Acionamento, EstadoCarretel};
    use ct_parser::motor::{valvula_3_2_nc, Dispositivo, Porta};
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
        acumulado_ms: 0,
        sinal: 10,
    });
    m.passo_dt(0.05);
    assert_ne!(m.no(20), NoFluido::Suprimento, "ainda fechado");
    for _ in 0..6 {
        m.passo_dt(0.05);
    }
    assert_eq!(m.no(20), NoFluido::Suprimento, "abriu após atraso");
}

#[test]
fn p72_bomba_vacuo_e_motor() {
    use ct_parser::motor::Dispositivo;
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
    m2.dispositivos.push(Dispositivo::MotorPneumatico {
        id: 2,
        a: 1,
        b: 2,
        girando: false,
    });
    m2.passo();
    assert_eq!(m2.no(2), NoFluido::Suprimento);
    assert_eq!(m2.motor_girando(2), Some(true));
}

#[test]
fn par2_precisa_de_alimentacao_e_descarga() {
    for (a, b) in [(1, 2), (2, 1)] {
        let mut m = MotorFluidos::novo();
        m.dispositivos.push(Dispositivo::MotorPneumatico {
            id: 1,
            a,
            b,
            girando: false,
        });
        m.dispositivos.push(Dispositivo::Fonte { id: 2, no: 1 });
        m.passo();
        assert_eq!(m.motor_girando(1), Some(true), "saída livre");
        m.set_fonte_config(2, 600, 0);
        m.passo();
        assert_eq!(m.motor_girando(1), Some(false), "sem vazão");
        m.set_fonte_config(2, 600, 1000);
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
    });
    m.dispositivos.push(Dispositivo::Fonte { id: 2, no: 10 });
    m.dispositivos.push(Dispositivo::Retencao {
        id: 3,
        entrada: 10,
        saida: 11,
    });
    m.tubos.extend([(11, 1), (2, 20)]);
    m.passo();
    assert_eq!(m.pressao_kpa(1), 600);
    assert_eq!(m.pressao_kpa(2), 0);
    assert_eq!(m.no(3), NoFluido::Escape);
    assert_eq!(m.nos_vacuo, [2, 20].into());

    // O bocal esvazia o trecho entre a retenção e o ejetor ao cortar a alimentação.
    m.set_fonte_config(2, 0, 1000);
    m.passo();
    assert_eq!(m.pressao_kpa(1), 0);
    assert!(m.nos_vacuo.is_empty());

    // Com a sucção aberta à atmosfera não se estabelece vácuo.
    m.set_fonte_config(2, 600, 1000);
    m.dispositivos.push(Dispositivo::Escape { id: 4, no: 20 });
    m.passo();
    assert_eq!(m.pressao_kpa(1), 600);
    assert!(m.nos_vacuo.is_empty());
}

// --- Velocidade, 5/3 e pressão retida -------------------------------------------------------

use ct_parser::contrato::Valvula;
use ct_parser::motor::{valvula_5_3, Centro53};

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
        if let Dispositivo::CilindroDuplo { avanco, .. } = d {
            *avanco = 41;
        }
    }
    m.dispositivos.push(Dispositivo::Estrangulamento {
        id: 6,
        a,
        b,
        abertura: 25,
        retorno_livre: true,
    });
    m
}

#[test]
fn curso_sem_reguladora_demora_cerca_de_um_segundo() {
    let mut m = circuito_5_2_cilindro(EstadoCarretel::Acionado);
    let t = tempo_ate(&mut m, 1000);
    assert!((1.0..1.1).contains(&t), "{t} s");
}

#[test]
fn reguladora_abranda_so_o_sentido_que_regula() {
    // Regulada à entrada: avanço a 25 %, recuo livre.
    let mut m = com_reguladora(40, 41);
    let avanco = tempo_ate(&mut m, 1000);
    assert!((4.0..4.2).contains(&avanco), "{avanco} s");
    set_carretel(&mut m, 4, EstadoCarretel::Repouso);
    let recuo = tempo_ate(&mut m, 0);
    assert!((1.0..1.1).contains(&recuo), "{recuo} s");

    // Virada ao contrário regula o escape: o recuo é que fica lento.
    let mut m = com_reguladora(41, 40);
    assert!(tempo_ate(&mut m, 1000) < 1.1);
    set_carretel(&mut m, 4, EstadoCarretel::Repouso);
    let recuo = tempo_ate(&mut m, 0);
    assert!((4.0..4.2).contains(&recuo), "{recuo} s");
}

#[test]
fn cinco_tres_para_a_meio_consoante_o_centro() {
    for centro in [Centro53::Fechado, Centro53::Escape, Centro53::Pressao] {
        let mut m = circuito_5_2_cilindro(EstadoCarretel::Repouso);
        troca_valvula(&mut m, valvula_5_3(EstadoCarretel::Acionado, centro));
        for _ in 0..40 {
            m.passo_dt(0.01);
        }
        set_carretel(&mut m, 4, EstadoCarretel::Centro);
        for _ in 0..50 {
            m.passo_dt(0.01);
        }
        let parado = m.pistao(5).unwrap().pos_pm;
        assert!(parado > 300 && parado < 600, "{centro:?}: {parado}");
        for _ in 0..100 {
            m.passo_dt(0.01);
        }
        let depois = m.pistao(5).unwrap().pos_pm;
        match centro {
            Centro53::Fechado => {
                assert_eq!(depois, parado);
                assert_eq!(m.pressao_kpa(40), 600, "ar preso na câmara");
            }
            Centro53::Escape => {
                assert_eq!(depois, parado);
                assert_eq!(m.no(40), NoFluido::Escape);
                assert_eq!(m.no(20), NoFluido::Escape);
            }
            Centro53::Pressao => {
                assert!(depois > parado + 100, "avança devagar: {parado} a {depois}");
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
        },
        Dispositivo::Pressostato {
            id: 3,
            no_ar: 12,
            contato_fechado: false,
        },
    ];
    m.tubos.push((11, 12));
    m.passo_dt(0.04);
    assert_eq!(m.pressao_kpa(12), 600);
    m.set_fonte_config(1, 0, 1000);
    for _ in 0..10 {
        m.passo_dt(0.04);
    }
    assert_eq!(m.pressao_kpa(12), 600);
    assert_eq!(m.contato_fechado(3), Some(true));
    m.dispositivos.push(Dispositivo::Escape { id: 4, no: 12 });
    m.passo_dt(0.04);
    assert_eq!(m.pressao_kpa(12), 0);
}
