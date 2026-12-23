//! A folha no ecrã: zoom e deslocamento, e o desenho com o `resvg`/`tiny-skia`.
//!
//! O núcleo exporta a folha (com o estado da simulação) para SVG; aqui esse SVG é
//! desenhado só na parte visível, à resolução do ecrã. O Slint mostra o resultado
//! como uma imagem. O desenho é lento para o fazer a cada movimento do dedo: corre
//! noutra thread (ver `worker`) e, entretanto, a imagem existente é movida e esticada.

use std::collections::HashMap;
use std::sync::Arc;

use resvg::usvg;
use rustsimu_core::export::{
    create_usvg_options, export_to_svg, sheet_dimensions_cad, ExportOptions, WireInk, SVG_SCALE,
};
use rustsimu_core::model::GridDensity;
use rustsimu_core::model::SchematicDocument;
use rustsimu_core::wires::WireColors;

pub use rustsimu_core::viewport::{drawing_area, View};
use rustsimu_core::viewport::{MAX_ZOOM, MIN_ZOOM};

/// Núcleos usados para desenhar uma imagem; mais do que isto pouco ganha e aquece.
const MAX_THREADS: usize = 4;

/// Gesto de dois dedos em curso: a vista no início e o ponto do mundo sob os dedos.
#[derive(Debug, Clone, Copy)]
pub struct Pinch {
    start: View,
    anchor: Option<(f32, f32)>,
}

impl Pinch {
    pub fn new(start: View) -> Self {
        Self {
            start,
            anchor: None,
        }
    }

    /// Vista para a escala acumulada `scale` com os dedos centrados em `(cx, cy)`.
    /// O ponto que estava sob os dedos no início acompanha-os (ampliar e arrastar).
    pub fn update(&mut self, scale: f32, cx: f32, cy: f32) -> View {
        let anchor = *self
            .anchor
            .get_or_insert_with(|| self.start.to_world(cx, cy));
        let zoom = (self.start.zoom * scale).clamp(MIN_ZOOM, MAX_ZOOM);
        View {
            zoom,
            pan_x: cx - anchor.0 * zoom,
            pan_y: cy - anchor.1 * zoom,
        }
    }
}

/// Imagem pronta para o Slint: RGBA pré-multiplicado, transparente fora da folha.
pub struct Frame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// Tamanho da folha em unidades do mundo.
pub fn sheet_size(doc: &SchematicDocument) -> (f32, f32) {
    sheet_dimensions_cad(doc)
}

/// Como a folha se mostra.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Look {
    /// Os fios com tensão e as peças acionadas; sem isto, a grelha de edição.
    pub simulation: bool,
    /// Papel escuro com traço claro.
    pub dark: bool,
    /// Sem as cores dos condutores: fios todos com a tinta do desenho.
    pub plain_wires: bool,
    /// As cores dos condutores que o utilizador escolheu.
    pub colors: WireColors,
    pub grid: GridView,
}

/// Exibir: grelha visível, espaçamento e a grade fina para alinhar textos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GridView {
    pub show: bool,
    pub density: GridDensity,
    pub text: bool,
    /// Os limites das células da régua, a tracejado.
    pub cells: bool,
    /// Guias de alinhamento com os outros elementos.
    pub guides: bool,
    /// Mira em toda a folha (só com rato).
    pub crosshair: bool,
    /// Cabeçalhos das colunas e linhas sempre à vista.
    pub headers: bool,
    /// TAGs, valores e números dos bornes.
    pub texts: bool,
    pub pin_numbers: bool,
    /// O carimbo da folha.
    pub cajetin: bool,
    /// A biblioteca à esquerda, no computador e no tablet.
    pub library: bool,
}

impl Default for GridView {
    fn default() -> Self {
        Self {
            show: true,
            density: GridDensity::default(),
            text: false,
            cells: false,
            guides: false,
            crosshair: false,
            headers: false,
            texts: true,
            pin_numbers: true,
            cajetin: true,
            library: true,
        }
    }
}

/// Exporta a folha para SVG.
pub fn export_sheet(doc: &SchematicDocument, look: Look) -> String {
    let wires = if look.plain_wires {
        WireInk::Plain
    } else {
        WireInk::Conductors {
            colors: look.colors,
            sheet: if look.dark { DARK_SHEET } else { 0xFFFFFF },
        }
    };
    let g = look.grid;
    let shown = rustsimu_core::sheet_view::hide_for_view(doc, g.texts, g.pin_numbers, g.cajetin);
    let svg = export_to_svg(
        &shown,
        None,
        ExportOptions {
            include_cajetin: true,
            simulation: look.simulation,
            wires,
            ..Default::default()
        },
    );
    let mut svg = if look.dark { darken(&svg) } else { svg };
    if !look.simulation {
        // Logo a seguir ao papel, que é o primeiro retângulo.
        let paper = svg
            .find("<rect")
            .and_then(|i| Some(i + svg[i..].find('\n')? + 1));
        if let Some(at) = paper {
            let mut lines = grid(sheet_size(doc), look.dark, look.grid);
            if look.grid.cells {
                lines.push_str(&cell_bounds(doc, look.dark));
            }
            svg.insert_str(at, &lines);
        }
    }
    svg
}

/// Os limites das células, a tracejado, como no computador.
fn cell_bounds(doc: &SchematicDocument, dark: bool) -> String {
    use rustsimu_core::xref::CellGrid;
    use std::fmt::Write;
    let cells = CellGrid::of(doc);
    let (w, h) = sheet_size(doc);
    let mut d = String::new();
    for c in 1..cells.cols {
        let x = cells.col_edge(c) * SVG_SCALE;
        let _ = write!(
            d,
            "M{x:.1} {:.1}V{:.1}",
            6.0 * SVG_SCALE,
            (h - 6.0) * SVG_SCALE
        );
    }
    for r in 1..cells.rows {
        let y = cells.row_edge(r) * SVG_SCALE;
        let _ = write!(
            d,
            "M{:.1} {y:.1}H{:.1}",
            6.0 * SVG_SCALE,
            (w - 6.0) * SVG_SCALE
        );
    }
    let color = if dark { "#5a5e66" } else { "#9a978e" };
    format!(
        "<path d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-opacity=\"0.75\" stroke-width=\"1\" stroke-dasharray=\"4 3\"/>\n"
    )
}

/// A grelha com o espaçamento escolhido, num só traço, e a grade de texto por cima.
fn grid((w, h): (f32, f32), dark: bool, view: GridView) -> String {
    use std::fmt::Write;
    let (right, bottom) = (w * SVG_SCALE, h * SVG_SCALE);
    let lines = |from: f32, step: f32| {
        let mut d = String::new();
        let mut x = from;
        while x < w {
            let _ = write!(d, "M{:.1} 0V{bottom:.0}", x * SVG_SCALE);
            x += step;
        }
        let mut y = from;
        while y < h {
            let _ = write!(d, "M0 {:.1}H{right:.0}", y * SVG_SCALE);
            y += step;
        }
        d
    };
    let mut out = String::new();
    if view.show {
        let step = view.density.step() as f32;
        let color = if dark { "#26282d" } else { "#ecebe6" };
        let d = lines(step, step);
        let _ = writeln!(
            out,
            "<path d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"1\"/>"
        );
    }
    if view.text {
        // Como no computador: de 2 em 2 unidades, a partir da margem, na cor de destaque.
        let d = lines(8.0, 2.0);
        let _ = writeln!(
            out,
            "<path d=\"{d}\" fill=\"none\" stroke=\"#3b82f6\" stroke-opacity=\"0.16\" stroke-width=\"0.6\"/>"
        );
    }
    out
}

const DARK_SHEET: u32 = 0x1C1D21;
use rustsimu_core::sheet_view::ink_on_dark as dark_color;

/// Passa o desenho para papel escuro: os cinzentos invertem-se entre a tinta clara e o
/// papel, e as cores aclaram sem mudar de tom. Os fios já trazem a cor certa.
fn darken(svg: &str) -> String {
    let mut out = String::with_capacity(svg.len() + 64);
    for line in svg.split_inclusive('\n') {
        if line.contains("class=\"fio\"") {
            out.push_str(line);
        } else {
            darken_line(line, &mut out);
        }
    }
    // O que não diz a cor é preto; a raiz passa a dar-lhe a tinta clara.
    let [r, g, b] = dark_color([0; 3]);
    out.replacen(
        "<svg ",
        &format!("<svg fill=\"#{r:02x}{g:02x}{b:02x}\" "),
        1,
    )
}

fn darken_line(line: &str, out: &mut String) {
    let mut rest = line;
    // Uma cor só aparece como valor de um atributo ou de um estilo, nunca no texto.
    while let Some(i) = rest.find(['"', '\'', ':']) {
        out.push_str(&rest[..=i]);
        rest = &rest[i + 1..];
        if let Some((rgb, len)) = color_at(rest) {
            let [r, g, b] = dark_color(rgb);
            out.push_str(&format!("#{r:02x}{g:02x}{b:02x}"));
            rest = &rest[len..];
        }
    }
    out.push_str(rest);
}

/// Cor no início de `s` (`#rgb`, `#rrggbb`, `black`, `white`) e quantos bytes ocupa.
fn color_at(s: &str) -> Option<([u8; 3], usize)> {
    let ends = |len: usize| {
        let next = s.as_bytes().get(len);
        next.is_none_or(|c| matches!(c, b'"' | b'\'' | b';'))
    };
    for (name, rgb) in [("black", [0; 3]), ("white", [255; 3])] {
        if s.starts_with(name) && ends(name.len()) {
            return Some((rgb, name.len()));
        }
    }
    let hex = s.strip_prefix('#')?;
    let digits = hex.bytes().take_while(u8::is_ascii_hexdigit).count();
    if !ends(digits + 1) {
        return None;
    }
    let v = u32::from_str_radix(&hex[..digits], 16).ok()?;
    let rgb = match digits {
        3 => [v >> 8, v >> 4 & 15, v & 15].map(|c| (c * 17) as u8),
        6 => [v >> 16, v >> 8 & 255, v & 255].map(|c| c as u8),
        _ => return None,
    };
    Some((rgb, digits + 1))
}

/// Separa os textos do resto do SVG exportado. O exportador escreve cada texto numa
/// linha; os que estão dentro de grupos transformados ficam onde estão.
fn split_texts(svg: &str) -> (String, Vec<&str>) {
    let mut shapes = String::with_capacity(svg.len());
    let mut texts = Vec::new();
    let mut depth = 0_i32;
    for line in svg.lines() {
        let t = line.trim();
        if depth <= 1 && t.starts_with("<text") && t.ends_with("</text>") {
            texts.push(t);
            continue;
        }
        depth += line.matches("<g").count() as i32 - line.matches("</g>").count() as i32;
        shapes.push_str(line);
        shapes.push('\n');
    }
    (shapes, texts)
}

/// Desenha a folha a partir do SVG, repartindo a imagem por vários núcleos.
///
/// Interpretar os textos custa muito mais do que o resto da folha, e quase nenhum muda
/// durante a simulação: ficam guardados, um a um, e são desenhados por cima.
pub struct SheetRenderer {
    options: usvg::Options<'static>,
    tree: Option<usvg::Tree>,
    header: String,
    texts: Vec<Arc<usvg::Tree>>,
    text_cache: HashMap<String, Arc<usvg::Tree>>,
    threads: usize,
}

impl Default for SheetRenderer {
    fn default() -> Self {
        Self::new()
    }
}

impl SheetRenderer {
    pub fn new() -> Self {
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        Self::with_threads(cores.min(MAX_THREADS))
    }

    pub fn with_threads(threads: usize) -> Self {
        Self {
            options: create_usvg_options(),
            tree: None,
            header: String::new(),
            texts: Vec::new(),
            text_cache: HashMap::new(),
            threads: threads.max(1),
        }
    }

    /// Troca a folha a desenhar.
    pub fn set_svg(&mut self, svg: &str) {
        let (shapes, texts) = split_texts(svg);
        self.tree = usvg::Tree::from_str(&shapes, &self.options).ok();
        let header = svg
            .lines()
            .find(|l| l.trim_start().starts_with("<svg"))
            .unwrap_or_default();
        // Só passam para a folha nova os textos que ela usa; se o tamanho da folha mudou,
        // nenhum serve.
        let mut old = std::mem::take(&mut self.text_cache);
        if header != self.header {
            old.clear();
            self.header = header.to_string();
        }
        self.texts.clear();
        for text in texts {
            let known = self.text_cache.get(text).cloned();
            let tree = known.or_else(|| {
                let tree = old.remove(text).or_else(|| self.parse_text(header, text))?;
                self.text_cache.insert(text.to_string(), tree.clone());
                Some(tree)
            });
            self.texts.extend(tree);
        }
    }

    /// `header` é o `<svg …>` da folha: o tamanho arredondado que ele traz desloca tudo
    /// uma fração de píxel, e os textos têm de acompanhar.
    fn parse_text(&self, header: &str, text: &str) -> Option<Arc<usvg::Tree>> {
        let svg = format!("{header}{text}</svg>");
        usvg::Tree::from_str(&svg, &self.options).ok().map(Arc::new)
    }

    /// Desenha a área visível: `w` × `h` píxeis lógicos com `dpr` píxeis físicos cada.
    pub fn render(&self, view: View, w: f32, h: f32, dpr: f32) -> Option<Frame> {
        let tree = self.tree.as_ref()?;
        let width = (w * dpr).round().max(1.0) as u32;
        let height = (h * dpr).round().max(1.0) as u32;
        let row = width as usize * 4;
        let mut rgba = vec![0_u8; row * height as usize];
        // SVG em unidades do mundo × SVG_SCALE.
        let s = view.zoom * dpr / SVG_SCALE;
        let strip = (height as usize).div_ceil(self.threads);
        std::thread::scope(|scope| {
            for (i, bytes) in rgba.chunks_mut(row * strip).enumerate() {
                scope.spawn(move || {
                    let rows = (bytes.len() / row) as u32;
                    let y = view.pan_y * dpr - (i * strip) as f32;
                    let transform =
                        tiny_skia::Transform::from_row(s, 0.0, 0.0, s, view.pan_x * dpr, y);
                    if let Some(mut part) = tiny_skia::PixmapMut::from_bytes(bytes, width, rows) {
                        resvg::render(tree, transform, &mut part);
                        for text in &self.texts {
                            resvg::render(text, transform, &mut part);
                        }
                    }
                });
            }
        });
        Some(Frame {
            width,
            height,
            rgba,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ajustar_centra_a_folha() {
        let v = View::fit(330.0, 233.0, 800.0, 600.0);
        let (x0, y0) = v.to_world(v.pan_x, v.pan_y);
        assert!(x0.abs() < 1e-3 && y0.abs() < 1e-3);
        let right = v.pan_x + 330.0 * v.zoom;
        assert!((v.pan_x - (800.0 - right)).abs() < 1e-3, "margens iguais");
    }

    #[test]
    fn zoom_mantem_o_ponto_sob_o_cursor() {
        let mut v = View::fit(330.0, 233.0, 800.0, 600.0);
        let before = v.to_world(400.0, 300.0);
        v.zoom_around(v.zoom * 3.0, 400.0, 300.0);
        let after = v.to_world(400.0, 300.0);
        assert!((before.0 - after.0).abs() < 1e-3 && (before.1 - after.1).abs() < 1e-3);
    }

    #[test]
    fn pinca_segue_os_dedos() {
        let start = View::fit(330.0, 233.0, 800.0, 600.0);
        let mut pinch = Pinch::new(start);
        let anchor = start.to_world(300.0, 200.0);
        pinch.update(1.0, 300.0, 200.0);
        let v = pinch.update(2.0, 350.0, 260.0);
        assert!((v.zoom - start.zoom * 2.0).abs() < 1e-4);
        let moved = v.to_world(350.0, 260.0);
        assert!((moved.0 - anchor.0).abs() < 1e-3 && (moved.1 - anchor.1).abs() < 1e-3);
    }

    #[test]
    fn a_area_do_desenho_cabe_e_amplia() {
        let doc = rustsimu_core::io::build_dol_starter_preset();
        let (sw, sh) = sheet_size(&doc);
        let area = drawing_area(&doc).expect("tem peças");
        let v = View::fit_area(area, 390.0, 300.0);
        assert!(v.zoom > View::fit(sw, sh, 390.0, 300.0).zoom, "fica maior");
        let (x, y) = v.to_world(0.0, 0.0);
        let (x2, y2) = v.to_world(390.0, 300.0);
        assert!(x <= area.0 && y <= area.1);
        assert!(x2 >= area.0 + area.2 && y2 >= area.1 + area.3);
        assert_eq!(drawing_area(&SchematicDocument::default()), None);
    }

    #[test]
    fn desenha_a_partida_direta() {
        let doc = rustsimu_core::io::build_dol_starter_preset();
        let svg = export_sheet(
            &doc,
            Look {
                simulation: true, // sem a grelha
                dark: false,
                ..Default::default()
            },
        );
        let (sw, sh) = sheet_size(&doc);
        let v = View::fit(sw, sh, 400.0, 300.0);
        let draw = |threads| {
            let mut r = SheetRenderer::with_threads(threads);
            assert!(r.render(v, 400.0, 300.0, 2.0).is_none(), "ainda sem folha");
            r.set_svg(&svg);
            r.render(v, 400.0, 300.0, 2.0).expect("imagem")
        };
        let whole = draw(1);
        assert_eq!((whole.width, whole.height), (800, 600));
        let center = (300 * 800 + 400) * 4;
        assert_eq!(whole.rgba[center..center + 4], [255; 4], "a folha é branca");
        assert_eq!(whole.rgba[..4], [0; 4], "fora da folha é transparente");

        // Repartir por núcleos não pode deixar costuras visíveis.
        let parts = draw(3);
        let worst = whole
            .rgba
            .iter()
            .zip(&parts.rgba)
            .map(|(a, b)| a.abs_diff(*b))
            .max();
        assert!(worst <= Some(2), "diferença máxima {worst:?}");
    }

    #[test]
    fn a_folha_escura_inverte_o_papel_e_mantem_as_cores() {
        assert_eq!(dark_color([255; 3]), [0x1c, 0x1d, 0x21]);
        assert_eq!(dark_color([0; 3]), [0xd2, 0xcf, 0xc8]);
        let [r, g, b] = dark_color([0xd3, 0x2f, 0x2f]);
        assert!(r > 200 && g == b && g > 0x2f, "vermelho mais claro");

        let svg = darken(
            "<svg width=\"1\"><g fill=\"#fff\" style=\"stroke:black\"/><text x=\"1\">cor #fff</text></svg>",
        );
        assert!(svg.starts_with("<svg fill=\"#d2cfc8\" width"));
        assert!(svg.contains("fill=\"#1c1d21\"") && svg.contains("stroke:#d2cfc8"));
        assert!(svg.contains("cor #fff"), "o texto da folha não muda");

        let doc = rustsimu_core::io::build_dol_starter_preset();
        let dark = Look {
            dark: true,
            ..Default::default()
        };
        let mut r = SheetRenderer::with_threads(1);
        r.set_svg(&export_sheet(&doc, dark));
        let (sw, sh) = sheet_size(&doc);
        let f = r.render(View::fit(sw, sh, 400.0, 300.0), 400.0, 300.0, 1.0);
        let rgba = f.expect("imagem").rgba;
        let white = rgba.chunks(4).filter(|p| p[..3] == [255; 3]).count();
        assert_eq!(white, 0, "não sobra papel branco");
    }

    #[test]
    fn textos_a_parte_dao_a_mesma_imagem() {
        let doc = rustsimu_core::io::build_dol_starter_preset();
        let svg = export_sheet(&doc, Look::default());
        let (shapes, texts) = split_texts(&svg);
        assert!(!shapes.contains("<text") && texts.len() > 50);
        let (sw, sh) = sheet_size(&doc);
        let v = View::fit(sw, sh, 800.0, 600.0);

        let mut split = SheetRenderer::with_threads(1);
        split.set_svg(&svg);
        let mut whole = SheetRenderer::with_threads(1);
        whole.tree = usvg::Tree::from_str(&svg, &whole.options).ok();
        let (a, b) = (
            split.render(v, 800.0, 600.0, 1.0).unwrap(),
            whole.render(v, 800.0, 600.0, 1.0).unwrap(),
        );
        let differ = a.rgba.iter().zip(&b.rgba);
        let worst = differ.map(|(a, b)| a.abs_diff(*b)).max();
        assert!(worst <= Some(2), "diferença máxima {worst:?}");

        // A mesma folha outra vez: os textos vêm todos da memória.
        let before = split.texts.clone();
        split.set_svg(&svg);
        assert!(before
            .iter()
            .zip(&split.texts)
            .all(|(a, b)| Arc::ptr_eq(a, b)));
    }
}
