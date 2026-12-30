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

#[test]
fn cada_regua_da_os_contactos_das_pontas_ao_cilindro_mais_perto() {
    let regua = [
        ("label0", "1B1"),
        ("pos0", "0"),
        ("label1", "1B3"),
        ("pos1", "100"),
        ("label2", "1B2"),
        ("pos2", "200"),
    ];
    let mut pagina = Pagina::default();
    for o in [
        objeto(1, "CylDGPPAB", (0, 0), &[("HUB", "200")]),
        objeto(2, "CylDGPPAB", (900, 0), &[]),
        objeto(3, "R_SCHALT", (0, 60), &regua),
        objeto(
            4,
            "R_SCHALT",
            (900, 60),
            &[("label1", "2B2"), ("pos1", "100")],
        ),
    ] {
        pagina.objetos.insert(o.id, o);
    }
    let cursos = Cursos::de(&pagina);
    // O do meio do curso não é de ponta nenhuma, e uma régua pode trazer só o segundo.
    assert_eq!(cursos.do_cilindro(1), Some(["1B1", "1B2"]));
    assert_eq!(cursos.do_cilindro(2), Some(["", "2B2"]));
    assert_eq!(cursos.do_cilindro(3), None);
}
