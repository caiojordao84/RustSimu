//! Os textos de um desenho: onde ficam e o contorno das letras.

use super::{outline, Point};
use crate::base::letters::{letters, LETTERS};
use crate::symbols::svg_symbol::SvgShape;

/// O meio da caixa das letras de um texto.
pub(crate) fn text_middle(shape: &SvgShape) -> Point {
    let corners = outline(shape);
    match corners[..] {
        [a, _, c, ..] => ((a.0 + c.0) / 2.0, (a.1 + c.1) / 2.0),
        _ => (0.0, 0.0),
    }
}

/// Põe o meio de um texto em `at`.
pub(crate) fn center_text(shape: &mut SvgShape, at: Point) {
    let now = text_middle(shape);
    if let SvgShape::Text { x, y, .. } = shape {
        *x += at.0 - now.0;
        *y += at.1 - now.1;
    }
}

/// Roda as letras à volta do meio delas.
pub(crate) fn turn_text(shape: &mut SvgShape, degrees: f32) {
    let middle = text_middle(shape);
    if let SvgShape::Text { rotation, .. } = shape {
        *rotation += degrees;
    }
    center_text(shape, middle);
}

/// Altura das maiúsculas e dos números, em alturas de letra.
pub(super) const CAPITALS: f32 = 0.73;

/// O contorno das letras de um texto: `pen` recebe cada comando de um caminho SVG com os pontos
/// dele, nas medidas do desenho.
pub(crate) fn text_contours(shape: &SvgShape, pen: &mut dyn FnMut(char, &[Point])) {
    struct Pen<'a> {
        out: &'a mut dyn FnMut(char, &[Point]),
        place: &'a dyn Fn(f32, f32) -> Point,
    }
    impl ttf_parser::OutlineBuilder for Pen<'_> {
        fn move_to(&mut self, x: f32, y: f32) {
            (self.out)('M', &[(self.place)(x, y)]);
        }
        fn line_to(&mut self, x: f32, y: f32) {
            (self.out)('L', &[(self.place)(x, y)]);
        }
        fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
            (self.out)('Q', &[(self.place)(x1, y1), (self.place)(x, y)]);
        }
        fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
            let at = self.place;
            (self.out)('C', &[at(x1, y1), at(x2, y2), at(x, y)]);
        }
        fn close(&mut self) {
            (self.out)('Z', &[]);
        }
    }
    let (
        SvgShape::Text {
            x,
            y,
            text,
            size,
            rotation,
            ..
        },
        Some(face),
    ) = (shape, LETTERS.as_ref())
    else {
        return;
    };
    let (sin, cos) = rotation.to_radians().sin_cos();
    let scale = size / f32::from(face.units_per_em());
    for (glyph, start) in letters(text).0 {
        let place = |a: f32, b: f32| {
            // Nas letras o `y` cresce para cima.
            let (a, b) = (a * scale + start * size, -b * scale);
            (x + a * cos - b * sin, y + a * sin + b * cos)
        };
        let mut pen = Pen {
            out: pen,
            place: &place,
        };
        face.outline_glyph(glyph, &mut pen);
    }
}
