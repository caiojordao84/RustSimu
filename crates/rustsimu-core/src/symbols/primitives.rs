//! As linhas, elipses, arcos e textos com que se desenha uma peça sem SVG.

/// Primitivas vetoriais extraídas do motor `Dibujo.cpp` (`0x008462f0`) de `CADe_SIMU.exe`.
#[derive(Debug, Clone)]
pub enum VectorPrimitive {
    Line {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
    },
    Ellipse {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
    },
    Arc {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        x3: i32,
        y3: i32,
        x4: i32,
        y4: i32,
    },
    Polygon {
        pts: [(i32, i32); 4],
    },
    Text {
        x: i32,
        y: i32,
        text: String,
    },
}

/// Geometria calculada de um arco vetorial do CADe_SIMU (`ARCO,x1,y1,x2,y2,x3,y3,x4,y4`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ArcGeometry {
    pub cx: f32,
    pub cy: f32,
    pub rx: f32,
    pub ry: f32,
    pub start_x: f32,
    pub start_y: f32,
    pub end_x: f32,
    pub end_y: f32,
    pub start_angle: f32,
    pub sweep_angle: f32,
    pub large_arc: bool,
}

impl VectorPrimitive {
    /// Calcula a geometria exata do arco Windows GDI (CADe_SIMU `ARCO,x1,y1,x2,y2,x3,y3,x4,y4`)
    /// em coordenadas `.cad` (escala 1/5).
    #[allow(clippy::too_many_arguments)]
    pub fn arc_geometry(
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        x3: i32,
        y3: i32,
        x4: i32,
        y4: i32,
    ) -> ArcGeometry {
        let cx = (x1 + x2) as f32 / 10.0;
        let cy = (y1 + y2) as f32 / 10.0;
        let rx = ((x2 - x1).abs() as f32 / 10.0).max(0.05);
        let ry = ((y2 - y1).abs() as f32 / 10.0).max(0.05);

        let dx_s = (x3 as f32 / 5.0) - cx;
        let dy_s = (y3 as f32 / 5.0) - cy;
        let start_angle = (dy_s / ry).atan2(dx_s / rx);

        let dx_e = (x4 as f32 / 5.0) - cx;
        let dy_e = (y4 as f32 / 5.0) - cy;
        let end_angle = (dy_e / ry).atan2(dx_e / rx);

        let start_x = cx + rx * start_angle.cos();
        let start_y = cy + ry * start_angle.sin();
        let end_x = cx + rx * end_angle.cos();
        let end_y = cy + ry * end_angle.sin();

        let mut sweep_angle = start_angle - end_angle;
        while sweep_angle <= 0.0 {
            sweep_angle += 2.0 * std::f32::consts::PI;
        }
        while sweep_angle > 2.0 * std::f32::consts::PI {
            sweep_angle -= 2.0 * std::f32::consts::PI;
        }
        let large_arc = sweep_angle > std::f32::consts::PI;

        ArcGeometry {
            cx,
            cy,
            rx,
            ry,
            start_x,
            start_y,
            end_x,
            end_y,
            start_angle,
            sweep_angle,
            large_arc,
        }
    }
}

/// Comando de um símbolo desenhado num ficheiro do utilizador: `SVG,<chave de get_parsed_svg>`.
pub(crate) const SVG_COMMAND: &str = "SVG,";

/// Faz o parse de uma string de comando vetorial ASCII de `.rdata` do `CADe_SIMU.exe`
/// (`LINE,+000,+000,+000,+015`, `ELIP,-015,+015,+075,+105`, `POLI,...`, `ARCO,...`, `TEXT,...`).
pub fn parse_vector_cmd(cmd: &str) -> Option<VectorPrimitive> {
    let parts: Vec<&str> = cmd.split(',').collect();
    let kind = *parts.first()?;
    let parse_i32 = |s: &str| -> Option<i32> { s.trim().parse::<i32>().ok() };

    match kind {
        "LINE" if parts.len() >= 5 => Some(VectorPrimitive::Line {
            x1: parse_i32(parts[1])?,
            y1: parse_i32(parts[2])?,
            x2: parse_i32(parts[3])?,
            y2: parse_i32(parts[4])?,
        }),
        "ELIP" if parts.len() >= 5 => Some(VectorPrimitive::Ellipse {
            x1: parse_i32(parts[1])?,
            y1: parse_i32(parts[2])?,
            x2: parse_i32(parts[3])?,
            y2: parse_i32(parts[4])?,
        }),
        "ARCO" | "CUER" if parts.len() >= 9 => Some(VectorPrimitive::Arc {
            x1: parse_i32(parts[1])?,
            y1: parse_i32(parts[2])?,
            x2: parse_i32(parts[3])?,
            y2: parse_i32(parts[4])?,
            x3: parse_i32(parts[5])?,
            y3: parse_i32(parts[6])?,
            x4: parse_i32(parts[7])?,
            y4: parse_i32(parts[8])?,
        }),
        "POLI" if parts.len() >= 9 => Some(VectorPrimitive::Polygon {
            pts: [
                (parse_i32(parts[1])?, parse_i32(parts[2])?),
                (parse_i32(parts[3])?, parse_i32(parts[4])?),
                (parse_i32(parts[5])?, parse_i32(parts[6])?),
                (parse_i32(parts[7])?, parse_i32(parts[8])?),
            ],
        }),
        "RECT" if parts.len() >= 5 => {
            let (x1, y1) = (parse_i32(parts[1])?, parse_i32(parts[2])?);
            let (x2, y2) = (parse_i32(parts[3])?, parse_i32(parts[4])?);
            Some(VectorPrimitive::Polygon {
                pts: [(x1, y1), (x2, y1), (x2, y2), (x1, y2)],
            })
        }
        "TEXT" if parts.len() >= 4 => {
            let x = parse_i32(parts[1])?;
            let y = parse_i32(parts[2])?;
            let text = parts[3].trim().to_string();
            if text.contains('%') {
                None
            } else {
                Some(VectorPrimitive::Text { x, y, text })
            }
        }
        _ => None,
    }
}
