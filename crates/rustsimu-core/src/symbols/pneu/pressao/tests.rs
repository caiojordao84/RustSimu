use super::*;

fn ar(kpa: u32) -> LeituraTubo {
    LeituraTubo {
        oleo: false,
        estado: NoFluido::Suprimento,
        kpa,
        vacuo: false,
        misturado: false,
    }
}

#[test]
fn mais_pressao_mais_escuro_e_mais_grosso() {
    let (Pintura::Cor(baixa, w1), Pintura::Cor(alta, w2)) = (pintura(ar(200)), pintura(ar(600)))
    else {
        panic!("o ar com pressão tem cor");
    };
    assert!(alta.iter().sum::<f32>() < baixa.iter().sum::<f32>());
    assert!(w2 > w1);
}

#[test]
fn leitura_em_bar() {
    assert_eq!(texto(ar(600)), "6,0 bar");
    assert_eq!(texto(ar(1_500)), "15 bar");
    let vacuo = LeituraTubo {
        vacuo: true,
        ..ar(0)
    };
    assert_eq!(texto(vacuo), "Vácuo");
    assert_eq!(pintura(vacuo), Pintura::Cor(VACUO, 2.4));
    let erro = LeituraTubo {
        misturado: true,
        ..ar(600)
    };
    assert_eq!(pintura(erro), Pintura::Erro);
}
