//! Módulo de Exportação Real (Folha → SVG / PNG / JPG / BMP / DXF / PDF / CAD).
//!
//! Implementa os requisitos de exportação vetorial e raster de alta resolução:
//! - **SVG**: Exporta folha ou seleção em SVG vetorial padrão, com Inter embutida, linecap/linejoin arredondados,
//!   arcos matematicamente exatos e elipses não facetadas.
//! - **PNG / JPG / BMP**: Renderização raster de impressão em 300 DPI (~3508 px para A4 paisagem) via `resvg`/`tiny-skia`.
//! - **DXF**: Exportação AutoCAD R12 ASCII vetorial (`LINE`, `CIRCLE`, `ARC`, `TEXT`) por camadas.
//! - **PDF**: PDF vetorial puro e multipágina via `svg2pdf` e `pdf-writer`, com texto selecionável e curvas perfeitas.
//! - **CAD**: Exportação byte-exata no formato CP-1252 original do CADe_SIMU 4.0.
//! - **Cajetín Estruturado**: Moldura de legenda dividida em células (Entidade, Data, Título, Autor, Arquivo, Folha)
//!   com truncamento inteligente anti-transbordamento.
//! - **Modo Monocromático / Alto Contraste**: Preto e cinza de alto contraste para impressão técnica.
//! - **Bornes Opcionais**: Supressão dos círculos vermelhos nos pinos para documentos limpos.

use crate::failure::Failure;
use std::fmt;
use std::io::Write;

use flate2::write::ZlibEncoder;
use flate2::Compression;
use pdf_writer::Finish;

use crate::model::{
    transform_offset, transform_offset_f32, CajetinStyle, GraphicLineStyle, PageFormat,
    ProjectPage, SchematicDocument, SchematicItem,
};
use crate::symbols::find_symbol_ref;

/// Escala base do SVG em pixels por unidade de mundo CADe_SIMU a 300 DPI.
/// 1 unidade CADe = 8.0 pixels.
/// 1 módulo do grid (6 unidades CADe) = 48.0 pixels (4.0 mm).
/// 1 meio módulo (3 unidades CADe) = 24.0 pixels (2.0 mm).
pub const SVG_SCALE: f32 = 8.0;

/// Fonte TrueType Inter embutida para renderização independente do sistema operacional.
pub static INTER_FONT_DATA: &[u8] = include_bytes!("../../../assets/fonts/Inter-Regular.ttf");

/// Cria opções padrão para o `resvg`/`usvg` configuradas com a fonte Inter embutida e fontes do sistema.
pub fn create_usvg_options() -> resvg::usvg::Options<'static> {
    let mut opt = resvg::usvg::Options::default();
    opt.fontdb_mut().load_system_fonts();
    opt.fontdb_mut().load_font_data(INTER_FONT_DATA.to_vec());
    opt.fontdb_mut().set_sans_serif_family("Inter");
    opt
}

/// Formatos de exportação suportados pelo CADe_SIMU / RustSimu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    Png,
    Jpg,
    Bmp,
    Svg,
    Dxf,
    Cad,
    Pdf,
}

impl ExportFormat {
    pub const ALL: [ExportFormat; 7] = [
        ExportFormat::Png,
        ExportFormat::Jpg,
        ExportFormat::Bmp,
        ExportFormat::Svg,
        ExportFormat::Dxf,
        ExportFormat::Cad,
        ExportFormat::Pdf,
    ];

    pub fn extension(&self) -> &'static str {
        match self {
            ExportFormat::Png => "png",
            ExportFormat::Jpg => "jpg",
            ExportFormat::Bmp => "bmp",
            ExportFormat::Svg => "svg",
            ExportFormat::Dxf => "dxf",
            ExportFormat::Cad => "cad",
            ExportFormat::Pdf => "pdf",
        }
    }

    pub fn filter_label(&self) -> &'static str {
        match self {
            ExportFormat::Png => "Imagem PNG 300 DPI (*.png)",
            ExportFormat::Jpg => "Imagem JPEG (*.jpg)",
            ExportFormat::Bmp => "Imagem Bitmap (*.bmp)",
            ExportFormat::Svg => "Gráfico Vetorial SVG (*.svg)",
            ExportFormat::Dxf => "Desenho AutoCAD DXF (*.dxf)",
            ExportFormat::Cad => "CADe_SIMU Original (*.cad)",
            ExportFormat::Pdf => "Documento PDF Vetorial (*.pdf)",
        }
    }
}

impl fmt::Display for ExportFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ExportFormat::Png => write!(f, "Imagem PNG (.png)"),
            ExportFormat::Jpg => write!(f, "Imagem JPEG (.jpg)"),
            ExportFormat::Bmp => write!(f, "Imagem Bitmap (.bmp)"),
            ExportFormat::Svg => write!(f, "Gráfico Vetorial (.svg)"),
            ExportFormat::Dxf => write!(f, "AutoCAD DXF (.dxf)"),
            ExportFormat::Cad => write!(f, "CADe_SIMU Original (.cad)"),
            ExportFormat::Pdf => write!(f, "Documento PDF (.pdf)"),
        }
    }
}

/// Escopo de abrangência da exportação.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportScope {
    /// Projeto completo (todas as páginas do projeto em um único arquivo PDF).
    Project,
    /// Página/folha única selecionada.
    Page,
    /// Apenas os elementos atualmente selecionados pelo usuário.
    Selection,
    /// Recorte automático apenas da região desenhada (`0x8111`, `0x00433d70`).
    DrawnRegion,
}

impl ExportScope {
    pub fn label(&self) -> &'static str {
        match self {
            ExportScope::Project => "Projeto Completo (todas as folhas)",
            ExportScope::Page => "Folha Atual / Selecionada",
            ExportScope::Selection => "Seleção de Elementos",
            ExportScope::DrawnRegion => "Região Desenhada (Recorte Automático)",
        }
    }

    /// Retorna os escopos válidos para um determinado formato de exportação.
    pub fn valid_scopes(format: ExportFormat, is_multipage: bool) -> Vec<ExportScope> {
        match format {
            ExportFormat::Cad => vec![ExportScope::Page],
            ExportFormat::Png | ExportFormat::Jpg | ExportFormat::Bmp | ExportFormat::Svg => {
                vec![
                    ExportScope::Page,
                    ExportScope::Selection,
                    ExportScope::DrawnRegion,
                ]
            }
            ExportFormat::Dxf => {
                vec![ExportScope::Page, ExportScope::Selection]
            }
            ExportFormat::Pdf => {
                if is_multipage {
                    vec![
                        ExportScope::Project,
                        ExportScope::Page,
                        ExportScope::Selection,
                    ]
                } else {
                    vec![ExportScope::Page, ExportScope::Selection]
                }
            }
        }
    }
}

impl fmt::Display for ExportScope {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.label())
    }
}

/// Com que cores se desenham os fios.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum WireInk {
    /// Pelo tipo do fio (exportações).
    #[default]
    ByType,
    /// Todos com a tinta do desenho; na simulação só os que têm tensão ganham cor.
    Plain,
    /// Cada fio com a cor do seu condutor, sobre uma folha da cor `sheet` (`0xRRGGBB`).
    /// Estes elementos levam a classe `fio`: a cor já é a final.
    Conductors {
        colors: crate::wires::WireColors,
        sheet: u32,
    },
}

/// Opções completas de exportação gráfica (SVG, PNG, PDF).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportOptions {
    /// Idioma dos rótulos da moldura. Os valores da folha são do projeto.
    pub language: crate::i18n::AppLanguage,
    /// Se true, inclui a moldura externa, réguas e carimbo de legenda (cajetín).
    pub include_cajetin: bool,
    /// Se true, desenha os círculos de bornes (#d32f2f) em cada terminal de conexão.
    /// Padrão é `false` para documentos de engenharia limpos sem ruído visual.
    pub show_terminals: bool,
    /// Se true, exporta em modo monocromático / alto contraste para impressão.
    pub monochrome: bool,
    /// Se true, desenha o estado da simulação: fios com tensão coloridos e mais grossos,
    /// contactos e aparelhos acionados, avarias a vermelho. Serve as interfaces que
    /// mostram a folha como imagem (a do telemóvel).
    pub simulation: bool,
    /// Cores dos fios.
    pub wires: WireInk,
}

impl Default for ExportOptions {
    fn default() -> Self {
        Self {
            language: Default::default(),
            include_cajetin: true,
            show_terminals: false,
            monochrome: false,
            simulation: false,
            wires: WireInk::ByType,
        }
    }
}

impl From<bool> for ExportOptions {
    fn from(include_cajetin: bool) -> Self {
        Self {
            language: Default::default(),
            include_cajetin,
            show_terminals: false,
            monochrome: false,
            simulation: false,
            wires: WireInk::ByType,
        }
    }
}

/// Uma exportação pedida na janela "Exportar": o que gravar e de que folha.
#[derive(Debug, Clone, Copy)]
pub struct ExportJob<'a> {
    pub pages: &'a [ProjectPage],
    /// A folha a exportar (no alcance `Project`, todas).
    pub page: usize,
    pub format: ExportFormat,
    pub scope: ExportScope,
    pub options: ExportOptions,
    /// Peças selecionadas, para o alcance `Selection`.
    pub selection: &'a [i32],
    /// Páginas da lista de peças no fim do PDF do projeto (ver [`parts_list_svgs_in`]).
    pub parts_pages: &'a [String],
}

impl<'a> ExportJob<'a> {
    /// A impressão: um PDF da folha `page` ou, com `whole` (ou uma folha só), do projeto
    /// com uma página por folha e as `parts_pages` no fim. Nunca mostra os bornes.
    pub fn print(
        pages: &'a [ProjectPage],
        page: usize,
        whole: bool,
        options: ExportOptions,
        parts_pages: &'a [String],
    ) -> Self {
        let whole = whole || pages.len() == 1;
        Self {
            pages,
            page,
            format: ExportFormat::Pdf,
            scope: if whole {
                ExportScope::Project
            } else {
                ExportScope::Page
            },
            options: ExportOptions {
                show_terminals: false,
                ..options
            },
            selection: &[],
            parts_pages: if whole { parts_pages } else { &[] },
        }
    }

    /// O conteúdo do ficheiro. A seleção vazia não se exporta.
    pub fn render(&self) -> Result<Vec<u8>, Failure> {
        let Some(page) = self
            .pages
            .get(self.page.min(self.pages.len().saturating_sub(1)))
        else {
            return Err(crate::failure!("O projeto não tem folhas."));
        };
        let doc = &page.doc;
        if self.scope == ExportScope::Selection && self.selection.is_empty() {
            return Err(crate::failure!(
                "Selecione um elemento antes de exportar a seleção."
            ));
        }
        let filter = (self.scope == ExportScope::Selection).then_some(self.selection);
        let mut options = self.options;
        let region = self.scope == ExportScope::DrawnRegion;
        if region {
            options.include_cajetin = false;
        }
        match self.format {
            ExportFormat::Cad => Ok(export_to_cad(doc, options.include_cajetin)),
            ExportFormat::Svg if region => {
                export_drawn_region_to_svg(doc, options).map(String::into_bytes)
            }
            ExportFormat::Svg => Ok(export_to_svg(doc, filter, options).into_bytes()),
            ExportFormat::Dxf => Ok(export_to_dxf(doc, filter, options)),
            ExportFormat::Png if region => export_drawn_region_to_png(doc, options, None),
            ExportFormat::Png => export_to_png(doc, filter, options, None),
            ExportFormat::Jpg => export_to_jpg(doc, filter, options, None),
            ExportFormat::Bmp if region => export_drawn_region_to_bmp(doc, options, None),
            ExportFormat::Bmp => export_to_bmp(doc, filter, options, None),
            ExportFormat::Pdf if self.scope == ExportScope::Project => {
                export_project_to_pdf_with(self.pages, self.parts_pages, options)
            }
            ExportFormat::Pdf => export_doc_to_pdf(doc, filter, options),
        }
    }

    /// Nome sugerido: o do projeto, com o da folha quando há várias, e a extensão.
    pub fn file_name(&self, lang: crate::i18n::AppLanguage, stem: &str) -> String {
        let ext = self.format.extension();
        let title = self
            .pages
            .get(self.page)
            .map(|p| p.name.as_str())
            .unwrap_or_default();
        let clean: String = title
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '_' || c == '-' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        let clean = clean.trim_matches('_');
        match self.scope {
            ExportScope::Project => lang.format("{}_completo.{}", &[&stem, &ext]),
            ExportScope::Selection => lang.format("{}_{}_selecao.{}", &[&stem, &clean, &ext]),
            ExportScope::DrawnRegion => lang.format("{}_{}_recorte.{}", &[&stem, &clean, &ext]),
            ExportScope::Page if self.pages.len() > 1 => format!("{stem}_{clean}.{ext}"),
            ExportScope::Page => format!("{stem}.{ext}"),
        }
    }
}

/// Páginas A4 deitadas com a lista de peças: TAG, descrição, quantidade, modelo, marca, preço e
/// subtotal, e o total na última. As linhas postas fora da lista não aparecem.
pub fn parts_list_svgs(rows: &[crate::parts::Row], currency: &str, title: &str) -> Vec<String> {
    parts_list_svgs_in(Default::default(), rows, currency, title)
}

pub fn parts_list_svgs_in(
    lang: crate::i18n::AppLanguage,
    rows: &[crate::parts::Row],
    currency: &str,
    title: &str,
) -> Vec<String> {
    use crate::parts::{format_money_in, total_cents};
    const W: f32 = 1123.0;
    const H: f32 = 794.0;
    const TOP: f32 = 118.0;
    const ROW_H: f32 = 22.0;
    const PER_PAGE: usize = 27;
    // (x, largura em caracteres, alinhado à direita)
    const COLS: [(f32, usize, bool); 7] = [
        (40.0, 16, false),
        (160.0, 52, false),
        (580.0, 5, true),
        (600.0, 22, false),
        (775.0, 16, false),
        (975.0, 14, true),
        (1083.0, 16, true),
    ];
    let rows: Vec<&crate::parts::Row> = rows.iter().filter(|r| !r.data.excluded).collect();
    let chunks: Vec<&[&crate::parts::Row]> = if rows.is_empty() {
        vec![&[]]
    } else {
        rows.chunks(PER_PAGE).collect()
    };
    let n = chunks.len();
    let cell = |x: f32, y: f32, s: &str, right: bool, bold: bool| {
        format!(
            "<text x=\"{x:.1}\" y=\"{y:.1}\" font-size=\"11\" font-family=\"Inter, Arial, DejaVu Sans, sans-serif\"{}{} fill=\"#111827\">{}</text>\n",
            if right { " text-anchor=\"end\"" } else { "" },
            if bold { " font-weight=\"bold\"" } else { "" },
            xml_escape(s)
        )
    };
    let all: Vec<crate::parts::Row> = rows.iter().map(|r| (*r).clone()).collect();
    chunks
        .iter()
        .enumerate()
        .map(|(page, chunk)| {
            let mut out = format!(
                "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {W} {H}\" width=\"297mm\" height=\"210mm\">\n<rect width=\"{W}\" height=\"{H}\" fill=\"#ffffff\"/>\n"
            );
            out.push_str(&format!(
                "<text x=\"40\" y=\"60\" font-size=\"20\" font-weight=\"bold\" font-family=\"Inter, Arial, DejaVu Sans, sans-serif\" fill=\"#111827\">{}</text>\n<text x=\"40\" y=\"82\" font-size=\"12\" font-family=\"Inter, Arial, DejaVu Sans, sans-serif\" fill=\"#4b5563\">{}</text>\n",
                lang.tr("Lista de peças"),xml_escape(title)
            ));
            out.push_str(&cell(W - 40.0, 60.0, &lang.format("Página {} / {}", &[&(page+1),&n]), true, false));
            let unit = if currency.trim().is_empty() {
                String::new()
            } else {
                format!(" ({})", currency.trim())
            };
            let headings = [
                "TAG".to_string(),
                lang.tr("Descrição").to_string(),
                lang.tr("Qtd.").to_string(),
                lang.tr("Modelo").to_string(),
                lang.tr("Marca").to_string(),
                format!("{}{unit}",lang.tr("Preço unitário")),
                format!("Subtotal{unit}"),
            ];
            for ((x, _, right), h) in COLS.iter().zip(&headings) {
                out.push_str(&cell(*x, TOP - 8.0, h, *right, true));
            }
            out.push_str(&format!(
                "<line x1=\"40\" y1=\"{TOP:.1}\" x2=\"{:.1}\" y2=\"{TOP:.1}\" stroke=\"#111827\" stroke-width=\"1.2\"/>\n",
                W - 40.0
            ));
            for (i, r) in chunk.iter().enumerate() {
                let y = TOP + ROW_H * (i as f32 + 1.0) - 7.0;
                let money = |c: Option<i64>| c.map(|c| format_money_in(lang, c, "")).unwrap_or_default();
                let values = [
                    r.tags_label(),
                    r.description.clone(),
                    r.quantity.to_string(),
                    r.data.model.clone(),
                    r.data.brand.clone(),
                    money(r.unit_cents),
                    money(r.subtotal_cents),
                ];
                for ((x, width, right), v) in COLS.iter().zip(&values) {
                    out.push_str(&cell(*x, y, &truncate_str(v, *width), *right, false));
                }
                let line_y = TOP + ROW_H * (i as f32 + 1.0);
                out.push_str(&format!(
                    "<line x1=\"40\" y1=\"{line_y:.1}\" x2=\"{:.1}\" y2=\"{line_y:.1}\" stroke=\"#d1d5db\" stroke-width=\"0.6\"/>\n",
                    W - 40.0
                ));
            }
            if page + 1 == n {
                let y = TOP + ROW_H * (chunk.len() as f32 + 1.0) + 10.0;
                out.push_str(&cell(COLS[5].0, y, "Total", true, true));
                out.push_str(&cell(
                    COLS[6].0,
                    y,
                    &format_money_in(lang, total_cents(&all), currency),
                    true,
                    true,
                ));
                let missing = crate::parts::missing_prices(&all);
                if missing > 0 {
                    out.push_str(&cell(
                        40.0,
                        y,
                        &lang.format("Linhas sem preço excluídas do total: {}", &[&missing]),
                        false,
                        false,
                    ));
                }
            }
            out.push_str("</svg>\n");
            out
        })
        .collect()
}

/// Escapa caracteres especiais XML/SVG.
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

/// Trunca strings longas adicionando reticências para proteger células do cajetín.
fn truncate_str(s: &str, max_chars: usize) -> String {
    if s.chars().count() <= max_chars {
        s.to_string()
    } else {
        let truncated: String = s.chars().take(max_chars.saturating_sub(3)).collect();
        format!("{truncated}...")
    }
}

/// Resolve a cor de traço hexadecimal de um item considerando modo monocromático e fallback padrão.
fn resolve_item_stroke_color(color: i32, monochrome: bool, default_hex: &str) -> String {
    if monochrome {
        "#000000".to_string()
    } else if color != 0 {
        let r_col = ((color >> 16) & 0xFF) as u8;
        let g_col = ((color >> 8) & 0xFF) as u8;
        let b_col = (color & 0xFF) as u8;
        format!("#{r_col:02x}{g_col:02x}{b_col:02x}")
    } else {
        default_hex.to_string()
    }
}

/// Retorna as dimensões da folha em unidades CADe_SIMU (`sheet_w`, `sheet_h`).
pub fn sheet_dimensions_cad(doc: &SchematicDocument) -> (f32, f32) {
    // O tamanho vem do formato; os campos personalizados só contam no formato personalizado.
    let (w_mm, h_mm) = match doc.settings.page_format() {
        PageFormat::A4Horizontal => (297.0, 210.0),
        other => other.dimensions_mm(doc.settings.custom_width_mm, doc.settings.custom_height_mm),
    };
    let w_cad = (w_mm * (330.0 / 297.0)).max(100.0);
    let h_cad = (h_mm * (330.0 / 297.0)).max(100.0);
    (w_cad, h_cad)
}

/// Retorna o retângulo envolvente `(min_x, min_y, max_x, max_y)` de todos os elementos desenhados no documento.
// RE: 0x00433d70 (`Exportar imagen` região desenhada `0x8111`)
pub fn drawn_region_bounds(doc: &SchematicDocument) -> Option<(f32, f32, f32, f32)> {
    if doc.items.is_empty() {
        return None;
    }
    let mut min_x = f32::MAX;
    let mut min_y = f32::MAX;
    let mut max_x = f32::MIN;
    let mut max_y = f32::MIN;
    for item in &doc.items {
        if item.is_wire() || item.is_graphic_object() {
            min_x = min_x.min(item.x1 as f32).min(item.x2 as f32);
            max_x = max_x.max(item.x1 as f32).max(item.x2 as f32);
            min_y = min_y.min(item.y1 as f32).min(item.y2 as f32);
            max_y = max_y.max(item.y1 as f32).max(item.y2 as f32);
        } else if item.tipo == 8 {
            let (bx1, by1, bx2, by2) = item.text_world_bounds();
            min_x = min_x.min(bx1 as f32);
            max_x = max_x.max(bx2 as f32);
            min_y = min_y.min(by1 as f32);
            max_y = max_y.max(by2 as f32);
        } else {
            min_x = min_x.min((item.x1 - 6) as f32);
            max_x = max_x.max((item.x1 + 12) as f32);
            min_y = min_y.min((item.y1 - 6) as f32);
            max_y = max_y.max((item.y1 + 12) as f32);
        }
    }
    Some((
        (min_x - 6.0).max(0.0),
        (min_y - 6.0).max(0.0),
        max_x + 6.0,
        max_y + 6.0,
    ))
}

/// Retângulo `[x0, y0, x1, y1]`, em unidades da folha, dos traços e textos que a folha desenha para
/// estes elementos, no estado em que estão.
fn drawn_extent(
    doc: &SchematicDocument,
    items: &[&SchematicItem],
    simulation: bool,
) -> Option<[f32; 4]> {
    use crate::scene::{Frame, Horizontal, PathStep, Shape, Size, Vector, Vertical};
    let (chosen, colors) = (
        std::collections::HashSet::new(),
        crate::wires::WireColors::default(),
    );
    let view = crate::sheet_view::SheetView {
        zoom: SVG_SCALE,
        pan: Vector::new(0.0, 0.0),
        sim_running: simulation,
        ..crate::sheet_view::SheetView::new(doc, &chosen, &colors)
    };
    let (w, h) = sheet_dimensions_cad(doc);
    let mut frame = Frame::new(Size::new(w * SVG_SCALE, h * SVG_SCALE));
    for item in items {
        view.draw_item(&mut frame, item);
    }
    let mut r = [f32::MAX, f32::MAX, f32::MIN, f32::MIN];
    let mut add = |x0: f32, y0: f32, x1: f32, y1: f32| {
        r = [r[0].min(x0), r[1].min(y0), r[2].max(x1), r[3].max(y1)];
    };
    // Entre `Save` e `Restore` as coordenadas são as das letras rodadas do próprio símbolo.
    let mut turned = 0;
    for shape in &frame.shapes {
        match shape {
            Shape::Save => turned += 1,
            Shape::Restore => turned -= 1,
            Shape::Stroke(path, _) if turned == 0 => {
                for step in &path.steps {
                    match *step {
                        PathStep::MoveTo(p) | PathStep::LineTo(p) => add(p.x, p.y, p.x, p.y),
                        PathStep::Arc { center, radius, .. } => add(
                            center.x - radius,
                            center.y - radius,
                            center.x + radius,
                            center.y + radius,
                        ),
                        PathStep::Close => {}
                    }
                }
            }
            Shape::Text(t) if turned == 0 && !t.content.is_empty() => {
                let width = t.content.chars().count() as f32 * t.size * 0.6;
                let x = match t.horizontal_alignment {
                    Horizontal::Left => t.position.x,
                    Horizontal::Center => t.position.x - width / 2.0,
                    Horizontal::Right => t.position.x - width,
                };
                let y = match t.vertical_alignment {
                    Vertical::Top => t.position.y,
                    Vertical::Center => t.position.y - 0.6 * t.size,
                    Vertical::Bottom => t.position.y - 1.2 * t.size,
                };
                add(x, y, x + width, y + 1.2 * t.size);
            }
            _ => {}
        }
    }
    (r[0] <= r[2]).then(|| r.map(|v| v / SVG_SCALE))
}

/// Calcula centro, raios e ângulos (em graus) de um arco gráfico (`tipo == 10`).
pub fn graphic_arc_params(item: &SchematicItem) -> (f32, f32, f32, f32, f32, f32) {
    let cx = (item.x1 + item.x2) as f32 * 0.5;
    let cy = (item.y1 + item.y2) as f32 * 0.5;
    let rx = ((item.x2 - item.x1).abs() as f32 * 0.5).max(1.5);
    let ry = ((item.y2 - item.y1).abs() as f32 * 0.5).max(1.5);
    let start_deg = item.aux_coords[0] as f32;
    let sweep_deg = if item.aux_coords[1] == 0 {
        90.0
    } else {
        item.aux_coords[1] as f32
    };
    (cx, cy, rx, ry, start_deg, sweep_deg)
}

fn svg_graphic_stroke_attrs(item: &SchematicItem, stroke_col: &str) -> String {
    let w = item.graphic_stroke_width();
    let dash = match item.graphic_line_style() {
        GraphicLineStyle::Solid => "",
        GraphicLineStyle::Dash => r#" stroke-dasharray="6,4""#,
        GraphicLineStyle::Dot => r#" stroke-dasharray="2,3""#,
        GraphicLineStyle::DashDot => r#" stroke-dasharray="8,3,2,3""#,
    };
    format!(r#"stroke="{stroke_col}" stroke-width="{w:.2}" stroke-linecap="round"{dash}"#)
}

fn svg_graphic_fill_attrs(item: &SchematicItem, opts: &ExportOptions, stroke_col: &str) -> String {
    if !item.graphic_has_fill() {
        return r#"fill="none""#.to_string();
    }
    let fill_col = if item.color != 0 || opts.monochrome {
        stroke_col
    } else {
        "#2563eb"
    };
    let opacity = if matches!(item.tipo, 4 | 5) {
        "0.35"
    } else {
        "0.12"
    };
    format!(r#"fill="{fill_col}" fill-opacity="{opacity}""#)
}

fn emit_svg_vector_graphic(
    out: &mut String,
    item: &SchematicItem,
    scale: f32,
    opts: &ExportOptions,
) {
    match item.tipo {
        1 => {
            let ax = item.x1 as f32 * scale;
            let ay = item.y1 as f32 * scale;
            let bx = item.x2 as f32 * scale;
            let by = item.y2 as f32 * scale;
            let stroke_col = resolve_item_stroke_color(item.color, opts.monochrome, "#1b2230");
            let stroke_attrs = svg_graphic_stroke_attrs(item, &stroke_col);
            out.push_str(&format!(
                r###"  <line x1="{ax:.1}" y1="{ay:.1}" x2="{bx:.1}" y2="{by:.1}" {stroke_attrs}/>"###
            ));
            out.push('\n');
        }
        2 | 4 => {
            let min_x = item.x1.min(item.x2) as f32 * scale;
            let min_y = item.y1.min(item.y2) as f32 * scale;
            let w = (item.x2 - item.x1).abs().max(2) as f32 * scale;
            let h = (item.y2 - item.y1).abs().max(2) as f32 * scale;
            let stroke_col = resolve_item_stroke_color(item.color, opts.monochrome, "#1b2230");
            let stroke_attrs = svg_graphic_stroke_attrs(item, &stroke_col);
            let fill_attrs = svg_graphic_fill_attrs(item, opts, &stroke_col);
            let rx_attr = if item.graphic_rounded_corners() {
                let r = (4.0 * scale).min(w * 0.25).min(h * 0.25);
                format!(r#" rx="{r:.1}""#)
            } else {
                String::new()
            };
            out.push_str(&format!(
                r###"  <rect x="{min_x:.1}" y="{min_y:.1}" width="{w:.1}" height="{h:.1}"{rx_attr} {stroke_attrs} {fill_attrs}/>"###
            ));
            out.push('\n');
        }
        3 | 5 => {
            let cx = ((item.x1 + item.x2) as f32 * 0.5) * scale;
            let cy = ((item.y1 + item.y2) as f32 * 0.5) * scale;
            let rx = ((item.x2 - item.x1).abs() as f32 * 0.5).max(2.0) * scale;
            let ry = ((item.y2 - item.y1).abs() as f32 * 0.5).max(2.0) * scale;
            let stroke_col = resolve_item_stroke_color(item.color, opts.monochrome, "#1b2230");
            let stroke_attrs = svg_graphic_stroke_attrs(item, &stroke_col);
            let fill_attrs = svg_graphic_fill_attrs(item, opts, &stroke_col);
            if (rx - ry).abs() < 0.05 {
                out.push_str(&format!(
                    r###"  <circle cx="{cx:.1}" cy="{cy:.1}" r="{rx:.1}" {stroke_attrs} {fill_attrs}/>"###
                ));
            } else {
                out.push_str(&format!(
                    r###"  <ellipse cx="{cx:.1}" cy="{cy:.1}" rx="{rx:.1}" ry="{ry:.1}" {stroke_attrs} {fill_attrs}/>"###
                ));
            }
            out.push('\n');
        }
        10 => {
            let (cx, cy, rx, ry, start_deg, sweep_deg) = graphic_arc_params(item);
            let stroke_col = resolve_item_stroke_color(item.color, opts.monochrome, "#1b2230");
            let stroke_attrs = svg_graphic_stroke_attrs(item, &stroke_col);
            if sweep_deg.abs() >= 360.0 {
                let scx = cx * scale;
                let scy = cy * scale;
                let srx = rx * scale;
                let sry = ry * scale;
                out.push_str(&format!(
                    r###"  <ellipse cx="{scx:.1}" cy="{scy:.1}" rx="{srx:.1}" ry="{sry:.1}" {stroke_attrs} fill="none"/>"###
                ));
            } else {
                let start_rad = start_deg.to_radians();
                let end_rad = (start_deg + sweep_deg).to_radians();
                let sx = (cx + rx * start_rad.cos()) * scale;
                let sy = (cy - ry * start_rad.sin()) * scale;
                let ex = (cx + rx * end_rad.cos()) * scale;
                let ey = (cy - ry * end_rad.sin()) * scale;
                let rad_x = rx * scale;
                let rad_y = ry * scale;
                let large_arc = if sweep_deg.abs() > 180.0 { 1 } else { 0 };
                let sweep_flag = if sweep_deg >= 0.0 { 0 } else { 1 };
                out.push_str(&format!(
                    r###"  <path d="M {sx:.2} {sy:.2} A {rad_x:.2} {rad_y:.2} 0 {large_arc} {sweep_flag} {ex:.2} {ey:.2}" {stroke_attrs} fill="none"/>"###
                ));
            }
            out.push('\n');
        }
        9 => {
            let bx = item.x1.min(item.x2) as f32 * scale;
            let by = item.y1.min(item.y2) as f32 * scale;
            let bw = ((item.x2 - item.x1).abs().max(12) as f32) * scale;
            let bh = ((item.y2 - item.y1).abs().max(12) as f32) * scale;
            if let Some(data_uri) = image_data_uri_for_svg(&item.trailing_str) {
                out.push_str(&format!(
                    r###"  <image x="{bx:.1}" y="{by:.1}" width="{bw:.1}" height="{bh:.1}" href="{data_uri}" preserveAspectRatio="none"/>"###
                ));
                out.push('\n');
            } else {
                let stroke_col = resolve_item_stroke_color(item.color, opts.monochrome, "#64748b");
                out.push_str(&format!(
                    r###"  <rect x="{bx:.1}" y="{by:.1}" width="{bw:.1}" height="{bh:.1}" fill="#f1f5f9" stroke="{stroke_col}" stroke-width="1.0" stroke-dasharray="4,3"/>"###
                ));
                out.push('\n');
                let label = std::path::Path::new(&item.trailing_str)
                    .file_name()
                    .and_then(|n| n.to_str())
                    .filter(|s| !s.is_empty())
                    .unwrap_or("Imagem");
                let font_sz = (2.6 * scale).clamp(7.5, 12.0);
                let tx = bx + bw * 0.5;
                let ty = by + bh * 0.5 + font_sz * 0.35;
                out.push_str(&format!(
                    r###"  <text x="{tx:.1}" y="{ty:.1}" text-anchor="middle" font-size="{font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{stroke_col}">[IMG: {}]</text>"###,
                    xml_escape(&truncate_str(label, 24))
                ));
                out.push('\n');
            }
        }
        _ => {}
    }
}

fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = chunk[0] as usize;
        let b1 = if chunk.len() > 1 {
            chunk[1] as usize
        } else {
            0
        };
        let b2 = if chunk.len() > 2 {
            chunk[2] as usize
        } else {
            0
        };
        let n = (b0 << 16) | (b1 << 8) | b2;
        out.push(TABLE[(n >> 18) & 0x3F] as char);
        out.push(TABLE[(n >> 12) & 0x3F] as char);
        out.push(if chunk.len() > 1 {
            TABLE[(n >> 6) & 0x3F] as char
        } else {
            '='
        });
        out.push(if chunk.len() > 2 {
            TABLE[n & 0x3F] as char
        } else {
            '='
        });
    }
    out
}

fn image_data_uri_for_svg(path_str: &str) -> Option<String> {
    let trimmed = path_str.trim();
    if trimmed.is_empty() {
        return None;
    }
    if trimmed.starts_with("data:image/") {
        return Some(trimmed.to_string());
    }
    let path = std::path::Path::new(trimmed);
    let bytes = std::fs::read(path).ok()?;
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "png" => Some(format!("data:image/png;base64,{}", encode_base64(&bytes))),
        "jpg" | "jpeg" => Some(format!("data:image/jpeg;base64,{}", encode_base64(&bytes))),
        "svg" => Some(format!(
            "data:image/svg+xml;base64,{}",
            encode_base64(&bytes)
        )),
        _ => {
            // Decodifica BMP ou outros formatos raster e re-codifica em PNG embutível em SVG
            let dyn_img = image::load_from_memory(&bytes).ok()?;
            let mut png_buf = std::io::Cursor::new(Vec::new());
            dyn_img
                .write_to(&mut png_buf, image::ImageFormat::Png)
                .ok()?;
            Some(format!(
                "data:image/png;base64,{}",
                encode_base64(png_buf.get_ref())
            ))
        }
    }
}

fn emit_svg_text_lines(
    out: &mut String,
    px: f32,
    first_baseline: f32,
    font_sz: f32,
    fill: &str,
    is_bold: bool,
    content: &str,
) {
    let mut lines = content.split('\n');
    let first = lines.next().unwrap_or("");
    let line_step = font_sz * 1.32;
    let weight_attr = if is_bold { r#" font-weight="700""# } else { "" };
    if content.contains('\n') {
        out.push_str(&format!(
            r###"  <text x="{px:.1}" y="{first_baseline:.1}" font-size="{font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif"{weight_attr} fill="{fill}">{}"###,
            xml_escape(first.trim_end_matches('\r'))
        ));
        for line in lines {
            out.push_str(&format!(
                r###"<tspan x="{px:.1}" dy="{line_step:.1}">{}</tspan>"###,
                xml_escape(line.trim_end_matches('\r'))
            ));
        }
        out.push_str("</text>\n");
    } else {
        out.push_str(&format!(
            r###"  <text x="{px:.1}" y="{first_baseline:.1}" font-size="{font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif"{weight_attr} fill="{fill}">{}</text>"###,
            xml_escape(first.trim_end_matches('\r'))
        ));
        out.push('\n');
    }
}

/// Renderiza primitivas vetoriais de um símbolo SVG interno (QET ou gerado pelo cade2svg)
/// aplicando rigorosamente as transformações de `canvas_view.rs`.
#[allow(clippy::too_many_arguments)]
fn render_svg_symbol_to_svg(
    out: &mut String,
    origin_x: i32,
    origin_y: i32,
    orientation: i32,
    svg_path: &str,
    stroke_color: &str,
    stroke_width: f32,
    fill_active: Option<&str>,
    monochrome: bool,
    target_span: f32,
    scale: f32,
) -> bool {
    let Some(parsed) = crate::svg_symbol::get_parsed_svg(svg_path) else {
        return false;
    };
    if parsed.shapes.is_empty() {
        return false;
    }

    let ox = origin_x as f32;
    let oy = origin_y as f32;

    let resolve_fill = |fill_mode: crate::svg_symbol::SvgFill| -> Option<String> {
        match fill_mode {
            crate::svg_symbol::SvgFill::Solid => Some(stroke_color.to_string()),
            crate::svg_symbol::SvgFill::White => Some(fill_active.unwrap_or("#ffffff").to_string()),
            crate::svg_symbol::SvgFill::Tint => Some(fill_active.unwrap_or("#f1f5f9").to_string()),
            crate::svg_symbol::SvgFill::None => {
                if parsed.is_qet_native {
                    None
                } else {
                    fill_active.map(|s| s.to_string())
                }
            }
        }
    };

    for (shape, pen) in parsed.shapes_with_pens() {
        // Traço e cor desta forma, como na folha.
        let stroke_color = if pen.alert && !monochrome {
            "#d32f2f"
        } else {
            stroke_color
        };
        let stroke_width = stroke_width * pen.width;
        let resolve_fill = |fill_mode| match fill_mode {
            crate::svg_symbol::SvgFill::Solid => Some(stroke_color.to_string()),
            other => resolve_fill(other),
        };
        match shape {
            crate::svg_symbol::SvgShape::Line {
                x1,
                y1,
                x2,
                y2,
                dashed,
            } => {
                let (lx1, ly1) = parsed.map_point(*x1, *y1, target_span);
                let (lx2, ly2) = parsed.map_point(*x2, *y2, target_span);
                let (rx1, ry1) = transform_offset_f32(lx1, ly1, orientation);
                let (rx2, ry2) = transform_offset_f32(lx2, ly2, orientation);
                let ax = (ox + rx1) * scale;
                let ay = (oy + ry1) * scale;
                let bx = (ox + rx2) * scale;
                let by = (oy + ry2) * scale;
                let dash_attr = if *dashed {
                    " stroke-dasharray=\"4,3\""
                } else {
                    ""
                };
                out.push_str(&format!(
                    r###"  <line x1="{ax:.2}" y1="{ay:.2}" x2="{bx:.2}" y2="{by:.2}" stroke="{stroke_color}" stroke-width="{stroke_width:.2}"{dash_attr}/>"###
                ));
                out.push('\n');
            }
            crate::svg_symbol::SvgShape::Polyline { points } => {
                if points.len() < 2 {
                    continue;
                }
                let pts: Vec<String> = points
                    .iter()
                    .map(|&(px, py)| {
                        let (lx, ly) = parsed.map_point(px, py, target_span);
                        let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                        format!("{:.2},{:.2}", (ox + rx) * scale, (oy + ry) * scale)
                    })
                    .collect();
                out.push_str(&format!(
                    r###"  <polyline points="{}" stroke="{stroke_color}" stroke-width="{stroke_width:.2}" fill="none"/>"###,
                    pts.join(" ")
                ));
                out.push('\n');
            }
            crate::svg_symbol::SvgShape::Polygon { points, fill } => {
                if points.is_empty() {
                    continue;
                }
                let pts: Vec<String> = points
                    .iter()
                    .map(|&(px, py)| {
                        let (lx, ly) = parsed.map_point(px, py, target_span);
                        let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                        format!("{:.2},{:.2}", (ox + rx) * scale, (oy + ry) * scale)
                    })
                    .collect();
                let fill_attr = match resolve_fill(*fill) {
                    Some(col) => format!(" fill=\"{col}\""),
                    None => " fill=\"none\"".to_string(),
                };
                out.push_str(&format!(
                    r###"  <polygon points="{}" stroke="{stroke_color}" stroke-width="{stroke_width:.2}"{fill_attr}/>"###,
                    pts.join(" ")
                ));
                out.push('\n');
            }
            crate::svg_symbol::SvgShape::Circle {
                cx,
                cy,
                r,
                is_terminal,
                fill,
            } => {
                if *is_terminal {
                    continue;
                }
                let (lx, ly) = parsed.map_point(*cx, *cy, target_span);
                let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                let center_x = (ox + rx) * scale;
                let center_y = (oy + ry) * scale;
                let rad = *r * parsed.length_scale(target_span) * scale;
                let rad = rad.max(1.2);
                let fill_attr = match resolve_fill(*fill) {
                    Some(col) => format!(" fill=\"{col}\""),
                    None => " fill=\"none\"".to_string(),
                };
                out.push_str(&format!(
                    r###"  <circle cx="{center_x:.2}" cy="{center_y:.2}" r="{rad:.2}" stroke="{stroke_color}" stroke-width="{stroke_width:.2}"{fill_attr}/>"###
                ));
                out.push('\n');
            }
            crate::svg_symbol::SvgShape::Ellipse {
                cx,
                cy,
                rx,
                ry,
                fill,
            } => {
                let (lx, ly) = parsed.map_point(*cx, *cy, target_span);
                let (rot_x, rot_y) = transform_offset_f32(lx, ly, orientation);
                let sc_cx = (ox + rot_x) * scale;
                let sc_cy = (oy + rot_y) * scale;

                let scale_factor = parsed.length_scale(target_span) * scale;

                let (m_rx, m_ry) = if orientation.rem_euclid(2) == 1 {
                    (*ry * scale_factor, *rx * scale_factor)
                } else {
                    (*rx * scale_factor, *ry * scale_factor)
                };

                let fill_attr = match resolve_fill(*fill) {
                    Some(col) => format!(" fill=\"{col}\""),
                    None => " fill=\"none\"".to_string(),
                };
                out.push_str(&format!(
                    r###"  <ellipse cx="{sc_cx:.2}" cy="{sc_cy:.2}" rx="{m_rx:.2}" ry="{m_ry:.2}" stroke="{stroke_color}" stroke-width="{stroke_width:.2}"{fill_attr}/>"###
                ));
                out.push('\n');
            }
            crate::svg_symbol::SvgShape::Rect {
                x,
                y,
                w,
                h,
                dashed,
                fill,
            } => {
                let corners = [
                    parsed.map_point(*x, *y, target_span),
                    parsed.map_point(*x + *w, *y, target_span),
                    parsed.map_point(*x + *w, *y + *h, target_span),
                    parsed.map_point(*x, *y + *h, target_span),
                ];
                let pts: Vec<String> = corners
                    .iter()
                    .map(|&(lx, ly)| {
                        let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                        format!("{:.2},{:.2}", (ox + rx) * scale, (oy + ry) * scale)
                    })
                    .collect();
                let fill_attr = match resolve_fill(*fill) {
                    Some(col) => format!(" fill=\"{col}\""),
                    None => " fill=\"none\"".to_string(),
                };
                let dash_attr = if *dashed {
                    " stroke-dasharray=\"3,2\""
                } else {
                    ""
                };
                out.push_str(&format!(
                    r###"  <polygon points="{}" stroke="{stroke_color}" stroke-width="{stroke_width:.2}"{fill_attr}{dash_attr}/>"###,
                    pts.join(" ")
                ));
                out.push('\n');
            }
            crate::svg_symbol::SvgShape::Text {
                x,
                y,
                text,
                size,
                rotation,
                exata,
            } => {
                let (lx, ly) = parsed.map_point(*x, *y, target_span);
                let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                let raw_pos_x = (ox + rx) * scale;
                let raw_pos_y = (oy + ry) * scale;
                let (font_size, offset_y) = if *exata {
                    let fs = size * parsed.scale_factor() * scale;
                    (fs, -fs * 0.78)
                } else if parsed.is_qet_native {
                    let fs = (size * 1.15 * scale).clamp(6.0, 22.0);
                    (fs, -fs * 0.82)
                } else if parsed.is_cade_svg {
                    let fs = (size * 0.25 * scale).clamp(8.0, 16.0);
                    (fs, 0.0)
                } else {
                    let fs = (size * parsed.scale_factor() * scale).clamp(5.0, 16.0);
                    (fs, -fs * 0.82)
                };

                if orientation.rem_euclid(8) != 0 && !parsed.is_qet_native {
                    let ((x, y), angle) = crate::labels::symbol_text(
                        (raw_pos_x, raw_pos_y),
                        offset_y,
                        font_size,
                        text.chars().count(),
                        *rotation,
                        orientation,
                    );
                    out.push_str(&format!(
                        r###"  <text transform="translate({x:.2}, {y:.2}) rotate({angle:.1})" y="{:.2}" text-anchor="middle" font-size="{font_size:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{stroke_color}">{}</text>"###,
                        font_size * 0.36,
                        xml_escape(text)
                    ));
                    out.push('\n');
                    continue;
                }

                let total_rot_deg = match orientation.rem_euclid(4) {
                    1 => *rotation + 90.0,
                    2 => *rotation + 180.0,
                    3 => *rotation + 270.0,
                    _ => *rotation,
                };

                let baseline_offset = font_size * 0.78;
                if total_rot_deg.abs() > 0.1 {
                    out.push_str(&format!(
                        r###"  <text transform="translate({raw_pos_x:.2}, {raw_pos_y:.2}) rotate({total_rot_deg:.1})" y="{:.2}" font-size="{font_size:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{stroke_color}">{}</text>"###,
                        offset_y + baseline_offset,
                        xml_escape(text)
                    ));
                } else {
                    out.push_str(&format!(
                        r###"  <text x="{raw_pos_x:.2}" y="{:.2}" font-size="{font_size:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{stroke_color}">{}</text>"###,
                        raw_pos_y + offset_y + baseline_offset,
                        xml_escape(text)
                    ));
                }
                out.push('\n');
            }
        }
    }

    true
}

/// Renderiza primitivas vetoriais nativas do CADe_SIMU C++ (`idle_cmds`)
/// aplicando rigorosamente as transformações de `canvas_view.rs`.
#[allow(clippy::too_many_arguments)]
fn render_symbol_primitives_to_svg(
    out: &mut String,
    origin_x: i32,
    origin_y: i32,
    orientation: i32,
    cmds: &[&str],
    stroke_color: &str,
    fill_active: Option<&str>,
    stroke_width: f32,
    scale: f32,
) {
    let ox = origin_x as f32;
    let oy = origin_y as f32;

    for &cmd in cmds {
        let Some(prim) = crate::symbols::parse_vector_cmd(cmd) else {
            continue;
        };
        match prim {
            crate::symbols::VectorPrimitive::Line { x1, y1, x2, y2 } => {
                let (rx1, ry1) =
                    transform_offset_f32(x1 as f32 / 5.0, y1 as f32 / 5.0, orientation);
                let (rx2, ry2) =
                    transform_offset_f32(x2 as f32 / 5.0, y2 as f32 / 5.0, orientation);
                let ax = (ox + rx1) * scale;
                let ay = (oy + ry1) * scale;
                let bx = (ox + rx2) * scale;
                let by = (oy + ry2) * scale;
                out.push_str(&format!(
                    r###"  <line x1="{ax:.2}" y1="{ay:.2}" x2="{bx:.2}" y2="{by:.2}" stroke="{stroke_color}" stroke-width="{stroke_width:.1}"/>"###
                ));
                out.push('\n');
            }
            crate::symbols::VectorPrimitive::Ellipse { x1, y1, x2, y2 } => {
                let cx = (x1 + x2) as f32 / 10.0;
                let cy = (y1 + y2) as f32 / 10.0;
                let rx = ((x2 - x1).abs() as f32 / 10.0).max(0.05);
                let ry = ((y2 - y1).abs() as f32 / 10.0).max(0.05);
                let (rot_cx, rot_cy) = transform_offset_f32(cx, cy, orientation);
                let (r_rx, r_ry) = if orientation.rem_euclid(2) == 1 {
                    (ry, rx)
                } else {
                    (rx, ry)
                };
                let center_x = (ox + rot_cx) * scale;
                let center_y = (oy + rot_cy) * scale;
                let rad_x = r_rx * scale;
                let rad_y = r_ry * scale;
                let fill_attr = match fill_active {
                    Some(col) => format!(" fill=\"{col}\""),
                    None => " fill=\"none\"".to_string(),
                };
                out.push_str(&format!(
                    r###"  <ellipse cx="{center_x:.2}" cy="{center_y:.2}" rx="{rad_x:.2}" ry="{rad_y:.2}" stroke="{stroke_color}" stroke-width="{stroke_width:.1}"{fill_attr}/>"###
                ));
                out.push('\n');
            }
            crate::symbols::VectorPrimitive::Arc {
                x1,
                y1,
                x2,
                y2,
                x3,
                y3,
                x4,
                y4,
            } => {
                let geom =
                    crate::symbols::VectorPrimitive::arc_geometry(x1, y1, x2, y2, x3, y3, x4, y4);
                let (rot_sx, rot_sy) =
                    transform_offset_f32(geom.start_x, geom.start_y, orientation);
                let (rot_ex, rot_ey) = transform_offset_f32(geom.end_x, geom.end_y, orientation);
                let (r_rx, r_ry) = if orientation.rem_euclid(2) == 1 {
                    (geom.ry, geom.rx)
                } else {
                    (geom.rx, geom.ry)
                };
                let sx = (ox + rot_sx) * scale;
                let sy = (oy + rot_sy) * scale;
                let ex = (ox + rot_ex) * scale;
                let ey = (oy + rot_ey) * scale;
                let rad_x = r_rx * scale;
                let rad_y = r_ry * scale;
                let large_arc_flag = if geom.large_arc { 1 } else { 0 };
                let sweep_flag = if orientation.rem_euclid(8) >= 4 { 1 } else { 0 };
                out.push_str(&format!(
                    r###"  <path d="M {sx:.2} {sy:.2} A {rad_x:.2} {rad_y:.2} 0 {large_arc_flag} {sweep_flag} {ex:.2} {ey:.2}" stroke="{stroke_color}" stroke-width="{stroke_width:.1}" fill="none"/>"###
                ));
                out.push('\n');
            }
            crate::symbols::VectorPrimitive::Polygon { pts } => {
                let pts_str: Vec<String> = pts
                    .iter()
                    .map(|&(px, py)| {
                        let (rx, ry) =
                            transform_offset_f32(px as f32 / 5.0, py as f32 / 5.0, orientation);
                        format!("{:.2},{:.2}", (ox + rx) * scale, (oy + ry) * scale)
                    })
                    .collect();
                let fill_attr = match fill_active {
                    Some(col) => format!(" fill=\"{col}\""),
                    None => " fill=\"none\"".to_string(),
                };
                out.push_str(&format!(
                    r###"  <polygon points="{}" stroke="{stroke_color}" stroke-width="{stroke_width:.1}"{fill_attr}/>"###,
                    pts_str.join(" ")
                ));
                out.push('\n');
            }
            crate::symbols::VectorPrimitive::Text { x, y, text } => {
                let font_size = (crate::labels::COMMAND_TEXT * scale).clamp(8.0, 16.0);
                let (cx, cy) = crate::labels::command_text(x, y, text.chars().count(), orientation);
                let pos_x = (ox + cx) * scale;
                let baseline_y = (oy + cy) * scale + font_size * 0.36;
                out.push_str(&format!(
                    r###"  <text x="{pos_x:.2}" y="{baseline_y:.2}" text-anchor="middle" font-size="{font_size:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{stroke_color}">{}</text>"###,
                    xml_escape(&text)
                ));
                out.push('\n');
            }
        }
    }
}

/// Cor e espessura de um fio com tensão na simulação; `None` se está sem tensão.
/// As cores são as dos condutores por omissão (`wires::DEFAULT_WIRE_COLORS`).
fn sim_wire_paint(potential: crate::model::Potential) -> Option<(String, f32)> {
    use crate::model::Potential;
    let c = crate::wires::DEFAULT_WIRE_COLORS;
    let rgb = match potential {
        Potential::None => return None,
        Potential::ShortCircuit => return Some(("#d32f2f".to_string(), 3.2)),
        Potential::L1 => c.l1,
        Potential::L2 => c.l2,
        Potential::L3 => c.l3,
        Potential::N => c.n,
        Potential::PE => c.pe,
        Potential::DcPos => c.dc_pos,
        Potential::DcNeg => c.dc_neg,
    };
    Some((crate::wires::hex(rgb), 2.8))
}

/// Condutor que a tensão de um fio indica.
fn live_conductor(potential: crate::model::Potential) -> Option<crate::wires::Conductor> {
    use crate::model::Potential;
    use crate::wires::Conductor;
    match potential {
        Potential::None | Potential::ShortCircuit => None,
        Potential::L1 => Some(Conductor::L1),
        Potential::L2 => Some(Conductor::L2),
        Potential::L3 => Some(Conductor::L3),
        Potential::N => Some(Conductor::N),
        Potential::PE => Some(Conductor::PE),
        Potential::DcPos => Some(Conductor::DcPos),
        Potential::DcNeg => Some(Conductor::DcNeg),
    }
}

/// Fios e nós com as cores dos condutores, pelas mesmas regras da folha do computador: a
/// cor própria do fio, senão a da sua linha; a terra às riscas; contorno se se confunde
/// com a folha. Na simulação, com tensão é mais grosso e brilha; sem tensão fica esbatido.
fn conductor_wires_svg(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    simulation: bool,
    colors: &crate::wires::WireColors,
    sheet: u32,
    scale: f32,
) -> String {
    use crate::wires::{self, Conductor};
    use std::fmt::Write;
    let roles = wires::roles(&doc.items);
    // Os contornos ficam por baixo de todos os fios, para não cortarem os vizinhos.
    let (mut under, mut over) = (String::new(), String::new());
    for item in &doc.items {
        let wire = item.is_wire() && !item.is_tube() && !item.is_hose_trunk();
        if !(wire || item.is_junction()) || items_filter.is_some_and(|f| !f.contains(&item.id)) {
            continue;
        }
        let potential = doc.sim_potential(item.id);
        let live = live_conductor(potential).filter(|_| simulation);
        let short = simulation && potential == crate::model::Potential::ShortCircuit;
        let role = wires::role_of(item, &roles).or(live);
        let color = match role {
            _ if short => 0xD32F2F,
            _ if item.color != 0 => item.color as u32 & 0xFF_FFFF,
            Some(role) => colors.get(role),
            None if wires::luminance(sheet) < 0.2 => 0xD2CFC8,
            None => 0x1B2230,
        };
        let dim = if simulation && wire && live.is_none() && !short {
            " opacity=\"0.45\""
        } else {
            ""
        };
        let halo = wires::halo_for(color, sheet);
        let hex = wires::hex(color);
        let (x, y) = (item.x1 as f32 * scale, item.y1 as f32 * scale);
        if !wire {
            let r = 0.9 * scale;
            if let Some(halo) = halo {
                let (halo, r) = (wires::hex(halo), r + 0.7);
                let _ = writeln!(
                    under,
                    r#"  <circle class="fio" cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{halo}"/>"#
                );
            }
            let _ = writeln!(
                over,
                r#"  <circle class="fio" cx="{x:.1}" cy="{y:.1}" r="{r:.1}" fill="{hex}"/>"#
            );
            continue;
        }
        // Mais grossos do que nas exportações: num ecrã pequeno um traço fino perde a cor.
        // Na proporção da espessura escolhida; a de um projeto novo (1,8 px) dá estes valores.
        let k = wires::base_width(doc.settings.line_thickness, item.extra_int1) / 1.8;
        let width = k * if live.is_some() || short { 3.8 } else { 2.6 };
        let (x2, y2) = (item.x2 as f32 * scale, item.y2 as f32 * scale);
        let line = |out: &mut String, color: &str, width: f32, more: &str| {
            let _ = writeln!(
                out,
                r#"  <line class="fio" x1="{x:.1}" y1="{y:.1}" x2="{x2:.1}" y2="{y2:.1}" stroke="{color}" stroke-width="{width:.1}"{more}/>"#
            );
        };
        if short || live.is_some_and(|l| l != Conductor::PE) {
            let more = " stroke-linecap=\"round\" opacity=\"0.28\"";
            // Um fio que se confunde com a folha brilha com a cor do contorno.
            let glow = wires::hex(halo.unwrap_or(color));
            line(&mut under, &glow, width + 5.0, more);
        }
        if let Some(halo) = halo {
            let halo = wires::hex(halo);
            // Discreto, para não desbotar a cor do fio.
            let opacity = if dim.is_empty() { 0.55 } else { 0.25 };
            let more = format!(" stroke-linecap=\"round\" opacity=\"{opacity}\"");
            line(&mut under, &halo, width + 1.4, &more);
        }
        line(&mut over, &hex, width, dim);
        if role == Some(Conductor::PE) && item.color == 0 && !short {
            let stripe = wires::hex(colors.pe_stripe);
            let more = format!(" stroke-dasharray=\"8 8\"{dim}");
            line(&mut over, &stripe, width, &more);
        }
    }
    under + &over
}

/// Peça acionada na simulação, pelas mesmas regras da folha do computador.
fn sim_item_active(item: &SchematicItem, st: &crate::model::ItemSimState) -> bool {
    let motor = matches!(item.tipo, 1000..=1012)
        && (st.motor_dir != 0 || st.motor_mode != crate::model::MotorMode::Off);
    st.active
        || st.manual_latched
        || motor
        || (matches!(item.tipo, 7500..=7600) && st.sensor_triggered)
}

/// Traço de uma peça durante a simulação: avaria a vermelho, lâmpada acesa na sua cor,
/// peça acionada a verde. `None` fora da simulação ou em repouso.
fn sim_item_stroke(
    item: &SchematicItem,
    st: &crate::model::ItemSimState,
    opts: &ExportOptions,
) -> Option<String> {
    if !opts.simulation || opts.monochrome {
        return None;
    }
    // Num fusível, o vermelho fica só no polo fundido.
    if st.fault && crate::sim::fused_poles(item.tipo) == 0 {
        return Some("#d32f2f".to_string());
    }
    if !sim_item_active(item, st) || crate::symbols::state_in_drawing(item.tipo) {
        return None;
    }
    let hex = if item.is_lamp_or_signaling() {
        lamp_hex(item.color)
    } else {
        "#16a34a"
    };
    Some(hex.to_string())
}

/// Cor de uma lâmpada acesa, conforme a cor das propriedades.
fn lamp_hex(color: i32) -> &'static str {
    match color {
        2 => "#e5484d",
        3 => "#e0a23f",
        4 => "#2563eb",
        5 => "#e07a3f",
        0 => "#94a3b8",
        _ => "#16a34a",
    }
}

/// Gera uma representação SVG pura a partir de um `SchematicDocument`.
///
/// - `items_filter`: Se `Some(ids)`, exporta apenas os itens com esses IDs (modo Seleção)
///   com bounding box ajustado sem cortar rótulos. Se `None`, exporta a folha inteira.
/// - `options`: Configurações de cajetín, exibição de bornes e modo monocromático.
pub fn export_to_svg(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: impl Into<ExportOptions>,
) -> String {
    let opts = options.into();
    let scale = SVG_SCALE;

    // Folha A4 padrão em escala CADe (330 x 233.35) preservando rigorosamente a razão de aspecto √2 (~1.4142):
    let (sheet_w, sheet_h) = sheet_dimensions_cad(doc);

    let is_selection = items_filter.is_some();
    let (view_x, view_y, view_w, view_h) = if let Some(filter) = items_filter {
        let sel_items: Vec<&SchematicItem> = doc
            .items
            .iter()
            .filter(|i| filter.contains(&i.id))
            .collect();

        if sel_items.is_empty() {
            (0.0, 0.0, sheet_w * scale, sheet_h * scale)
        } else {
            let mut min_x = f32::MAX;
            let mut min_y = f32::MAX;
            let mut max_x = f32::MIN;
            let mut max_y = f32::MIN;

            for item in &sel_items {
                if item.is_wire() {
                    min_x = min_x.min(item.x1 as f32).min(item.x2 as f32);
                    max_x = max_x.max(item.x1 as f32).max(item.x2 as f32);
                    min_y = min_y.min(item.y1 as f32).min(item.y2 as f32);
                    max_y = max_y.max(item.y1 as f32).max(item.y2 as f32);
                } else if let Some(qet_type) = item.symbol_id_or_slug() {
                    let active_key = format!("{qet_type}_active");
                    let effective_key = if item.symbol_state == Some('1')
                        && crate::svg_symbol::get_parsed_svg(&active_key).is_some()
                    {
                        active_key.as_str()
                    } else {
                        qet_type
                    };
                    if let Some(parsed) = crate::svg_symbol::get_parsed_svg(effective_key) {
                        let (vx, vy, vw, vh) = parsed.view_box;
                        let s = parsed.scale_factor();
                        let (p1x, p1y) = transform_offset_f32(vx * s, vy * s, item.orientation);
                        let (p2x, p2y) =
                            transform_offset_f32((vx + vw) * s, (vy + vh) * s, item.orientation);
                        min_x = min_x.min(item.x1 as f32 + p1x.min(p2x));
                        max_x = max_x.max(item.x1 as f32 + p1x.max(p2x));
                        min_y = min_y.min(item.y1 as f32 + p1y.min(p2y));
                        max_y = max_y.max(item.y1 as f32 + p1y.max(p2y));
                    } else {
                        min_x = min_x.min(item.x1 as f32 - 4.0);
                        max_x = max_x.max(item.x1 as f32 + 10.0);
                        min_y = min_y.min(item.y1 as f32 - 4.0);
                        max_y = max_y.max(item.y1 as f32 + 10.0);
                    }
                } else if let Some(sym) = find_symbol_ref(item.tipo) {
                    let (bx1, by1, bx2, by2) = (
                        sym.bounds.0 / 5,
                        sym.bounds.1 / 5,
                        sym.bounds.2 / 5,
                        sym.bounds.3 / 5,
                    );
                    let (p1x, p1y) = transform_offset(bx1, by1, item.orientation);
                    let (p2x, p2y) = transform_offset(bx2, by2, item.orientation);
                    min_x = min_x.min((item.x1 + p1x.min(p2x)) as f32);
                    max_x = max_x.max((item.x1 + p1x.max(p2x)) as f32);
                    min_y = min_y.min((item.y1 + p1y.min(p2y)) as f32);
                    max_y = max_y.max((item.y1 + p1y.max(p2y)) as f32);

                    // Inclui posições de pinos e rótulos de bornes
                    for (idx, lbl, (wx, wy)) in sym.world_pins(item) {
                        min_x = min_x.min(wx as f32);
                        max_x = max_x.max(wx as f32);
                        min_y = min_y.min(wy as f32);
                        max_y = max_y.max(wy as f32);
                        if doc.settings.show_pin_numbers_flag()
                            && item.pin_visibility.get(idx).copied().unwrap_or(1) == 1
                        {
                            let (lx, ly) = crate::labels::pin_label(sym, item, idx, &lbl)
                                .top_left(lbl.chars().count(), 2.4);
                            min_x = min_x.min(lx - 1.0);
                            max_x = max_x.max(lx + 4.0);
                            min_y = min_y.min(ly - 1.0);
                            max_y = max_y.max(ly + 3.0);
                        }
                    }
                } else if item.is_graphic_object() {
                    min_x = min_x.min(item.x1.min(item.x2) as f32 - 2.0);
                    max_x = max_x.max(item.x1.max(item.x2) as f32 + 2.0);
                    min_y = min_y.min(item.y1.min(item.y2) as f32 - 2.0);
                    max_y = max_y.max(item.y1.max(item.y2) as f32 + 2.0);
                } else if item.tipo == 8 {
                    let (b_min_x, b_min_y, b_max_x, b_max_y) = item.text_world_bounds();
                    min_x = min_x.min(b_min_x as f32);
                    max_x = max_x.max(b_max_x as f32);
                    min_y = min_y.min(b_min_y as f32);
                    max_y = max_y.max(b_max_y as f32);
                } else {
                    min_x = min_x.min(item.x1 as f32 - 2.0);
                    max_x = max_x.max(item.x1 as f32 + 10.0);
                    min_y = min_y.min(item.y1 as f32 - 2.0);
                    max_y = max_y.max(item.y1 as f32 + 10.0);
                }

                // O valor, que a exportação escreve também na simulação, quando a folha mostra o estado.
                if doc.settings.show_values_flag()
                    && item.show_value == 1
                    && !item.value.is_empty()
                    && find_symbol_ref(item.tipo).is_some()
                {
                    let (at, text) = crate::labels::value(item);
                    let chars = text.chars().count();
                    let (x, y) = at.top_left(chars, 2.7);
                    min_x = min_x.min(x);
                    max_x = max_x.max(x + chars as f32 * 2.7 * 0.6);
                    min_y = min_y.min(y);
                    max_y = max_y.max(y + 2.7 * 1.2);
                }

                // Inclui tag do componente no bounding box para evitar corte
                if doc.settings.show_tags_flag() && item.show_tag == 1 && !item.tag.is_empty() {
                    let (tx, ty) =
                        crate::labels::tag(item, &item.tag).top_left(item.tag.chars().count(), 3.0);
                    let tag_width =
                        item.tag.chars().count() as f32 * crate::symbols::TAG_CHAR_WIDTH;
                    min_x = min_x.min(tx - 1.0);
                    max_x = max_x.max(tx + tag_width + 1.0);
                    min_y = min_y.min(ty - 1.0);
                    max_y = max_y.max(ty + 4.0);
                }
            }

            // O que se desenha pode passar da caixa da peça: uma haste avançada, um valor comprido.
            if let Some([x0, y0, x1, y1]) = drawn_extent(doc, &sel_items, opts.simulation) {
                min_x = min_x.min(x0);
                min_y = min_y.min(y0);
                max_x = max_x.max(x1);
                max_y = max_y.max(y1);
            }

            let pad = 6.0;
            let vx = (min_x - pad).max(0.0) * scale;
            let vy = (min_y - pad).max(0.0) * scale;
            let vw = (max_x - min_x + pad * 2.0).max(30.0) * scale;
            let vh = (max_y - min_y + pad * 2.0).max(25.0) * scale;
            (vx, vy, vw, vh)
        }
    } else {
        (0.0, 0.0, sheet_w * scale, sheet_h * scale)
    };

    let px_w = view_w.round();
    let px_h = view_h.round();

    let mut out = String::with_capacity(32_768);
    out.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    out.push_str(&format!(
        r###"<svg xmlns="http://www.w3.org/2000/svg" width="{px_w:.0}" height="{px_h:.0}" viewBox="{view_x:.1} {view_y:.1} {view_w:.1} {view_h:.1}">"###
    ));
    out.push('\n');

    // Definições de estilo e fontes
    out.push_str(
        r###"  <defs>
    <style>
      text { font-family: 'Inter', Arial, 'DejaVu Sans', sans-serif; }
    </style>
  </defs>
"###,
    );

    // Fundo do papel (personalizável quando não monocromático)
    let paper_bg = if !opts.monochrome {
        doc.settings
            .sheet_bg_color
            .map(|c| {
                let r = ((c >> 16) & 0xFF) as u8;
                let g = ((c >> 8) & 0xFF) as u8;
                let b = (c & 0xFF) as u8;
                format!("#{r:02x}{g:02x}{b:02x}")
            })
            .unwrap_or_else(|| "#ffffff".to_string())
    } else {
        "#ffffff".to_string()
    };
    out.push_str(&format!(
        r###"  <rect x="{view_x:.1}" y="{view_y:.1}" width="{view_w:.1}" height="{view_h:.1}" fill="{paper_bg}"/>"###
    ));
    out.push('\n');

    // Moldura e Cajetín (apenas se página completa e cajetin ativado)
    if !is_selection && opts.include_cajetin {
        let border_stroke_w = 1.5;
        let border_col = if opts.monochrome {
            "#000000"
        } else {
            "#1b2230"
        };
        let guide_text_col = if opts.monochrome {
            "#475569"
        } else {
            "#5c6675"
        };

        // Moldura externa da folha
        let outer_w = sheet_w * scale;
        let outer_h = sheet_h * scale;
        out.push_str(&format!(
            r###"  <rect x="0" y="0" width="{outer_w:.1}" height="{outer_h:.1}" fill="none" stroke="{border_col}" stroke-width="{border_stroke_w}"/>"###
        ));
        out.push('\n');

        // Moldura interna da folha
        let inner_x = 6.0 * scale;
        let inner_y = 6.0 * scale;
        let inner_w = (sheet_w - 12.0) * scale;
        let inner_h = (sheet_h - 12.0) * scale;
        out.push_str(&format!(
            r###"  <rect x="{inner_x:.1}" y="{inner_y:.1}" width="{inner_w:.1}" height="{inner_h:.1}" fill="none" stroke="{border_col}" stroke-width="{border_stroke_w}"/>"###
        ));
        out.push('\n');

        // Referências numéricas de colunas dinâmicas (1..cols)
        let grid_cols = doc.settings.effective_grid_cols();
        let grid_rows = doc.settings.effective_grid_rows();
        let font_label_sz = (3.2 * scale).clamp(8.0, 14.0);
        let label_baseline_offset = font_label_sz * 0.78;
        for col in 0..grid_cols {
            let cx = (6.0 + (col as f32 + 0.5) * ((sheet_w - 12.0) / grid_cols as f32)) * scale;
            let y_top = 1.2 * scale + label_baseline_offset;
            let y_bot = (sheet_h - 4.5) * scale + label_baseline_offset;
            out.push_str(&format!(
                r###"  <text x="{cx:.1}" y="{y_top:.1}" text-anchor="middle" font-size="{font_label_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{guide_text_col}">{}</text>"###,
                col + 1
            ));
            out.push('\n');
            out.push_str(&format!(
                r###"  <text x="{cx:.1}" y="{y_bot:.1}" text-anchor="middle" font-size="{font_label_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{guide_text_col}">{}</text>"###,
                col + 1
            ));
            out.push('\n');
        }

        // Referências alfabéticas de linhas dinâmicas (A..rows)
        for row in 0..grid_rows {
            let ch = char::from(b'A' + row as u8);
            let ry = (6.0 + (row as f32 + 0.5) * ((sheet_h - 12.0) / grid_rows as f32)) * scale
                + label_baseline_offset;
            out.push_str(&format!(
                r###"  <text x="{:.1}" y="{ry:.1}" text-anchor="middle" font-size="{font_label_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{guide_text_col}">{}</text>"###,
                1.8 * scale,
                ch
            ));
            out.push('\n');
            out.push_str(&format!(
                r###"  <text x="{:.1}" y="{ry:.1}" text-anchor="middle" font-size="{font_label_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{guide_text_col}">{}</text>"###,
                (sheet_w - 4.5) * scale,
                ch
            ));
            out.push('\n');
        }

        let caj_style = doc.settings.cajetin_style();
        let caj_w = if caj_style == CajetinStyle::Cajetin2 {
            (sheet_w - 12.0).max(115.0)
        } else {
            115.0
        };
        let caj_h = if caj_style == CajetinStyle::Cajetin2 {
            24.0
        } else {
            22.0
        };
        let caj_x = sheet_w - caj_w - 6.0;
        let caj_y = sheet_h - caj_h - 6.0;
        let cp_x = caj_x * scale;
        let cp_y = caj_y * scale;
        let cs_w = caj_w * scale;
        let cs_h = caj_h * scale;

        let caj_bg = if opts.monochrome {
            "#ffffff"
        } else {
            "#f8fafc"
        };
        let div_line = if opts.monochrome {
            "#94a3b8"
        } else {
            "#cbd5e1"
        };

        let tb = &doc.title_block;
        let lbl_col = if opts.monochrome {
            "#475569"
        } else {
            "#64748b"
        };
        let val_col = if opts.monochrome {
            "#000000"
        } else {
            "#0f172a"
        };
        let lbl_font_sz = (1.8 * scale).clamp(5.0, 9.0);
        let val_font_sz = (2.6 * scale).clamp(7.0, 12.0);

        if caj_style == CajetinStyle::Cajetin1 {
            // Bloco de legenda compacto (Cajetín 1) no canto inferior direito
            out.push_str(&format!(
                r###"  <rect x="{cp_x:.1}" y="{cp_y:.1}" width="{cs_w:.1}" height="{cs_h:.1}" fill="{caj_bg}" stroke="{border_col}" stroke-width="{border_stroke_w}"/>"###
            ));
            out.push('\n');

            // Divisórias horizontais (y = 7.0 e y = 14.0)
            let line_y1 = (caj_y + 7.0) * scale;
            let line_y2 = (caj_y + 14.0) * scale;
            out.push_str(&format!(
                r###"  <line x1="{cp_x:.1}" y1="{line_y1:.1}" x2="{:.1}" y2="{line_y1:.1}" stroke="{div_line}" stroke-width="1.0"/>"###,
                cp_x + cs_w
            ));
            out.push('\n');
            out.push_str(&format!(
                r###"  <line x1="{cp_x:.1}" y1="{line_y2:.1}" x2="{:.1}" y2="{line_y2:.1}" stroke="{div_line}" stroke-width="1.0"/>"###,
                cp_x + cs_w
            ));
            out.push('\n');

            // Divisória vertical Linha 1 (x = 75.0: Entidade | Data)
            let col_x1 = (caj_x + 75.0) * scale;
            out.push_str(&format!(
                r###"  <line x1="{col_x1:.1}" y1="{cp_y:.1}" x2="{col_x1:.1}" y2="{line_y1:.1}" stroke="{div_line}" stroke-width="1.0"/>"###
            ));
            out.push('\n');

            // Divisórias verticais Linha 3 (x = 45.0 e x = 90.0: Desenhado por | Arquivo | Folha)
            let col_x2 = (caj_x + 45.0) * scale;
            let col_x3 = (caj_x + 90.0) * scale;
            out.push_str(&format!(
                r###"  <line x1="{col_x2:.1}" y1="{line_y2:.1}" x2="{col_x2:.1}" y2="{:.1}" stroke="{div_line}" stroke-width="1.0"/>"###,
                cp_y + cs_h
            ));
            out.push('\n');
            out.push_str(&format!(
                r###"  <line x1="{col_x3:.1}" y1="{line_y2:.1}" x2="{col_x3:.1}" y2="{:.1}" stroke="{div_line}" stroke-width="1.0"/>"###,
                cp_y + cs_h
            ));
            out.push('\n');

            let c1_x = (caj_x + 2.0) * scale;
            let c1_y = (caj_y + 2.0) * scale + lbl_font_sz * 0.78;
            let c1_val_y = (caj_y + 4.8) * scale + val_font_sz * 0.78;
            out.push_str(&format!(
                r###"  <text x="{c1_x:.1}" y="{c1_y:.1}" font-size="{lbl_font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{lbl_col}">{}</text>"###, opts.language.tr("Entidade:")
            ));
            out.push('\n');
            out.push_str(&format!(
                r###"  <text x="{c1_x:.1}" y="{c1_val_y:.1}" font-size="{val_font_sz:.1}" font-weight="bold" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{val_col}">{}</text>"###,
                xml_escape(&truncate_str(&tb.entity, 35))
            ));
            out.push('\n');

            let c2_x = (caj_x + 77.0) * scale;
            out.push_str(&format!(
                r###"  <text x="{c2_x:.1}" y="{c1_y:.1}" font-size="{lbl_font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{lbl_col}">{}</text>"###, opts.language.tr("DATA")
            ));
            out.push('\n');
            out.push_str(&format!(
                r###"  <text x="{c2_x:.1}" y="{c1_val_y:.1}" font-size="{val_font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{val_col}">{}</text>"###,
                xml_escape(&truncate_str(&tb.drawn_date, 16))
            ));
            out.push('\n');

            let c3_y = (caj_y + 8.8) * scale + lbl_font_sz * 0.78;
            let c3_val_y = (caj_y + 11.8) * scale + val_font_sz * 0.78;
            let full_title = if tb.subtitle.is_empty() {
                tb.title.clone()
            } else {
                format!("{} — {}", tb.title, tb.subtitle)
            };
            let title_font_sz = (2.9 * scale).clamp(8.0, 13.5);
            out.push_str(&format!(
                r###"  <text x="{c1_x:.1}" y="{c3_y:.1}" font-size="{lbl_font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{lbl_col}">{}</text>"###, opts.language.tr("TÍTULO DO PROJETO")
            ));
            out.push('\n');
            out.push_str(&format!(
                r###"  <text x="{c1_x:.1}" y="{c3_val_y:.1}" font-size="{title_font_sz:.1}" font-weight="bold" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{val_col}">{}</text>"###,
                xml_escape(&truncate_str(&full_title, 55))
            ));
            out.push('\n');

            let c4_y = (caj_y + 15.6) * scale + lbl_font_sz * 0.78;
            let c4_val_y = (caj_y + 18.8) * scale + val_font_sz * 0.78;
            out.push_str(&format!(
                r###"  <text x="{c1_x:.1}" y="{c4_y:.1}" font-size="{lbl_font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{lbl_col}">{}</text>"###, opts.language.tr("DESENHADO POR")
            ));
            out.push('\n');
            out.push_str(&format!(
                r###"  <text x="{c1_x:.1}" y="{c4_val_y:.1}" font-size="{val_font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{val_col}">{}</text>"###,
                xml_escape(&truncate_str(&tb.drawn_by, 22))
            ));
            out.push('\n');

            let c5_x = (caj_x + 47.0) * scale;
            out.push_str(&format!(
                r###"  <text x="{c5_x:.1}" y="{c4_y:.1}" font-size="{lbl_font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{lbl_col}">{}</text>"###, opts.language.tr("ARQUIVO")
            ));
            out.push('\n');
            out.push_str(&format!(
                r###"  <text x="{c5_x:.1}" y="{c4_val_y:.1}" font-size="{val_font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{val_col}">{}</text>"###,
                xml_escape(&truncate_str(&tb.file_ref, 22))
            ));
            out.push('\n');

            let c6_x = (caj_x + 92.0) * scale;
            out.push_str(&format!(
                r###"  <text x="{c6_x:.1}" y="{c4_y:.1}" font-size="{lbl_font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{lbl_col}">{}</text>"###, opts.language.tr("FOLHA")
            ));
            out.push('\n');
            out.push_str(&format!(
                r###"  <text x="{c6_x:.1}" y="{c4_val_y:.1}" font-size="{val_font_sz:.1}" font-weight="bold" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{val_col}">{}</text>"###,
                xml_escape(&truncate_str(&tb.sheet, 10))
            ));
            out.push('\n');
        } else if caj_style == CajetinStyle::Cajetin2 {
            // Cajetín 2 estendido cobrindo toda a largura útil inferior com os 10 campos ISO
            out.push_str(&format!(
                r###"  <rect x="{cp_x:.1}" y="{cp_y:.1}" width="{cs_w:.1}" height="{cs_h:.1}" fill="{caj_bg}" stroke="{border_col}" stroke-width="{border_stroke_w}"/>"###
            ));
            out.push('\n');
            let row_mid = (caj_y + 12.0) * scale;
            out.push_str(&format!(
                r###"  <line x1="{cp_x:.1}" y1="{row_mid:.1}" x2="{:.1}" y2="{row_mid:.1}" stroke="{div_line}" stroke-width="1.0"/>"###,
                cp_x + cs_w
            ));
            out.push('\n');
            for frac in [0.22_f32, 0.44, 0.74, 0.88] {
                let lx = (caj_x + caj_w * frac) * scale;
                out.push_str(&format!(
                    r###"  <line x1="{lx:.1}" y1="{cp_y:.1}" x2="{lx:.1}" y2="{:.1}" stroke="{div_line}" stroke-width="1.0"/>"###,
                    cp_y + cs_h
                ));
                out.push('\n');
            }
            let r1_lbl = (caj_y + 2.5) * scale + lbl_font_sz * 0.78;
            let r1_val = (caj_y + 6.5) * scale + val_font_sz * 0.78;
            let r2_lbl = (caj_y + 14.5) * scale + lbl_font_sz * 0.78;
            let r2_val = (caj_y + 18.5) * scale + val_font_sz * 0.78;
            let cells = [
                (
                    0.015_f32,
                    r1_lbl,
                    r1_val,
                    "Desenhado:",
                    tb.drawn_by.as_str(),
                ),
                (0.235, r1_lbl, r1_val, "Data Des.:", tb.drawn_date.as_str()),
                (0.455, r1_lbl, r1_val, "Título:", tb.title.as_str()),
                (0.755, r1_lbl, r1_val, "Entidade:", tb.entity.as_str()),
                (0.895, r1_lbl, r1_val, "Folha:", tb.sheet.as_str()),
                (0.015, r2_lbl, r2_val, "Verificado:", tb.checked_by.as_str()),
                (
                    0.235,
                    r2_lbl,
                    r2_val,
                    "Data Verif.:",
                    tb.checked_date.as_str(),
                ),
                (0.455, r2_lbl, r2_val, "Subtítulo:", tb.subtitle.as_str()),
                (0.755, r2_lbl, r2_val, "Arquivo:", tb.file_ref.as_str()),
                (0.895, r2_lbl, r2_val, "Assinatura:", tb.signature.as_str()),
            ];
            for (fx, ly, vy, lbl, val) in cells {
                let lbl = opts.language.tr(lbl);
                let tx = (caj_x + caj_w * fx) * scale;
                out.push_str(&format!(
                    r###"  <text x="{tx:.1}" y="{ly:.1}" font-size="{lbl_font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{lbl_col}">{lbl}</text>"###
                ));
                out.push('\n');
                out.push_str(&format!(
                    r###"  <text x="{tx:.1}" y="{vy:.1}" font-size="{val_font_sz:.1}" font-weight="bold" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{val_col}">{}</text>"###,
                    xml_escape(&truncate_str(val, 24))
                ));
                out.push('\n');
            }
        }
    }

    // Grupo com pontas e junções arredondadas para todos os elementos gráficos
    out.push_str("  <g stroke-linecap=\"round\" stroke-linejoin=\"round\">\n");

    // 0. Objetos vetoriais e imagens de fundo sempre abaixo de cabos e elementos
    for item in &doc.items {
        if let Some(filter) = items_filter {
            if !filter.contains(&item.id) {
                continue;
            }
        }
        if item.is_graphic_object() {
            emit_svg_vector_graphic(&mut out, item, scale, &opts);
        }
    }

    let sim_has_pneu = !doc.sim.fluids.sem_pecas();

    let conductors = match opts.wires {
        WireInk::Conductors { colors, sheet } if !opts.monochrome => Some((colors, sheet)),
        _ => None,
    };
    if let Some((colors, sheet)) = &conductors {
        out.push_str(&conductor_wires_svg(
            doc,
            items_filter,
            opts.simulation,
            colors,
            *sheet,
            scale,
        ));
    }
    // 1. Cabos (fios)
    for item in &doc.items {
        if let Some(filter) = items_filter {
            if !filter.contains(&item.id) {
                continue;
            }
        }
        if !item.is_wire() || (conductors.is_some() && !item.is_tube() && !item.is_hose_trunk()) {
            continue;
        }

        let ax = item.x1 as f32 * scale;
        let ay = item.y1 as f32 * scale;
        let bx = item.x2 as f32 * scale;
        let by = item.y2 as f32 * scale;

        let live = opts
            .simulation
            .then(|| sim_wire_paint(doc.sim_potential(item.id)))
            .flatten();
        // A espessura escolhida para o fio ou para o projeto, como no ecrã.
        let width = crate::wires::base_width(doc.settings.line_thickness, item.extra_int1);
        let (stroke_color, stroke_w) = if opts.monochrome {
            ("#000000".to_string(), 1.4)
        } else if let Some(paint) = live.filter(|_| !item.is_tube()) {
            paint
        } else if let Some(reading) = sim_has_pneu
            .then(|| doc.sim.tube_reading(item.id))
            .flatten()
            .filter(|_| item.is_tube())
        {
            use crate::pneu::pressao::{hex, pintura, Pintura};
            match pintura(reading) {
                Pintura::Erro => ("#d32f2f".to_string(), 3.0),
                Pintura::Cor(c, w) => (hex(c), w),
                Pintura::Normal if item.is_oil_tube() => ("#7a4a12".to_string(), 1.6),
                Pintura::Normal => ("#1b2230".to_string(), 1.6),
            }
        } else if opts.wires == WireInk::Plain {
            ("#1b2230".to_string(), width)
        } else if sim_has_pneu && item.tipo == 4003 {
            match doc.sim_potential(item.id) {
                crate::model::Potential::DcPos | crate::model::Potential::L1 => {
                    ("#e60000".to_string(), 2.4)
                }
                crate::model::Potential::DcNeg | crate::model::Potential::N => {
                    ("#1461d1".to_string(), 2.2)
                }
                _ => ("#64748b".to_string(), 1.4),
            }
        } else if item.color != 0 {
            let r_col = ((item.color >> 16) & 0xFF) as u8;
            let g_col = ((item.color >> 8) & 0xFF) as u8;
            let b_col = (item.color & 0xFF) as u8;
            (format!("#{r_col:02x}{g_col:02x}{b_col:02x}"), width)
        } else {
            let col = match item.tipo {
                30..=39 => "#1b2230",
                40..=49 => "#15803d",
                50..=59 => "#2563eb",
                60..=69 => "#b45309",
                70..=79 => "#b91c1c",
                80..=89 => "#0284c7",
                4003 => "#b91c1c",
                4004 => "#2563eb",
                4005 if item.is_oil_tube() => "#7a4a12",
                _ => "#1b2230",
            };
            (col.to_string(), width)
        };

        out.push_str(&format!(
            r###"  <line x1="{ax:.1}" y1="{ay:.1}" x2="{bx:.1}" y2="{by:.1}" stroke="{stroke_color}" stroke-width="{stroke_w:.1}"/>"###
        ));
        out.push('\n');
    }

    // 2. Junções (nós de conexão elétrica)
    for item in &doc.items {
        if let Some(filter) = items_filter {
            if !filter.contains(&item.id) {
                continue;
            }
        }
        if item.is_junction() && conductors.is_none() {
            let cx = item.x1 as f32 * scale;
            let cy = item.y1 as f32 * scale;
            let r = 0.9 * scale;
            let dot_col = if opts.monochrome {
                "#000000".to_string()
            } else if opts.wires == WireInk::Plain {
                "#1b2230".to_string()
            } else if item.color != 0 {
                let r_col = ((item.color >> 16) & 0xFF) as u8;
                let g_col = ((item.color >> 8) & 0xFF) as u8;
                let b_col = (item.color & 0xFF) as u8;
                format!("#{r_col:02x}{g_col:02x}{b_col:02x}")
            } else {
                match item.tipo {
                    4000 | 4018 => "#8c2e1f".to_string(),
                    4009 | 4019 => "#1461d1".to_string(),
                    4002 | 4010 => "#1f9e33".to_string(),
                    4003..=4008 => "#8c2e1f".to_string(),
                    _ => "#1b2230".to_string(),
                }
            };
            out.push_str(&format!(
                r###"  <circle cx="{cx:.1}" cy="{cy:.1}" r="{r:.1}" fill="{dot_col}"/>"###
            ));
            out.push('\n');
        }
    }

    // 3. Símbolos e Componentes
    for item in &doc.items {
        if let Some(filter) = items_filter {
            if !filter.contains(&item.id) {
                continue;
            }
        }
        if item.is_wire() || item.is_graphic_object() {
            continue;
        }

        // Texto em linha ou Campo de texto gráfico (tipo == 8)
        if item.tipo == 8 {
            let world_h = item.text_world_height();
            let font_sz = (world_h * scale).clamp(7.0, 120.0);
            let text_col = resolve_item_stroke_color(item.color, opts.monochrome, "#0f141c");
            let is_bold = item.text_is_bold();
            let (local_w, local_h) = item.text_local_size();
            let ox = if item.subvariant == 1 {
                item.x1.min(item.x2) as f32 * scale
            } else {
                item.x1 as f32 * scale
            };
            let oy = if item.subvariant == 1 {
                item.y1.min(item.y2) as f32 * scale
            } else {
                item.y1 as f32 * scale
            };
            let rot_deg = item.orientation.rem_euclid(4) * 90;
            if rot_deg != 0 {
                out.push_str(&format!(
                    r#"  <g transform="rotate({rot_deg} {ox:.1} {oy:.1})">"#
                ));
                out.push('\n');
            }

            if item.subvariant == 1 {
                let bw = local_w as f32 * scale;
                let bh = local_h as f32 * scale;
                let box_stroke = resolve_item_stroke_color(item.color, opts.monochrome, "#475569");
                let box_fill = if opts.monochrome {
                    "#ffffff"
                } else {
                    "#f8fafc"
                };
                out.push_str(&format!(
                    r###"  <rect x="{ox:.1}" y="{oy:.1}" width="{bw:.1}" height="{bh:.1}" rx="2" fill="{box_fill}" stroke="{box_stroke}" stroke-width="1.0"/>"###
                ));
                out.push('\n');
                if !item.trailing_str.is_empty() {
                    let tx = ox + 1.5 * scale;
                    let text_baseline = oy + 1.2 * scale + font_sz * 0.78;
                    emit_svg_text_lines(
                        &mut out,
                        tx,
                        text_baseline,
                        font_sz,
                        &text_col,
                        is_bold,
                        &item.trailing_str,
                    );
                }
            } else if !item.trailing_str.is_empty() {
                let text_baseline = oy + font_sz * 0.78;
                emit_svg_text_lines(
                    &mut out,
                    ox,
                    text_baseline,
                    font_sz,
                    &text_col,
                    is_bold,
                    &item.trailing_str,
                );
            }
            if rot_deg != 0 {
                out.push_str("  </g>\n");
            }
            continue;
        }

        // Símbolos QET ou gerados pelo cade2svg
        if let Some(qet_type) = item
            .symbol_id_or_slug()
            .filter(|slug| crate::svg_symbol::has_svg(slug))
        {
            let sim_has_pneu = !doc.sim.fluids.sem_pecas();
            let sim_st = doc.sim.get(item.id);
            let animated = sim_has_pneu
                .then(|| crate::pneu::symbols::chave_animada(qet_type, sim_st.timer_elapsed_ms))
                .flatten();
            let effective_key_owned = if let Some(key) = animated {
                key
            } else {
                let sentido = if opts.simulation || sim_has_pneu {
                    sim_st.motor_dir
                } else {
                    0
                };
                let active_key = crate::pneu::symbols::chave_ativa(qet_type, sentido);
                let use_active = if opts.simulation {
                    sim_st.active
                        || sim_st.manual_latched
                        || crate::pneu::symbols::classe_manometro(qet_type)
                } else if sim_has_pneu {
                    sim_st.active || crate::pneu::symbols::classe_manometro(qet_type)
                } else {
                    item.symbol_state == Some('1')
                };
                if use_active && crate::svg_symbol::get_parsed_svg(&active_key).is_some() {
                    active_key
                } else {
                    qet_type.to_string()
                }
            };
            let effective_key = effective_key_owned.as_str();
            let air_cylinder = crate::pneu::cilindro::e_cilindro(qet_type);
            // Num cilindro de ar vê-se o movimento e o ar nas câmaras: só uma avaria muda a cor.
            let stroke_col = sim_item_stroke(item, &sim_st, &opts)
                .filter(|_| !air_cylinder || sim_st.fault)
                .unwrap_or_else(|| {
                    resolve_item_stroke_color(item.color, opts.monochrome, "#111827")
                });
            if sim_has_pneu && air_cylinder && !opts.monochrome {
                for zone in crate::pneu::cilindro::camaras(item, &doc.sim) {
                    let [x, y, w, h] = zone.area;
                    let (ax, ay) = transform_offset_f32(x, y, item.orientation);
                    let (bx, by) = transform_offset_f32(x + w, y + h, item.orientation);
                    out.push_str(&format!(
                        r###"  <rect x="{:.2}" y="{:.2}" width="{:.2}" height="{:.2}" fill="{}" fill-opacity="{}" stroke="none"/>"###,
                        (item.x1 as f32 + ax.min(bx)) * scale,
                        (item.y1 as f32 + ay.min(by)) * scale,
                        (ax - bx).abs() * scale,
                        (ay - by).abs() * scale,
                        crate::pneu::pressao::hex(zone.cor),
                        crate::pneu::cilindro::OPACIDADE_CAMARA,
                    ));
                    out.push('\n');
                }
            }
            render_svg_symbol_to_svg(
                &mut out,
                item.x1,
                item.y1,
                item.orientation,
                effective_key,
                &stroke_col,
                1.5,
                None,
                opts.monochrome,
                1.0,
                scale,
            );
            if sim_has_pneu && crate::pneu::symbols::classe_manometro(qet_type) {
                let reading =
                    crate::pneu::symbols::leitura_manometro(qet_type, sim_st.timer_elapsed_ms);
                let (mx, my) = crate::pneu::svg_editaveis::CENTRO_MANOMETRO;
                let (cx_off, cy_off) = transform_offset_f32(mx, my, item.orientation);
                let cx = (item.x1 as f32 + cx_off) * scale;
                let cy = (item.y1 as f32 + cy_off + 0.9) * scale;
                let font_sz = (2.6 * scale).clamp(7.0, 14.0);
                out.push_str(&format!(
                    r###"  <text x="{cx:.1}" y="{cy:.1}" text-anchor="middle" font-size="{font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{stroke_col}">{reading}</text>"###
                ));
                out.push('\n');
            }

            if item.show_tag == 1 && !item.tag.is_empty() {
                let texto = crate::pneu::symbols::rotulo_com_vinculos(item);
                let font_sz = (3.0 * scale).clamp(8.0, 15.0);
                let (tpos_x, baseline_y, anchor) =
                    crate::labels::tag(item, &texto).svg(scale, font_sz);
                let tag_col = if opts.monochrome {
                    "#000000"
                } else {
                    "#8c2e1f"
                };
                out.push_str(&format!(
                    r###"  <text x="{tpos_x:.1}" y="{baseline_y:.1}"{anchor} font-size="{font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{tag_col}">{}</text>"###,
                    xml_escape(&texto)
                ));
                out.push('\n');
            }
            // Bornes elétricos de pressostatos e conversores: o nome vem das propriedades.
            if doc.settings.show_pin_numbers_flag() {
                let text_col = if opts.monochrome {
                    "#374151"
                } else {
                    "#5c6675"
                };
                for (nome, at) in crate::labels::fluid_pin_labels(item) {
                    let font_sz = (2.4 * scale).clamp(6.5, 11.5);
                    let (lpos_x, baseline_y, anchor) = at.svg(scale, font_sz);
                    out.push_str(&format!(
                        r###"  <text x="{lpos_x:.1}" y="{baseline_y:.1}"{anchor} font-size="{font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{text_col}">{}</text>"###,
                        xml_escape(&nome)
                    ));
                    out.push('\n');
                }
            }
            if opts.show_terminals {
                if let Some(parsed) = crate::svg_symbol::get_parsed_svg(effective_key) {
                    let pin_rad = (crate::model::TERMINAL_RADIUS_UNITS * scale).max(1.2);
                    let pin_col = if opts.monochrome {
                        "#000000"
                    } else {
                        "#d32f2f"
                    };
                    for shape in &parsed.shapes {
                        if let crate::svg_symbol::SvgShape::Circle {
                            cx,
                            cy,
                            is_terminal: true,
                            ..
                        } = shape
                        {
                            let (lx, ly) = parsed.map_point(*cx, *cy, 1.0);
                            let (rx, ry) = transform_offset_f32(lx, ly, item.orientation);
                            let pt_x = ((item.x1 as f32) + rx) * scale;
                            let pt_y = ((item.y1 as f32) + ry) * scale;
                            out.push_str(&format!(
                                r###"  <circle cx="{pt_x:.1}" cy="{pt_y:.1}" r="{pin_rad:.1}" stroke="{pin_col}" stroke-width="1.0" fill="none"/>"###
                            ));
                            out.push('\n');
                        }
                    }
                }
            }
            continue;
        }

        let Some(sym) = find_symbol_ref(item.tipo) else {
            if !crate::symbols_retired::is_retired_item(item) {
                continue;
            }
            // Símbolo que já não existe no catálogo: caixa tracejada com a tag, como na folha.
            out.push_str(&format!(
                r###"  <rect x="{:.1}" y="{:.1}" width="{:.1}" height="{:.1}" stroke="#111827" stroke-width="1.3" stroke-dasharray="3 2" fill="none"/>"###,
                (item.x1 - 6) as f32 * scale,
                (item.y1 - 6) as f32 * scale,
                12.0 * scale,
                12.0 * scale
            ));
            out.push('\n');
            out.push_str(&format!(
                r###"  <text x="{:.1}" y="{:.1}" font-size="{:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="#111827">{}</text>"###,
                (item.x1 - 5) as f32 * scale,
                (item.y1 - 3) as f32 * scale,
                (2.8 * scale).clamp(7.5, 13.0),
                xml_escape(if item.tag.is_empty() { "?" } else { &item.tag })
            ));
            out.push('\n');
            continue;
        };

        let sim_st = doc.sim.get(item.id);
        let active_in_sim = opts.simulation && sim_item_active(item, &sim_st);
        let stroke_color = sim_item_stroke(item, &sim_st, &opts).unwrap_or_else(|| {
            resolve_item_stroke_color(
                // Nas lâmpadas e no botão de painel, a cor é a da luz ou da tecla.
                if item.is_lamp_or_signaling() || item.tipo == 8023 {
                    0
                } else {
                    item.color
                },
                opts.monochrome,
                "#111827",
            )
        });
        let mut drew_svg = false;
        // A lâmpada acesa leva a sua cor; a intermitente, só na meia fase em que está acesa.
        let lit = active_in_sim
            && crate::symbols::is_pilot_lamp(item.tipo)
            && !(item.tipo == 9009 && sim_st.timer_phase != 0)
            && !opts.monochrome;
        if let Some(svg_path) = sym.svg_for_item(item, opts.simulation, &sim_st, active_in_sim) {
            let max_pin_y = sym.pins.iter().map(|p| p.conn_pos.1).fold(0, i32::max) as f32;
            let target_span = if max_pin_y > 0.0 { max_pin_y } else { 12.0 };
            drew_svg = render_svg_symbol_to_svg(
                &mut out,
                item.x1,
                item.y1,
                item.orientation,
                &svg_path,
                &stroke_color,
                sym.svg_stroke_width(),
                lit.then(|| lamp_hex(item.color)),
                opts.monochrome,
                target_span,
                scale,
            );
        }
        if !drew_svg {
            render_symbol_primitives_to_svg(
                &mut out,
                item.x1,
                item.y1,
                item.orientation,
                if active_in_sim {
                    sym.active_cmds
                } else {
                    sym.idle_cmds
                },
                &stroke_color,
                None,
                1.6,
                scale,
            );
        }

        // Desenha bornes (pinos) se a opção estiver ativada
        if opts.show_terminals {
            for (_idx, _pin_label, (wx, wy)) in sym.world_pins(item) {
                let pt_x = wx as f32 * scale;
                let pt_y = wy as f32 * scale;
                let pin_rad = (crate::model::TERMINAL_RADIUS_UNITS * scale).max(1.2);
                let pin_col = if opts.monochrome {
                    "#000000"
                } else {
                    "#d32f2f"
                };
                out.push_str(&format!(
                    r###"  <circle cx="{pt_x:.1}" cy="{pt_y:.1}" r="{pin_rad:.1}" stroke="{pin_col}" stroke-width="1.0" fill="none"/>"###
                ));
                out.push('\n');
            }
        }

        // Referências numéricas dos pinos (13/14, A1/A2, U1/V1/W1)
        if doc.settings.show_pin_numbers_flag() {
            for (idx, pin_label, (_wx, _wy)) in sym.world_pins(item) {
                if item.pin_visibility.get(idx).copied().unwrap_or(1) == 1 {
                    let font_sz = (2.4 * scale).clamp(6.5, 11.5);
                    let (lpos_x, baseline_y, anchor) =
                        crate::labels::pin_label(sym, item, idx, &pin_label).svg(scale, font_sz);
                    let text_col = if opts.monochrome {
                        "#374151"
                    } else {
                        "#5c6675"
                    };
                    out.push_str(&format!(
                        r###"  <text x="{lpos_x:.1}" y="{baseline_y:.1}"{anchor} font-size="{font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{text_col}">{}</text>"###,
                        xml_escape(&pin_label)
                    ));
                    out.push('\n');
                }
            }
        }

        // Tag do componente (-KM1, -Q1, -S1, -M1)
        if doc.settings.show_tags_flag() && item.show_tag == 1 && !item.tag.is_empty() {
            let font_sz = (3.0 * scale).clamp(7.5, 14.0);
            let (tpos_x, baseline_y, anchor) =
                crate::labels::tag(item, &item.tag).svg(scale, font_sz);
            let tag_col = if opts.monochrome {
                "#000000"
            } else {
                "#8c2e1f"
            };
            out.push_str(&format!(
                r###"  <text x="{tpos_x:.1}" y="{baseline_y:.1}"{anchor} font-size="{font_sz:.1}" font-weight="bold" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{tag_col}">{}</text>"###,
                xml_escape(&item.tag)
            ));
            out.push('\n');
        }

        // Valor do componente (tempo em segundos, ohms, etc.)
        if doc.settings.show_values_flag() && item.show_value == 1 && !item.value.is_empty() {
            let (at, texto) = crate::labels::value(item);
            let font_sz = (2.7 * scale).clamp(7.0, 12.5);
            let (vpos_x, baseline_y, anchor) = at.svg(scale, font_sz);
            let val_col = if opts.monochrome {
                "#374151"
            } else {
                "#5c6675"
            };
            out.push_str(&format!(
                r###"  <text x="{vpos_x:.1}" y="{baseline_y:.1}"{anchor} font-size="{font_sz:.1}" font-family="Inter, Arial, DejaVu Sans, sans-serif" fill="{val_col}">{}</text>"###,
                xml_escape(&texto)
            ));
            out.push('\n');
        }
    }

    // Fecha o grupo com linecap/linejoin arredondados
    out.push_str("  </g>\n");
    out.push_str("</svg>\n");
    out
}

/// Renderiza uma representação SVG para um buffer `tiny_skia::Pixmap` com suporte a escala de DPI.
pub fn render_svg_to_pixmap(svg_str: &str, scale: f32) -> Result<tiny_skia::Pixmap, Failure> {
    let opt = create_usvg_options();
    let tree = resvg::usvg::Tree::from_str(svg_str, &opt)
        .map_err(|e| crate::failure!("Falha ao interpretar o SVG: {}"; e))?;

    let size = tree.size().to_int_size();
    let target_w = ((size.width() as f32) * scale).round().max(1.0) as u32;
    let target_h = ((size.height() as f32) * scale).round().max(1.0) as u32;

    let mut pixmap = tiny_skia::Pixmap::new(target_w, target_h).ok_or_else(|| {
        crate::failure!(
            "Não foi possível reservar memória para uma imagem de {} × {} pixels",
            target_w,
            target_h
        )
    })?;

    let transform = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&tree, transform, &mut pixmap.as_mut());

    Ok(pixmap)
}

/// Renderiza uma representação SVG para bytes de imagem PNG com suporte a escala de DPI.
pub fn render_svg_to_png(svg_str: &str, scale: f32) -> Result<Vec<u8>, Failure> {
    render_svg_to_pixmap(svg_str, scale)?
        .encode_png()
        .map_err(|e| crate::failure!("Falha ao gerar a imagem {}: {}", "PNG"; Failure::raw(e)))
}

fn export_to_pixmap(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: impl Into<ExportOptions>,
    scale: impl Into<Option<f32>>,
) -> Result<tiny_skia::Pixmap, Failure> {
    let opts = options.into();
    let svg = export_to_svg(doc, items_filter, opts);

    let opt = create_usvg_options();
    let tree = resvg::usvg::Tree::from_str(&svg, &opt)
        .map_err(|e| crate::failure!("Falha ao interpretar o SVG: {}"; e))?;

    let size = tree.size().to_int_size();
    let eff_scale = scale.into().unwrap_or_else(|| {
        // Padrão 300 DPI para A4 horizontal: ~3508 px de largura
        (3508.0 / size.width() as f32).max(2.0)
    });

    render_svg_to_pixmap(&svg, eff_scale)
}

fn pixmap_to_rgb24(pixmap: &tiny_skia::Pixmap) -> Vec<u8> {
    let data = pixmap.data();
    let mut rgb = Vec::with_capacity((data.len() / 4) * 3);
    for px in data.as_chunks::<4>().0 {
        let alpha_inv = 255u8.saturating_sub(px[3]);
        rgb.push(px[0].saturating_add(alpha_inv));
        rgb.push(px[1].saturating_add(alpha_inv));
        rgb.push(px[2].saturating_add(alpha_inv));
    }
    rgb
}

/// Exporta uma folha ou seleção para PNG em alta resolução (300 DPI por padrão para folha inteira ~3508 px).
pub fn export_to_png(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: impl Into<ExportOptions>,
    scale: impl Into<Option<f32>>,
) -> Result<Vec<u8>, Failure> {
    let pixmap = export_to_pixmap(doc, items_filter, options, scale)?;
    pixmap
        .encode_png()
        .map_err(|e| crate::failure!("Falha ao gerar a imagem {}: {}", "PNG"; Failure::raw(e)))
}

/// Exporta uma folha ou seleção para JPEG em alta resolução (qualidade 92).
pub fn export_to_jpg(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: impl Into<ExportOptions>,
    scale: impl Into<Option<f32>>,
) -> Result<Vec<u8>, Failure> {
    let pixmap = export_to_pixmap(doc, items_filter, options, scale)?;
    let rgb = pixmap_to_rgb24(&pixmap);
    let mut buf = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut buf, 92);
    encoder
        .encode(
            &rgb,
            pixmap.width(),
            pixmap.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| crate::failure!("Falha ao gerar a imagem {}: {}", "JPEG"; e))?;
    Ok(buf)
}

/// Exporta uma folha ou seleção para BMP (RGB 24-bit sem compressão).
pub fn export_to_bmp(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: impl Into<ExportOptions>,
    scale: impl Into<Option<f32>>,
) -> Result<Vec<u8>, Failure> {
    let pixmap = export_to_pixmap(doc, items_filter, options, scale)?;
    let rgb = pixmap_to_rgb24(&pixmap);
    let mut buf = Vec::new();
    let mut encoder = image::codecs::bmp::BmpEncoder::new(&mut buf);
    encoder
        .encode(
            &rgb,
            pixmap.width(),
            pixmap.height(),
            image::ExtendedColorType::Rgb8,
        )
        .map_err(|e| crate::failure!("Falha ao gerar a imagem {}: {}", "BMP"; e))?;
    Ok(buf)
}

/// `[F6-06]` Exporta exclusivamente a região desenhada para SVG com recorte automático (`0x8111`, `0x00433d70`).
pub fn export_drawn_region_to_svg(
    doc: &SchematicDocument,
    options: impl Into<ExportOptions>,
) -> Result<String, Failure> {
    if doc.items.is_empty() {
        return Err(crate::failure!(
            "Nenhum elemento desenhado na folha para recortar."
        ));
    }
    let ids: Vec<i32> = doc.items.iter().map(|i| i.id).collect();
    let mut opts = options.into();
    opts.include_cajetin = false;
    Ok(export_to_svg(doc, Some(&ids), opts))
}

/// `[F6-06]` Exporta exclusivamente a região desenhada para PNG com recorte automático (`0x8111`).
pub fn export_drawn_region_to_png(
    doc: &SchematicDocument,
    options: impl Into<ExportOptions>,
    scale: impl Into<Option<f32>>,
) -> Result<Vec<u8>, Failure> {
    if doc.items.is_empty() {
        return Err(crate::failure!(
            "Nenhum elemento desenhado na folha para exportar PNG."
        ));
    }
    let ids: Vec<i32> = doc.items.iter().map(|i| i.id).collect();
    let mut opts = options.into();
    opts.include_cajetin = false;
    export_to_png(doc, Some(&ids), opts, scale)
}

/// `[F6-06]` Exporta exclusivamente a região desenhada para BMP 24-bit com recorte automático (`0x8111`).
pub fn export_drawn_region_to_bmp(
    doc: &SchematicDocument,
    options: impl Into<ExportOptions>,
    scale: impl Into<Option<f32>>,
) -> Result<Vec<u8>, Failure> {
    if doc.items.is_empty() {
        return Err(crate::failure!(
            "Nenhum elemento desenhado na folha para exportar BMP."
        ));
    }
    let ids: Vec<i32> = doc.items.iter().map(|i| i.id).collect();
    let mut opts = options.into();
    opts.include_cajetin = false;
    export_to_bmp(doc, Some(&ids), opts, scale)
}

struct DxfWriter {
    buf: String,
    sheet_h: f32,
}

impl DxfWriter {
    fn new(sheet_h: f32) -> Self {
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

    #[inline]
    fn dy(&self, y: f32) -> f32 {
        self.sheet_h - y
    }

    #[allow(clippy::too_many_arguments)]
    fn line_styled(
        &mut self,
        layer: &str,
        aci: u8,
        ltype: &str,
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
    ) {
        let ay = self.dy(y1);
        let by = self.dy(y2);
        self.buf.push_str(&format!(
            "0\nLINE\n8\n{layer}\n6\n{ltype}\n62\n{aci}\n10\n{x1:.3}\n20\n{ay:.3}\n30\n0.0\n11\n{x2:.3}\n21\n{by:.3}\n31\n0.0\n"
        ));
    }

    fn line(&mut self, layer: &str, aci: u8, x1: f32, y1: f32, x2: f32, y2: f32) {
        self.line_styled(layer, aci, "CONTINUOUS", x1, y1, x2, y2);
    }

    fn rect(&mut self, layer: &str, aci: u8, x: f32, y: f32, w: f32, h: f32) {
        self.rect_styled(layer, aci, "CONTINUOUS", x, y, w, h);
    }

    #[allow(clippy::too_many_arguments)]
    fn rect_styled(&mut self, layer: &str, aci: u8, ltype: &str, x: f32, y: f32, w: f32, h: f32) {
        self.line_styled(layer, aci, ltype, x, y, x + w, y);
        self.line_styled(layer, aci, ltype, x + w, y, x + w, y + h);
        self.line_styled(layer, aci, ltype, x + w, y + h, x, y + h);
        self.line_styled(layer, aci, ltype, x, y + h, x, y);
    }

    fn circle(&mut self, layer: &str, aci: u8, cx: f32, cy: f32, r: f32) {
        self.circle_styled(layer, aci, "CONTINUOUS", cx, cy, r);
    }

    fn circle_styled(&mut self, layer: &str, aci: u8, ltype: &str, cx: f32, cy: f32, r: f32) {
        let y = self.dy(cy);
        self.buf.push_str(&format!(
            "0\nCIRCLE\n8\n{layer}\n6\n{ltype}\n62\n{aci}\n10\n{cx:.3}\n20\n{y:.3}\n30\n0.0\n40\n{r:.3}\n"
        ));
    }

    #[allow(clippy::too_many_arguments)]
    fn arc_styled(
        &mut self,
        layer: &str,
        aci: u8,
        ltype: &str,
        center: (f32, f32),
        r: f32,
        start_deg: f32,
        end_deg: f32,
    ) {
        let (cx, cy) = center;
        let y = self.dy(cy);
        let a0 = start_deg.rem_euclid(360.0);
        let a1 = end_deg.rem_euclid(360.0);
        self.buf.push_str(&format!(
            "0\nARC\n8\n{layer}\n6\n{ltype}\n62\n{aci}\n10\n{cx:.3}\n20\n{y:.3}\n30\n0.0\n40\n{r:.3}\n50\n{a0:.2}\n51\n{a1:.2}\n"
        ));
    }

    fn ellipse_approx(&mut self, layer: &str, aci: u8, cx: f32, cy: f32, rx: f32, ry: f32) {
        self.ellipse_approx_styled(layer, aci, "CONTINUOUS", cx, cy, rx, ry);
    }

    #[allow(clippy::too_many_arguments)]
    fn ellipse_approx_styled(
        &mut self,
        layer: &str,
        aci: u8,
        ltype: &str,
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
    ) {
        if (rx - ry).abs() < 0.05 {
            self.circle_styled(layer, aci, ltype, cx, cy, rx);
            return;
        }
        let steps = 24;
        for i in 0..steps {
            let a0 = (i as f32 / steps as f32) * std::f32::consts::TAU;
            let a1 = ((i + 1) as f32 / steps as f32) * std::f32::consts::TAU;
            self.line_styled(
                layer,
                aci,
                ltype,
                cx + rx * a0.cos(),
                cy - ry * a0.sin(),
                cx + rx * a1.cos(),
                cy - ry * a1.sin(),
            );
        }
    }

    fn text(&mut self, layer: &str, aci: u8, x: f32, y: f32, height: f32, content: &str) {
        self.text_rotated(layer, aci, x, y, height, 0.0, content);
    }

    #[allow(clippy::too_many_arguments)]
    fn text_rotated(
        &mut self,
        layer: &str,
        aci: u8,
        x: f32,
        y: f32,
        height: f32,
        rot_deg: f32,
        content: &str,
    ) {
        let sanitized: String = content
            .chars()
            .map(|c| if c == '\n' || c == '\r' { ' ' } else { c })
            .collect();
        if sanitized.trim().is_empty() {
            return;
        }
        let dy = self.dy(y);
        self.buf.push_str(&format!(
            "0\nTEXT\n8\n{layer}\n62\n{aci}\n10\n{x:.3}\n20\n{dy:.3}\n30\n0.0\n40\n{height:.2}\n50\n{rot_deg:.1}\n1\n{sanitized}\n"
        ));
    }

    fn finish(mut self) -> Vec<u8> {
        self.buf.push_str("0\nENDSEC\n0\nEOF\n");
        self.buf.into_bytes()
    }
}

fn wire_tipo_to_dxf_aci(tipo: i32, color: i32, monochrome: bool) -> u8 {
    if monochrome {
        return 7;
    }
    if color != 0 {
        let r = (color >> 16) & 0xFF;
        let g = (color >> 8) & 0xFF;
        let b = color & 0xFF;
        if r > 170 && g < 90 && b < 90 {
            return 1;
        }
        if g > 140 && r < 90 && b < 90 {
            return 3;
        }
        if b > 150 && r < 90 {
            return 5;
        }
        if r > 170 && g > 140 && b < 90 {
            return 2;
        }
    }
    match tipo {
        40..=49 => 3,
        50..=59 => 5,
        60..=69 => 2,
        70..=79 => 1,
        80..=89 => 4,
        4003 => 1,
        4004 => 5,
        4005 => 7,
        _ => 7,
    }
}

/// Exporta uma folha ou seleção em formato AutoCAD DXF R12 ASCII vetorial.
pub fn export_to_dxf(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: impl Into<ExportOptions>,
) -> Vec<u8> {
    let opts = options.into();
    let (sheet_w, sheet_h) = sheet_dimensions_cad(doc);
    let mut dxf = DxfWriter::new(sheet_h);

    if items_filter.is_none() && opts.include_cajetin {
        dxf.rect("BORDER", 7, 0.0, 0.0, sheet_w, sheet_h);
        dxf.rect("BORDER", 7, 6.0, 6.0, sheet_w - 12.0, sheet_h - 12.0);
        let caj_y = sheet_h - 32.0;
        dxf.rect("BORDER", 7, 6.0, caj_y, sheet_w - 12.0, 26.0);
        let tb = &doc.title_block;
        if !tb.title.is_empty() {
            dxf.text("TEXT", 7, 130.0, caj_y + 12.0, 3.6, &tb.title);
        }
        if !tb.entity.is_empty() {
            dxf.text("TEXT", 7, 65.0, caj_y + 20.0, 3.0, &tb.entity);
        }
        if !tb.sheet.is_empty() {
            dxf.text("TEXT", 7, sheet_w - 30.0, caj_y + 20.0, 3.0, &tb.sheet);
        }
    }

    for item in &doc.items {
        if let Some(filter) = items_filter {
            if !filter.contains(&item.id) {
                continue;
            }
        }
        if item.is_wire() {
            let aci = wire_tipo_to_dxf_aci(item.tipo, item.color, opts.monochrome);
            dxf.line(
                "WIRES",
                aci,
                item.x1 as f32,
                item.y1 as f32,
                item.x2 as f32,
                item.y2 as f32,
            );
            continue;
        }
        if item.is_junction() {
            let aci = wire_tipo_to_dxf_aci(item.tipo, item.color, opts.monochrome);
            dxf.circle("WIRES", aci, item.x1 as f32, item.y1 as f32, 0.9);
            continue;
        }

        let aci = wire_tipo_to_dxf_aci(item.tipo, item.color, opts.monochrome);
        let ltype = match item.graphic_line_style() {
            GraphicLineStyle::Solid => "CONTINUOUS",
            GraphicLineStyle::Dash => "DASHED",
            GraphicLineStyle::Dot => "DOTTED",
            GraphicLineStyle::DashDot => "DASHDOT",
        };
        match item.tipo {
            1 => {
                dxf.line_styled(
                    "GRAPHICS",
                    aci,
                    ltype,
                    item.x1 as f32,
                    item.y1 as f32,
                    item.x2 as f32,
                    item.y2 as f32,
                );
            }
            2 | 4 => {
                let x = item.x1.min(item.x2) as f32;
                let y = item.y1.min(item.y2) as f32;
                let w = (item.x2 - item.x1).abs().max(2) as f32;
                let h = (item.y2 - item.y1).abs().max(2) as f32;
                dxf.rect_styled("GRAPHICS", aci, ltype, x, y, w, h);
            }
            3 | 5 => {
                let cx = (item.x1 + item.x2) as f32 * 0.5;
                let cy = (item.y1 + item.y2) as f32 * 0.5;
                let rx = ((item.x2 - item.x1).abs() as f32 * 0.5).max(2.0);
                let ry = ((item.y2 - item.y1).abs() as f32 * 0.5).max(2.0);
                dxf.ellipse_approx_styled("GRAPHICS", aci, ltype, cx, cy, rx, ry);
            }
            10 => {
                let (cx, cy, rx, ry, start_deg, sweep_deg) = graphic_arc_params(item);
                if (rx - ry).abs() < 0.05 && sweep_deg.abs() < 360.0 {
                    let (a0, a1) = if sweep_deg >= 0.0 {
                        (start_deg, start_deg + sweep_deg)
                    } else {
                        (start_deg + sweep_deg, start_deg)
                    };
                    dxf.arc_styled("GRAPHICS", aci, ltype, (cx, cy), rx, a0, a1);
                } else {
                    let steps = 16;
                    for i in 0..steps {
                        let t0 = (start_deg + sweep_deg * (i as f32 / steps as f32)).to_radians();
                        let t1 =
                            (start_deg + sweep_deg * ((i + 1) as f32 / steps as f32)).to_radians();
                        dxf.line_styled(
                            "GRAPHICS",
                            aci,
                            ltype,
                            cx + rx * t0.cos(),
                            cy - ry * t0.sin(),
                            cx + rx * t1.cos(),
                            cy - ry * t1.sin(),
                        );
                    }
                }
            }
            9 => {
                let x = item.x1.min(item.x2) as f32;
                let y = item.y1.min(item.y2) as f32;
                let w = (item.x2 - item.x1).abs().max(12) as f32;
                let h = (item.y2 - item.y1).abs().max(12) as f32;
                dxf.rect("GRAPHICS", aci, x, y, w, h);
                dxf.text("TEXT", aci, x + 2.0, y + h * 0.5, 2.5, &item.trailing_str);
            }
            8 => {
                let world_h = item.text_world_height();
                let line_step = world_h * 1.32;
                let rot = item.orientation.rem_euclid(4);
                let dxf_rot = match rot {
                    1 => 270.0,
                    2 => 180.0,
                    3 => 90.0,
                    _ => 0.0,
                };
                let (local_w, local_h) = item.text_local_size();
                let ox = if item.subvariant == 1 {
                    item.x1.min(item.x2) as f32
                } else {
                    item.x1 as f32
                };
                let oy = if item.subvariant == 1 {
                    item.y1.min(item.y2) as f32
                } else {
                    item.y1 as f32
                };
                if item.subvariant == 1 {
                    let c0 = transform_offset_f32(0.0, 0.0, rot);
                    let c1 = transform_offset_f32(local_w as f32, 0.0, rot);
                    let c2 = transform_offset_f32(local_w as f32, local_h as f32, rot);
                    let c3 = transform_offset_f32(0.0, local_h as f32, rot);
                    dxf.line("GRAPHICS", aci, ox + c0.0, oy + c0.1, ox + c1.0, oy + c1.1);
                    dxf.line("GRAPHICS", aci, ox + c1.0, oy + c1.1, ox + c2.0, oy + c2.1);
                    dxf.line("GRAPHICS", aci, ox + c2.0, oy + c2.1, ox + c3.0, oy + c3.1);
                    dxf.line("GRAPHICS", aci, ox + c3.0, oy + c3.1, ox + c0.0, oy + c0.1);
                }
                let (pad_x, pad_y) = if item.subvariant == 1 {
                    (1.5, 1.2 + world_h)
                } else {
                    (0.0, world_h)
                };
                for (idx, line) in item.trailing_str.split('\n').enumerate() {
                    let (lx, ly) =
                        transform_offset_f32(pad_x, pad_y + (idx as f32) * line_step, rot);
                    dxf.text_rotated("TEXT", aci, ox + lx, oy + ly, world_h, dxf_rot, line);
                }
            }
            _ => {
                let ox = item.x1 as f32;
                let oy = item.y1 as f32;
                if let Some(qet_path) = item
                    .symbol_id_or_slug()
                    .filter(|slug| crate::svg_symbol::has_svg(slug))
                {
                    let active_key = format!("{qet_path}_active");
                    let effective_key = if item.symbol_state == Some('1')
                        && crate::svg_symbol::get_parsed_svg(&active_key).is_some()
                    {
                        active_key.as_str()
                    } else {
                        qet_path
                    };
                    if let Some(parsed) = crate::svg_symbol::get_parsed_svg(effective_key) {
                        emit_dxf_qet_shapes(
                            &mut dxf,
                            &parsed,
                            ox,
                            oy,
                            item.orientation,
                            aci,
                            opts.show_terminals,
                        );
                    }
                } else if let Some(sym) = find_symbol_ref(item.tipo) {
                    // O mesmo desenho da folha; os comandos são só para as peças sem SVG.
                    let drawn = sym
                        .svg_for_item(item, false, &Default::default(), false)
                        .and_then(|key| crate::svg_symbol::get_parsed_svg(&key));
                    if let Some(parsed) = drawn {
                        emit_dxf_qet_shapes(
                            &mut dxf,
                            &parsed,
                            ox,
                            oy,
                            item.orientation,
                            aci,
                            false,
                        );
                    } else {
                        emit_dxf_symbol_primitives(
                            &mut dxf,
                            sym.idle_cmds,
                            ox,
                            oy,
                            item.orientation,
                            aci,
                        );
                    }
                    if opts.show_terminals {
                        for (_, _, (wx, wy)) in sym.world_pins(item) {
                            dxf.circle("SYMBOLS", 1, wx as f32, wy as f32, 0.7);
                        }
                    }
                    if doc.settings.show_tags_flag() && item.show_tag == 1 && !item.tag.is_empty() {
                        let (tx, ty) = crate::labels::tag(item, &item.tag)
                            .top_left(item.tag.chars().count(), 2.8);
                        let tag_aci = if opts.monochrome { 7 } else { 1 };
                        dxf.text("TEXT", tag_aci, tx, ty + 3.0, 2.8, &item.tag);
                    }
                    if item.show_value == 1 && !item.value.is_empty() {
                        let (at, texto) = crate::labels::value(item);
                        let (vx, vy) = at.top_left(texto.chars().count(), 2.5);
                        dxf.text("TEXT", 7, vx, vy + 3.0, 2.5, &texto);
                    }
                } else if crate::symbols_retired::is_retired_item(item) {
                    dxf.rect("SYMBOLS", aci, ox - 6.0, oy - 6.0, 12.0, 12.0);
                    dxf.text("TEXT", aci, ox - 5.0, oy - 2.0, 2.8, &item.tag);
                }
            }
        }
    }

    dxf.finish()
}

fn emit_dxf_qet_shapes(
    dxf: &mut DxfWriter,
    parsed: &crate::svg_symbol::ParsedSvgSymbol,
    ox: f32,
    oy: f32,
    orientation: i32,
    aci: u8,
    show_terminals: bool,
) {
    for shape in &parsed.shapes {
        match shape {
            crate::svg_symbol::SvgShape::Line { x1, y1, x2, y2, .. } => {
                let (lx1, ly1) = parsed.map_point(*x1, *y1, 1.0);
                let (lx2, ly2) = parsed.map_point(*x2, *y2, 1.0);
                let (rx1, ry1) = transform_offset_f32(lx1, ly1, orientation);
                let (rx2, ry2) = transform_offset_f32(lx2, ly2, orientation);
                dxf.line("SYMBOLS", aci, ox + rx1, oy + ry1, ox + rx2, oy + ry2);
            }
            crate::svg_symbol::SvgShape::Polyline { points }
            | crate::svg_symbol::SvgShape::Polygon { points, .. } => {
                if points.len() < 2 {
                    continue;
                }
                let mapped: Vec<(f32, f32)> = points
                    .iter()
                    .map(|&(px, py)| {
                        let (lx, ly) = parsed.map_point(px, py, 1.0);
                        let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                        (ox + rx, oy + ry)
                    })
                    .collect();
                for pair in mapped.windows(2) {
                    dxf.line("SYMBOLS", aci, pair[0].0, pair[0].1, pair[1].0, pair[1].1);
                }
                if matches!(shape, crate::svg_symbol::SvgShape::Polygon { .. }) && mapped.len() > 2
                {
                    let last = mapped[mapped.len() - 1];
                    dxf.line("SYMBOLS", aci, last.0, last.1, mapped[0].0, mapped[0].1);
                }
            }
            crate::svg_symbol::SvgShape::Circle {
                cx,
                cy,
                r,
                is_terminal,
                ..
            } => {
                if *is_terminal && !show_terminals {
                    continue;
                }
                let (lx, ly) = parsed.map_point(*cx, *cy, 1.0);
                let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                let scale_r = (*r * parsed.scale_factor()).max(0.6);
                dxf.circle("SYMBOLS", aci, ox + rx, oy + ry, scale_r);
            }
            crate::svg_symbol::SvgShape::Ellipse { cx, cy, rx, ry, .. } => {
                let (lx, ly) = parsed.map_point(*cx, *cy, 1.0);
                let (rot_x, rot_y) = transform_offset_f32(lx, ly, orientation);
                let sf = parsed.scale_factor();
                let (m_rx, m_ry) = if orientation.rem_euclid(2) == 1 {
                    (*ry * sf, *rx * sf)
                } else {
                    (*rx * sf, *ry * sf)
                };
                dxf.ellipse_approx("SYMBOLS", aci, ox + rot_x, oy + rot_y, m_rx, m_ry);
            }
            crate::svg_symbol::SvgShape::Rect { x, y, w, h, .. } => {
                let corners = [
                    parsed.map_point(*x, *y, 1.0),
                    parsed.map_point(*x + *w, *y, 1.0),
                    parsed.map_point(*x + *w, *y + *h, 1.0),
                    parsed.map_point(*x, *y + *h, 1.0),
                ];
                let mapped: Vec<(f32, f32)> = corners
                    .iter()
                    .map(|&(lx, ly)| {
                        let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                        (ox + rx, oy + ry)
                    })
                    .collect();
                for i in 0..4 {
                    let a = mapped[i];
                    let b = mapped[(i + 1) % 4];
                    dxf.line("SYMBOLS", aci, a.0, a.1, b.0, b.1);
                }
            }
            crate::svg_symbol::SvgShape::Text { x, y, text, .. } => {
                let (lx, ly) = parsed.map_point(*x, *y, 1.0);
                let (rx, ry) = transform_offset_f32(lx, ly, orientation);
                dxf.text("TEXT", aci, ox + rx, oy + ry + 2.0, 2.5, text);
            }
        }
    }
}

fn emit_dxf_symbol_primitives(
    dxf: &mut DxfWriter,
    cmds: &[&str],
    ox: f32,
    oy: f32,
    orientation: i32,
    aci: u8,
) {
    for &cmd in cmds {
        let Some(prim) = crate::symbols::parse_vector_cmd(cmd) else {
            continue;
        };
        match prim {
            crate::symbols::VectorPrimitive::Line { x1, y1, x2, y2 } => {
                let (rx1, ry1) =
                    transform_offset_f32(x1 as f32 / 5.0, y1 as f32 / 5.0, orientation);
                let (rx2, ry2) =
                    transform_offset_f32(x2 as f32 / 5.0, y2 as f32 / 5.0, orientation);
                dxf.line("SYMBOLS", aci, ox + rx1, oy + ry1, ox + rx2, oy + ry2);
            }
            crate::symbols::VectorPrimitive::Ellipse { x1, y1, x2, y2 } => {
                let cx = (x1 + x2) as f32 / 10.0;
                let cy = (y1 + y2) as f32 / 10.0;
                let rx = ((x2 - x1).abs() as f32 / 10.0).max(0.2);
                let ry = ((y2 - y1).abs() as f32 / 10.0).max(0.2);
                let (rot_cx, rot_cy) = transform_offset_f32(cx, cy, orientation);
                let (m_rx, m_ry) = if orientation.rem_euclid(2) == 1 {
                    (ry, rx)
                } else {
                    (rx, ry)
                };
                dxf.ellipse_approx("SYMBOLS", aci, ox + rot_cx, oy + rot_cy, m_rx, m_ry);
            }
            crate::symbols::VectorPrimitive::Arc {
                x1,
                y1,
                x2,
                y2,
                x3,
                y3,
                x4,
                y4,
            } => {
                let geom =
                    crate::symbols::VectorPrimitive::arc_geometry(x1, y1, x2, y2, x3, y3, x4, y4);
                let (rot_sx, rot_sy) =
                    transform_offset_f32(geom.start_x, geom.start_y, orientation);
                let (rot_ex, rot_ey) = transform_offset_f32(geom.end_x, geom.end_y, orientation);
                dxf.line(
                    "SYMBOLS",
                    aci,
                    ox + rot_sx,
                    oy + rot_sy,
                    ox + rot_ex,
                    oy + rot_ey,
                );
            }
            crate::symbols::VectorPrimitive::Polygon { pts } => {
                let mapped: Vec<(f32, f32)> = pts
                    .iter()
                    .map(|&(px, py)| {
                        let (rx, ry) =
                            transform_offset_f32(px as f32 / 5.0, py as f32 / 5.0, orientation);
                        (ox + rx, oy + ry)
                    })
                    .collect();
                for pair in mapped.windows(2) {
                    dxf.line("SYMBOLS", aci, pair[0].0, pair[0].1, pair[1].0, pair[1].1);
                }
                if mapped.len() > 2 {
                    let last = mapped[mapped.len() - 1];
                    dxf.line("SYMBOLS", aci, last.0, last.1, mapped[0].0, mapped[0].1);
                }
            }
            crate::symbols::VectorPrimitive::Text { x, y, text } => {
                let chars = text.chars().count();
                let (cx, cy) = crate::labels::command_text(x, y, chars, orientation);
                let half = chars as f32 * 2.5 * 0.31;
                dxf.text("TEXT", aci, ox + cx - half, oy + cy + 1.25, 2.5, &text);
            }
        }
    }
}

/// Exporta uma folha ou seleção de elementos para documento PDF vetorial puro (via `svg2pdf`).
pub fn export_doc_to_pdf(
    doc: &SchematicDocument,
    items_filter: Option<&[i32]>,
    options: impl Into<ExportOptions>,
) -> Result<Vec<u8>, Failure> {
    let opts = options.into();
    let svg = export_to_svg(doc, items_filter, opts);

    let usvg_opt = create_usvg_options();
    let tree = resvg::usvg::Tree::from_str(&svg, &usvg_opt)
        .map_err(|e| crate::failure!("Falha ao analisar SVG para PDF: {}"; e))?;

    let mut pdf_bytes = svg2pdf::to_pdf(
        &tree,
        svg2pdf::ConversionOptions::default(),
        svg2pdf::PageOptions { dpi: 300.0 },
    );
    if pdf_bytes.starts_with(b"%PDF-1.7") {
        pdf_bytes[7] = b'4';
    }
    Ok(pdf_bytes)
}

/// Exporta um projeto completo multipáginas para um único documento PDF vetorial (uma página por folha).
pub fn export_project_to_pdf(
    pages: &[ProjectPage],
    options: impl Into<ExportOptions>,
) -> Result<Vec<u8>, Failure> {
    export_project_to_pdf_with(pages, &[], options)
}

/// Como [`export_project_to_pdf`], com páginas SVG extra no fim (a lista de peças).
pub fn export_project_to_pdf_with(
    pages: &[ProjectPage],
    extra_svgs: &[String],
    options: impl Into<ExportOptions>,
) -> Result<Vec<u8>, Failure> {
    let opts = options.into();
    if pages.is_empty() {
        return Err(crate::failure!(
            "Nenhuma página disponível no projeto para exportar."
        ));
    }

    if pages.len() == 1 && extra_svgs.is_empty() {
        return export_doc_to_pdf(&pages[0].doc, None, opts);
    }

    let svgs: Vec<String> = pages
        .iter()
        .map(|p| export_to_svg(&p.doc, None, opts))
        .chain(extra_svgs.iter().cloned())
        .collect();

    let usvg_opt = create_usvg_options();
    let mut pdf = pdf_writer::Pdf::new();
    pdf.set_version(1, 4);
    let mut alloc = pdf_writer::Ref::new(1);
    let catalog_id = alloc.bump();
    let page_tree_id = alloc.bump();

    let mut page_ids = Vec::with_capacity(svgs.len());
    let mut page_chunks = Vec::with_capacity(svgs.len());

    for (page_idx, svg) in svgs.iter().enumerate() {
        let tree = resvg::usvg::Tree::from_str(svg, &usvg_opt).map_err(
            |e| crate::failure!("Falha ao converter a folha {} em PDF: {}", page_idx + 1; e),
        )?;
        let (svg_chunk, raw_svg_id) =
            svg2pdf::to_chunk(&tree, svg2pdf::ConversionOptions::default());

        let page_id = alloc.bump();
        let content_id = alloc.bump();

        let mut id_map = std::collections::HashMap::new();
        let renumbered_chunk =
            svg_chunk.renumber(|old| *id_map.entry(old).or_insert_with(|| alloc.bump()));
        let svg_xobj_id = *id_map.get(&raw_svg_id).ok_or_else(|| {
            crate::failure!(
                "Falha ao converter a folha {} em PDF: o desenho não foi encontrado",
                page_idx + 1
            )
        })?;

        let svg_w = tree.size().width();
        let svg_h = tree.size().height();

        let page_w_pt = 841.89_f32;
        let page_h_pt = 595.28_f32;

        let scale_x = page_w_pt / svg_w;
        let scale_y = page_h_pt / svg_h;
        let fit_scale = scale_x.min(scale_y);

        let final_w = svg_w * fit_scale;
        let final_h = svg_h * fit_scale;
        let offset_x = (page_w_pt - final_w) * 0.5;
        let offset_y = (page_h_pt - final_h) * 0.5;

        let svg_name = pdf_writer::Name(b"SvgSheet");

        let mut pdf_page = pdf.page(page_id);
        pdf_page.media_box(pdf_writer::Rect::new(0.0, 0.0, page_w_pt, page_h_pt));
        pdf_page.parent(page_tree_id);
        pdf_page.contents(content_id);

        let mut resources = pdf_page.resources();
        resources.x_objects().pair(svg_name, svg_xobj_id);
        resources.finish();
        pdf_page.finish();

        let mut content = pdf_writer::Content::new();
        content.save_state();
        content.transform([fit_scale, 0.0, 0.0, fit_scale, offset_x, offset_y]);
        content.x_object(svg_name);
        content.restore_state();

        let stream_bytes = content.finish();
        let mut encoder = ZlibEncoder::new(Vec::new(), Compression::default());
        encoder.write_all(&stream_bytes)?;
        let compressed_stream = encoder.finish()?;

        pdf.stream(content_id, &compressed_stream)
            .filter(pdf_writer::Filter::FlateDecode)
            .finish();

        page_ids.push(page_id);
        page_chunks.push(renumbered_chunk);
    }

    pdf.catalog(catalog_id).pages(page_tree_id);
    pdf.pages(page_tree_id)
        .kids(page_ids)
        .count(svgs.len() as i32);

    for chunk in page_chunks {
        pdf.extend(&chunk);
    }

    Ok(pdf.finish())
}

/// Exporta uma folha em formato CADe_SIMU original (.cad) em bytes CP-1252.
/// Se `include_cajetin` for falso, os campos do cajetín são limpos antes da gravação.
pub fn export_to_cad(doc: &SchematicDocument, include_cajetin: bool) -> Vec<u8> {
    if include_cajetin {
        crate::io::serialize_cad_bytes(doc)
    } else {
        let mut clean_doc = doc.clone();
        clean_doc.title_block = crate::model::TitleBlock {
            drawn_date: String::new(),
            drawn_by: String::new(),
            checked_date: String::new(),
            checked_by: String::new(),
            entity: String::new(),
            title: String::new(),
            subtitle: String::new(),
            sheet: String::new(),
            file_ref: String::new(),
            signature: String::new(),
        };
        crate::io::serialize_cad_bytes(&clean_doc)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::io::build_dol_starter_preset;

    #[test]
    fn test_export_to_svg_contains_valid_xml_and_elements() {
        let doc = build_dol_starter_preset();
        let svg = export_to_svg(&doc, None, true);

        assert!(svg.starts_with("<?xml version=\"1.0\""));
        assert!(svg.contains("<svg"));
        assert!(svg.ends_with("</svg>\n"));
        // Cajetín estruturado ativado
        assert!(svg.contains("Entidade:"));
        assert!(svg.contains("Partida Direta Trifasica"));
        // Wires e componentes
        assert!(svg.contains("<line"));
        assert!(svg.contains("-Q1"));
        // Grupo de cantos arredondados
        assert!(svg.contains("<g stroke-linecap=\"round\" stroke-linejoin=\"round\">"));
        // Bornes desligados por padrão
        assert!(!svg.contains("#d32f2f"));
    }

    #[test]
    fn test_export_to_svg_without_cajetin() {
        let doc = build_dol_starter_preset();
        let svg = export_to_svg(&doc, None, false);

        assert!(svg.starts_with("<?xml version=\"1.0\""));
        assert!(!svg.contains("Entidade:"));
        assert!(!svg.contains("Partida Direta Trifasica"));
        // Mas contém os componentes do circuito
        assert!(svg.contains("-Q1"));
    }

    #[test]
    fn exportar_com_simulacao_mostra_tensao_e_pecas_acionadas() {
        let mut doc = build_dol_starter_preset();
        let tag_id = |doc: &SchematicDocument, tag: &str| {
            doc.items
                .iter()
                .find(|i| i.tag.trim() == tag)
                .map(|i| i.id)
                .unwrap()
        };
        let (q1, s1) = (tag_id(&doc, "-Q1"), tag_id(&doc, "-S1"));
        crate::sim::step_simulation(&mut doc, 0);
        crate::sim::press_component_on_sim(&mut doc, q1);
        crate::sim::press_component_on_sim(&mut doc, s1);
        crate::sim::step_simulation(&mut doc, 40);
        crate::sim::release_component_on_sim(&mut doc, s1);
        crate::sim::step_simulation(&mut doc, 40);

        let quiet = export_to_svg(&doc, None, ExportOptions::default());
        let live = export_to_svg(
            &doc,
            None,
            ExportOptions {
                simulation: true,
                ..Default::default()
            },
        );
        assert_ne!(quiet, live, "a simulação muda o desenho");
        let l1 = crate::wires::hex(crate::wires::DEFAULT_WIRE_COLORS.l1);
        assert!(
            live.contains(&format!("stroke=\"{l1}\"")),
            "fio L1 com tensão"
        );
        assert!(live.contains("#16a34a"), "peça acionada a verde");
        assert!(!quiet.contains("#16a34a"));
    }

    #[test]
    fn os_fios_levam_a_cor_do_condutor() {
        let mut doc = build_dol_starter_preset();
        let colors = crate::wires::DEFAULT_WIRE_COLORS;
        let draw = |doc: &SchematicDocument, wires, simulation| {
            let options = ExportOptions {
                wires,
                simulation,
                ..Default::default()
            };
            export_to_svg(doc, None, options)
        };
        let on = |sheet| WireInk::Conductors { colors, sheet };
        let svg = draw(&doc, on(0xFFFFFF), false);
        for rgb in [
            colors.l1,
            colors.l2,
            colors.l3,
            colors.n,
            colors.pe,
            colors.pe_stripe,
        ] {
            let stroke = format!("stroke=\"{}\"", crate::wires::hex(rgb));
            assert!(svg.contains(&stroke), "falta {stroke}");
        }
        assert_eq!(
            svg.matches("<line class=\"fio\"").count(),
            doc.items.iter().filter(|i| i.is_wire()).count()
                + svg.matches("stroke-dasharray=\"8 8\"").count(),
            "cada fio uma vez, sem contorno numa folha branca"
        );
        assert!(
            draw(&doc, on(0x1C1D21), false).contains("#CBD5E1"),
            "o preto do L2 ganha contorno numa folha escura"
        );

        // Desligadas: nem o tipo nem a cor própria aparecem.
        let wire = doc.items.iter_mut().find(|i| i.is_wire()).unwrap();
        wire.color = 0x12AB34;
        assert!(draw(&doc, on(0xFFFFFF), false).contains("#12AB34"));
        let plain = draw(&doc, WireInk::Plain, false);
        assert!(!plain.contains("fio") && !plain.to_uppercase().contains("#12AB34"));

        // Na simulação, sem tensão os fios ficam esbatidos.
        crate::sim::step_simulation(&mut doc, 0);
        assert!(draw(&doc, on(0xFFFFFF), true).contains("opacity=\"0.45\""));
    }

    #[test]
    fn test_export_to_svg_with_terminals_and_monochrome() {
        let doc = build_dol_starter_preset();
        let options = ExportOptions {
            language: Default::default(),
            include_cajetin: true,
            show_terminals: true,
            monochrome: true,
            simulation: false,
            wires: WireInk::ByType,
        };
        let svg = export_to_svg(&doc, None, options);

        // Com bornes ativados
        assert!(svg.contains("<circle"));
        // Modo monocromático
        assert!(!svg.contains("#8c2e1f")); // Tags em preto, sem marrom
    }

    #[test]
    fn test_export_selection_to_svg() {
        let doc = build_dol_starter_preset();
        let item_q1 = doc
            .items
            .iter()
            .find(|i| i.tag == "-Q1")
            .expect("Item -Q1 deve existir no preset");
        let svg = export_to_svg(&doc, Some(&[item_q1.id]), false);

        assert!(svg.contains("-Q1"));
        assert!(!svg.contains("Entidade:"));
    }

    #[test]
    fn test_export_to_png_produces_valid_png_bytes() {
        let doc = build_dol_starter_preset();
        let png = export_to_png(&doc, None, true, 1.0).expect("Render PNG");

        assert!(png.len() > 100);
        // Assinatura mágica do PNG: 0x89 0x50 0x4E 0x47 0x0D 0x0A 0x1A 0x0A
        assert_eq!(&png[0..8], b"\x89PNG\r\n\x1a\n");
    }

    #[test]
    fn test_export_to_pdf_vector_single_and_multipage() {
        let doc1 = build_dol_starter_preset();
        let pdf_single = export_doc_to_pdf(&doc1, None, true).expect("PDF single");

        assert!(pdf_single.starts_with(b"%PDF-"));
        assert!(pdf_single.ends_with(b"%%EOF\n") || pdf_single.ends_with(b"%%EOF"));

        // Multipage
        let page1 = ProjectPage::new(1, "Potência".to_string(), doc1.clone());
        let page2 = ProjectPage::new(2, "Comando".to_string(), doc1);
        let pdf_multi = export_project_to_pdf(&[page1, page2], true).expect("PDF multi");

        assert!(pdf_multi.starts_with(b"%PDF-"));
        assert!(pdf_multi
            .windows(b"/Count 2".len())
            .any(|w| w == b"/Count 2"));
    }

    #[test]
    fn test_export_to_cad_cajetin_toggle() {
        let doc = build_dol_starter_preset();
        let cad_with = export_to_cad(&doc, true);
        let cad_without = export_to_cad(&doc, false);

        let parsed_with = crate::io::parse_cad_bytes(&cad_with).expect("Parse com cajetin");
        let parsed_without = crate::io::parse_cad_bytes(&cad_without).expect("Parse sem cajetin");

        assert_eq!(parsed_with.title_block.title, "Partida Direta Trifasica");
        assert_eq!(parsed_without.title_block.title, "");
    }

    #[test]
    fn test_export_vector_primitives_arc_and_ellipse() {
        // Comandos ARCO do botão cogumelo, desenhados sem passar pelo SVG da peça.
        let mut arc = String::new();
        let cmds = crate::symbols::find_symbol(8004).unwrap().idle_cmds;
        render_symbol_primitives_to_svg(&mut arc, 50, 50, 0, cmds, "#111827", None, 1.6, 8.0);
        assert!(arc.contains("<path d=\"M ") && arc.contains(" A "));

        // Comandos ELIP do interruptor, também sem passar pelo SVG da peça.
        let mut svg = String::new();
        let cmds = crate::symbols::find_symbol(2007).unwrap().idle_cmds;
        render_symbol_primitives_to_svg(&mut svg, 20, 20, 0, cmds, "#111827", None, 1.6, 8.0);
        // Deve conter ellipse com rx e ry reais e NÃO circle
        assert!(svg.contains("<ellipse "));
        assert!(svg.contains("rx=\""));
        assert!(svg.contains("ry=\""));
    }

    #[test]
    fn test_export_to_jpg_and_bmp_produce_valid_raster_bytes() {
        let doc = build_dol_starter_preset();
        let jpg = export_to_jpg(&doc, None, true, 0.5).expect("Render JPG");
        // Assinatura SOI do JPEG: FF D8 FF
        assert!(jpg.len() > 200);
        assert_eq!(&jpg[0..3], &[0xFF, 0xD8, 0xFF]);

        let bmp = export_to_bmp(&doc, None, true, 0.5).expect("Render BMP");
        // Assinatura mágica BMP: 'BM'
        assert!(bmp.len() > 200);
        assert_eq!(&bmp[0..2], b"BM");
    }

    #[test]
    fn test_export_to_dxf_contains_entities_and_layers() {
        let doc = build_dol_starter_preset();
        let dxf_bytes = export_to_dxf(&doc, None, true);
        let dxf = String::from_utf8(dxf_bytes).expect("DXF ASCII válido");
        assert!(dxf.contains("AC1009"));
        assert!(dxf.contains("ENTITIES"));
        assert!(dxf.contains("LINE"));
        assert!(dxf.contains("-KM1"));
        assert!(dxf.contains("EOF"));
    }

    #[test]
    fn test_export_graphic_primitives_svg_and_dxf() {
        use crate::model::{SchematicDocument, SchematicItem};

        let mut doc = SchematicDocument::default();
        let mut t_inline = SchematicItem::new_symbol(1, 8, 20, 20, "");
        t_inline.trailing_str = "LinhaLivre".to_string();
        doc.items.push(t_inline);

        let mut t_box = SchematicItem::new_symbol(2, 8, 20, 35, "");
        t_box.subvariant = 1;
        t_box.x2 = 80;
        t_box.y2 = 55;
        t_box.trailing_str = "CampoCaixa".to_string();
        doc.items.push(t_box);

        let mut circle = SchematicItem::new_symbol(3, 3, 100, 40, "");
        circle.x2 = 120;
        circle.y2 = 60;
        doc.items.push(circle);

        let mut arc = SchematicItem::new_symbol(4, 10, 140, 40, "");
        arc.x2 = 160;
        arc.y2 = 60;
        arc.aux_coords[0] = 0;
        arc.aux_coords[1] = 120;
        doc.items.push(arc);

        let svg = export_to_svg(&doc, None, false);
        assert!(svg.contains("LinhaLivre"));
        assert!(svg.contains("CampoCaixa"));
        assert!(svg.contains("<circle "));
        assert!(svg.contains("<path d=\"M "));

        let dxf = String::from_utf8(export_to_dxf(&doc, None, false)).expect("DXF texto");
        assert!(dxf.contains("LinhaLivre"));
        assert!(dxf.contains("CampoCaixa"));
        assert!(dxf.contains("CIRCLE"));
        assert!(dxf.contains("ARC"));
    }

    #[test]
    fn test_export_styled_and_rotated_text_svg_dxf() {
        use crate::model::{SchematicDocument, SchematicItem};

        let mut doc = SchematicDocument::default();
        let mut title = SchematicItem::new_graphic(1, 8, 30, 40, 90, 60);
        title.subvariant = 1;
        title.trailing_str = "Comando\nPrincipal".to_string();
        title.extra_int1 = -32; // 6.4 u
        title.set_text_bold(true);
        title.orientation = 1; // 90 deg CW
        title.color = 0x2563EB;
        title.sync_text_bounds();
        doc.items.push(title);

        let svg = export_to_svg(&doc, None, false);
        assert!(svg.contains("Comando"));
        assert!(svg.contains("Principal"));
        assert!(svg.contains("<tspan"));
        assert!(svg.contains("font-weight=\"700\""));
        assert!(svg.contains("rotate(90 "));
        assert!(svg.contains("#2563eb"));

        let dxf = String::from_utf8(export_to_dxf(&doc, None, false)).expect("DXF texto");
        assert!(dxf.contains("Comando"));
        assert!(dxf.contains("Principal"));
        assert!(dxf.contains("50\n270.0"));

        let pdf = export_doc_to_pdf(&doc, None, true).expect("PDF com texto rotacionado");
        assert!(pdf.starts_with(b"%PDF-"));
    }

    #[test]
    fn test_export_styled_graphic_vectors_svg_dxf_pdf() {
        use crate::model::{SchematicDocument, SchematicItem};

        let mut doc = SchematicDocument::default();

        let mut line = SchematicItem::new_graphic(1, 1, 40, 40, 160, 40);
        line.extra_int1 = 1; // Tracejado
        line.extra_int2 = 20; // 2.0 px
        doc.items.push(line);

        let mut rect = SchematicItem::new_graphic(2, 2, 50, 60, 170, 130);
        rect.subvariant = 1; // Arredondado
        rect.show_value = 1; // Preenchimento translúcido
        rect.extra_int1 = 2; // Pontilhado
        rect.extra_int2 = 25; // 2.5 px
        doc.items.push(rect);

        let mut ellipse = SchematicItem::new_graphic(3, 3, 200, 60, 300, 120);
        ellipse.show_value = 1;
        ellipse.extra_int1 = 3; // Traço-Ponto
        ellipse.extra_int2 = 15; // 1.5 px
        doc.items.push(ellipse);

        let mut arc = SchematicItem::new_graphic(4, 10, 220, 150, 280, 210);
        arc.aux_coords[0] = 0;
        arc.aux_coords[1] = 180;
        arc.extra_int1 = 1;
        arc.extra_int2 = 20;
        arc.rotate_graphic_90_cw();
        doc.items.push(arc);

        let svg = export_to_svg(&doc, None, false);
        assert!(svg.contains(r#"stroke-dasharray="6,4""#));
        assert!(svg.contains(r#"stroke-dasharray="2,3""#));
        assert!(svg.contains(r#"stroke-dasharray="8,3,2,3""#));
        assert!(svg.contains(r#"stroke-width="2.00""#));
        assert!(svg.contains(r#"stroke-width="2.50""#));
        assert!(svg.contains(r#"fill-opacity="0.12""#));
        assert!(svg.contains(r#"rx="#));
        assert!(svg.contains("<ellipse"));
        assert!(svg.contains("<path d=\"M"));

        let dxf = String::from_utf8(export_to_dxf(&doc, None, false)).expect("DXF vetores");
        assert!(dxf.contains("LTYPE"));
        assert!(dxf.contains("DASHED"));
        assert!(dxf.contains("DOTTED"));
        assert!(dxf.contains("DASHDOT"));
        assert!(dxf.contains("0\nARC\n"));

        let pdf = export_doc_to_pdf(&doc, None, true).expect("PDF com vetores estilizados");
        assert!(pdf.starts_with(b"%PDF-"));
    }
}
