//! O texto de um DXF: o cabeçalho, as linhas, os arcos e os textos.

use crate::model::TextSide;

/// A camada, a cor e o tipo de linha com que se desenha.
#[derive(Clone, Copy)]
pub(super) struct Ink<'a> {
    pub layer: &'a str,
    /// O índice de cor do AutoCAD.
    pub color: u8,
    pub line: &'a str,
}

impl<'a> Ink<'a> {
    pub const fn new(layer: &'a str, color: u8) -> Self {
        Self {
            layer,
            color,
            line: "CONTINUOUS",
        }
    }
}

type Point = (f32, f32);

/// Recebe coordenadas da folha, com o `y` para baixo. No DXF é para cima.
pub(super) struct DxfWriter {
    buf: String,
    sheet_h: f32,
}

impl DxfWriter {
    pub fn new(sheet_h: f32) -> Self {
        let mut buf = String::with_capacity(16_384);
        buf.push_str(
            "0\nSECTION\n2\nHEADER\n9\n$ACADVER\n1\nAC1009\n9\n$INSUNITS\n70\n4\n0\nENDSEC\n",
        );
        buf.push_str("0\nSECTION\n2\nTABLES\n0\nTABLE\n2\nLTYPE\n70\n4\n");
        buf.push_str("0\nLTYPE\n2\nCONTINUOUS\n70\n0\n3\nSolid line\n72\n65\n73\n0\n40\n0.0\n");
        buf.push_str("0\nLTYPE\n2\nDASHED\n70\n0\n3\nDashed __ __\n72\n65\n73\n2\n40\n6.0\n49\n4.0\n49\n-2.0\n");
        buf.push_str("0\nLTYPE\n2\nDOTTED\n70\n0\n3\nDotted . . .\n72\n65\n73\n2\n40\n3.0\n49\n0.5\n49\n-2.5\n");
        buf.push_str("0\nLTYPE\n2\nDASHDOT\n70\n0\n3\nDash dot _ . _\n72\n65\n73\n4\n40\n8.0\n49\n4.0\n49\n-1.5\n49\n0.5\n49\n-2.0\n");
        buf.push_str("0\nENDTAB\n0\nTABLE\n2\nLAYER\n70\n5\n");
        for (name, color) in [
            ("BORDER", 7),
            ("WIRES", 7),
            ("SYMBOLS", 7),
            ("GRAPHICS", 7),
            ("TEXT", 7),
        ] {
            buf.push_str(&format!(
                "0\nLAYER\n2\n{name}\n70\n0\n62\n{color}\n6\nCONTINUOUS\n"
            ));
        }
        buf.push_str("0\nENDTAB\n0\nENDSEC\n0\nSECTION\n2\nENTITIES\n");
        Self { buf, sheet_h }
    }

    pub fn finish(mut self) -> Vec<u8> {
        self.buf.push_str("0\nENDSEC\n0\nEOF\n");
        self.buf.into_bytes()
    }

    /// Uma entidade, até à cor dela.
    fn start(&mut self, entity: &str, ink: Ink) {
        let Ink { layer, color, line } = ink;
        self.buf += &format!("0\n{entity}\n8\n{layer}\n6\n{line}\n62\n{color}\n");
    }

    pub fn line(&mut self, ink: Ink, (x1, y1): Point, (x2, y2): Point) {
        let (y1, y2) = (self.sheet_h - y1, self.sheet_h - y2);
        self.start("LINE", ink);
        self.buf +=
            &format!("10\n{x1:.3}\n20\n{y1:.3}\n30\n0.0\n11\n{x2:.3}\n21\n{y2:.3}\n31\n0.0\n");
    }

    /// Uma linha por vários pontos, que `closed` fecha.
    pub fn path(&mut self, ink: Ink, points: &[Point], closed: bool) {
        for pair in points.windows(2) {
            self.line(ink, pair[0], pair[1]);
        }
        if let (true, [first, _, .., last]) = (closed, points) {
            self.line(ink, *last, *first);
        }
    }

    pub fn rect(&mut self, ink: Ink, (x, y): Point, (w, h): Point) {
        let corners = [(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
        self.path(ink, &corners, true);
    }

    pub fn circle(&mut self, ink: Ink, (cx, cy): Point, r: f32) {
        let y = self.sheet_h - cy;
        self.start("CIRCLE", ink);
        self.buf += &format!("10\n{cx:.3}\n20\n{y:.3}\n30\n0.0\n40\n{r:.3}\n");
    }

    /// Um arco de círculo entre dois ângulos, em graus.
    pub fn arc(&mut self, ink: Ink, (cx, cy): Point, r: f32, (from, to): (f32, f32)) {
        let y = self.sheet_h - cy;
        let (a0, a1) = (from.rem_euclid(360.0), to.rem_euclid(360.0));
        self.start("ARC", ink);
        self.buf +=
            &format!("10\n{cx:.3}\n20\n{y:.3}\n30\n0.0\n40\n{r:.3}\n50\n{a0:.2}\n51\n{a1:.2}\n");
    }

    /// Uma elipse, em 24 linhas se não for um círculo.
    pub fn ellipse(&mut self, ink: Ink, center: Point, (rx, ry): Point) {
        if (rx - ry).abs() < 0.05 {
            self.circle(ink, center, rx);
            return;
        }
        let points: Vec<Point> = (0..=24)
            .map(|i| on_ellipse(center, (rx, ry), (i as f32 / 24.0) * std::f32::consts::TAU))
            .collect();
        self.path(ink, &points, false);
    }

    pub fn text(&mut self, ink: Ink, at: Point, height: f32, content: &str) {
        self.text_rotated(ink, at, height, 0.0, content);
    }

    pub fn text_rotated(&mut self, ink: Ink, at: Point, height: f32, deg: f32, content: &str) {
        self.text_aligned(ink, at, height, deg, TextSide::Left, content);
    }

    /// Um texto preso em `at` pelo lado `side`.
    pub fn text_aligned(
        &mut self,
        ink: Ink,
        (x, y): Point,
        height: f32,
        deg: f32,
        side: TextSide,
        content: &str,
    ) {
        let content = content.replace(['\n', '\r'], " ");
        if content.trim().is_empty() {
            return;
        }
        let y = self.sheet_h - y;
        let Ink { layer, color, .. } = ink;
        let held = match side {
            TextSide::Left => String::new(),
            // O ponto de alinhamento vai à parte; o da inserção calcula-o quem abre.
            side => {
                let code = if side == TextSide::Center { 1 } else { 2 };
                format!("72\n{code}\n11\n{x:.3}\n21\n{y:.3}\n31\n0.0\n")
            }
        };
        self.buf += &format!(
            "0\nTEXT\n8\n{layer}\n62\n{color}\n10\n{x:.3}\n20\n{y:.3}\n30\n0.0\n40\n{height:.2}\n50\n{deg:.1}\n1\n{content}\n{held}"
        );
    }
}

/// O ponto de uma elipse a um ângulo, em radianos.
pub(super) fn on_ellipse((cx, cy): Point, (rx, ry): Point, angle: f32) -> Point {
    (cx + rx * angle.cos(), cy - ry * angle.sin())
}
