//! Solenoide A1–A2 e pressostato, com o contacto elétrico de saída.

use crate::{cilindro_32, solenoide_e_mola, Leituras};
use fluidos::contrato::{Acionamento, CursoCilindro, EstadoCarretel, NoFluido};
use fluidos::motor::{valvula_5_2, Dispositivo, MotorFluidos, Porta};

/// O circuito do `motor.rs`, com 5/2 solenóide monoestável em vez de manual.
fn circuito_5_2_solenoide() -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    for n in [10u32, 20, 30, 40, 50] {
        m.garante_no(n);
    }
    m.dispositivos.push(Dispositivo::Fonte { id: 1, no: 10 });
    m.dispositivos.push(Dispositivo::Escape { id: 2, no: 30 });
    m.dispositivos.push(Dispositivo::Escape { id: 3, no: 50 });
    m.dispositivos.push(Dispositivo::Direcional {
        id: 4,
        valvula: valvula_5_2(EstadoCarretel::Repouso, vec![Acionamento::Eletrico]),
        portas: vec![
            Porta::nova("1", 10),
            Porta::nova("2", 20),
            Porta::nova("3", 30),
            Porta::nova("4", 40),
            Porta::nova("5", 50),
        ],
        carretel: Some(solenoide_e_mola()),
    });
    m.dispositivos.push(cilindro_32(5, 40, Some(20)));
    // Pressostato na linha de avanço (nó 40).
    m.dispositivos.push(Dispositivo::Pressostato {
        id: 8,
        no_ar: 40,
        contra: None,
        comuta: crate::QUALQUER_PRESSAO,
        contato_fechado: false,
    });
    m
}

#[test]
fn solenoide_repete_cinco_dois_do_p3() {
    let mut m = circuito_5_2_solenoide();
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
    assert_eq!(m.no(40), NoFluido::Escape);
    assert_eq!(m.contato_fechado(8), Some(false));

    m.comanda(4, 70.0, 0.0);
    m.passo();
    assert_eq!(m.no(40), NoFluido::Suprimento);
    assert_eq!(m.no(20), NoFluido::Escape);
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    // Pressostato fecha só com suprimento na linha de avanço.
    assert_eq!(m.contato_fechado(8), Some(true));

    m.comanda(4, 0.0, 0.0);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
    assert_eq!(m.contato_fechado(8), Some(false));
}

#[test]
fn pressostato_nao_fecha_sem_suprimento_no_avanco() {
    let mut m = circuito_5_2_solenoide();
    m.passo();
    assert_eq!(m.contato_fechado(8), Some(false));
    // Mesmo com cilindro ainda recolhido, energizar pressuriza o avanço.
    m.comanda(4, 70.0, 0.0);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    assert_eq!(m.contato_fechado(8), Some(true));
}

#[test]
fn dois_solenoides_cada_um_leva_para_o_seu_lado_e_fica_la() {
    let mut m = circuito_5_2_solenoide();
    for d in &mut m.dispositivos {
        if let Dispositivo::Direcional { carretel, .. } = d {
            *carretel = Some(Box::default());
        }
    }
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
    // Um impulso leva-a, e ela fica lá. Repetido, não faz nada.
    for _ in 0..2 {
        m.comanda(4, 70.0, 0.0);
        m.passo();
        assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
        m.comanda(4, 0.0, 0.0);
        m.passo();
        assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    }
    // Os dois ao mesmo tempo anulam-se.
    m.comanda(4, 70.0, 70.0);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    m.comanda(4, 0.0, 70.0);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
}
