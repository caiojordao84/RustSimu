use super::*;
use crate::export::project_reports::to_csv_in;

#[test]
fn precos_escritos_de_varias_maneiras() {
    assert_eq!(parse_price("12"), Some(1200));
    assert_eq!(parse_price("12,5"), Some(1250));
    assert_eq!(parse_price("12.50 €"), Some(1250));
    assert_eq!(parse_price("1.234,56"), Some(123_456));
    assert_eq!(parse_price("1 234,56"), Some(123_456));
    assert_eq!(parse_price("1,234"), Some(123_400));
    assert_eq!(parse_price(",5"), Some(50));
    assert_eq!(parse_price(""), None);
    assert_eq!(parse_price("abc"), None);
    assert_eq!(parse_price("-3"), None);
    assert_eq!(format_money_in(AppLanguage::Pt, 123_456, "€"), "1 234,56 €");
    assert_eq!(format_money_in(AppLanguage::Pt, 5, ""), "0,05");
    assert_eq!(
        format_money_in(AppLanguage::Pt, 100_000_000, "R$"),
        "1 000 000,00 R$"
    );
}

#[test]
fn tags_por_ordem_natural() {
    let mut t = vec!["-K10", "-K2", "-KM1", "-K1", "H1"];
    t.sort_by(|a, b| natural_cmp(a, b));
    assert_eq!(t, ["H1", "-K1", "-K2", "-K10", "-KM1"]);
}

#[test]
fn valores_em_ingles_preservam_a_moeda_e_os_centavos() {
    assert_eq!(
        format_money_in(AppLanguage::En, 123_456, "BRL"),
        "BRL 1,234.56"
    );
    assert_eq!(
        format_money_in(AppLanguage::Es, 123_456, "USD"),
        "1 234,56 USD"
    );
}

#[test]
fn csv_escapa_e_soma() {
    let mut list = PartsList::default();
    list.manual.push(ManualLine {
        description: "Cabo; 1,5 mm²".into(),
        quantity: "25".into(),
        data: PartData {
            price: "0,80".into(),
            ..PartData::default()
        },
    });
    let rows = build_rows_in(AppLanguage::Pt, &[], &list);
    let csv = to_csv_in(AppLanguage::Pt, &rows, "€");
    assert!(
        csv.contains("\"Cabo; 1,5 mm²\";25;;;0,80;20,00\r\n"),
        "{csv}"
    );
    assert!(csv.ends_with(";;;;;Total;20,00\r\n"));
    let english = to_csv_in(AppLanguage::En, &rows, "€");
    assert!(english.contains("TAG;Description;Quantity;Model;Brand;Unit price"));
    assert!(english.contains("\"Cabo; 1,5 mm²\";25;;;0.80;20.00"));
    assert!(english.ends_with(";;;;;Total;20.00\r\n"));
    assert!(!list.is_empty() && PartsList::default().is_empty());
}
