//! O estado que vai no desenho e volta dele, e a marca, o valor e a borboleta nos sítios certos.

use super::*;

const TEXT: &str = "<svg>
<g id=\"Ruler\">
<circle cx=\"56\" cy=\"72\" r=\"3\" fill=\"#000\"/>
</g>
<g id=\"Chosen\">
<circle cx=\"1\" cy=\"106\" r=\"3.6\" fill=\"#000\"/>
<circle cx=\"2\" cy=\"106\" r=\"3.6\"/>
</g>
<g id=\"Disc\">
<polygon points=\"0,0\" fill=\"#000\"/>
</g>
</svg>";

#[test]
fn o_estado_volta_igual_do_numero() {
    for chosen in 0..8 {
        for level in [-1.0, -0.5, 0.0, 0.25, 1.0] {
            let shown = Shown { level, chosen };
            assert_eq!(Shown::unpack(shown.pack()), shown);
        }
    }
}

#[test]
fn cada_parte_do_desenho_vai_para_o_seu_sitio() {
    let drawn = |tipo, level, chosen| composed(TEXT, tipo, Shown { level, chosen }.pack());
    assert_eq!(composed(TEXT, CARD, 0), TEXT);
    assert!(drawn(CARD, 1.0, 0).contains("cy=\"55.00\""));
    assert!(drawn(CARD, -1.0, 0).contains("cy=\"89.00\""));
    assert!(drawn(TWO_CHANNELS, 1.0, 0).contains("cy=\"56.00\""));
    let second = drawn(CARD, 0.0, 1);
    assert!(
        second.contains("cx=\"1\" cy=\"106\" r=\"3.6\"/>"),
        "{second}"
    );
    assert!(second.contains("cx=\"2\" cy=\"106\" r=\"3.6\" fill=\"#000\"/>"));
    // Aberta de todo, a borboleta fica ao alto.
    assert!(drawn(VIEWER, 1.0, 0).contains("77.60,67.00 77.60,29.00 74.40,29.00 74.40,67.00"));
}
