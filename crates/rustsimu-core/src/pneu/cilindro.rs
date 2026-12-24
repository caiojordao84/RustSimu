//! Cilindros de ar e de óleo, com o desenho feito pelo utilizador (as peças-base do novo estilo).
//! O ar tem as vias `1` e `2` com triângulos vazios; o óleo, `A` e `B` com triângulos cheios.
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
/// Interior do corpo: esquerda, direita, topo e base. A parede tem 8 px a toda a volta.
const INTERIOR: (f64, f64, f64, f64) = (8.5, 144.5, 8.5, 56.5);
/// Topo e base da haste.
const HASTE: (f64, f64) = (24.5, 40.5);
/// Distância do borne de recuo ao de avanço: 15 unidades.
const ENTRE_BORNES: f64 = 120.0;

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
///
/// Proposta A da revisão: a haste e o êmbolo, com o fundo da folha, passam à frente das paredes e
/// da mola; o respiro do simples efeito fica fora do corpo. As vias do ar são `1` e `2`, com
/// triângulos vazios, e as do óleo `A` e `B`, com triângulos cheios. Desenha-se pela ordem do
/// documento.
pub fn svg_cilindro(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let (duplo, oleo) = tipo(classe)?;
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
    let (avanco, retorno) = if oleo { ("A", "B") } else { ("1", "2") };
    let mut bornes = vec![(avanco, 0.0)];
    if duplo {
        bornes.push((retorno, ENTRE_BORNES));
    }
    // Sem retorno, a segunda via é o respiro: triângulo vazio por baixo do corpo, sem borne.
    let segunda = if duplo { retorno } else { "Vent" };
    for (nome, cx) in [(avanco, ORIGEM.0), (segunda, recuo)] {
        let com_borne = nome != "Vent";
        let cheio = oleo && com_borne;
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
        if com_borne {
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

    /// As posições das extremidades são as dos quatro SVG originais, com a parede do cabeçote.
    #[test]
    fn repouso_e_atuado_tem_o_curso_dos_desenhos_originais() {
        for classe in [SIMPLES, DUPLO] {
            for (pos, embolo, haste, ponta) in
                [(0.0, 32.5, 48.5, 160.5), (1.0, 112.5, 128.5, 240.5)]
            {
                let c = caixas(classe, pos);
                for parte in [
                    (8.5, 136.0),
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
        for (classe, pos) in [SIMPLES, crate::pneu::hidraulica::CILINDRO_SIMPLES]
            .into_iter()
            .flat_map(|c| [0.0, 0.3, 1.0].map(|p| (c, p)))
        {
            let (svg, _) = svg_cilindro(classe, pos).unwrap();
            let mola = parse_svg_content(&svg)
                .unwrap()
                .shapes
                .into_iter()
                .find_map(|s| match s {
                    SvgShape::Polyline { points } => Some(points),
                    _ => None,
                })
                .expect("mola");
            assert!((mola[0].0 + 20.5 - (48.5 + 80.0 * pos as f32)).abs() < 0.02);
            assert!((mola.last().unwrap().0 + 20.5 - 144.5).abs() < 0.02);
        }
        assert!(!svg_cilindro(DUPLO, 0.0).unwrap().0.contains("Spring"));
    }

    /// Cada via tem o nome escrito e o triângulo do seu fluido: vazio no ar, cheio no óleo.
    #[test]
    fn cada_via_tem_o_nome_e_o_triangulo_do_seu_fluido() {
        use crate::pneu::hidraulica as h;
        for (classe, vias, cheio) in [
            (SIMPLES, &["1"][..], "none"),
            (DUPLO, &["1", "2"], "none"),
            (h::CILINDRO_SIMPLES, &["A"], "#000"),
            (h::CILINDRO_DUPLO, &["A", "B"], "#000"),
        ] {
            let (svg, bornes) = svg_cilindro(classe, 0.0).unwrap();
            let nomes: Vec<&str> = bornes.iter().map(|b| b.nome.as_str()).collect();
            assert_eq!(nomes, vias, "{classe}");
            assert_eq!(svg.matches("<text").count(), vias.len(), "{classe}");
            for via in vias {
                assert!(svg.contains(&format!(">{via}</text>")), "{classe} {via}");
                let linha = svg.lines().find(|l| l.contains(&format!("\"Port_{via}\"")));
                let fill = format!("fill=\"{cheio}\"");
                assert!(linha.unwrap().contains(&fill), "{classe} {via}");
            }
            assert_eq!(svg.contains("Port_Vent"), vias.len() == 1, "{classe}");
        }
    }

    /// O ar pinta-se até à parede do cabeçote, não por cima dela.
    #[test]
    fn a_camara_de_retorno_acaba_na_parede_do_cabecote() {
        let (_, dir, _, _) = INTERIOR;
        let (svg, _) = svg_cilindro(DUPLO, 0.5).unwrap();
        let interior = format!("width=\"{:.2}\"", dir - INTERIOR.0);
        let linha = svg.lines().find(|l| l.contains("Casing_Internal")).unwrap();
        assert!(linha.contains(&interior), "{linha}");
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
