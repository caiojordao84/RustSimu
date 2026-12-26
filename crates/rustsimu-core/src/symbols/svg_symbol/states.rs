//! Os estados que se compõem a partir do desenho em repouso: polos fundidos, seta que roda,
//! triângulos que conduzem, saída NPN e de dois fios.

use super::{get_parsed_svg, ParsedSvgSymbol, SvgFill, SvgPen, SvgShape};

/// Separa, na chave de um desenho, o ficheiro do fusível intacto da máscara dos polos fundidos.
pub(crate) const BLOWN_POLES: &str = "#fundidos=";

/// Fusível com os polos de `mask` fundidos (bit 0 = primeira fase). O desenho acionado traz o
/// primeiro polo fundido; os outros são esse polo, um módulo (48 px) mais à direita cada.
pub(super) fn with_blown_poles(intact: &str, mask: u8) -> Option<ParsedSvgSymbol> {
    const MODULE: f32 = 48.0;
    let mut symbol = get_parsed_svg(intact)?;
    let blown = get_parsed_svg(crate::symbols::canonical::active_of(intact)?)?;
    // Módulo em que a forma está; os bornes não mudam.
    let pole = |shape: &SvgShape| -> Option<u8> {
        let x = match shape {
            SvgShape::Line { x1, x2, .. } => (x1 + x2) / 2.0,
            SvgShape::Rect { x, w, .. } => x + w / 2.0,
            _ => return None,
        };
        Some((x / MODULE).round() as u8)
    };
    let mut drawn: Vec<(SvgShape, SvgPen)> = symbol
        .shapes_with_pens()
        .filter(|(s, _)| pole(s).is_none_or(|p| mask & (1 << p) == 0))
        .map(|(s, pen)| (s.clone(), pen))
        .collect();
    for p in (0..8u8).filter(|p| mask & (1 << p) != 0) {
        for (shape, pen) in blown.shapes_with_pens().filter(|(s, _)| pole(s) == Some(0)) {
            let mut shape = shape.clone();
            let dx = MODULE * f32::from(p);
            match &mut shape {
                SvgShape::Line { x1, x2, .. } => {
                    *x1 += dx;
                    *x2 += dx;
                }
                SvgShape::Rect { x, .. } => *x += dx,
                _ => {}
            }
            drawn.push((shape, pen));
        }
    }
    (symbol.shapes, symbol.pens) = drawn.into_iter().unzip();
    Some(symbol)
}

/// Separa o ficheiro de repouso dos semicondutores a conduzir. Ver [`with_conducting`].
/// Separa o desenho do motor a girar do ângulo (décimos de grau) e do sentido da seta.
pub(crate) const TURNING: &str = "#giro=";

/// O motor com a seta rodada `tenths` décimos de grau em torno do eixo. O ficheiro tem a seta no
/// sentido horário; no outro (`dir` negativo) é espelhada antes de rodar. O eixo é o centro do
/// círculo mais pequeno: a carcaça ou, no rotor bobinado, o rotor.
pub(super) fn with_turned_arrow(turning: &str, tenths: i32, dir: i32) -> Option<ParsedSvgSymbol> {
    let mut symbol = get_parsed_svg(turning)?;
    let (cx, cy, _) = symbol
        .shapes
        .iter()
        .filter_map(|shape| match shape {
            SvgShape::Circle {
                cx,
                cy,
                r,
                is_terminal: false,
                ..
            } => Some((*cx, *cy, *r)),
            _ => None,
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))?;
    let (sin, cos) = (tenths as f32 / 10.0).to_radians().sin_cos();
    for shape in &mut symbol.shapes {
        // Nestes desenhos só a seta é feita de um arco e de um triângulo.
        if let SvgShape::Polyline { points } | SvgShape::Polygon { points, .. } = shape {
            for (x, y) in points {
                let (dx, dy) = (*x - cx, (*y - cy) * if dir < 0 { -1.0 } else { 1.0 });
                (*x, *y) = (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos);
            }
        }
    }
    Some(symbol)
}

pub(crate) const CONDUCTING: &str = "#conduz=";

/// Desenho de repouso com os semicondutores de `mask` cheios (bit 0 = primeiro triângulo).
pub(super) fn with_conducting(idle: &str, mask: u16) -> Option<ParsedSvgSymbol> {
    let mut symbol = get_parsed_svg(idle)?;
    let triangles = symbol.shapes.iter_mut().filter_map(|shape| match shape {
        SvgShape::Polygon { fill, .. } => Some(fill),
        _ => None,
    });
    for (i, fill) in triangles.enumerate() {
        if mask & (1 << i) != 0 {
            *fill = SvgFill::Solid;
        }
    }
    Some(symbol)
}

/// Marca o desenho de uma bobina normal com retenção. Ver [`with_latching_band`].
pub(crate) const LATCHING_COIL: &str = "#retencao";

/// Bobina normal com a faixa da biestável (diagonal) encostada à esquerda da caixa.
pub(super) fn with_latching_band(coil: &str) -> Option<ParsedSvgSymbol> {
    /// Lado esquerdo da caixa, largura da faixa, topo e fundo (px).
    const BOX: (f32, f32, f32, f32) = (-24.0, 16.0, 32.0, 64.0);
    let (right, width, top, bottom) = BOX;
    let left = right - width;
    let mut symbol = get_parsed_svg(coil)?;
    symbol.shapes.push(SvgShape::Polyline {
        points: vec![(right, top), (left, top), (left, bottom), (right, bottom)],
    });
    symbol.shapes.push(SvgShape::Line {
        x1: left,
        y1: bottom,
        x2: right,
        y2: top,
        dashed: false,
    });
    symbol.pens.extend([SvgPen::default(); 2]);
    Some(symbol)
}

/// Marca o desenho de um detetor com saída NPN. Ver [`with_npn_output`].
pub(crate) const NPN_OUTPUT: &str = "#npn";

/// Detetor com o contacto entre a saída e o `−`: o mesmo contacto do ficheiro PNP, virado ao
/// contrário na altura. A marca, o losango e a caixa, à esquerda do contacto, ficam como estão.
pub(super) fn with_npn_output(pnp: &str) -> Option<ParsedSvgSymbol> {
    /// O contacto e os condutores estão à direita desta coordenada (px).
    const CONTACT_LEFT: f32 = -12.0;
    const HEIGHT: f32 = 96.0;
    let mut symbol = get_parsed_svg(pnp)?;
    for shape in &mut symbol.shapes {
        match shape {
            SvgShape::Line { x1, y1, x2, y2, .. } if x1.min(*x2) > CONTACT_LEFT => {
                (*y1, *y2) = (HEIGHT - *y1, HEIGHT - *y2);
            }
            SvgShape::Polyline { points } if points.iter().all(|p| p.0 > CONTACT_LEFT) => {
                for p in points {
                    p.1 = HEIGHT - p.1;
                }
            }
            _ => {}
        }
    }
    Some(symbol)
}

/// Marca o desenho de um detetor de três bornes ligado a dois fios. Ver [`with_two_wire_output`].
pub(crate) const TWO_WIRE_OUTPUT: &str = "#2fios";

/// Detetor de três bornes ligado a dois fios: o contacto fica entre o `+` e o `−`, e o borne da
/// saída fica solto na borda da caixa.
pub(super) fn with_two_wire_output(pnp: &str) -> Option<ParsedSvgSymbol> {
    /// Borda direita e borda de baixo da caixa (px).
    const BOX: (f32, f32) = (34.0, 76.0);
    let mut symbol = get_parsed_svg(pnp)?;
    // O condutor que vai do eixo da lâmina à saída.
    let output = symbol.shapes.iter().position(
        |s| matches!(s, SvgShape::Polyline { points } if points.last() == Some(&(48.0, 48.0))),
    )?;
    let SvgShape::Polyline { points } = &mut symbol.shapes[output] else {
        return None;
    };
    let (hinge, pin) = (points[0], *points.last()?);
    *points = vec![(BOX.0, pin.1), pin];
    symbol.shapes.push(SvgShape::Polyline {
        points: vec![hinge, (hinge.0, BOX.1)],
    });
    symbol.pens.push(SvgPen::default());
    Some(symbol)
}
