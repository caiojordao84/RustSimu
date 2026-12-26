use super::*;

#[test]
fn o_nome_perde_so_a_extensao_de_projeto() {
    assert_eq!(stem("Prensa.JSON"), "Prensa");
    assert_eq!(stem("motor 1.5 kW"), "motor 1.5 kW");
    assert_eq!(stem("ç.cad"), "ç");
    assert_eq!(stem("é"), "é");
}
