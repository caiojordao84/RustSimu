use super::*;

const COIL: &str = r#"<definition type="element" width="20" height="40" hotspot_x="10" hotspot_y="20">
<names><name lang="en">Aux</name><name lang="pt">Bobina</name></names>
<description><rect x="-8" y="-10" width="16" height="20" style="line-style:normal;line-weight:normal;filling:none;color:black"/>
<terminal x="0" y="-20" orientation="n"/><terminal x="0" y="20" orientation="s"/></description></definition>"#;

#[test]
fn junta_os_elementos_novos_a_uma_biblioteca() {
    let base = std::env::temp_dir().join(format!("rustsimu-elmt-{}", std::process::id()));
    let source = base.join("elementos/10_electric/20_coils");
    fs::create_dir_all(&source).unwrap();
    fs::write(source.join("a.elmt"), COIL).unwrap();
    let library = base.join("simbolos/MINHA");
    for expected in [1, 0] {
        let mut target = Target::open(&library).unwrap();
        let added = convert_folder(&base.join("elementos"), "", &mut target).unwrap();
        assert_eq!(added, expected);
        target.save().unwrap();
    }
    let text = fs::read_to_string(library.join(rustsimu_core::base::paths::LIBRARY_FILE)).unwrap();
    let table: toml::Table = text.parse().unwrap();
    let symbols = table["symbols"].as_array().unwrap();
    assert_eq!(symbols.len(), 1);
    let field = |name: &str| symbols[0][name].as_str().unwrap();
    assert_eq!(field("id"), "00001");
    assert_eq!(field("name"), "Bobina");
    assert_eq!(field("category"), "electric/20_coils");
    assert_eq!(field("group"), "coils");
    assert_eq!(symbols[0]["terminals"].as_array().unwrap().len(), 2);
    // `aux.svg` não se pode criar no Windows.
    assert_eq!(field("drawing"), "simbolo-aux.svg");
    assert!(library.join(field("drawing")).is_file());
    fs::remove_dir_all(&base).unwrap();
}
