//! Circuito de óleo: os valores esperados são calculados à mão a partir de áreas e caudais.

use ct_parser::contrato::{EstadoCarretel, NoFluido};
use ct_parser::motor::{Dispositivo, Meio, MotorFluidos, Porta};
use ct_parser::oleo::{valvula_4_2, valvula_4_3, Centro43, DadosCilindro, PecaOleo, PistaoOleo};

const T: u32 = 1;
const P: u32 = 2;
const A: u32 = 3;
const B: u32 = 4;
/// Lado do cilindro, quando há uma reguladora entre ele e a válvula.
const A2: u32 = 5;
const B2: u32 = 6;

fn portas() -> Vec<Porta> {
    [("P", P), ("T", T), ("A", A), ("B", B)]
        .map(|(nome, no)| Porta::nova(nome, no))
        .to_vec()
}

fn bomba() -> PecaOleo {
    PecaOleo::Bomba {
        id: 11,
        succao: T,
        pressao: P,
        caudal: 1000,
        maxima_kpa: 25_000,
        ligada: true,
        sobrepressao: false,
    }
}

fn limitadora() -> PecaOleo {
    PecaOleo::Limitadora {
        id: 12,
        p: P,
        t: T,
        ajuste_kpa: 5000,
        aberta: false,
    }
}

fn cilindro(a: u32, b: u32) -> PecaOleo {
    PecaOleo::CilindroDuplo {
        id: 20,
        a,
        b,
        dados: DadosCilindro::default(),
        pistao: PistaoOleo::default(),
    }
}

fn circuito(valvula: ct_parser::contrato::Valvula, resto: Vec<PecaOleo>) -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    m.oleo = vec![
        PecaOleo::Reservatorio { id: 10, no: T },
        bomba(),
        limitadora(),
        PecaOleo::Direcional {
            id: 13,
            valvula,
            portas: portas(),
        },
    ];
    m.oleo.extend(resto);
    m
}

fn comuta(m: &mut MotorFluidos, estado: EstadoCarretel) {
    for p in &mut m.oleo {
        if let PecaOleo::Direcional { valvula, .. } = p {
            valvula.estado = estado;
        }
    }
}

/// Segundos até o cilindro chegar a `alvo` (milésimos do curso).
fn tempo_ate(m: &mut MotorFluidos, alvo: u16) -> f32 {
    for n in 1..=100_000 {
        m.passo_dt(0.001);
        if m.pistao(20).unwrap().pos_pm == alvo {
            return n as f32 / 1000.0;
        }
    }
    panic!("não chegou a {alvo}: {:?}", m.pistao(20));
}

fn limitadora_aberta(m: &MotorFluidos) -> bool {
    matches!(
        m.peca_oleo(12),
        Some(PecaOleo::Limitadora { aberta: true, .. })
    )
}

#[test]
fn velocidade_vem_do_caudal_e_das_areas() {
    // 10 l/min; êmbolo 40 mm = 12,57 cm²; haste 25 mm; curso 200 mm.
    // Avanço: 251,3 cm³ / 166,7 cm³/s = 1,508 s. Recuo: 153,2 cm³ / 166,7 cm³/s = 0,919 s.
    let mut m = circuito(valvula_4_2(EstadoCarretel::Acionado), vec![cilindro(A, B)]);
    let avanco = tempo_ate(&mut m, 1000);
    assert!((avanco - 1.508).abs() < 0.01, "avanço em {avanco} s");
    comuta(&mut m, EstadoCarretel::Repouso);
    let recuo = tempo_ate(&mut m, 0);
    assert!((recuo - 0.919).abs() < 0.01, "recuo em {recuo} s");
}

#[test]
fn pressao_e_a_da_carga_em_movimento_e_a_da_limitadora_no_fim() {
    let mut m = circuito(valvula_4_2(EstadoCarretel::Acionado), vec![cilindro(A, B)]);
    m.passo_dt(0.1);
    assert_eq!(m.pressao_kpa(P), 3000);
    assert_eq!(m.pressao_kpa(A), 3000);
    assert_eq!(m.no(B), NoFluido::Escape);
    assert!(!limitadora_aberta(&m));

    tempo_ate(&mut m, 1000);
    m.passo_dt(0.1);
    assert_eq!(m.pressao_kpa(P), 5000);
    assert!(limitadora_aberta(&m));
}

#[test]
fn passos_curtos_e_lentos_nao_perdem_movimento() {
    // 0,1 l/min em passos de 1 ms: 6,6 milionésimos do curso por passo.
    let mut m = circuito(
        valvula_4_2(EstadoCarretel::Acionado),
        vec![
            PecaOleo::Reguladora {
                id: 14,
                a: A,
                b: A2,
                caudal: 10,
                retorno_livre: true,
            },
            cilindro(A2, B),
        ],
    );
    for _ in 0..15_080 {
        m.passo_dt(0.001);
    }
    let pos = m.pistao(20).unwrap().pos_pm;
    assert!((90..=110).contains(&pos), "posição {pos}");
}

#[test]
fn reguladora_abranda_o_avanco_e_deixa_livre_o_recuo() {
    let mut m = circuito(
        valvula_4_2(EstadoCarretel::Acionado),
        vec![
            PecaOleo::Reguladora {
                id: 14,
                a: A,
                b: A2,
                caudal: 250,
                retorno_livre: true,
            },
            cilindro(A2, B),
        ],
    );
    m.passo_dt(0.01);
    // O que não passa na reguladora sai pela limitadora.
    assert!(limitadora_aberta(&m));
    assert_eq!(m.pressao_kpa(A), 5000);
    assert_eq!(m.pressao_kpa(A2), 3000);
    let avanco = tempo_ate(&mut m, 1000);
    assert!((avanco - 6.02).abs() < 0.03, "avanço em {avanco} s");
    comuta(&mut m, EstadoCarretel::Repouso);
    let recuo = tempo_ate(&mut m, 0);
    assert!((recuo - 0.919).abs() < 0.01, "recuo em {recuo} s");
}

#[test]
fn reguladora_no_retorno_cria_contrapressao() {
    let mut m = circuito(
        valvula_4_2(EstadoCarretel::Acionado),
        vec![
            PecaOleo::Reguladora {
                id: 14,
                a: B2,
                b: B,
                caudal: 250,
                retorno_livre: true,
            },
            cilindro(A, B2),
        ],
    );
    m.passo_dt(0.01);
    assert_eq!(m.pressao_kpa(A), 5000);
    // (5000 − 3000) × 12,566 / 7,658 = 3282 kPa na câmara da haste.
    assert_eq!(m.pressao_kpa(B2), 3282);
    // 2,5 l/min a sair da câmara anular: 153,2 cm³ / 41,67 cm³/s = 3,68 s.
    let avanco = tempo_ate(&mut m, 1000);
    assert!((avanco - 3.67).abs() < 0.03, "avanço em {avanco} s");
}

#[test]
fn centro_fechado_prende_o_cilindro_a_meio() {
    let mut m = circuito(
        valvula_4_3(EstadoCarretel::Acionado, Centro43::Fechado),
        vec![cilindro(A, B)],
    );
    for _ in 0..7 {
        m.passo_dt(0.1);
    }
    let meio = m.pistao(20).unwrap().pos_pm;
    assert!((400..600).contains(&meio));
    comuta(&mut m, EstadoCarretel::Centro);
    for _ in 0..50 {
        m.passo_dt(0.1);
    }
    assert_eq!(m.pistao(20).unwrap().pos_pm, meio);
    assert_eq!(m.pressao_kpa(P), 5000, "a bomba descarrega pela limitadora");
    assert!(limitadora_aberta(&m));
    comuta(&mut m, EstadoCarretel::Repouso);
    tempo_ate(&mut m, 0);
}

#[test]
fn centro_de_circulacao_descarrega_a_bomba_sem_pressao() {
    let mut m = circuito(
        valvula_4_3(EstadoCarretel::Centro, Centro43::Circulacao),
        vec![cilindro(A, B)],
    );
    m.passo_dt(0.1);
    assert_eq!(m.pressao_kpa(P), 0);
    assert_eq!(m.no(P), NoFluido::Escape);
    assert!(!limitadora_aberta(&m));
}

#[test]
fn sem_retorno_ao_reservatorio_o_cilindro_nao_anda() {
    let mut m = circuito(valvula_4_2(EstadoCarretel::Acionado), vec![cilindro(A, B2)]);
    for _ in 0..20 {
        m.passo_dt(0.1);
    }
    assert_eq!(m.pistao(20).unwrap().pos_pm, 0);
    assert_eq!(m.pressao_kpa(A), 5000);
}

#[test]
fn limitadora_abaixo_da_carga_impede_o_avanco() {
    let mut m = circuito(valvula_4_2(EstadoCarretel::Acionado), vec![cilindro(A, B)]);
    for p in &mut m.oleo {
        if let PecaOleo::Limitadora { ajuste_kpa, .. } = p {
            *ajuste_kpa = 2000;
        }
    }
    for _ in 0..20 {
        m.passo_dt(0.1);
    }
    assert_eq!(m.pistao(20).unwrap().pos_pm, 0);
    assert_eq!(m.pressao_kpa(A), 2000);
}

#[test]
fn bomba_sem_succao_ou_sem_limitadora() {
    let mut m = circuito(valvula_4_2(EstadoCarretel::Acionado), vec![cilindro(A, B)]);
    m.oleo.retain(|p| !matches!(p, PecaOleo::Limitadora { .. }));
    tempo_ate(&mut m, 1000);
    m.passo_dt(0.1);
    assert!(matches!(
        m.peca_oleo(11),
        Some(PecaOleo::Bomba {
            sobrepressao: true,
            ..
        })
    ));
    assert_eq!(m.pressao_kpa(P), 25_000);

    let mut seca = circuito(valvula_4_2(EstadoCarretel::Acionado), vec![cilindro(A, B)]);
    for p in &mut seca.oleo {
        if let PecaOleo::Bomba { succao, .. } = p {
            *succao = 99;
        }
    }
    seca.passo_dt(0.1);
    assert_eq!(seca.pressao_kpa(P), 0);
    assert_eq!(seca.pistao(20).unwrap().pos_pm, 0);
}

#[test]
fn pressostato_fecha_no_ajuste_e_abre_com_histerese() {
    let mut m = circuito(
        valvula_4_2(EstadoCarretel::Acionado),
        vec![
            cilindro(A, B),
            PecaOleo::Pressostato {
                id: 30,
                no: A,
                ajuste_kpa: 4000,
                fechado: false,
            },
        ],
    );
    let fechado = |m: &MotorFluidos| {
        matches!(
            m.peca_oleo(30),
            Some(PecaOleo::Pressostato { fechado: true, .. })
        )
    };
    m.passo_dt(0.1);
    assert!(!fechado(&m), "30 bar em movimento, ajuste a 40");
    tempo_ate(&mut m, 1000);
    m.passo_dt(0.1);
    assert!(fechado(&m), "50 bar no fim do curso");
    comuta(&mut m, EstadoCarretel::Repouso);
    m.passo_dt(0.1);
    assert!(!fechado(&m));
}

#[test]
fn motor_roda_nos_dois_sentidos() {
    let motor = PecaOleo::Motor {
        id: 40,
        a: A,
        b: B,
        cilindrada_cm3: 10,
        carga_kpa: 3000,
        sentido: 0,
        rpm: 0,
    };
    let mut m = circuito(
        valvula_4_3(EstadoCarretel::Acionado, Centro43::Fechado),
        vec![motor],
    );
    let le = |m: &MotorFluidos| match m.peca_oleo(40) {
        Some(PecaOleo::Motor { sentido, rpm, .. }) => (*sentido, *rpm),
        _ => unreachable!(),
    };
    m.passo_dt(0.1);
    assert_eq!(le(&m), (1, 1000));
    comuta(&mut m, EstadoCarretel::Repouso);
    m.passo_dt(0.1);
    assert_eq!(le(&m), (-1, 1000));
    comuta(&mut m, EstadoCarretel::Centro);
    m.passo_dt(0.1);
    assert_eq!(le(&m), (0, 0));
}

#[test]
fn retencao_so_deixa_passar_num_sentido() {
    for (entrada, saida, esperado) in [(A, A2, 1000), (A2, A, 0)] {
        let mut m = circuito(
            valvula_4_2(EstadoCarretel::Acionado),
            vec![
                PecaOleo::Retencao {
                    id: 15,
                    entrada,
                    saida,
                },
                cilindro(A2, B),
            ],
        );
        for _ in 0..30 {
            m.passo_dt(0.1);
        }
        assert_eq!(m.pistao(20).unwrap().pos_pm, esperado);
    }
}

#[test]
fn cilindro_de_simples_efeito_volta_pela_mola() {
    let mut m = circuito(
        valvula_4_2(EstadoCarretel::Acionado),
        vec![PecaOleo::CilindroSimples {
            id: 20,
            a: A,
            dados: DadosCilindro::default(),
            pistao: PistaoOleo::default(),
        }],
    );
    tempo_ate(&mut m, 1000);
    comuta(&mut m, EstadoCarretel::Repouso);
    tempo_ate(&mut m, 0);
}

#[test]
fn dois_cilindros_repartem_o_caudal() {
    let segundo = PecaOleo::CilindroDuplo {
        id: 21,
        a: A,
        b: B,
        dados: DadosCilindro::default(),
        pistao: PistaoOleo::default(),
    };
    let mut m = circuito(
        valvula_4_2(EstadoCarretel::Acionado),
        vec![cilindro(A, B), segundo],
    );
    let avanco = tempo_ate(&mut m, 1000);
    assert!((avanco - 3.016).abs() < 0.01, "avanço em {avanco} s");
    assert_eq!(m.pistao(20), m.pistao(21));
}

#[test]
fn ar_e_oleo_no_mesmo_tubo_ficam_sem_pressao() {
    let mut m = circuito(valvula_4_2(EstadoCarretel::Acionado), vec![cilindro(A, B)]);
    m.passo_dt(0.1);
    assert_eq!(m.meio(P), Some(Meio::Oleo));

    // Um circuito de ar à parte não interfere.
    m.dispositivos.push(Dispositivo::Fonte { id: 50, no: 80 });
    m.passo_dt(0.1);
    assert!(m.nos_misturados.is_empty());
    assert_eq!(m.meio(80), Some(Meio::Ar));
    assert_eq!(m.pressao_kpa(80), 600);

    m.tubos.push((80, P));
    let parado = m.pistao(20).unwrap().pos_pm;
    for _ in 0..10 {
        m.passo_dt(0.1);
    }
    assert!(m.nos_misturados.contains(&P) && m.nos_misturados.contains(&80));
    assert_eq!(m.pressao_kpa(P), 0);
    assert_eq!(m.pressao_kpa(80), 0);
    assert_eq!(m.pistao(20).unwrap().pos_pm, parado);
}

// --- Várias bombas, acumuladores e pressão retida -------------------------------------------

fn bomba_em(id: u32, no: u32, caudal: u32) -> PecaOleo {
    PecaOleo::Bomba {
        id,
        succao: T,
        pressao: no,
        caudal,
        maxima_kpa: 25_000,
        ligada: true,
        sobrepressao: false,
    }
}

fn limitadora_em(id: u32, no: u32, ajuste_kpa: u32) -> PecaOleo {
    PecaOleo::Limitadora {
        id,
        p: no,
        t: T,
        ajuste_kpa,
        aberta: false,
    }
}

fn retencao(id: u32, entrada: u32, saida: u32) -> PecaOleo {
    PecaOleo::Retencao { id, entrada, saida }
}

fn com_carga(carga_kpa: u32) -> PecaOleo {
    PecaOleo::CilindroDuplo {
        id: 20,
        a: A,
        b: B,
        dados: DadosCilindro {
            carga_kpa,
            ..DadosCilindro::default()
        },
        pistao: PistaoOleo::default(),
    }
}

fn aberta(m: &MotorFluidos, id: u32) -> bool {
    matches!(
        m.peca_oleo(id),
        Some(PecaOleo::Limitadora { aberta: true, .. })
    )
}

fn para_bombas(m: &mut MotorFluidos) {
    for p in &mut m.oleo {
        if let PecaOleo::Bomba { ligada, .. } = p {
            *ligada = false;
        }
    }
}

fn perto(valor: f32, esperado: f32) {
    assert!(
        (valor - esperado).abs() <= esperado * 0.01 + 0.002,
        "{valor} em vez de {esperado}"
    );
}

#[test]
fn duas_bombas_somam_caudal_no_mesmo_cilindro() {
    // 15 l/min = 250 cm³/s para 251,3 cm³.
    let mut m = circuito(
        valvula_4_2(EstadoCarretel::Acionado),
        vec![bomba_em(15, P, 500), cilindro(A, B)],
    );
    perto(tempo_ate(&mut m, 1000), 1.005);
}

#[test]
fn reguladora_comum_a_duas_bombas_nao_passa_em_dobro() {
    // 2 l/min = 33,3 cm³/s, venham de onde vierem.
    let mut m = circuito(
        valvula_4_2(EstadoCarretel::Acionado),
        vec![
            bomba_em(15, P, 500),
            PecaOleo::Reguladora {
                id: 14,
                a: A,
                b: A2,
                caudal: 200,
                retorno_livre: true,
            },
            cilindro(A2, B),
        ],
    );
    perto(tempo_ate(&mut m, 1000), 7.54);
    assert!(limitadora_aberta(&m));
}

/// Bomba grande de baixa pressão (20 l/min, 20 bar) e pequena de alta (5 l/min, 100 bar).
fn alta_e_baixa(carga_kpa: u32) -> MotorFluidos {
    const BAIXA: u32 = 7;
    const ALTA: u32 = 8;
    let mut m = MotorFluidos::novo();
    m.oleo = vec![
        PecaOleo::Reservatorio { id: 10, no: T },
        bomba_em(31, BAIXA, 2000),
        limitadora_em(32, BAIXA, 2000),
        retencao(33, BAIXA, P),
        bomba_em(34, ALTA, 500),
        limitadora_em(35, ALTA, 10_000),
        retencao(36, ALTA, P),
        PecaOleo::Direcional {
            id: 13,
            valvula: valvula_4_2(EstadoCarretel::Acionado),
            portas: portas(),
        },
        com_carga(carga_kpa),
    ];
    m
}

#[test]
fn bomba_de_baixa_pressao_so_ajuda_enquanto_a_carga_e_leve() {
    // 25 l/min com 10 bar de carga; só os 5 l/min da outra com 30 bar.
    let mut m = alta_e_baixa(1000);
    perto(tempo_ate(&mut m, 1000), 0.603);

    let mut m = alta_e_baixa(3000);
    m.passo_dt(0.1);
    assert!(aberta(&m, 32) && !aberta(&m, 35));
    assert_eq!(m.pressao_kpa(7), 2000);
    assert_eq!(m.pressao_kpa(P), 3000);
    perto(tempo_ate(&mut m, 1000), 2.916);
    m.passo_dt(0.1);
    assert_eq!(m.pressao_kpa(P), 10_000);
}

/// Bomba com retenção, acumulador de 1 l com 30 bar de pré-carga e válvula fechada.
fn com_acumulador(carga_kpa: u32) -> MotorFluidos {
    const BOMBA: u32 = 7;
    let mut m = MotorFluidos::novo();
    m.oleo = vec![
        PecaOleo::Reservatorio { id: 10, no: T },
        bomba_em(31, BOMBA, 1000),
        limitadora_em(12, BOMBA, 5000),
        retencao(33, BOMBA, P),
        PecaOleo::Acumulador {
            id: 40,
            no: P,
            volume_cm3: 1000,
            precarga_kpa: 3000,
            oleo_mm3: 0,
        },
        PecaOleo::Direcional {
            id: 13,
            valvula: valvula_4_3(EstadoCarretel::Centro, Centro43::Fechado),
            portas: portas(),
        },
        com_carga(carga_kpa),
    ];
    m
}

fn oleo_guardado_cm3(m: &MotorFluidos) -> f32 {
    match m.peca_oleo(40) {
        Some(PecaOleo::Acumulador { oleo_mm3, .. }) => *oleo_mm3 as f32 / 1000.0,
        _ => panic!("sem acumulador"),
    }
}

#[test]
fn acumulador_enche_ate_a_limitadora_e_segura_a_pressao() {
    // Óleo a 50 bar: 1000 · (1 − 31/51) = 392,2 cm³, que a bomba dá em 2,353 s.
    let mut m = com_acumulador(3000);
    m.passo_dt(0.001);
    assert_eq!(m.pressao_kpa(P), 3000, "começa na pré-carga");
    for _ in 0..2300 {
        m.passo_dt(0.001);
    }
    assert!(!limitadora_aberta(&m));
    for _ in 0..100 {
        m.passo_dt(0.001);
    }
    assert!(limitadora_aberta(&m));
    perto(oleo_guardado_cm3(&m), 392.2);

    para_bombas(&mut m);
    for _ in 0..1000 {
        m.passo_dt(0.01);
    }
    perto(m.pressao_kpa(P) as f32, 5000.0);
    assert_eq!(m.pressao_kpa(7), 0, "do lado da bomba parada cai");
}

#[test]
fn acumulador_move_o_cilindro_com_a_bomba_parada() {
    // O avanço gasta 251,3 cm³ a 30 l/min; restam 140,9 cm³, a 35,1 bar.
    let mut m = com_acumulador(3000);
    for _ in 0..300 {
        m.passo_dt(0.01);
    }
    para_bombas(&mut m);
    comuta(&mut m, EstadoCarretel::Acionado);
    perto(tempo_ate(&mut m, 1000), 0.503);
    m.passo_dt(0.01);
    perto(oleo_guardado_cm3(&m), 140.9);
    perto(m.pressao_kpa(P) as f32, 3508.0);
}

#[test]
fn acumulador_para_quando_ja_nao_vence_a_carga() {
    // A 45 bar restam 1000 · (1 − 31/46) = 326,1 cm³: saíram 66,1, 26,3 % do curso.
    let mut m = com_acumulador(4500);
    for _ in 0..300 {
        m.passo_dt(0.01);
    }
    para_bombas(&mut m);
    comuta(&mut m, EstadoCarretel::Acionado);
    for _ in 0..2000 {
        m.passo_dt(0.001);
    }
    perto(f32::from(m.pistao(20).unwrap().pos_pm), 263.0);
}

#[test]
fn acumulador_aberto_ao_reservatorio_esvazia_se() {
    let mut m = com_acumulador(3000);
    for _ in 0..300 {
        m.passo_dt(0.01);
    }
    para_bombas(&mut m);
    m.tubos.push((P, T));
    for _ in 0..100 {
        m.passo_dt(0.01);
    }
    assert_eq!(oleo_guardado_cm3(&m), 0.0);
    assert_eq!(m.pressao_kpa(P), 0);
}

#[test]
fn centro_fechado_conserva_a_pressao_da_camara() {
    let mut m = circuito(
        valvula_4_3(EstadoCarretel::Acionado, Centro43::Fechado),
        vec![cilindro(A, B)],
    );
    tempo_ate(&mut m, 1000);
    m.passo_dt(0.01);
    comuta(&mut m, EstadoCarretel::Centro);
    para_bombas(&mut m);
    for _ in 0..100 {
        m.passo_dt(0.1);
    }
    assert_eq!(m.pressao_kpa(A), 5000);
    assert_eq!(m.pressao_kpa(P), 0);
    comuta(&mut m, EstadoCarretel::Repouso);
    m.passo_dt(0.1);
    assert_eq!(m.pressao_kpa(A), 0, "aberta ao reservatório, perde-a");
}

#[test]
fn retencao_mantem_o_aperto_enquanto_outro_cilindro_anda() {
    // O cilindro de aperto (22) fica a 50 bar; depois o outro anda com 10 bar no mesmo P.
    const APERTO: u32 = 9;
    let mut m = circuito(
        valvula_4_2(EstadoCarretel::Repouso),
        vec![
            retencao(21, P, APERTO),
            PecaOleo::CilindroSimples {
                id: 22,
                a: APERTO,
                dados: DadosCilindro::default(),
                pistao: PistaoOleo::default(),
            },
            com_carga(1000),
        ],
    );
    for _ in 0..300 {
        m.passo_dt(0.01);
    }
    assert_eq!(m.pressao_kpa(APERTO), 5000);
    comuta(&mut m, EstadoCarretel::Acionado);
    m.passo_dt(0.1);
    assert_eq!(m.pressao_kpa(P), 1000);
    assert_eq!(m.pressao_kpa(APERTO), 5000);
    assert_eq!(m.pistao(22).unwrap().pos_pm, 1000);
}

#[test]
fn camara_sem_saida_multiplica_a_pressao() {
    // (50 − 30) bar · 12,57/7,66 cm² = 32,8 bar do lado da haste.
    let mut m = circuito(
        valvula_4_2(EstadoCarretel::Acionado),
        vec![retencao(21, B, B2), cilindro(A, B2)],
    );
    for _ in 0..50 {
        m.passo_dt(0.01);
    }
    assert_eq!(m.pistao(20).unwrap().pos_pm, 0);
    assert_eq!(m.pressao_kpa(A), 5000);
    perto(m.pressao_kpa(B2) as f32, 3282.0);
}
