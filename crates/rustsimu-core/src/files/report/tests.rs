use super::*;

#[test]
fn endereco_codificado_e_curto() {
    let url = issue_url("Peça & falta", &"x".repeat(9000));
    assert!(url.starts_with(NEW_ISSUE));
    assert!(url.contains("title=Pe%C3%A7a%20%26%20falta"));
    assert!(url.len() < MAX_BODY + 400);
}

#[test]
fn texto_da_issue() {
    let report = ConversionReport {
        title: "Importação de a.cad".into(),
        converted: 3,
        drawing_only: vec!["K1: Relé".into(), "K1: Relé".into()],
        ..Default::default()
    };
    let lang = AppLanguage::Pt;
    let body = issue_body(lang, &report, " falta o relé ", &["a.cad".into()]);
    assert!(body.contains("- K1: Relé (2)"));
    assert!(body.contains("falta o relé\n"));
    assert!(body.contains("- a.cad"));
}
