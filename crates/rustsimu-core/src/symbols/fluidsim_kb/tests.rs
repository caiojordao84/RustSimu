use super::*;
#[test]
fn catalogo_72_com_v1() {
    let c = fluidsim_concepts();
    assert_eq!(c.len(), 77); // 72 ep.kb + 4 instrumentos P8 + pressostato eletrónico
    assert_eq!(c.iter().filter(|x| x.simular).count(), 50); // 28 + 5/3 + pol1/pol2 + 4 P8 + PPE2 + 7 direcionais de ar + 5 de vácuo e blocos + manômetro + régua
    assert!(c
        .iter()
        .any(|x| x.fluidsim_class.as_deref() == Some("PPE1")));
    assert!(c.iter().any(|x| x.kind == CanonicalKind::DirectionalValve));
}
