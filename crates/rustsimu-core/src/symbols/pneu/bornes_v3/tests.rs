use super::*;

#[test]
fn todas_as_valvulas_da_biblioteca_tem_os_bornes_antigos() {
    // Estas nunca estiveram num projeto dessa versão: só passaram a peças depois.
    let novas = ["PVWM5", "PVWP5"];
    for c in ct_parser::dicionario::catalogo() {
        if novas.contains(&c.classe) {
            continue;
        }
        if crate::symbols::pneu::valvulas_fixas::svg_valvula_fixa(c.classe, 0.0).is_some() {
            assert!(valvula_fixa(c.classe).is_some(), "{}", c.classe);
        }
    }
    let c = ConfigValvula::predefinida_5_2();
    let v = bornes(&c.codigo()).unwrap();
    assert_eq!(v[0], ("4".to_string(), 0, 0));
    assert_eq!(v[1], ("2".to_string(), 12, 0));
    assert_eq!(v[3], ("1".to_string(), 6, 24));
}
