//! P3 — motor de ar: 5/2, cilindro, PVS1/PVS3, fim de curso.

use ct_parser::contrato::{Acionamento, CursoCilindro, EstadoCarretel, NoAr};
use ct_parser::motor::{valvula_3_2_nc, valvula_5_2, ComandoEletrico, Dispositivo, MotorAr, Porta};

/// Circuito didático: fonte —(1)— 5/2 —(2/4)— cilindro; escapes 3 e 5.
///
/// Nós: 10=fonte/P, 20=via2 (retorno), 40=via4 (avanço), 30=esc3, 50=esc5.
fn circuito_5_2_cilindro(estado: EstadoCarretel) -> MotorAr {
    let mut m = MotorAr::novo();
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

fn set_carretel(m: &mut MotorAr, id: u32, estado: EstadoCarretel) {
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
    assert_eq!(m.no(20), NoAr::Suprimento);
    assert_eq!(m.no(40), NoAr::Escape);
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
    assert_eq!(m.no(40), NoAr::Suprimento);
    assert_eq!(m.no(20), NoAr::Escape);
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));

    set_carretel(&mut m, 4, EstadoCarretel::Repouso);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
}

#[test]
fn pvs1_ou_quatro_combinacoes() {
    // Nós: 1=A, 2=B, 3=saída. Fontes opcionais em A/B.
    let casos = [
        (false, false, NoAr::SemPressao),
        (true, false, NoAr::Suprimento),
        (false, true, NoAr::Suprimento),
        (true, true, NoAr::Suprimento),
    ];
    for (fa, fb, esperado) in casos {
        let mut m = MotorAr::novo();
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
        (false, false, NoAr::SemPressao),
        (true, false, NoAr::SemPressao),
        (false, true, NoAr::SemPressao),
        (true, true, NoAr::Suprimento),
    ];
    for (fa, fb, esperado) in casos {
        let mut m = MotorAr::novo();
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
    assert_eq!(m.no(71), NoAr::Suprimento);
    // FC avanço em repouso: 2–3 → nó 61 no escape.
    assert_eq!(m.no(61), NoAr::Escape);

    set_carretel(&mut m, 4, EstadoCarretel::Acionado);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    assert_eq!(m.fim_de_curso_ativo(6), Some(true));
    assert_eq!(m.fim_de_curso_ativo(7), Some(false));
    assert_eq!(m.no(61), NoAr::Suprimento);
    assert_eq!(m.no(71), NoAr::Escape);
}

#[test]
fn cilindro_simples_mola_recolhe() {
    let mut m = MotorAr::novo();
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
    let mut m = MotorAr::novo();
    m.garante_no(1);
    m.garante_no(2);
    m.dispositivos.push(Dispositivo::Fonte { id: 1, no: 1 });
    m.dispositivos.push(Dispositivo::Retencao {
        id: 2,
        entrada: 1,
        saida: 2,
    });
    m.passo();
    assert_eq!(m.no(2), NoAr::Suprimento);

    // Inverso: fonte na saída não alimenta a entrada.
    let mut m2 = MotorAr::novo();
    m2.garante_no(1);
    m2.garante_no(2);
    m2.dispositivos.push(Dispositivo::Fonte { id: 1, no: 2 });
    m2.dispositivos.push(Dispositivo::Retencao {
        id: 2,
        entrada: 1,
        saida: 2,
    });
    m2.passo();
    assert_eq!(m2.no(1), NoAr::SemPressao);
}

#[test]
fn p72_temporizador_nf_abre_apos_atraso() {
    use ct_parser::contrato::{Acionamento, EstadoCarretel};
    use ct_parser::motor::{valvula_3_2_nc, Dispositivo, Porta};
    let mut m = MotorAr::novo();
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
    assert_ne!(m.no(20), NoAr::Suprimento, "ainda fechado");
    for _ in 0..6 {
        m.passo_dt(0.05);
    }
    assert_eq!(m.no(20), NoAr::Suprimento, "abriu após atraso");
}

#[test]
fn p72_bomba_vacuo_e_motor() {
    use ct_parser::motor::Dispositivo;
    let mut m = MotorAr::novo();
    m.garante_no(1);
    m.dispositivos
        .push(Dispositivo::BombaVacuo { id: 1, no: 1 });
    m.passo();
    assert_eq!(m.no(1), NoAr::Escape);

    let mut m2 = MotorAr::novo();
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
    assert_eq!(m2.no(2), NoAr::Suprimento);
    assert_eq!(m2.motor_girando(2), Some(true));
}
