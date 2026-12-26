use super::*;
use crate::Pagina;

#[test]
fn o1_gera_segmentos_hv_nao_diagonal() {
    let bytes = include_bytes!("../../../tests/fixtures/TP101_17.ct.corpo.txt");
    let pag = Pagina::parse(bytes).expect("TP101");
    let o1 = pag.objetos.get(&1).expect("O1");
    let segs = segmentos_de_linhas(o1, None, &Grelha::de(&pag));
    assert!(segs.len() >= 3, "esperava ≥3 trechos, got {}", segs.len());
    for (a, b) in &segs {
        assert!(
            a.0 == b.0 || a.1 == b.1,
            "segmento diagonal {:?}→{:?}",
            a,
            b
        );
    }
}

#[test]
fn uma_falha_a_meio_do_tubo_fecha_se() {
    // Um módulo por desenhar entre os dois troços verticais, como o ficheiro traz junto de um canto.
    let mut segs = vec![
        ((0, 0), (0, 96)),
        ((0, 144), (0, 192)),
        ((0, 192), (48, 192)),
    ];
    fechar_falhas(&mut segs);
    assert_eq!(segs.len(), 4);
    assert_eq!(segs[3], ((0, 96), (0, 144)));
}

#[test]
fn uma_falha_com_degrau_fecha_se_a_direito() {
    let mut segs = vec![((0, 48), (96, 48)), ((96, 0), (192, 0))];
    fechar_falhas(&mut segs);
    assert_eq!(segs.len(), 3);
    assert_eq!(segs[2], ((96, 48), (96, 0)));

    let mut segs = vec![((0, 48), (96, 48)), ((144, 0), (192, 0))];
    fechar_falhas(&mut segs);
    assert!(segs.iter().all(|(a, b)| a.0 == b.0 || a.1 == b.1));
    assert_eq!(segs.len(), 4);
}

#[test]
fn um_tubo_inteiro_fica_como_estava() {
    // Um canto, uma derivação a meio e nada por fechar.
    let inteiro = vec![((0, 0), (96, 0)), ((96, 0), (96, 96)), ((48, 0), (48, 48))];
    let mut segs = inteiro.clone();
    fechar_falhas(&mut segs);
    assert_eq!(segs, inteiro);
    let mut vazio = Vec::new();
    fechar_falhas(&mut vazio);
    assert!(vazio.is_empty());
}
