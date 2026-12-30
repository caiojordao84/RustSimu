//! O SVG de uma peça como texto, para as miniaturas: cores do tema e peças sem ficheiro.

use super::primitives::{parse_vector_cmd, VectorPrimitive};
use crate::model::symbol::{SymbolDef, SymbolPin};

/// Adapta as cores de um documento SVG para tema claro ou escuro.
/// No tema escuro, substitui traços e preenchimentos escuros/pretos por traços claros (#E2E8F0)
/// e suaviza preenchimentos brancos para (#1E293B).
pub fn adapt_svg_colors(svg_content: &str, is_dark: bool) -> String {
    if !is_dark {
        return svg_content.to_string();
    }
    let mut s = svg_content.replace("color=\"#000000\"", "color=\"#E2E8F0\"");

    // Lista de padrões de traço escuro para substituir por claro (#E2E8F0)
    let dark_strokes = [
        "stroke=\"black\"",
        "stroke='black'",
        "stroke=\"#111827\"",
        "stroke='#111827'",
        "stroke=\"#000000\"",
        "stroke='#000000'",
        "stroke=\"#000\"",
        "stroke='#000'",
        "stroke=\"HTMLGrayBlack\"",
        "stroke='HTMLGrayBlack'",
        "stroke=\"#1f2937\"",
        "stroke='#1f2937'",
        "stroke=\"#212529\"",
        "stroke='#212529'",
        "stroke=\"#222222\"",
        "stroke='#222222'",
        "stroke=\"#222\"",
        "stroke='#222'",
        "stroke=\"#333333\"",
        "stroke='#333333'",
        "stroke=\"#333\"",
        "stroke='#333'",
        "stroke=\"#1a1a1a\"",
        "stroke='#1a1a1a'",
        "stroke=\"#111\"",
        "stroke='#111'",
    ];
    for ds in dark_strokes {
        s = s.replace(ds, "stroke=\"#E2E8F0\"");
    }

    // Lista de padrões de preenchimento escuro (sólido) para substituir por claro (#E2E8F0)
    let dark_fills = [
        "fill=\"black\"",
        "fill='black'",
        "fill=\"#111827\"",
        "fill='#111827'",
        "fill=\"#000000\"",
        "fill='#000000'",
        "fill=\"#000\"",
        "fill='#000'",
        "fill=\"HTMLGrayBlack\"",
        "fill='HTMLGrayBlack'",
        "fill=\"#1f2937\"",
        "fill='#1f2937'",
        "fill=\"#212529\"",
        "fill='#212529'",
        "fill=\"#222222\"",
        "fill='#222222'",
        "fill=\"#222\"",
        "fill='#222'",
        "fill=\"#333333\"",
        "fill='#333333'",
        "fill=\"#333\"",
        "fill='#333'",
    ];
    for df in dark_fills {
        s = s.replace(df, "fill=\"#E2E8F0\"");
    }

    // Substitui preenchimento branco opaco por tom escuro suave (#1E293B)
    let white_fills = [
        "fill=\"white\"",
        "fill='white'",
        "fill=\"#ffffff\"",
        "fill='#ffffff'",
        "fill=\"#fff\"",
        "fill='#fff'",
        "fill=\"HTMLWhiteIvory\"",
        "fill='HTMLWhiteIvory'",
        "fill=\"HTMLWhiteSnow\"",
        "fill='HTMLWhiteSnow'",
        "fill=\"HTMLWhiteGhostWhite\"",
        "fill='HTMLWhiteGhostWhite'",
        "fill=\"HTMLWhiteAliceBlue\"",
        "fill='HTMLWhiteAliceBlue'",
    ];
    for wf in white_fills {
        s = s.replace(wf, "fill=\"#1E293B\"");
    }

    s
}

/// Gera uma string SVG a partir dos comandos vetoriais do símbolo com o traço especificado.
pub fn generate_svg_from_cmds(
    title: &str,
    cmds: &[&str],
    pins: &[SymbolPin],
    bounds: (i32, i32, i32, i32),
    stroke_color: &str,
    is_active: bool,
) -> String {
    // Escala padronizada de 300 DPI: 1 módulo do grid = 48 px (4.0 mm)
    // No CADe original, 1 módulo (6 unidades CADe) correspondia a 30 unidades vetoriais.
    // Fator de escala vetorial = 48.0 / 30.0 = 1.6
    let s = 1.6f32;
    let margin = 16.0f32;
    let min_x = (bounds.0 as f32 * s) - margin;
    let min_y = (bounds.1 as f32 * s) - margin;
    let width = (((bounds.2 - bounds.0).abs() as f32 * s) + margin * 2.0).max(16.0);
    let height = (((bounds.3 - bounds.1).abs() as f32 * s) + margin * 2.0).max(16.0);

    let mut svg = String::new();
    svg.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    svg.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width:.1}\" height=\"{height:.1}\" viewBox=\"{min_x:.1} {min_y:.1} {width:.1} {height:.1}\" data-generator=\"cade2svg\" data-standard=\"48px\">\n"
    ));
    svg.push_str(&format!("  <title>{title}</title>\n"));
    svg.push_str(&format!(
        "  <g stroke=\"{stroke_color}\" stroke-width=\"2.4\" fill=\"none\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n"
    ));

    for &cmd in cmds {
        if let Some(prim) = parse_vector_cmd(cmd) {
            match prim {
                VectorPrimitive::Line { x1, y1, x2, y2 } => {
                    svg.push_str(&format!(
                        "    <line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" />\n",
                        x1 as f32 * s,
                        y1 as f32 * s,
                        x2 as f32 * s,
                        y2 as f32 * s
                    ));
                }
                VectorPrimitive::Ellipse { x1, y1, x2, y2 } => {
                    let cx = (x1 + x2) as f32 * 0.5 * s;
                    let cy = (y1 + y2) as f32 * 0.5 * s;
                    let rx = (x2 - x1).abs() as f32 * 0.5 * s;
                    let ry = (y2 - y1).abs() as f32 * 0.5 * s;
                    let fill = if is_active { "#fee2e2" } else { "none" };
                    svg.push_str(&format!(
                        "    <ellipse cx=\"{cx:.1}\" cy=\"{cy:.1}\" rx=\"{rx:.1}\" ry=\"{ry:.1}\" fill=\"{fill}\" />\n"
                    ));
                }
                VectorPrimitive::Polygon { pts } => {
                    let pts_str = pts
                        .iter()
                        .map(|(x, y)| format!("{:.1},{:.1}", *x as f32 * s, *y as f32 * s))
                        .collect::<Vec<_>>()
                        .join(" ");
                    let fill = if is_active { "#fee2e2" } else { "none" };
                    svg.push_str(&format!(
                        "    <polygon points=\"{pts_str}\" fill=\"{fill}\" />\n"
                    ));
                }
                VectorPrimitive::Arc {
                    x1,
                    y1,
                    x2,
                    y2,
                    x3,
                    y3,
                    x4,
                    y4,
                } => {
                    let geom = VectorPrimitive::arc_geometry(x1, y1, x2, y2, x3, y3, x4, y4);
                    let large_arc_flag = if geom.large_arc { 1 } else { 0 };
                    svg.push_str(&format!(
                        "    <path d=\"M {:.2} {:.2} A {:.2} {:.2} 0 {} 0 {:.2} {:.2}\" />\n",
                        geom.start_x * s,
                        geom.start_y * s,
                        geom.rx * s,
                        geom.ry * s,
                        large_arc_flag,
                        geom.end_x * s,
                        geom.end_y * s
                    ));
                }
                VectorPrimitive::Text { x, y, text } => {
                    svg.push_str(&format!(
                        "    <text x=\"{:.1}\" y=\"{:.1}\" font-size=\"14\" fill=\"{stroke_color}\" stroke=\"none\">{text}</text>\n",
                        x as f32 * s,
                        y as f32 * s
                    ));
                }
            }
        }
    }

    // Desenha os bornes / terminais padronizados:
    // Distância entre bornes = 48 px (4.0 mm a 300 DPI = 6.0 unidades CADe)
    // Diâmetro = 8 px (raio = 4.0 px / 0.67 mm)
    for pin in pins {
        let (px, py) = (pin.conn_pos.0 as f32 * 8.0, pin.conn_pos.1 as f32 * 8.0);
        svg.push_str(&format!(
            "    <circle class=\"qet-terminal\" cx=\"{px:.1}\" cy=\"{py:.1}\" r=\"4.0\" fill=\"#dc2626\" stroke=\"none\" data-label=\"{}\" />\n",
            pin.default_label
        ));
    }

    svg.push_str("  </g>\n");
    svg.push_str("</svg>\n");

    svg
}

/// Obtém o conteúdo SVG do símbolo já devidamente adaptado para o tema (claro ou escuro).
pub fn get_themed_symbol_svg_string(sym: &SymbolDef, is_dark: bool) -> String {
    // 1. Tenta carregar do caminho SVG declarado no símbolo (QElectroTech ou especializado)
    if let Some((svg_idle_path, _)) = sym.svg_paths() {
        if let Some(content) = crate::symbols::svg_symbol::embedded_svg(svg_idle_path) {
            return adapt_svg_colors(content, is_dark);
        }
        if let Some(content) = crate::symbols::pneu::atuadores::svg_da_chave(svg_idle_path) {
            return adapt_svg_colors(&content, is_dark);
        }
        let full_path = crate::symbols::svg_symbol::resolve_svg_path(svg_idle_path);
        if let Ok(content) = crate::base::disk::read_to_string(&full_path) {
            return adapt_svg_colors(&content, is_dark);
        }
    }

    // 2. Sem SVG próprio, o mesmo desenho que vai para a folha: os comandos vetoriais.
    //    (Um ficheiro gerado à parte podia ficar diferente do que se coloca.)
    // 3. Fallback dinâmico: gera o SVG diretamente a partir dos comandos vetoriais e pinos do símbolo
    let stroke_color = if is_dark { "#E2E8F0" } else { "#111827" };
    generate_svg_from_cmds(
        sym.name,
        sym.idle_cmds,
        &sym.pins,
        sym.bounds,
        stroke_color,
        false,
    )
}
