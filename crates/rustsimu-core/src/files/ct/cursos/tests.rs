use super::*;
use ct_parser::Propriedade;

fn objeto(id: u32, tipo: &str, em: (i64, i64), props: &[(&str, &str)]) -> Objeto {
    let prop = |&(nome, valor): &(&str, &str)| Propriedade {
        nome: nome.into(),
        tipo: 'S',
        valor: valor.into(),
        contexto: None,
    };
    Objeto {
        id,
        tipo: tipo.into(),
        bbox: [em.0, em.1, em.0, em.1],
        flag: 0,
        angulo: 0,
        cor: 0,
        props: props.iter().map(prop).collect(),
        linhas: Vec::new(),
    }
}

fn em(nome: &str, mm: f64) -> Marca {
    Marca::em(nome, mm)
}

fn entre(nome: &str, de_mm: f64, ate_mm: f64) -> Marca {
    let nome = nome.into();
    Marca {
        nome,
        de_mm,
        ate_mm,
    }
}

#[test]
fn cada_regua_e_do_cilindro_mais_perto() {
    let mut pagina = Pagina::default();
    for o in [
        objeto(1, "CylDGPPAB", (0, 0), &[("HUB", "200")]),
        objeto(2, "CylDGPPAB", (900_000, 0), &[]),
        objeto(3, "R_SCHALT", (13_108, 60), &[]),
        objeto(4, "R_SCHALT", (980_000, 60), &[]),
    ] {
        pagina.objetos.insert(o.id, o);
    }
    let cursos = Cursos::de(&pagina);
    let vistos: Vec<_> = (cursos.0.iter())
        .map(|r| (r.id, r.cilindro, r.lugar))
        .collect();
    assert_eq!(vistos, [(3, 1, BODY), (4, 2, FRONT)]);
}

#[test]
fn os_sensores_trazem_o_ponto_ou_o_troco() {
    let regua = objeto(
        3,
        "R_SCHALT",
        (0, 0),
        &[
            ("label1", "1B1"),
            ("pos1", "0"),
            ("label2", "1B2"),
            ("pos2", "200"),
            // No meio, com as bordas por preencher.
            ("label3", "1B3"),
            ("pos3", "100"),
            ("pos_l_3", "0"),
            ("pos_r_3", "0"),
            // Um troço, com as bordas trocadas.
            ("label4", "1B4"),
            ("pos4", "60"),
            ("pos_l_4", "80"),
            ("pos_r_4", "40"),
            // Quase nas pontas.
            ("label5", "1B5"),
            ("pos5", "195"),
            ("label6", "1B6"),
            ("pos6", "5"),
            ("label7", ""),
            ("pos7", "50"),
        ],
    );
    let esperadas = [
        em("1B1", 0.0),
        em("1B2", 200.0),
        em("1B3", 100.0),
        entre("1B4", 40.0, 80.0),
        entre("1B5", 195.0, 200.0),
        entre("1B6", 0.0, 5.0),
    ];
    assert_eq!(marcas(&regua, 200.0), esperadas);
}
