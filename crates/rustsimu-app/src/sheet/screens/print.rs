//! Imprimir, com a página à vista antes.

use std::path::PathBuf;

use slint::ComponentHandle;

use super::export::{parts_pdf_pages, Job};
use super::{choice, open_form, toggle, Form};
use crate::app::state::State;
use crate::{AppWindow, FormField};
use rustsimu_core::export::{ExportFormat, ExportJob, ExportOptions, ExportScope};

/// O PDF a imprimir está pronto: o Android mostra a impressão; o computador abre-o no
/// visualizador do sistema, que imprime.
pub(super) fn print_ready(ui: &AppWindow, s: &State, path: PathBuf) {
    if s.folders.device {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        ui.app()
            .invoke_print_file(path.to_string_lossy().as_ref().into(), name.into());
        ui.app().set_status(String::new().into());
        return;
    }
    #[cfg(not(target_os = "android"))]
    {
        let text = match crate::app::desktop::open_document(&path) {
            Ok(()) => s.lang.format(
                "PDF de impressão gerado em '{}' e enviado ao visualizador do sistema.",
                &[&path.display()],
            ),
            Err(_) => s.lang.format("Salvo em {}", &[&path.display()]),
        };
        ui.app().set_status(text.into());
    }
}

/// O que se escolheu na janela Imprimir; fica para a próxima vez.
#[derive(Debug, Clone, Copy)]
pub struct PrintChoice {
    pub whole: bool,
    pub cajetin: bool,
    pub parts: bool,
    pub monochrome: bool,
}

impl Default for PrintChoice {
    fn default() -> Self {
        Self {
            whole: false,
            cajetin: true,
            parts: true,
            monochrome: false,
        }
    }
}

/// Intervalo e folha (com várias folhas) e as três caixas, com a prévia por cima.
pub fn print_dialog(ui: &AppWindow, s: &mut State) {
    if s.editor.pages.is_empty() {
        return;
    }
    let c = s.print;
    let lang = s.lang;
    let mut fields = Vec::new();
    if s.editor.pages.len() > 1 {
        let ranges = [ExportScope::Page, ExportScope::Project]
            .map(|r| lang.tr(r.label()).to_string())
            .to_vec();
        fields.push(choice(s, "Intervalo de impressão", ranges, c.whole.into()));
        let names = s.editor.pages.iter().enumerate();
        let names = names
            .map(|(i, p)| lang.format("Folha {}: {}", &[&(i + 1), &p.name]))
            .collect();
        fields.push(choice(s, "Folha a imprimir", names, s.editor.active));
    }
    fields.extend([
        toggle(s, "Incluir moldura e carimbo", c.cajetin),
        toggle(
            s,
            "Incluir a lista de peças no fim (projeto completo)",
            c.parts,
        ),
        toggle(s, "Preto e branco (alto contraste)", c.monochrome),
    ]);
    open_form(ui, s, Form::Print, "Visualizar impressão", fields);
    print_preview(ui, s, c, s.editor.active);
}

pub(super) fn print_choice(s: &State, fields: &[FormField]) -> (PrintChoice, usize) {
    let n = fields.len();
    let many = n == 5;
    let on = |i: usize| fields[i].choice == 1;
    let choice = PrintChoice {
        whole: many && on(0),
        cajetin: on(n - 3),
        parts: on(n - 2),
        monochrome: on(n - 1),
    };
    let page = if many {
        fields[1].choice.max(0) as usize
    } else {
        s.editor.active
    };
    (choice, page.min(s.editor.pages.len() - 1))
}

fn print_options(s: &State, c: PrintChoice) -> ExportOptions {
    ExportOptions {
        language: s.lang,
        include_cajetin: c.cajetin,
        monochrome: c.monochrome,
        ..Default::default()
    }
}

/// A folha escolhida como sai na impressão, pequena.
pub(super) fn print_preview(ui: &AppWindow, s: &State, c: PrintChoice, page: usize) {
    use rustsimu_core::export::{export_to_svg, render_svg_to_fit};
    let doc = &s.editor.pages[page].doc;
    let svg = export_to_svg(doc, None, print_options(s, c));
    // O tamanho da caixa na janela: reduzida depois, perdia as linhas finas.
    let density = ui.window().scale_factor();
    let Ok(pixmap) = render_svg_to_fit(&svg, 392.0 * density, 172.0 * density) else {
        return;
    };
    ui.app().set_form_preview(image_of(&pixmap));
}

pub(crate) fn image_of(pixmap: &resvg::tiny_skia::Pixmap) -> slint::Image {
    let buffer = slint::SharedPixelBuffer::<slint::Rgba8Pixel>::clone_from_slice(
        pixmap.data(),
        pixmap.width(),
        pixmap.height(),
    );
    slint::Image::from_rgba8_premultiplied(buffer)
}

/// Imprime (ou, sem `print`, guarda o PDF que se imprimiria).
pub(super) fn print(ui: &AppWindow, s: &mut State, c: PrintChoice, page: usize, print: bool) {
    let pages = s.editor.pages.clone();
    let parts_pages = if c.parts {
        parts_pdf_pages(s)
    } else {
        Vec::new()
    };
    let options = print_options(s, c);
    let job = ExportJob::print(&pages, page, c.whole, options, &parts_pages);
    let (scope, options, with_parts) = (job.scope, job.options, !job.parts_pages.is_empty());
    Job {
        page,
        format: ExportFormat::Pdf,
        scope,
        options,
        selection: Vec::new(),
        parts_pages: if with_parts { parts_pages } else { Vec::new() },
        pages,
    }
    .spawn(ui, s, print);
}
