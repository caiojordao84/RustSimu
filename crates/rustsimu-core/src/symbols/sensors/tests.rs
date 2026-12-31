//! O estado num só número e as marcas do desenho.

use super::*;

#[test]
fn o_estado_volta_igual_de_um_so_numero() {
    let shown = Shown {
        level: 0.35,
        on: [false, true],
        reads: [-1.25, 5000.0],
    };
    assert_eq!(Shown::unpack(shown.pack()), shown);
    assert_eq!(Shown::default().pack(), 0);
    // O desenho não depende do que o visor escreve.
    let other = Shown {
        reads: [3.0, 4.0],
        ..shown
    };
    assert_eq!(other.look(), shown.look());
    assert_ne!(other.pack(), shown.pack());
}

#[test]
fn as_marcas_vao_para_onde_o_estado_diz() {
    let rest = "<g id=\"Marks\">\n<circle cx=\"50\" cy=\"56\" r=\"2.6\"/>\n</g>\n\
                <g id=\"Marks\">\n<circle cx=\"55\" cy=\"78\" r=\"2.6\"/>\n</g>\n\
                <g id=\"Level\">\n<rect x=\"1\"/>\n<rect x=\"2\"/>\n<rect x=\"3\"/>\n<rect x=\"4\"/>\n</g>\n\
                <g id=\"Rod\">\n<line x1=\"4\" y1=\"92\" x2=\"4\" y2=\"99\"/>\n</g>";
    let drawn = composed(
        rest,
        Shown {
            level: 0.5,
            on: [true, false],
            ..Shown::default()
        },
    );
    assert!(drawn.contains("cx=\"61\" cy=\"49.5\""), "a meio da rampa");
    assert!(drawn.contains("cx=\"67\" cy=\"66\""), "no patamar de cima");
    assert_eq!(
        drawn.matches("fill=\"#000\"").count(),
        2,
        "duas de quatro barras"
    );
    assert!(
        drawn.contains("x1=\"20\" y1=\"92\" x2=\"20\""),
        "a haste a meio"
    );
    assert_eq!(composed(rest, Shown::default()), rest);
}
