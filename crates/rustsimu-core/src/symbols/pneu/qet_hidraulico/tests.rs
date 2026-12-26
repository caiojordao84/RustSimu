use super::*;

#[test]
fn todos_os_simbolos_existem_e_tem_os_bornes_declarados() {
    let dic = crate::symbols::canonical::global_dictionary().unwrap();
    for s in SIMBOLOS {
        let el = dic.get(s.slug).expect(s.slug);
        assert_eq!(el.family, "hydraulic", "{}", s.slug);
        let svg = crate::symbols::svg_symbol::get_parsed_svg(s.slug).expect(s.slug);
        assert_eq!(svg.terminals().len(), s.vias.len(), "{}", s.slug);
        assert!(el.is_wireable(), "{}", s.slug);
    }
}
