//! Solenoide A1–A2 e pressostato, com o contacto elétrico de saída.

use crate::Leituras;
use fluidos::contrato::{Acionamento, CursoCilindro, EstadoCarretel, NoFluido};
use fluidos::motor::{valvula_5_2, ComandoEletrico, Dispositivo, MotorFluidos, Porta};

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
            // A1/A2 não entram no grafo de ar: só o bool de `ComandoEletrico`.
        ],
        comando: ComandoEletrico::Monoestavel { energizado: false },
    });
    m.dispositivos.push(Dispositivo::CilindroDuplo {
        id: 5,
        avanco: 40,
        retorno: 20,
        pistao: fluidos::contrato::EstadoPistao::recolhido(),
    });
    // Pressostato na linha de avanço (nó 40).
    m.dispositivos.push(Dispositivo::Pressostato {
        id: 8,
        no_ar: 40,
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

    assert!(m.set_energizado(4, true));
    m.passo();
    assert_eq!(m.no(40), NoFluido::Suprimento);
    assert_eq!(m.no(20), NoFluido::Escape);
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    // Pressostato fecha só com suprimento na linha de avanço.
    assert_eq!(m.contato_fechado(8), Some(true));

    assert!(m.set_energizado(4, false));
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
    m.set_energizado(4, true);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    assert_eq!(m.contato_fechado(8), Some(true));
}

#[test]
fn impulso_alterna_e_retem() {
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
        comando: ComandoEletrico::Impulso {
            energizado: false,
            anterior: false,
        },
    });
    m.dispositivos.push(Dispositivo::CilindroDuplo {
        id: 5,
        avanco: 40,
        retorno: 20,
        pistao: fluidos::contrato::EstadoPistao::recolhido(),
    });

    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));

    // Pulso: sobe → avança e retém mesmo ao soltar.
    m.set_energizado(4, true);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    m.set_energizado(4, false);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));

    // Segundo pulso → recolhe.
    m.set_energizado(4, true);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
}

#[test]
fn set_energizado_ignora_manual() {
    let mut m = MotorFluidos::novo();
    m.dispositivos.push(Dispositivo::Direcional {
        id: 1,
        valvula: valvula_5_2(EstadoCarretel::Repouso, vec![Acionamento::Manual]),
        portas: vec![],
        comando: ComandoEletrico::Nenhum,
    });
    assert!(!m.set_energizado(1, true));
    assert!(!m.set_energizado(99, true));
}
