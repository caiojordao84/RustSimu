use fluidos::contrato::NoFluido;
use fluidos::contrato::{Acionamento, EstadoPistao};
use fluidos::motor::{valvula_5_2, MotorFluidos, Porta};

use super::cylinders::match_cylinder;
use super::links::coil_tag_matches;
use super::*;
use fluidos::contrato::EstadoCarretel;
use fluidos::motor::{ComandoEletrico, Dispositivo};

#[test]
fn motor_manual_avanca_cilindro() {
    // Circuito mínimo montado direto no MotorFluidos.
    let mut m = MotorFluidos::novo();
    for n in [10u32, 20, 30, 40, 50] {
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
        pistao: EstadoPistao::recolhido(),
    });
    m.passo_dt(1.0);
    assert!(m.pistao(5).unwrap().no_recolhido());
    if let Dispositivo::Direcional { valvula, .. } = &mut m.dispositivos[3] {
        valvula.estado = EstadoCarretel::Acionado;
    }
    m.passo_dt(1.0);
    assert_eq!(m.no(40), NoFluido::Suprimento);
    assert!(m.pistao(5).unwrap().no_avancado());
}

#[test]
fn test_parse_tag_and_coil_tag_matches_anti_crosstalk() {
    let mut coils = HashSet::new();
    coils.insert("1Y1".to_string());
    coils.insert("2Y1".to_string());

    // 1V1 deve casar apenas com 1Y1, NUNCA com 2Y1
    assert!(coil_tag_matches(&coils, "1V1"));
    assert!(coil_tag_matches(&coils, "1V"));
    assert!(coil_tag_matches(&coils, "2V1"));

    let mut coils_only_2 = HashSet::new();
    coils_only_2.insert("2Y1".to_string());
    // Com apenas 2Y1 energizado, 1V1 NÃO pode casar (sem cross-talk)
    assert!(!coil_tag_matches(&coils_only_2, "1V1"));
    assert!(!coil_tag_matches(&coils_only_2, "1V"));
    assert!(coil_tag_matches(&coils_only_2, "2V1"));

    // Notação DIN com traço (-V1 ↔ -Y1)
    let mut coils_traco = HashSet::new();
    coils_traco.insert("-Y1".to_string());
    assert!(coil_tag_matches(&coils_traco, "-V1"));
    assert!(coil_tag_matches(&coils_traco, "V1"));
    assert!(!coil_tag_matches(&coils_traco, "-V2"));
}

#[test]
fn test_match_cylinder_anti_crosstalk() {
    let cilindros = vec![(101, "1A1".to_string()), (202, "2A1".to_string())];
    // Sensor do grupo 1 deve casar com cilindro 101, e grupo 2 com 202
    assert_eq!(match_cylinder(&cilindros, "1S1"), Some(101));
    assert_eq!(match_cylinder(&cilindros, "1S2"), Some(101));
    assert_eq!(match_cylinder(&cilindros, "2S1"), Some(202));
    assert_eq!(match_cylinder(&cilindros, "2S2"), Some(202));

    // Cilindros nomeados A e B
    let cilindros_ab = vec![(1, "A".to_string()), (2, "B".to_string())];
    assert_eq!(match_cylinder(&cilindros_ab, "A0"), Some(1));
    assert_eq!(match_cylinder(&cilindros_ab, "A1"), Some(1));
    assert_eq!(match_cylinder(&cilindros_ab, "B0"), Some(2));
    assert_eq!(match_cylinder(&cilindros_ab, "B1"), Some(2));
}
