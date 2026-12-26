use super::*;

#[test]
fn por_no_topo_esquecer_e_guardar() {
    let mut list = parse("/a.toml\n\n/b.toml\n");
    remember(&mut list, Path::new("/b.toml"));
    assert_eq!(list, [PathBuf::from("/b.toml"), PathBuf::from("/a.toml")]);
    for i in 0..20 {
        remember(&mut list, &PathBuf::from(format!("/{i}.toml")));
    }
    assert_eq!(list.len(), MAX);
    assert_eq!(list[0], PathBuf::from("/19.toml"));
    assert!(forget(&mut list, Path::new("/19.toml")));
    assert!(!forget(&mut list, Path::new("/19.toml")));
    assert_eq!(parse(&to_text(&list)), list);
}
