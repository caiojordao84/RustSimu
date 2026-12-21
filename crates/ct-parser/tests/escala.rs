//! P2 — escala 10240→48 px; bornes = opcodes 10–15.

use ct_parser::contrato::{GRADE_PX, RAIO_BORNE_PX};
use ct_parser::dicionario::{por_classe, CONJUNTO_V1};
use ct_parser::escala::{
    nome_pic, passo_x_un, por_nome, snap_px, svg_estados, svg_rustsimu, terminais, unidades_para_px,
};
use ct_parser::pic::{parse_pic_bin, PX_POR_GRADE, UN_POR_GRADE};

fn catalogo() -> Vec<ct_parser::pic::Registro> {
    let bytes = include_bytes!("../../rustsimu-core/src/pneu/PIC.BIN");
    parse_pic_bin(bytes).expect("PIC.BIN")
}

#[test]
fn fator_bate_com_grade_rustsimu() {
    assert_eq!(PX_POR_GRADE as i32, GRADE_PX);
    assert_eq!(unidades_para_px(UN_POR_GRADE), f64::from(GRADE_PX));
    assert_eq!(unidades_para_px(0.0), 0.0);
    // 6144 un = 0.6 grade = 28.8 px (passo fino do FluidSIM; snap sobe para 48).
    assert!((unidades_para_px(6144.0) - 28.8).abs() < 1e-9);
    assert_eq!(snap_px(28.8), GRADE_PX);
    assert_eq!(snap_px(57.6), GRADE_PX); // 1.2 → 1 módulo
    assert_eq!(snap_px(144.0), 3 * GRADE_PX);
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
    // Após snap, o passo efetivo na grade do RustSimu é 1 módulo.
    let xs: Vec<i32> = tv.iter().map(|t| snap_px(t.x_px())).collect();
    let mut uniq = xs.clone();
    uniq.sort_unstable();
    uniq.dedup();
    if uniq.len() >= 2 {
        let d = uniq[1] - uniq[0];
        assert_eq!(d % GRADE_PX, 0);
    }

    let c = por_nome(&cat, "PAL2.PIC").expect("PAL2");
    let tc = terminais(c);
    assert_eq!(tc.len(), 2);
    assert_eq!(passo_x_un(&tc), 55296);
    assert!((unidades_para_px(55296.0) - 259.2).abs() < 1e-9);
    assert_eq!(snap_px(259.2), 5 * GRADE_PX); // 5.4 → 5 módulos
}

#[test]
fn borne_coincide_com_opcode_escalado() {
    let cat = catalogo();
    let rec = por_nome(&cat, "PVS1.PIC").expect("PVS1");
    for t in terminais(rec) {
        let b = t.borne_snapped(t.numero.to_string());
        assert_eq!(b.x, snap_px(t.x_px()));
        assert_eq!(b.y, snap_px(t.y_px()));
        assert_eq!(b.x % GRADE_PX, 0);
        assert_eq!(b.y % GRADE_PX, 0);
        // Distância do snap ao ponto escalado < meio módulo.
        let dx = f64::from(b.x) - t.x_px();
        let dy = f64::from(b.y) - t.y_px();
        assert!(dx.abs() <= f64::from(GRADE_PX) / 2.0 + 1e-6);
        assert!(dy.abs() <= f64::from(GRADE_PX) / 2.0 + 1e-6);
    }
}

#[test]
fn svg_v1_com_pic_tem_borne_r4() {
    let cat = catalogo();
    let r_un = f64::from(RAIO_BORNE_PX) * UN_POR_GRADE / PX_POR_GRADE;
    let mut com_pic = 0usize;
    for classe in CONJUNTO_V1 {
        let nome = nome_pic(classe);
        let Some(rec) = por_nome(&cat, &nome) else {
            // PAL1 e eventuais elétricos sem pic ficam para desenho procedural.
            continue;
        };
        com_pic += 1;
        let svg = svg_rustsimu(rec, 256.0);
        assert!(svg.contains("viewBox="), "{classe}");
        assert!(
            svg.contains(&format!("r=\"{}\"", ct_parser::pic::fmt(r_un)))
                || terminais(rec).is_empty(),
            "{classe}: esperado círculo de borne r=4px"
        );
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

#[test]
fn v1_com_pic_tem_dois_estados() {
    let cat = catalogo();
    let mut n = 0usize;
    for classe in CONJUNTO_V1 {
        let Some((repouso, acionado)) = svg_estados(classe, &cat, 256.0) else {
            assert_eq!(*classe, "PAL1", "só PAL1 é procedural no v1");
            continue;
        };
        n += 1;
        assert!(repouso.starts_with("<svg"), "{classe} repouso");
        assert!(acionado.starts_with("<svg"), "{classe} acionado");
        if *classe == "PAL2" {
            assert_ne!(repouso, acionado, "cilindro avançado deve desenhar haste");
        }
    }
    assert!(n >= 18);
}
