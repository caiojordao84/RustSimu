//! Circuitos de prova (pneumático e eletropneumático).
//!
//! Montados à mão: o TP101_17 não tem exatamente fonte+5/2+cilindro+2 FC.

use crate::{acionada, cilindro_32, solenoide_e_mola, Leituras};
use fluidos::contrato::{Acionamento, CursoCilindro, EstadoCarretel, NoFluido};
use fluidos::motor::{valvula_3_2_nc, valvula_5_2, Dispositivo, Haste, MotorFluidos, Porta};

fn circuito_pneumatico() -> MotorFluidos {
    let mut m = MotorFluidos::novo();
    for n in [10u32, 20, 30, 40, 50, 60, 61, 62, 70, 71, 72] {
        m.garante_no(n);
    }
    m.dispositivos.push(Dispositivo::Fonte { id: 1, no: 10 });
    m.dispositivos.push(Dispositivo::Escape { id: 2, no: 30 });
    m.dispositivos.push(Dispositivo::Escape { id: 3, no: 50 });
    m.dispositivos.push(Dispositivo::Direcional {
        id: 4,
        valvula: valvula_5_2(EstadoCarretel::Repouso, vec![Acionamento::Manual]),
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
    m.dispositivos.push(Dispositivo::Fonte { id: 20, no: 60 });
    m.dispositivos.push(Dispositivo::Escape { id: 21, no: 62 });
    m.dispositivos.push(Dispositivo::Fonte { id: 22, no: 70 });
    m.dispositivos.push(Dispositivo::Escape { id: 23, no: 72 });
    for (id, avancado, no) in [(6, true, 60), (7, false, 70)] {
        let mut carretel = solenoide_e_mola();
        carretel.esquerdo.haste = Some(Haste {
            cilindro: 5,
            avancado,
            so_a_passar: false,
            forca_n: 100.0,
        });
        m.dispositivos.push(Dispositivo::Direcional {
            id,
            valvula: valvula_3_2_nc(EstadoCarretel::Repouso, vec![Acionamento::Mecanico]),
            portas: vec![
                Porta::nova("1", no),
                Porta::nova("2", no + 1),
                Porta::nova("3", no + 2),
            ],
            carretel: Some(carretel),
        });
    }
    m
}

fn set_manual(m: &mut MotorFluidos, estado: EstadoCarretel) {
    for d in &mut m.dispositivos {
        if let Dispositivo::Direcional { id: 4, valvula, .. } = d {
            valvula.estado = estado;
        }
    }
}

#[test]
fn prova_pneumatica_fonte_5_2_cilindro_fins_de_curso() {
    let mut m = circuito_pneumatico();
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
    assert!(!acionada(&m, 6));
    assert!(acionada(&m, 7));

    set_manual(&mut m, EstadoCarretel::Acionado);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    assert!(acionada(&m, 6));
    assert!(!acionada(&m, 7));

    set_manual(&mut m, EstadoCarretel::Repouso);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
    assert!(acionada(&m, 7));
}

#[test]
fn prova_eletropneumatica_solenoide_e_pressostato() {
    // Mesma 5/2 com solenóide; “botão+bobina” = a força do solenoide.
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
    m.dispositivos.push(Dispositivo::Pressostato {
        id: 8,
        no_ar: 40,
        contra: None,
        comuta: crate::QUALQUER_PRESSAO,
        contato_fechado: false,
    });

    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
    assert_eq!(m.contato_fechado(8), Some(false));

    // Botão energiza bobina → A1–A2 da válvula.
    m.comanda(4, 70.0, 0.0);
    m.passo();
    assert_eq!(m.no(40), NoFluido::Suprimento);
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    assert_eq!(m.contato_fechado(8), Some(true));

    m.comanda(4, 0.0, 0.0);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
    assert_eq!(m.contato_fechado(8), Some(false));
}
