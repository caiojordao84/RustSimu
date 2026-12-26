//! A escala dos desenhos: 10240 unidades são 48 px, e os bornes são os códigos 10 a 15.

use ct_parser::dicionario::por_classe;
use ct_parser::escala::{nome_pic, por_nome, terminais, unidades_para_px, TerminalPic};
use ct_parser::esquema::GRADE_PX;
use ct_parser::pic::{parse_pic_bin, PIC_BIN, PX_POR_GRADE, UN_POR_GRADE};

fn catalogo() -> Vec<ct_parser::pic::Registro> {
    parse_pic_bin(PIC_BIN).expect("PIC.BIN")
}

#[test]
fn fator_bate_com_grade_rustsimu() {
    assert_eq!(PX_POR_GRADE as i32, GRADE_PX);
    assert_eq!(unidades_para_px(UN_POR_GRADE), f64::from(GRADE_PX));
    assert_eq!(unidades_para_px(0.0), 0.0);
    // 6144 un = 0.6 grade = 28.8 px (passo fino do FluidSIM).
    assert!((unidades_para_px(6144.0) - 28.8).abs() < 1e-9);
}

/// Menor distância na horizontal entre dois bornes, em unidades do FluidSIM.
fn passo_x_un(bornes: &[TerminalPic]) -> i32 {
    let mut xs: Vec<i32> = bornes.iter().map(|t| t.x_un).collect();
    xs.sort_unstable();
    xs.dedup();
    xs.windows(2).map(|w| w[1] - w[0]).min().unwrap_or(0)
}

#[test]
fn passo_5_2_e_cilindro_duplo() {
    let cat = catalogo();
    let v = por_nome(&cat, "PVWM8.PIC").expect("PVWM8");
    let tv = terminais(v);
    assert!(tv.len() >= 3, "5/2 deveria expor vias");
    let passo = passo_x_un(&tv);
    assert_eq!(passo, 6144);
    let passo_px = unidades_para_px(f64::from(passo));
    assert!((passo_px - 28.8).abs() < 1e-9);

    let c = por_nome(&cat, "PAL2.PIC").expect("PAL2");
    let tc = terminais(c);
    assert_eq!(tc.len(), 2);
    assert_eq!(passo_x_un(&tc), 55296);
    assert!((unidades_para_px(55296.0) - 259.2).abs() < 1e-9);
}

#[test]
fn as_vias_do_v1_estao_no_pic() {
    let cat = catalogo();
    let mut com_pic = 0usize;
    for classe in crate::dicionario::PRIMEIRAS {
        let nome = nome_pic(classe);
        let Some(rec) = por_nome(&cat, &nome) else {
            // PAL1 e eventuais elétricos sem pic ficam para desenho procedural.
            continue;
        };
        com_pic += 1;
        let conceito = por_classe(classe).unwrap();
        // Vias pneumáticas ISO 1..=5 devem ecoar no pic; 13/14 e A1/A2 são elétricos.
        let vias: Vec<_> = conceito
            .bornes
            .iter()
            .copied()
            .filter(|b| matches!(*b, "1" | "2" | "3" | "4" | "5"))
            .collect();
        if !vias.is_empty() && !terminais(rec).is_empty() {
            assert!(
                terminais(rec)
                    .iter()
                    .any(|t| vias.iter().any(|b| *b == t.numero.to_string())),
                "{classe}: vias 1..=5 do dicionário sem eco no pic"
            );
        }
    }
    assert!(com_pic >= 18, "esperados ≥18 pics no v1, obtidos {com_pic}");
}

#[test]
fn nome_pic_segue_classe() {
    assert_eq!(nome_pic("PVWE4"), "PVWE4.PIC");
    assert_eq!(nome_pic("152841"), "152841.PIC");
}
