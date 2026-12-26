use super::*;

#[test]
fn bornes_saem_do_desenho() {
    let (_, b) = svg(h::BOMBA, 0.0).unwrap();
    let b: Vec<_> = b.iter().map(|t| (t.nome.as_str(), t.x, t.y)).collect();
    assert_eq!(b, [("P", 0, 0), ("S", 0, 9)]);
    let (_, b) = svg("PSW1", 1.0).unwrap();
    let b: Vec<_> = b.iter().map(|t| (t.nome.as_str(), t.x, t.y)).collect();
    assert_eq!(b, [("1", 0, 0), ("13", -3, -9), ("14", 3, -9)]);
}

#[test]
fn manometro_em_simulacao_nao_tem_ponteiro() {
    let (repouso, _) = svg("152841", 0.0).unwrap();
    let (leitura, _) = svg("152841", 1.0).unwrap();
    assert!(repouso.contains("Pointer"));
    assert!(!leitura.contains("Pointer"));
}

#[test]
fn nomes_eletricos_vem_das_propriedades() {
    let mut pins: [String; 9] = Default::default();
    pins[1] = "23".into();
    let r = rotulos_eletricos("PSW1", &pins);
    assert_eq!(r[0], (1, "23".to_string(), (-2, -10)));
    assert_eq!(r[1], (2, "14".to_string(), (4, -10)));
}
