use super::*;

fn peca(flag: i64, espelhada: bool) -> Objeto {
    let mut props = Vec::new();
    if espelhada {
        props.push(crate::Propriedade {
            nome: "FLIPPED".into(),
            tipo: 'I',
            valor: "1".into(),
            contexto: None,
        });
    }
    Objeto {
        id: 0,
        tipo: "PVS4".into(),
        bbox: [0; 4],
        flag,
        angulo: 0,
        cor: 0,
        props,
        linhas: Vec::new(),
    }
}

#[test]
fn a_rotacao_do_ficheiro_e_ao_contrario_da_nossa() {
    let rodadas = [0, 90, 180, 270].map(|f| orientacao(&peca(f, false)));
    assert_eq!(rodadas, [0, 3, 2, 1]);
}

#[test]
fn uma_peca_espelhada_tambem_roda() {
    // Espelha-se primeiro e roda-se depois.
    let rodadas = [0, 270, 180, 90].map(|f| orientacao(&peca(f, true)));
    assert_eq!(rodadas, [4, 6, 5, 7]);
}
