//! Cilindros de ar e de óleo, com o desenho feito pelo utilizador (as peças-base do novo estilo).
//! Os de óleo têm o mesmo corpo, com os triângulos das vias cheios e as vias `A` e `B`.
//!
//! Cada parte tem o nome da camada do desenho original (`Casing_Internal`, `Piston`, `Rod`...).
//! As medidas estão nas coordenadas desse desenho e passam para a folha tirando [`ORIGEM`], o
//! centro do borne de avanço. `pos ∈ [0, 1]` leva o êmbolo do desenho em repouso ao atuado.

use crate::model::{SchematicItem, SimState, GRID_MODULE_UNITS, TERMINAL_RADIUS_PX_300DPI};
use crate::pneu::pressao::{pintura, Pintura};
use crate::pneu::symbols::TerminalSimbolo;

/// Retorno por mola, só com a câmara de avanço.
pub const SIMPLES: &str = "PAL1";
/// Ar dos dois lados.
pub const DUPLO: &str = "PAL2";

const ORIGEM: (f64, f64) = (20.5, 76.5);
const CURSO: f64 = 80.0;
const EMBOLO_X: f64 = 32.5;
const EMBOLO_LARGURA: f64 = 16.0;
const HASTE_COMPRIMENTO: f64 = 112.0;
/// Interior do corpo: esquerda, direita, topo e base.
const INTERIOR: (f64, f64, f64, f64) = (8.5, 152.5, 8.5, 56.5);
/// Topo e base da haste.
const HASTE: (f64, f64) = (24.5, 40.5);
/// Distância do borne de recuo ao de avanço: 15 unidades.
const ENTRE_BORNES: f64 = 120.0;
/// Pontos da mola: fração do espaço entre o êmbolo e o fundo, e altura.
const MOLA: [(f64, f64); 13] = [
    (0.0, 10.9),
    (0.104_21, 56.5),
    (0.159_42, 8.5),
    (0.269_84, 56.5),
    (0.325_05, 8.5),
    (0.435_47, 56.5),
    (0.5, 8.5),
    (0.604_21, 56.5),
    (0.659_42, 8.5),
    (0.769_84, 56.5),
    (0.825_05, 8.5),
    (0.935_47, 56.5),
    (1.0, 11.85),
];

pub fn e_cilindro(classe: &str) -> bool {
    matches!(classe, SIMPLES | DUPLO)
}

/// Posição desenhada (`0` a `1`), em passos de 1 % do curso para o cache de desenhos.
pub fn posicao_desenhada(pos_permille: u64) -> u64 {
    pos_permille.min(1000) / 10 * 10
}

/// `(duplo efeito, óleo)` de um cilindro desenhado com este corpo.
fn tipo(classe: &str) -> Option<(bool, bool)> {
    use crate::pneu::hidraulica as h;
    match classe {
        SIMPLES => Some((false, false)),
        DUPLO => Some((true, false)),
        h::CILINDRO_SIMPLES => Some((false, true)),
        h::CILINDRO_DUPLO => Some((true, true)),
        _ => None,
    }
}

/// SVG e bornes de um cilindro de ar ou de óleo; `None` para as outras classes.
pub fn svg_cilindro(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let (duplo, oleo) = tipo(classe)?;
    if oleo {
        return Some(svg_oleo(duplo, pos));
    }
    let embolo = EMBOLO_X + CURSO * pos.clamp(0.0, 1.0);
    let face = embolo + EMBOLO_LARGURA;
    let ponta = face + HASTE_COMPRIMENTO;
    let x = |v: f64| v - ORIGEM.0;
    let y = |v: f64| v - ORIGEM.1;
    let (esq, dir, topo, base) = INTERIOR;

    let mut corpo = String::new();
    let mut caixa = |id: &str, cx: f64, cy: f64, w: f64, h: f64, estilo: &str| {
        corpo.push_str(&format!(
            "    <rect id=\"{id}\" x=\"{:.2}\" y=\"{:.2}\" width=\"{w:.2}\" height=\"{h:.2}\" {estilo}/>\n",
            x(cx),
            y(cy)
        ));
    };
    let vazio = r#"fill="none""#;
    caixa("Casing_Internal", esq, topo, dir - esq, base - topo, vazio);
    caixa("Piston", embolo, topo, EMBOLO_LARGURA, base - topo, vazio);
    let haste_h = HASTE.1 - HASTE.0;
    caixa("Rod", face, HASTE.0, HASTE_COMPRIMENTO, haste_h, vazio);
    caixa("Casing_External", 0.5, 0.5, 152.0, 64.0, vazio);
    let vedante = r##"fill="#000" stroke="none""##;
    caixa("Piston_Seal", embolo + 7.0, topo, 2.0, base - topo, vedante);
    caixa("Rod_Tip", ponta, 16.5, 16.0, 32.0, vazio);

    let mut triangulo = |id: &str, cx: f64, cy: f64, cheio: bool| {
        let enchimento = if cheio { "#000" } else { "none" };
        corpo.push_str(&format!(
            "    <polygon id=\"{id}\" points=\"{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}\" fill=\"{enchimento}\"/>\n",
            x(cx - 4.0),
            y(cy),
            x(cx + 4.0),
            y(cy),
            x(cx),
            y(cy + 8.0)
        ));
    };
    triangulo("Pump_Flow", ORIGEM.0, 64.5, oleo);
    let recuo = ORIGEM.0 + ENTRE_BORNES;
    let (via_avanco, via_recuo) = if oleo { ("A", "B") } else { ("1", "2") };
    let mut bornes = vec![(via_avanco, 0.0)];
    if duplo {
        triangulo("Return_Flow", recuo, 64.5, oleo);
        bornes.push((via_recuo, ENTRE_BORNES));
    } else {
        triangulo("Vent", recuo, base, false);
        let pontos: Vec<String> = MOLA
            .iter()
            .map(|&(f, my)| format!("{:.2},{:.2}", x(face + f * (dir - face)), y(my)))
            .collect();
        corpo.push_str(&format!(
            "    <polyline id=\"Spring\" points=\"{}\" fill=\"none\"/>\n",
            pontos.join(" ")
        ));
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
        "<svg xmlns=\"http://www.w3.org/2000/svg\" data-generator=\"cade2svg\" data-standard=\"48px\" viewBox=\"{vx:.2} {vy:.2} {vw:.2} {vh:.2}\" width=\"{vw:.2}\" height=\"{vh:.2}\">\n  <g fill=\"none\" stroke=\"#111827\" stroke-width=\"1.5\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n{corpo}  </g>\n</svg>\n"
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

/// Cilindro de óleo (proposta A da revisão): a haste e o êmbolo, com o fundo da folha, passam à
/// frente das paredes e da mola; o respiro do simples efeito fica fora do corpo; as vias têm as
/// letras `A` e `B`. Desenha-se pela ordem do documento.
fn svg_oleo(duplo: bool, pos: f64) -> (String, Vec<TerminalSimbolo>) {
    let embolo = EMBOLO_X + CURSO * pos.clamp(0.0, 1.0);
    let face = embolo + EMBOLO_LARGURA;
    let ponta = face + HASTE_COMPRIMENTO;
    let x = |v: f64| v - ORIGEM.0;
    let y = |v: f64| v - ORIGEM.1;
    // Interior com a parede do cabeçote: 8 px de cada lado.
    let (esq, dir, topo, base) = (8.5, 144.5, 8.5, 56.5);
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
    let vias: &[(&str, f64, bool)] = if duplo {
        bornes.push(("B", ENTRE_BORNES));
        &[("A", ORIGEM.0, true), ("B", recuo, true)]
    } else {
        // Respiro: triângulo vazio por baixo do corpo, sem borne.
        &[("A", ORIGEM.0, true), ("Vent", recuo, false)]
    };
    for &(nome, cx, cheio) in vias {
        let enchimento = if cheio { "#000" } else { "none" };
        corpo.push_str(&format!(
            "    <polygon id=\"Port_{nome}\" points=\"{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}\" fill=\"{enchimento}\"/>\n",
            x(cx - 4.0),
            y(64.5),
            x(cx + 4.0),
            y(64.5),
            x(cx),
            y(72.5)
        ));
        if cheio {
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
    (svg, terminais)
}

/// Zona de uma câmara com ar, para pintar por baixo do desenho.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ZonaCamara {
    /// `x, y, largura, altura` em unidades de folha, relativas à âncora e sem orientação.
    pub area: [f32; 4],
    /// Cor RGB da pressão, a mesma dos tubos.
    pub cor: [f32; 3],
}

/// Opacidade com que se pintam as câmaras, para o desenho continuar legível.
pub const OPACIDADE_CAMARA: f32 = 0.45;

/// Câmaras do cilindro com a cor da sua pressão no último passo. Sem ar não há nada a pintar.
pub fn camaras(item: &SchematicItem, sim: &SimState) -> Vec<ZonaCamara> {
    let Some(classe) = item.symbol_id_or_slug().filter(|c| e_cilindro(c)) else {
        return Vec::new();
    };
    let pos = posicao_desenhada(sim.get(item.id).timer_elapsed_ms) as f64 / 1000.0;
    let embolo = EMBOLO_X + CURSO * pos;
    let face = embolo + EMBOLO_LARGURA;
    let (esq, dir, topo, base) = INTERIOR;
    let por_px = f64::from(GRID_MODULE_UNITS) / 48.0;
    let zona = |x0: f64, x1: f64, y0: f64, y1: f64, cor: [f32; 3]| ZonaCamara {
        area: [x0 - ORIGEM.0, y0 - ORIGEM.1, x1 - x0, y1 - y0].map(|v| (v * por_px) as f32),
        cor,
    };
    let [avanco, retorno] = crate::sim::fluids::cylinder_chambers(item, sim);
    let mut zonas = Vec::new();
    if let Some(Pintura::Cor(cor, _)) = avanco.map(pintura) {
        zonas.push(zona(esq, embolo, topo, base, cor));
    }
    if let Some(Pintura::Cor(cor, _)) = retorno.map(pintura).filter(|_| classe == DUPLO) {
        // Por cima e por baixo da haste.
        zonas.push(zona(face, dir, topo, HASTE.0, cor));
        zonas.push(zona(face, dir, HASTE.1, base, cor));
    }
    zonas
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::svg_symbol::{parse_svg_content, SvgShape};

    fn caixas(classe: &str, pos: f64) -> Vec<(f32, f32)> {
        let (svg, _) = svg_cilindro(classe, pos).unwrap();
        parse_svg_content(&svg)
            .unwrap()
            .shapes
            .iter()
            .filter_map(|s| match s {
                SvgShape::Rect { x, w, .. } => Some((*x + 20.5, *w)),
                _ => None,
            })
            .collect()
    }

    /// As posições das extremidades são as dos quatro SVG originais.
    #[test]
    fn repouso_e_atuado_sao_os_desenhos_originais() {
        for classe in [SIMPLES, DUPLO] {
            for (pos, embolo, haste, ponta) in
                [(0.0, 32.5, 48.5, 160.5), (1.0, 112.5, 128.5, 240.5)]
            {
                let c = caixas(classe, pos);
                for parte in [
                    (8.5, 144.0),
                    (0.5, 152.0),
                    (embolo, 16.0),
                    (haste, 112.0),
                    (ponta, 16.0),
                ] {
                    assert!(c.contains(&parte), "{classe} {pos}: falta {parte:?}");
                }
            }
        }
    }

    #[test]
    fn a_mola_vai_sempre_do_embolo_ao_fundo() {
        for pos in [0.0, 0.3, 1.0] {
            let (svg, _) = svg_cilindro(SIMPLES, pos).unwrap();
            let mola = parse_svg_content(&svg)
                .unwrap()
                .shapes
                .into_iter()
                .find_map(|s| match s {
                    SvgShape::Polyline { points } => Some(points),
                    _ => None,
                })
                .expect("mola");
            assert_eq!(mola.len(), 13);
            assert!((mola[0].0 + 20.5 - (48.5 + 80.0 * pos as f32)).abs() < 0.02);
            assert!((mola[12].0 + 20.5 - 152.5).abs() < 0.02);
        }
        assert!(!svg_cilindro(DUPLO, 0.0).unwrap().0.contains("Spring"));
    }

    #[test]
    fn bornes_na_grelha() {
        let bornes = |c| -> Vec<(String, i32, i32)> {
            let t = svg_cilindro(c, 0.0).unwrap().1;
            t.into_iter().map(|t| (t.nome, t.x, t.y)).collect()
        };
        assert_eq!(bornes(SIMPLES), [("1".into(), 0, 0)]);
        assert_eq!(bornes(DUPLO), [("1".into(), 0, 0), ("2".into(), 15, 0)]);
    }
}
