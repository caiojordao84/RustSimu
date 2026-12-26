//! Levar a folha para fora do programa: SVG, PNG, JPG, BMP, DXF, PDF e CAD.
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

mod dxf;
mod images;
mod pdf;
pub mod project_reports;
mod svg;

use std::fmt;

use crate::model::{ProjectPage, SchematicDocument};
use crate::text::failure::Failure;

pub use dxf::export_to_dxf;
pub use images::{
    export_drawn_region_to_bmp, export_drawn_region_to_png, export_drawn_region_to_svg,
    export_to_bmp, export_to_jpg, export_to_png, render_svg_to_fit, render_svg_to_pixmap,
};
pub use pdf::{document_to_pdf, export_doc_to_pdf, export_project_to_pdf_with, svgs_to_pdf};
pub use svg::export_to_svg;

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
        colors: crate::project::wires::WireColors,
        sheet: u32,
    },
}

/// Opções completas de exportação gráfica (SVG, PNG, PDF).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExportOptions {
    /// Idioma dos rótulos da moldura. Os valores da folha são do projeto.
    pub language: crate::text::i18n::AppLanguage,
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
    /// Páginas da lista de peças no fim do PDF do projeto (ver [`parts_list_svgs_with`]).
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
    pub fn file_name(&self, lang: crate::text::i18n::AppLanguage, stem: &str) -> String {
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

/// Páginas da lista de peças, com as fotografias dos artigos.
pub fn parts_list_svgs_with(
    lang: crate::text::i18n::AppLanguage,
    rows: &[crate::project::parts::Row],
    currency: &str,
    title: &str,
    photos: &crate::library::articles::Photos,
) -> Vec<String> {
    use crate::export::project_reports as reports;
    let list = reports::parts_list_with(lang, rows, currency, photos);
    reports::parts_pages(lang, &list, title)
}

/// Exporta uma folha em formato CADe_SIMU original (.cad) em bytes CP-1252.
/// Se `include_cajetin` for falso, os campos do cajetín são limpos antes da gravação.
pub fn export_to_cad(doc: &SchematicDocument, include_cajetin: bool) -> Vec<u8> {
    if include_cajetin {
        crate::files::cad::serialize_cad_bytes(doc)
    } else {
        let mut clean_doc = doc.clone();
        clean_doc.title_block = crate::model::TitleBlock::blank(String::new());
        crate::files::cad::serialize_cad_bytes(&clean_doc)
    }
}

#[cfg(test)]
mod tests;
