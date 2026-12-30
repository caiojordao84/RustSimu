//! Os cilindros de óleo, com as vias `A` e `B` e os triângulos cheios.
//!
//! Cada parte tem o nome da camada do desenho do utilizador (`Casing_Internal`, `Piston`, `Rod`...).
//! As medidas estão nas coordenadas desse desenho e passam para a folha tirando [`ORIGEM`], o
//! centro do borne de avanço. A haste e o êmbolo, com o fundo da folha, passam à frente das paredes
//! e da mola; o respiro do simples efeito fica fora do corpo.

use crate::model::{GRID_MODULE_UNITS, TERMINAL_RADIUS_PX_300DPI};
use crate::symbols::pneu::hidraulica::{CILINDRO_DUPLO, CILINDRO_SIMPLES};
use crate::symbols::pneu::symbols::TerminalSimbolo;

pub(super) const ORIGEM: (f64, f64) = (20.5, 76.5);
pub(super) const CURSO: f64 = 80.0;
pub(super) const EMBOLO_X: f64 = 32.5;
pub(super) const EMBOLO_LARGURA: f64 = 16.0;
pub(super) const HASTE_COMPRIMENTO: f64 = 112.0;
/// Interior do corpo: esquerda, direita, topo e base. A parede tem 8 px a toda a volta.
pub(super) const INTERIOR: (f64, f64, f64, f64) = (8.5, 144.5, 8.5, 56.5);
/// Topo e base da haste.
pub(super) const HASTE: (f64, f64) = (24.5, 40.5);
/// Distância do borne de recuo ao de avanço: 15 unidades.
pub(super) const ENTRE_BORNES: f64 = 120.0;

/// O desenho e os bornes; `None` para as outras classes.
pub fn svg(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let duplo = match classe {
        CILINDRO_SIMPLES => false,
        CILINDRO_DUPLO => true,
        _ => return None,
    };
    let embolo = EMBOLO_X + CURSO * pos.clamp(0.0, 1.0);
    let face = embolo + EMBOLO_LARGURA;
    let ponta = face + HASTE_COMPRIMENTO;
    let x = |v: f64| v - ORIGEM.0;
    let y = |v: f64| v - ORIGEM.1;
    let (esq, dir, topo, base) = INTERIOR;
    let mut corpo = String::new();
    let caixa = |corpo: &mut String, id: &str, cx: f64, cy: f64, w: f64, h: f64, estilo: &str| {
        corpo.push_str(&format!(
            "    <rect id=\"{id}\" x=\"{:.2}\" y=\"{:.2}\" width=\"{w:.2}\" height=\"{h:.2}\" {estilo}/>\n",
            x(cx),
            y(cy)
        ));
    };
    let (vazio, fundo) = (r#"fill="none""#, r#"fill="white""#);
    caixa(&mut corpo, "Casing_External", 0.5, 0.5, 152.0, 64.0, vazio);
    caixa(
        &mut corpo,
        "Casing_Internal",
        esq,
        topo,
        dir - esq,
        base - topo,
        vazio,
    );
    if !duplo {
        // Mola entre o êmbolo e o cabeçote, com o passo ajustado ao espaço (2 a 6 espiras).
        let comprimento = dir - face;
        let espiras = (comprimento / 13.0).round().clamp(2.0, 6.0) as usize;
        let mut pontos = vec![(face, 32.5), (face + 2.0, 32.5)];
        for i in 0..espiras * 2 {
            let px = face + 2.0 + (i as f64 + 0.5) * (comprimento - 4.0) / (espiras * 2) as f64;
            pontos.push((px, if i % 2 == 1 { 50.5 } else { 14.5 }));
        }
        pontos.extend([(dir - 2.0, 32.5), (dir, 32.5)]);
        let pontos: Vec<String> = pontos
            .iter()
            .map(|&(px, py)| format!("{:.2},{:.2}", x(px), y(py)))
            .collect();
        corpo.push_str(&format!(
            "    <polyline id=\"Spring\" points=\"{}\" fill=\"none\"/>\n",
            pontos.join(" ")
        ));
    }
    let haste_h = HASTE.1 - HASTE.0;
    caixa(
        &mut corpo,
        "Rod",
        face,
        HASTE.0,
        HASTE_COMPRIMENTO,
        haste_h,
        fundo,
    );
    caixa(&mut corpo, "Rod_Tip", ponta, 16.5, 16.0, 32.0, fundo);
    caixa(
        &mut corpo,
        "Piston",
        embolo,
        topo,
        EMBOLO_LARGURA,
        base - topo,
        fundo,
    );
    let vedante = r##"fill="#000" stroke="none""##;
    caixa(
        &mut corpo,
        "Piston_Seal",
        embolo + 7.0,
        topo,
        2.0,
        base - topo,
        vedante,
    );

    let recuo = ORIGEM.0 + ENTRE_BORNES;
    let mut bornes = vec![("A", 0.0)];
    if duplo {
        bornes.push(("B", ENTRE_BORNES));
    }
    // Sem retorno, a segunda via é o respiro: triângulo vazio por baixo do corpo, sem borne.
    let segunda = if duplo { "B" } else { "Vent" };
    for (nome, cx) in [("A", ORIGEM.0), (segunda, recuo)] {
        let com_borne = nome != "Vent";
        let enchimento = if com_borne { "#000" } else { "none" };
        corpo.push_str(&format!(
            "    <polygon id=\"Port_{nome}\" points=\"{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}\" fill=\"{enchimento}\"/>\n",
            x(cx - 4.0),
            y(64.5),
            x(cx + 4.0),
            y(64.5),
            x(cx),
            y(72.5)
        ));
        if com_borne {
            // Da ponta do triângulo ao borne, onde o tubo se liga.
            let (px, de) = (x(cx), y(72.5));
            corpo.push_str(&format!(
                "    <line x1=\"{px:.2}\" y1=\"{de:.2}\" x2=\"{px:.2}\" y2=\"0\"/>\n"
            ));
            corpo.push_str(&format!(
                "    <text id=\"Port_Names_Label_{nome}\" x=\"{:.2}\" y=\"2.5\" font-size=\"7\" font-weight=\"bold\" data-texto=\"exato\" fill=\"#000\" stroke=\"none\">{nome}</text>\n",
                x(cx + 8.0)
            ));
        }
    }
    let raio = TERMINAL_RADIUS_PX_300DPI;
    for (nome, bx) in &bornes {
        corpo.push_str(&format!(
            "    <circle class=\"qet-terminal\" cx=\"{bx}\" cy=\"0\" r=\"{raio}\" fill=\"#dc2626\" stroke=\"none\" data-name=\"{nome}\"/>\n"
        ));
    }
    let (vx, vy) = (x(0.5) - 4.0, y(0.5) - 4.0);
    let vw = x(ponta + 16.0) + 4.0 - vx;
    let vh = f64::from(raio) + 4.0 - vy;
    let svg = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" data-generator=\"cade2svg\" data-standard=\"48px\" data-ordem=\"documento\" viewBox=\"{vx:.2} {vy:.2} {vw:.2} {vh:.2}\" width=\"{vw:.2}\" height=\"{vh:.2}\">\n  <g fill=\"none\" stroke=\"#111827\" stroke-width=\"1\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n{corpo}  </g>\n</svg>\n"
    );
    let por_px = f64::from(GRID_MODULE_UNITS) / 48.0;
    let terminais = bornes
        .iter()
        .map(|(nome, bx)| TerminalSimbolo {
            nome: (*nome).into(),
            x: (bx * por_px).round() as i32,
            y: 0,
        })
        .collect();
    Some((svg, terminais))
}
