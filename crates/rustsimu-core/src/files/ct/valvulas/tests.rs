use super::*;
use ct_parser::Propriedade;

fn valvula(tipo: &str, props: &[(&str, &str)]) -> Objeto {
    let prop = |&(nome, valor): &(&str, &str)| Propriedade {
        nome: nome.into(),
        tipo: 'S',
        valor: valor.into(),
        contexto: None,
    };
    Objeto {
        id: 0,
        tipo: tipo.into(),
        bbox: [0; 4],
        flag: 0,
        angulo: 0,
        cor: 0,
        props: props.iter().map(prop).collect(),
        linhas: Vec::new(),
    }
}

const CASAS_5_2: (&str, &str) = ("VALUECLASS", "(1\tC5CPB) (2\tC5PCB)");

#[test]
fn uma_5_2_pilotada_dos_dois_lados() {
    let obj = valvula(
        "WV_5",
        &[
            CASAS_5_2,
            ("POS_RESET", "2"),
            ("ACTUATION_L_EL_PN", "AL_PE2"),
            ("ACTUATION_R_EL_PN", "AR_PE2"),
            ("NN_FLOW", "360"),
        ],
    );
    let config = configuracao(&obj).expect("configuração");
    assert_eq!((config.vias, config.inicial), (5, 1));
    assert_eq!(config.casas, [vec![(1, 4), (2, 3)], vec![(1, 2), (4, 5)]]);
    assert!(config.esquerdo.piloto() && config.direito.piloto());
    // As vias de cima, as de baixo e os pilotos, pela ordem das portas do ficheiro.
    let vias: Vec<_> = (1..=8)
        .map(|p| via_da_porta("WV_5", Some(&config), p).unwrap_or_default())
        .collect();
    assert_eq!(vias, ["4", "2", "5", "1", "3", "14", "12", ""]);
    // E o código dela volta a dar a mesma válvula.
    assert_eq!(ConfigValvula::de_codigo(&config.codigo()), Some(config));
}

#[test]
fn uma_3_2_de_rolete_com_mola() {
    let obj = valvula(
        "WV_3",
        &[
            ("VALUECLASS", "(1\tC3P) (2\tC3C)"),
            ("POS_RESET", "2"),
            ("SPRING_R", "T"),
            ("ACTUATION_L_ME", "AL_ME2"),
            ("ACTUATION_R_ME", "ARN"),
        ],
    );
    let config = configuracao(&obj).expect("configuração");
    assert_eq!(config.esquerdo.mecanico, Some(Mecanico::Rolete));
    assert!(config.direito.mola && !config.direito.comandado());
    assert_eq!(via_da_porta("WV_3", Some(&config), 4), None);
}

#[test]
fn o_que_o_ficheiro_nao_diz_nao_se_inventa() {
    assert!(configuracao(&valvula("WV_5", &[])).is_none());
    let desconhecida = [("VALUECLASS", "(1\tC5X) (2\tC5PCB)"), ("POS_RESET", "2")];
    assert!(configuracao(&valvula("WV_5", &desconhecida)).is_none());
    assert!(configuracao(&valvula("PVS4", &[CASAS_5_2, ("POS_RESET", "1")])).is_none());
}
