//! Circuitos de prova (pneumático e eletropneumático).
//!
//! Montados à mão: o TP101_17 não tem exatamente fonte+5/2+cilindro+2 FC.

use crate::Leituras;
use fluidos::contrato::{Acionamento, CursoCilindro, EstadoCarretel, NoFluido};
use fluidos::motor::{
    valvula_3_2_nc, valvula_5_2, ComandoEletrico, Dispositivo, MotorFluidos, Porta,
};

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
        comando: ComandoEletrico::Nenhum,
    });
    m.dispositivos.push(Dispositivo::CilindroDuplo {
        id: 5,
        avanco: 40,
        retorno: 20,
        pistao: fluidos::contrato::EstadoPistao::recolhido(),
    });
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
    assert_eq!(m.fim_de_curso_ativo(6), Some(false));
    assert_eq!(m.fim_de_curso_ativo(7), Some(true));

    set_manual(&mut m, EstadoCarretel::Acionado);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    assert_eq!(m.fim_de_curso_ativo(6), Some(true));
    assert_eq!(m.fim_de_curso_ativo(7), Some(false));

    set_manual(&mut m, EstadoCarretel::Repouso);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
    assert_eq!(m.fim_de_curso_ativo(7), Some(true));
}

#[test]
fn prova_eletropneumatica_solenoide_e_pressostato() {
    // Mesma 5/2 com solenóide; “botão+bobina” = set_energizado(true).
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
        comando: ComandoEletrico::Monoestavel { energizado: false },
    });
    m.dispositivos.push(Dispositivo::CilindroDuplo {
        id: 5,
        avanco: 40,
        retorno: 20,
        pistao: fluidos::contrato::EstadoPistao::recolhido(),
    });
    m.dispositivos.push(Dispositivo::Pressostato {
        id: 8,
        no_ar: 40,
        contato_fechado: false,
    });

    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
    assert_eq!(m.contato_fechado(8), Some(false));

    // Botão energiza bobina → A1–A2 da válvula.
    assert!(m.set_energizado(4, true));
    m.passo();
    assert_eq!(m.no(40), NoFluido::Suprimento);
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Avancado));
    assert_eq!(m.contato_fechado(8), Some(true));

    m.set_energizado(4, false);
    m.passo();
    assert_eq!(m.curso_cilindro(5), Some(CursoCilindro::Recolhido));
    assert_eq!(m.contato_fechado(8), Some(false));
}
