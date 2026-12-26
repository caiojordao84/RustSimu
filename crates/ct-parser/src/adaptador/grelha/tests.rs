use super::*;

/// Uma página só com ligações nestes centros.
fn pagina(centros: &[(i64, i64)]) -> Pagina {
    let mut pagina = Pagina::default();
    for (id, &(x, y)) in (0..).zip(centros) {
        let conn = Objeto {
            id,
            tipo: "PConnection".into(),
            bbox: [x - 5120, y - 5120, x + 5120, y + 5120],
            flag: 0,
            angulo: 0,
            cor: 0,
            props: Vec::new(),
            linhas: Vec::new(),
        };
        pagina.objetos.insert(id, conn);
    }
    pagina
}

#[test]
fn um_passo_do_ficheiro_e_meio_modulo_nosso() {
    // A grelha desta página começa em (1000, 24).
    let ponto = |i: i64, j: i64| (1000 + i * PASSO_UN, 24 + j * PASSO_UN);
    let grelha = Grelha::de(&pagina(&[ponto(3, 2), ponto(5, 2), ponto(5, 9)]));
    let (x, y) = ponto(5, 9);
    assert_eq!(grelha.px(x as f64, y as f64), (5 * PASSO_PX, 9 * PASSO_PX));
    // Dois tubos a um passo um do outro ficam separados.
    let (x, y) = ponto(4, 9);
    assert_eq!(grelha.px(x as f64, y as f64), (4 * PASSO_PX, 9 * PASSO_PX));
}

#[test]
fn uma_porta_fora_da_grelha_nao_a_muda() {
    let certas = [(0, 0), (6144, 0), (0, 6144)];
    let com_torta = [certas.as_slice(), &[(6144 + 5000, 100)]].concat();
    let (a, b) = (
        Grelha::de(&pagina(&certas)),
        Grelha::de(&pagina(&com_torta)),
    );
    assert_eq!((a.x, a.y), (b.x, b.y));
}
