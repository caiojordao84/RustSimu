use super::*;

#[test]
fn um_paragrafo_parte_se_sem_perder_o_negrito() {
    let pen = pen(12.0, INK);
    let text = "Em *Simula como*, escolha a peça e *Guarde*.";
    let one = wrap(text, 1000.0, pen);
    let runs = [
        ("Em ", false),
        ("Simula como", true),
        (", escolha a peça e ", false),
        ("Guarde", true),
        (".", false),
    ];
    let runs = runs.map(|(t, b)| (t.to_string(), b));
    assert_eq!(one, [runs.to_vec()]);
    let many = wrap(text, 80.0, pen);
    assert!(many.len() > 2);
    for line in &many {
        let wide: f32 = line.iter().map(|(t, b)| width(t, 12.0, *b)).sum();
        assert!(wide <= 80.0, "{line:?}");
    }
    let joined: Vec<String> = many
        .iter()
        .map(|l| l.iter().map(|r| r.0.as_str()).collect())
        .collect();
    assert_eq!(joined.join(" "), text.replace('*', ""));
}

#[test]
fn uma_combinacao_de_teclas_fica_na_mesma_linha() {
    let pen = pen(12.0, INK);
    let lines = wrap("Desfaz-se com Ctrl + Z.", 100.0, pen);
    let last: String = lines.last().unwrap().iter().map(|r| r.0.as_str()).collect();
    assert_eq!(last, "Ctrl\u{a0}+\u{a0}Z.");
}
