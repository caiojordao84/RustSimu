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
use rustsimu_core::model::{SchematicDocument, GRID_MODULE_UNITS};
use rustsimu_core::wires::DEFAULT_WIRE_COLORS;

/// Zoom mínimo e máximo, em píxeis lógicos por unidade da folha.
const MIN_ZOOM: f32 = 0.2;
const MAX_ZOOM: f32 = 40.0;

/// Núcleos usados para desenhar uma imagem; mais do que isto pouco ganha e aquece.
const MAX_THREADS: usize = 4;

/// Zoom e deslocamento: `ecrã = mundo * zoom + pan`, em píxeis lógicos.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct View {
    pub zoom: f32,
    pub pan_x: f32,
    pub pan_y: f32,
}

impl Default for View {
    fn default() -> Self {
        Self {
            zoom: 1.0,
            pan_x: 0.0,
            pan_y: 0.0,
        }
    }
}

impl View {
    /// Folha inteira, centrada numa área `w` × `h`.
    pub fn fit(sheet_w: f32, sheet_h: f32, w: f32, h: f32) -> Self {
        Self::fit_area((0.0, 0.0, sheet_w, sheet_h), w, h)
    }

    /// Um retângulo `(x, y, largura, altura)` da folha, centrado numa área `w` × `h`.
    pub fn fit_area((x, y, aw, ah): (f32, f32, f32, f32), w: f32, h: f32) -> Self {
        let zoom = ((w / aw).min(h / ah) * 0.96).clamp(MIN_ZOOM, MAX_ZOOM);
        Self {
            zoom,
            pan_x: (w - aw * zoom) / 2.0 - x * zoom,
            pan_y: (h - ah * zoom) / 2.0 - y * zoom,
        }
    }

    pub fn to_world(&self, x: f32, y: f32) -> (f32, f32) {
        ((x - self.pan_x) / self.zoom, (y - self.pan_y) / self.zoom)
    }

    /// Muda o zoom mantendo parado o ponto do mundo que está em `(x, y)`.
    pub fn zoom_around(&mut self, new_zoom: f32, x: f32, y: f32) {
        let (wx, wy) = self.to_world(x, y);
        self.zoom = new_zoom.clamp(MIN_ZOOM, MAX_ZOOM);
        self.pan_x = x - wx * self.zoom;
        self.pan_y = y - wy * self.zoom;
    }

    pub fn pan_by(&mut self, dx: f32, dy: f32) {
        self.pan_x += dx;
        self.pan_y += dy;
    }
}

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

/// Retângulo `(x, y, largura, altura)` à volta das peças e dos fios, com margem para as
/// TAGs, sem sair da folha. `None` numa folha vazia.
pub fn drawing_area(doc: &SchematicDocument) -> Option<(f32, f32, f32, f32)> {
    const MARGIN: f32 = 12.0;
    let (sw, sh) = sheet_size(doc);
    let (x1, y1, x2, y2) = doc
        .items
        .iter()
        .map(rustsimu_core::transform::item_bounds)
        .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)))?;
    let left = (x1 as f32 - MARGIN).clamp(0.0, sw);
    let top = (y1 as f32 - MARGIN).clamp(0.0, sh);
    let right = (x2 as f32 + MARGIN).clamp(0.0, sw);
    let bottom = (y2 as f32 + MARGIN).clamp(0.0, sh);
    (right > left && bottom > top).then_some((left, top, right - left, bottom - top))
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
}

/// Exporta a folha para SVG.
pub fn export_sheet(doc: &SchematicDocument, look: Look) -> String {
    let wires = if look.plain_wires {
        WireInk::Plain
    } else {
        WireInk::Conductors {
            colors: DEFAULT_WIRE_COLORS,
            sheet: if look.dark { DARK_SHEET } else { 0xFFFFFF },
        }
    };
    let svg = export_to_svg(
        doc,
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
            svg.insert_str(at, &grid(sheet_size(doc), look.dark));
        }
    }
    svg
}

/// Quadrícula de um módulo, num só traço.
fn grid((w, h): (f32, f32), dark: bool) -> String {
    use std::fmt::Write;
    let module = GRID_MODULE_UNITS as usize;
    let (right, bottom) = (w * SVG_SCALE, h * SVG_SCALE);
    let mut d = String::new();
    for x in (module..w as usize).step_by(module) {
        let _ = write!(d, "M{} 0V{bottom:.0}", x as f32 * SVG_SCALE);
    }
    for y in (module..h as usize).step_by(module) {
        let _ = write!(d, "M0 {}H{right:.0}", y as f32 * SVG_SCALE);
    }
    let color = if dark { "#26282d" } else { "#ecebe6" };
    format!("<path d=\"{d}\" fill=\"none\" stroke=\"{color}\" stroke-width=\"1\"/>\n")
}

const DARK_SHEET: u32 = 0x1C1D21;
const DARK_PAPER: [f32; 3] = [0x1c as f32, 0x1d as f32, 0x21 as f32];
const LIGHT_INK: [f32; 3] = [0xd2 as f32, 0xcf as f32, 0xc8 as f32];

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

fn dark_color(rgb: [u8; 3]) -> [u8; 3] {
    let c = rgb.map(f32::from);
    let max = c.iter().copied().fold(0.0, f32::max);
    let min = c.iter().copied().fold(255.0, f32::min);
    let light = (max + min) / 510.0;
    let result = if max - min < 48.0 {
        std::array::from_fn(|i| LIGHT_INK[i] + (DARK_PAPER[i] - LIGHT_INK[i]) * light)
    } else {
        // Fundos claros ficam escuros; o resto fica com luz que chegue para se ler.
        // As mais escuras continuam mais escuras: a cor de um tubo diz a pressão.
        let target = if light > 0.8 {
            0.22
        } else {
            0.46 + 0.42 * light
        };
        // Afasta cada componente do meio na mesma proporção: a luz muda, o tom fica.
        let room = |l: f32| (1.0 - (2.0 * l - 1.0).abs()).max(0.01);
        let scale = room(target) / room(light);
        c.map(|v| target * 255.0 + (v - light * 255.0) * scale.min(1.0))
    };
    result.map(|v| v.round().clamp(0.0, 255.0) as u8)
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
