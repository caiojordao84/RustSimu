//! O carretel das direcionais: forças, tempos, avarias e a haste que o aciona, contra contas
//! feitas à mão.

use crate::{cilindro_32, Leituras};
use fluidos::contrato::{EstadoCarretel, NoFluido, Valvula};
use fluidos::motor::{
    valvula_3_2_nc, valvula_5_2, valvula_5_3, Carretel, Centro53, Dispositivo, Face, Haste, Lado,
    MotorFluidos, Porta,
};

/// A via de pilotagem da esquerda e a da direita, e a alimentação da pilotagem.
const P14: u32 = 14;
const P12: u32 = 12;

/// Uma direcional alimentada a 6 bar em 1, com as vias nos nós de 1 a 5 e as saídas tapadas, e
/// uma fonte sem pressão em cada via de pilotagem.
fn valvula(valvula: Valvula, carretel: Carretel) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    m.dispositivos = vec![
        Dispositivo::Fonte { id: 1, no: 1 },
        Dispositivo::Fonte { id: P14, no: P14 },
        Dispositivo::Fonte { id: P12, no: P12 },
        Dispositivo::Escape { id: 9, no: 3 },
        Dispositivo::Escape { id: 9, no: 5 },
        Dispositivo::Direcional {
            id: 9,
            valvula,
            portas: (1..=5).map(|n| Porta::nova(n.to_string(), n)).collect(),
            carretel: Some(Box::new(carretel)),
        },
    ];
    for no in [2, 4, P12, P14] {
        m.dispositivos.push(Dispositivo::Pressostato {
            id: 100 + no,
            no_ar: no,
            contra: None,
            comuta: crate::QUALQUER_PRESSAO,
            contato_fechado: false,
        });
    }
    m.set_fonte_config(P14, 0.0, 1000.0);
    m.set_fonte_config(P12, 0.0, 1000.0);
    m
}

fn cinco_dois(carretel: Carretel) -> MotorFluidos {
    valvula(valvula_5_2(EstadoCarretel::Repouso, Vec::new()), carretel)
}

fn cinco_tres(centro: Centro53, carretel: Carretel) -> MotorFluidos {
    valvula(valvula_5_3(EstadoCarretel::Centro, centro), carretel)
}

fn estado(m: &MotorFluidos) -> EstadoCarretel {
    (m.dispositivos.iter())
        .find_map(|d| match d {
            Dispositivo::Direcional { valvula, .. } => Some(valvula.estado),
            _ => None,
        })
        .expect("uma direcional")
}

fn carretel(m: &mut MotorFluidos) -> &mut Carretel {
    (m.dispositivos.iter_mut())
        .find_map(|d| match d {
            Dispositivo::Direcional { carretel, .. } => carretel.as_deref_mut(),
            _ => None,
        })
        .expect("um carretel")
}

fn mola(n: f64) -> Lado {
    Lado {
        mola_n: n,
        ..Lado::default()
    }
}

/// Uma via de pilotagem com 1,3 cm².
fn piloto(no: u32) -> Lado {
    Lado {
        piloto: Some(Face { no, area_cm2: 1.3 }),
        ..Lado::default()
    }
}

fn com_mola(esquerdo: Lado) -> Carretel {
    Carretel {
        esquerdo,
        direito: mola(20.0),
        ..Carretel::default()
    }
}

/// O tempo (ms) até a posição mudar, em passos de 0,1 ms.
fn ms_ate_mudar(m: &mut MotorFluidos) -> f64 {
    let antes = estado(m);
    for n in 1..=200_000 {
        m.passo_dt(0.0001);
        if estado(m) != antes {
            return f64::from(n) / 10.0;
        }
    }
    panic!("não mudou de posição");
}

use EstadoCarretel::{Acionado, Centro, Repouso};

#[test]
fn o_comando_tem_de_vencer_a_mola_e_o_atrito() {
    // (comando, mola, atrito) e se comuta.
    for (comando, contra, atrito, comuta) in [
        (70.0, 20.0, 15.0, true),
        (19.9, 20.0, 15.0, false),
        (20.0, 20.0, 15.0, true),
        (16.0, 10.0, 15.0, true),
        (14.9, 10.0, 15.0, false),
        (0.0, 0.0, 0.0, false),
    ] {
        let mut c = com_mola(Lado::default());
        c.direito.mola_n = contra;
        c.minima_n = atrito;
        let mut m = cinco_dois(c);
        m.comanda(9, comando, 0.0);
        m.passo_dt(0.1);
        assert_eq!(
            estado(&m) == Acionado,
            comuta,
            "{comando} {contra} {atrito}"
        );
    }
}

#[test]
fn uma_mola_mais_fraca_que_o_atrito_nao_a_traz_de_volta() {
    for (forca, volta) in [(15.0, true), (14.0, false)] {
        let mut c = com_mola(Lado::default());
        c.direito.mola_n = forca;
        let mut m = cinco_dois(c);
        m.comanda(9, 70.0, 0.0);
        m.passo_dt(0.1);
        assert_eq!(estado(&m), Acionado);
        m.comanda(9, 0.0, 0.0);
        m.passo_dt(0.1);
        assert_eq!(estado(&m) == Repouso, volta, "{forca} N");
    }
}

/// Os 20 N da mola sobre 1,3 cm² são 153,8 kPa. Sem mola, os 15 N do atrito são 115,4.
#[test]
fn um_piloto_comuta_com_a_pressao_que_a_area_pede() {
    let com = com_mola(piloto(P14));
    let sem = Carretel {
        esquerdo: piloto(P14),
        direito: piloto(P12),
        ..Carretel::default()
    };
    for (c, kpa, comuta) in [
        (&com, 152.0, false),
        (&com, 156.0, true),
        (&sem, 114.0, false),
        (&sem, 117.0, true),
    ] {
        let mut m = cinco_dois(c.clone());
        m.set_fonte_config(P14, kpa, 1000.0);
        m.passo();
        assert_eq!(estado(&m) == Acionado, comuta, "{kpa} kPa");
    }
}

/// Com 6 bar contra 5, a diferença são 13 N: menos do que o atrito. Contra 4 são 26.
#[test]
fn com_ar_dos_dois_lados_vence_o_mais_forte() {
    for (direita, comuta) in [(500.0, false), (400.0, true)] {
        let mut m = cinco_dois(Carretel {
            esquerdo: piloto(P14),
            direito: piloto(P12),
            ..Carretel::default()
        });
        m.set_fonte_config(P12, direita, 1000.0);
        m.passo();
        m.set_fonte_config(P14, 600.0, 1000.0);
        m.passo();
        assert_eq!(estado(&m) == Acionado, comuta, "{direita} kPa");
    }
}

#[test]
fn o_lado_dominante_vence_com_os_dois_a_empurrar() {
    for (domina, fica) in [
        (None, Repouso),
        (Some(true), Acionado),
        (Some(false), Repouso),
    ] {
        let mut m = cinco_dois(Carretel {
            domina_esquerdo: domina,
            ..Carretel::default()
        });
        m.comanda(9, 70.0, 70.0);
        m.passo();
        assert_eq!(estado(&m), fica, "{domina:?}");
    }
}

/// O servo abre com 15 N, e é o ar da alimentação que empurra: 20 N sobre 1 cm² são 200 kPa.
#[test]
fn servopilotada_so_comuta_com_ar_na_alimentacao() {
    let servo = Lado {
        servo: Some(Face {
            no: 1,
            area_cm2: 1.0,
        }),
        ..Lado::default()
    };
    for (kpa, comando, comuta) in [
        (600.0, 70.0, true),
        (203.0, 70.0, true),
        (197.0, 70.0, false),
        (0.0, 70.0, false),
        (600.0, 14.0, false),
    ] {
        let mut m = cinco_dois(com_mola(servo.clone()));
        m.set_fonte_config(1, kpa, 1000.0);
        m.passo();
        m.comanda(9, comando, 0.0);
        m.passo();
        assert_eq!(estado(&m) == Acionado, comuta, "{kpa} kPa, {comando} N");
        // Faltou o ar: a mola trá-la de volta, mesmo com o comando ligado.
        m.set_fonte_config(1, 0.0, 1000.0);
        m.passo();
        assert_eq!(estado(&m), Repouso);
    }
}

/// 0,5 cm² dão 30 N com 6 bar, e 15 N (o atrito) com 3.
#[test]
fn a_mola_pneumatica_so_existe_com_ar() {
    for (kpa, volta) in [(600.0, true), (310.0, true), (290.0, false), (0.0, false)] {
        let mut c = com_mola(Lado::default());
        c.direito = Lado {
            mola_pneumatica: Some(Face {
                no: P12,
                area_cm2: 0.5,
            }),
            ..Lado::default()
        };
        let mut m = cinco_dois(c);
        m.set_fonte_config(P12, kpa, 1000.0);
        m.comanda(9, 70.0, 0.0);
        m.passo();
        assert_eq!(estado(&m), Acionado, "70 N vencem os 30");
        m.comanda(9, 0.0, 0.0);
        m.passo();
        assert_eq!(estado(&m) == Repouso, volta, "{kpa} kPa");
    }
}

#[test]
fn demora_o_tempo_de_ida_e_o_de_volta() {
    for (ida, volta) in [(0.02, 0.03), (0.012, 0.038), (0.0001, 0.5), (1.5, 0.0001)] {
        let mut c = com_mola(Lado::default());
        (c.ida_s, c.volta_s) = (ida, volta);
        let mut m = cinco_dois(c);
        m.comanda(9, 70.0, 0.0);
        let medido = ms_ate_mudar(&mut m);
        assert!((medido - ida * 1e3).abs() < 0.11, "ida {ida}: {medido}");
        m.comanda(9, 0.0, 0.0);
        let medido = ms_ate_mudar(&mut m);
        assert!(
            (medido - volta * 1e3).abs() < 0.11,
            "volta {volta}: {medido}"
        );
    }
}

/// O ar tem de sair igual quer o passo seja curto, quer apanhe a comutação a meio.
#[test]
fn o_tamanho_do_passo_nao_muda_o_instante_da_comutacao() {
    let cheio = |passo: f32| {
        let mut m = cinco_dois(com_mola(Lado::default()));
        m.passo();
        m.comanda(9, 70.0, 0.0);
        let mut t = 0.0;
        while t < 0.0299 {
            m.passo_dt(passo);
            t += passo;
        }
        m.manometrica_kpa(4)
    };
    let fino = cheio(0.0005);
    assert!((50.0..550.0).contains(&fino), "a meio de encher: {fino}");
    for passo in [0.003, 0.03] {
        let kpa = cheio(passo);
        assert!((kpa - fino).abs() < 60.0, "{passo}: {kpa} e não {fino}");
    }
}

#[test]
fn um_comando_mais_curto_do_que_o_tempo_nao_comuta() {
    for (ms, comuta) in [(15.0, false), (25.0, true)] {
        let mut m = cinco_dois(Carretel::default());
        m.comanda(9, 70.0, 0.0);
        m.passo_dt(ms / 1000.0);
        m.comanda(9, 0.0, 0.0);
        m.passo();
        assert_eq!(estado(&m) == Acionado, comuta, "{ms} ms");
    }
}

#[test]
fn as_molas_trazem_uma_de_tres_posicoes_ao_centro() {
    let duas_molas = Carretel {
        posicoes: 3,
        inicial: 1,
        esquerdo: mola(20.0),
        direito: mola(20.0),
        ..Carretel::default()
    };
    let mut m = cinco_tres(Centro53::Fechado, duas_molas);
    for (esquerdo, direito, fica) in [
        (70.0, 0.0, Acionado),
        (0.0, 0.0, Centro),
        (0.0, 70.0, Repouso),
        (70.0, 70.0, Centro),
        (10.0, 0.0, Centro),
    ] {
        m.comanda(9, esquerdo, direito);
        m.passo();
        assert_eq!(estado(&m), fica, "{esquerdo} {direito}");
    }
}

#[test]
fn a_posicao_desejada_vence_as_forcas_mas_nao_o_carretel_preso() {
    let mut m = cinco_dois(com_mola(Lado::default()));
    carretel(&mut m).desejada = Some(0);
    m.passo();
    assert_eq!(estado(&m), Acionado);
    carretel(&mut m).preso = true;
    carretel(&mut m).desejada = Some(1);
    m.passo();
    assert_eq!(estado(&m), Acionado, "preso, não sai de onde está");
    carretel(&mut m).preso = false;
    m.passo();
    assert_eq!(estado(&m), Repouso);
    // Uma posição que a válvula não tem não conta.
    carretel(&mut m).desejada = Some(3);
    m.comanda(9, 70.0, 0.0);
    m.passo();
    assert_eq!(estado(&m), Acionado);
}

#[test]
fn a_fuga_de_1_para_3_gasta_ar_com_a_valvula_fechada() {
    let nc = || valvula_3_2_nc(Repouso, Vec::new());
    let gasta = |fuga: Option<f64>| {
        let mut c = com_mola(Lado::default());
        c.fuga_lpm = fuga;
        let mut m = valvula(nc(), c);
        m.set_fonte_config(1, 600.0, 5000.0);
        m.passo();
        (m.caudal_lpm(9, 1), m.manometrica_kpa(1), m.no(2))
    };
    assert_eq!(gasta(None).0, 0.0);
    // De 6 para 5 bar passa o nominal; para a atmosfera, em regime crítico, 1,645 vezes mais.
    for lpm in [100.0, 1000.0] {
        let (caudal, kpa, saida) = gasta(Some(lpm));
        let vezes = caudal / lpm;
        assert!((1.55..1.75).contains(&vezes), "{lpm}: {caudal}");
        assert!((kpa - 600.0).abs() < 1.0);
        assert_eq!(saida, NoFluido::Escape, "a saída continua a descarregar");
    }
    assert_eq!(gasta(Some(0.0)).0, 0.0);
}

#[test]
fn o_centro_com_pressao_alimenta_as_duas_saidas() {
    let duas_molas = Carretel {
        posicoes: 3,
        inicial: 1,
        esquerdo: mola(20.0),
        direito: mola(20.0),
        centro_com_pressao: true,
        ..Carretel::default()
    };
    let cheias = |m: &MotorFluidos| [2, 4].map(|n| m.no(n) == NoFluido::Suprimento);
    let mut m = cinco_tres(Centro53::Escape, duas_molas);
    m.passo();
    assert_eq!(cheias(&m), [true, true]);
    // Fora do centro, trabalha como as outras.
    m.comanda(9, 70.0, 0.0);
    m.passo();
    assert_eq!(cheias(&m), [false, true]);
    // Numa de duas posições o carretel ficou a meio, comande-se o que se comandar.
    let mut c = com_mola(Lado::default());
    c.centro_com_pressao = true;
    let mut m = cinco_dois(c);
    for comando in [0.0, 70.0] {
        m.comanda(9, comando, 0.0);
        m.passo();
        assert_eq!(cheias(&m), [true, true]);
    }
}

/// Um cilindro a andar para um lado e para o outro, com um rolete numa das pontas.
fn com_rolete(avancado: bool, so_a_passar: bool) -> MotorFluidos {
    com_haste(Haste::na_ponta(5, avancado, so_a_passar, 100.0))
}

fn com_haste(haste: Haste) -> MotorFluidos {
    let c = com_mola(Lado {
        haste: Some(haste),
        ..Lado::default()
    });
    let mut m = valvula(valvula_3_2_nc(Repouso, Vec::new()), c);
    m.dispositivos.extend([
        Dispositivo::Fonte { id: 21, no: 21 },
        Dispositivo::Fonte { id: 22, no: 22 },
        cilindro_32(5, 21, Some(22)),
    ]);
    m.set_fonte_config(21, 0.0, 60.0);
    m
}

/// Manda o cilindro para uma ponta e devolve quantos ms a válvula esteve acionada, e se ficou.
fn percorre(m: &mut MotorFluidos, avanca: bool) -> (u32, bool) {
    let (a, b) = if avanca { (600.0, 0.0) } else { (0.0, 600.0) };
    m.set_fonte_config(21, a, 60.0);
    m.set_fonte_config(22, b, 60.0);
    let mut ms = 0;
    for _ in 0..4000 {
        m.passo_dt(0.001);
        ms += u32::from(estado(m) == Acionado);
    }
    (ms, estado(m) == Acionado)
}

#[test]
fn um_rolete_fica_acionado_enquanto_a_haste_la_esta() {
    let mut m = com_rolete(true, false);
    assert!(percorre(&mut m, true).1);
    assert!(!percorre(&mut m, false).1);
    let mut m = com_rolete(false, false);
    assert!(percorre(&mut m, false).1);
    assert!(!percorre(&mut m, true).1);
}

#[test]
fn um_rolete_escamoteavel_da_um_impulso_num_so_sentido() {
    for avancado in [true, false] {
        let mut m = com_rolete(avancado, true);
        percorre(&mut m, !avancado);
        let (ms, fica) = percorre(&mut m, avancado);
        assert!(
            (5..500).contains(&ms) && !fica,
            "{avancado}: {ms} ms, {fica}"
        );
        assert_eq!(percorre(&mut m, !avancado), (0, false), "à volta não atua");
    }
}

/// Uma came a meio do curso: a válvula só está acionada enquanto a haste passa por ela, para os dois
/// lados, durante o tempo que demora a fazer esse troço.
#[test]
fn uma_came_a_meio_do_curso_atua_nos_dois_sentidos() {
    let zona_pm = [300, 700];
    let mut m = com_haste(Haste {
        cilindro: 5,
        zona_pm,
        so_para: None,
        forca_n: 100.0,
    });
    for avanca in [true, false, true] {
        let (a, b) = if avanca { (600.0, 0.0) } else { (0.0, 600.0) };
        m.set_fonte_config(21, a, 60.0);
        m.set_fonte_config(22, b, 60.0);
        let (mut dentro, mut acionada) = (0, 0);
        for _ in 0..4000 {
            m.passo_dt(0.001);
            let pos = m.pistao(5).unwrap().pos_pm;
            dentro += i32::from((zona_pm[0]..=zona_pm[1]).contains(&pos));
            acionada += i32::from(estado(&m) == Acionado);
        }
        // Demora 20 ms a ir e 30 ms a voltar.
        assert!(dentro > 40, "{avanca}: {dentro} ms na zona");
        assert!(
            (acionada - dentro - 10).abs() <= 4,
            "{avanca}: {acionada} ms acionada em {dentro} ms"
        );
        assert_ne!(estado(&m), Acionado, "{avanca}: já lá não está");
    }
}
