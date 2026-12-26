//! Caminhos, arcos e listas de pontos de um SVG, em linhas de vários pontos.

pub fn qet_arc_to_polyline(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    start_deg: f32,
    angle_deg: f32,
) -> Vec<(f32, f32)> {
    let rx = w / 2.0;
    let ry = h / 2.0;
    let cx = x + rx;
    let cy = y + ry;

    let steps = 16;
    let mut points = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let deg = start_deg + angle_deg * t;
        let rad = -deg * std::f32::consts::PI / 180.0;
        points.push((cx + rx * rad.cos(), cy + ry * rad.sin()));
    }
    points
}

/// Lê o próximo número em ponto flutuante de um fluxo de caracteres SVG.
fn read_next_num(chars: &mut std::iter::Peekable<std::str::Chars>) -> Option<f32> {
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() || c == ',' {
            chars.next();
        } else {
            break;
        }
    }
    let mut num_str = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() || c == '.' {
            num_str.push(c);
            chars.next();
        } else if c == '-' || c == '+' {
            if num_str.is_empty() || num_str.ends_with('e') || num_str.ends_with('E') {
                num_str.push(c);
                chars.next();
            } else {
                break;
            }
        } else if (c == 'e' || c == 'E') && !num_str.is_empty() {
            num_str.push(c);
            chars.next();
        } else {
            break;
        }
    }
    num_str.parse::<f32>().ok()
}

/// Converte um atributo `d` de `<path>` SVG em uma polilinha aproximada `Vec<(f32, f32)>`.
///
/// Suporta:
/// 1. Comandos de arco SVG: `M x1 y1 A rx ry rot large_arc sweep x2 y2`
/// 2. Sequências de linhas retas: `M x y`, `L x y`, `l x y`
/// 3. Curvas cúbicas de Bézier: `C cp1x cp1y cp2x cp2y x y`
pub(super) fn parse_svg_path_d(d: &str) -> Vec<(f32, f32)> {
    if d.contains('A') || d.contains('a') {
        return parse_svg_arc_d(d);
    }

    let mut pts: Vec<(f32, f32)> = Vec::new();
    let mut current_pt = (0.0f32, 0.0f32);

    let mut chars = d.chars().peekable();
    let mut cmd = 'M';

    while let Some(&c) = chars.peek() {
        if c.is_alphabetic() {
            cmd = c;
            chars.next();
            if cmd == 'Z' || cmd == 'z' {
                if let Some(&first) = pts.first() {
                    pts.push(first);
                }
            }
            continue;
        }
        if c.is_whitespace() || c == ',' {
            chars.next();
            continue;
        }

        match cmd {
            'M' | 'm' => {
                if let (Some(x), Some(y)) = (read_next_num(&mut chars), read_next_num(&mut chars)) {
                    current_pt = if cmd == 'm' && !pts.is_empty() {
                        (current_pt.0 + x, current_pt.1 + y)
                    } else {
                        (x, y)
                    };
                    pts.push(current_pt);
                    cmd = if cmd == 'm' { 'l' } else { 'L' };
                }
            }
            'L' | 'l' => {
                if let (Some(x), Some(y)) = (read_next_num(&mut chars), read_next_num(&mut chars)) {
                    current_pt = if cmd == 'l' {
                        (current_pt.0 + x, current_pt.1 + y)
                    } else {
                        (x, y)
                    };
                    pts.push(current_pt);
                }
            }
            'C' | 'c' => {
                if let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x3), Some(y3)) = (
                    read_next_num(&mut chars),
                    read_next_num(&mut chars),
                    read_next_num(&mut chars),
                    read_next_num(&mut chars),
                    read_next_num(&mut chars),
                    read_next_num(&mut chars),
                ) {
                    let (p0x, p0y) = current_pt;
                    let (cp1x, cp1y) = if cmd == 'c' {
                        (p0x + x1, p0y + y1)
                    } else {
                        (x1, y1)
                    };
                    let (cp2x, cp2y) = if cmd == 'c' {
                        (p0x + x2, p0y + y2)
                    } else {
                        (x2, y2)
                    };
                    let (p3x, p3y) = if cmd == 'c' {
                        (p0x + x3, p0y + y3)
                    } else {
                        (x3, y3)
                    };

                    let steps = 8;
                    for step in 1..=steps {
                        let t = step as f32 / steps as f32;
                        let omt = 1.0 - t;
                        let omt2 = omt * omt;
                        let omt3 = omt2 * omt;
                        let t2 = t * t;
                        let t3 = t2 * t;

                        let px =
                            omt3 * p0x + 3.0 * omt2 * t * cp1x + 3.0 * omt * t2 * cp2x + t3 * p3x;
                        let py =
                            omt3 * p0y + 3.0 * omt2 * t * cp1y + 3.0 * omt * t2 * cp2y + t3 * p3y;
                        pts.push((px, py));
                    }
                    current_pt = (p3x, p3y);
                }
            }
            _ => {
                let _ = read_next_num(&mut chars);
            }
        }
    }

    if pts.is_empty() {
        let tokens: Vec<f32> = d
            .replace(['M', 'L', 'C', 'Z', 'm', 'l', 'c', 'z', ','], " ")
            .split_whitespace()
            .filter_map(|s| s.parse::<f32>().ok())
            .collect();
        for &[x, y] in tokens.as_chunks::<2>().0 {
            pts.push((x, y));
        }
    }

    pts
}

/// Converte um comando SVG `<path d="M x1 y1 A rx ry rot large_arc sweep x2 y2">` em polilinha.
fn parse_svg_arc_d(d: &str) -> Vec<(f32, f32)> {
    let tokens: Vec<f32> = d
        .replace(['M', 'A', 'L', ','], " ")
        .split_whitespace()
        .filter_map(|s| s.parse::<f32>().ok())
        .collect();
    // Formato "M x1 y1 A rx ry 0 large_arc sweep x2 y2" -> 9 números
    if tokens.len() >= 9 {
        let (x1, y1) = (tokens[0], tokens[1]);
        let (mut rx, mut ry) = (tokens[2].abs(), tokens[3].abs());
        let large_arc = tokens[5] > 0.5;
        let sweep = tokens[6] > 0.5;
        let (x2, y2) = (tokens[7], tokens[8]);

        if rx < 0.01 || ry < 0.01 || ((x1 - x2).abs() < 0.01 && (y1 - y2).abs() < 0.01) {
            return vec![(x1, y1), (x2, y2)];
        }

        // Parametrização padrão W3C SVG Endpoint-to-Center Arc
        let dx2 = (x1 - x2) / 2.0;
        let dy2 = (y1 - y2) / 2.0;
        let lambda = (dx2 * dx2) / (rx * rx) + (dy2 * dy2) / (ry * ry);
        if lambda > 1.0 {
            let s = lambda.sqrt();
            rx *= s;
            ry *= s;
        }
        let rx2 = rx * rx;
        let ry2 = ry * ry;
        let num = (rx2 * ry2 - rx2 * dy2 * dy2 - ry2 * dx2 * dx2).max(0.0);
        let den = (rx2 * dy2 * dy2 + ry2 * dx2 * dx2).max(1e-6);
        let sign = if large_arc == sweep { -1.0 } else { 1.0 };
        let coef = sign * (num / den).sqrt();
        let cxp = coef * (rx * dy2 / ry);
        let cyp = coef * (-ry * dx2 / rx);
        let cx = cxp + (x1 + x2) / 2.0;
        let cy = cyp + (y1 + y2) / 2.0;

        let start_ang = ((y1 - cy) / ry).atan2((x1 - cx) / rx);
        let end_ang = ((y2 - cy) / ry).atan2((x2 - cx) / rx);
        let mut d_ang = end_ang - start_ang;
        let two_pi = 2.0 * std::f32::consts::PI;
        if sweep && d_ang < 0.0 {
            d_ang += two_pi;
        } else if !sweep && d_ang > 0.0 {
            d_ang -= two_pi;
        }
        if (large_arc && d_ang.abs() < std::f32::consts::PI)
            || (!large_arc && d_ang.abs() > std::f32::consts::PI)
        {
            if d_ang >= 0.0 {
                d_ang -= two_pi;
            } else {
                d_ang += two_pi;
            }
        }

        let steps = 16;
        let mut pts = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let a = start_ang + d_ang * (i as f32 / steps as f32);
            pts.push((cx + rx * a.cos(), cy + ry * a.sin()));
        }
        return pts;
    }
    Vec::new()
}

pub(super) fn parse_points(s: &str) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for token in s.split_whitespace() {
        let coords: Vec<&str> = token.split(',').collect();
        if coords.len() == 2 {
            if let (Ok(x), Ok(y)) = (coords[0].parse::<f32>(), coords[1].parse::<f32>()) {
                out.push((x, y));
            }
        }
    }
    out
}
