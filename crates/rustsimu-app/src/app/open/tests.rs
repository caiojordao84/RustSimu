use super::*;

#[test]
fn dois_ficheiros_com_o_mesmo_nome_mostram_a_pasta() {
    let names = ["a.toml", "b.toml", "a.toml", "Projeto novo"].map(String::from);
    let files = [
        Some(Path::new("/obra/quadro/a.toml")),
        Some(Path::new("/obra/quadro/b.toml")),
        Some(Path::new("/obra/campo/a.toml")),
        None,
    ];
    assert_eq!(
        labels(&names, &files),
        [
            "a.toml (quadro)",
            "b.toml",
            "a.toml (campo)",
            "Projeto novo"
        ]
    );
}
