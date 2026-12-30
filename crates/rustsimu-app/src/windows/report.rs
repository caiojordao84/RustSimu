//! Relatório de conversão: aparece ao abrir um ficheiro de outro programa (ou ao exportar
//! para `.cad`) quando alguma peça não passou, e pode seguir para o programador como uma
//! issue no GitHub (`rustsimu_core::files::report`).

use crate::app::link::{on, Link};
use std::path::{Path, PathBuf};

use slint::{ModelRc, VecModel};

use crate::app::state::State;
use crate::sheet::screens::{export_dir, stem};
use crate::AppWindow;
use rustsimu_core::files::conversion::{self, grouped, ConversionReport};

/// Ficheiros maiores do que isto não vão no `.zip` (o GitHub aceita até 25 MB).
const MAX_FILE: u64 = 20 * 1024 * 1024;

pub struct Reported {
    pub report: ConversionReport,
    /// O ficheiro aberto, tal como veio (nome e caminho), para juntar se o utilizador quiser.
    pub original: Option<(String, PathBuf)>,
    pub images: Vec<PathBuf>,
    /// O seletor do Android está aberto para escolher uma imagem.
    pub picking: bool,
}

fn texts(lines: Vec<String>) -> ModelRc<slint::SharedString> {
    ModelRc::new(VecModel::from(
        lines.into_iter().map(Into::into).collect::<Vec<_>>(),
    ))
}

/// Depois de abrir `path`: resume na barra de estado e mostra o relatório, se for preciso.
pub fn opened(ui: &AppWindow, s: &mut State, path: &Path, original: PathBuf) {
    let Some(report) = conversion::after_opening(s.lang, path, &s.editor.pages) else {
        if let Some(note) = conversion::retired_note(s.lang, &s.editor.pages) {
            let status = format!("{} {note}", ui.app().get_status());
            ui.app().set_status(status.trim().into());
        }
        return;
    };
    let status = format!("{} {}", ui.app().get_status(), report.summary_in(s.lang));
    ui.app().set_status(status.trim().into());
    if report.is_clean() {
        return;
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    show(ui, s, report, Some((name, original)));
}

pub fn show(
    ui: &AppWindow,
    s: &mut State,
    report: ConversionReport,
    original: Option<(String, PathBuf)>,
) {
    let lang = s.lang;
    ui.app().set_report_title(report.title.as_str().into());
    let converted = lang.format(
        "Peças convertidas e prontas para simular: {}",
        &[&report.converted],
    );
    ui.app().set_report_converted(converted.into());
    ui.app()
        .set_report_drawing_only(texts(grouped(report.drawing_only.iter().cloned())));
    ui.app()
        .set_report_dropped(texts(grouped(report.dropped.iter().cloned())));
    ui.app().set_report_notes(texts(report.notes.clone()));
    ui.app().set_report_has_file(original.is_some());
    ui.app().set_report_attach_file(false);
    ui.app().set_report_comment("".into());
    ui.app().set_report_sending(false);
    s.report = Some(Reported {
        report,
        original,
        images: Vec::new(),
        picking: false,
    });
    refresh_images(ui, s);
    ui.app().set_report_open(true);
}

fn refresh_images(ui: &AppWindow, s: &State) {
    let names = s.report.iter().flat_map(|r| &r.images).map(|p| {
        p.file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default()
    });
    ui.app().set_report_images(texts(names.collect()));
}

pub fn pick_images(ui: &AppWindow, s: &mut State) {
    #[cfg(not(target_os = "android"))]
    if !s.folders.device {
        crate::app::desktop::pick_images(ui, s.lang);
        return;
    }
    if let Some(r) = &mut s.report {
        r.picking = true;
        ui.app().invoke_pick_image();
    }
}

/// O seletor do Android devolveu um ficheiro: é uma imagem do relatório? Só com a janela
/// aberta: cancelar o seletor não avisa a aplicação, e o ficheiro seguinte é um projeto.
pub fn wants_image(ui: &AppWindow, s: &mut State) -> bool {
    let picking = s
        .report
        .as_mut()
        .is_some_and(|r| std::mem::take(&mut r.picking));
    picking && ui.app().get_report_open()
}

pub fn add_image(ui: &AppWindow, s: &mut State, path: PathBuf) {
    if let Some(r) = &mut s.report {
        if !r.images.contains(&path) {
            r.images.push(path);
        }
    }
    refresh_images(ui, s);
}

pub fn remove_image(ui: &AppWindow, s: &mut State, index: usize) {
    if let Some(r) = &mut s.report {
        if index < r.images.len() {
            r.images.remove(index);
        }
    }
    refresh_images(ui, s);
}

/// Prepara a issue e, havendo anexos, o `.zip`: primeiro guarda-se o `.zip`, depois abre-se
/// a issue, onde o utilizador o arrasta.
pub fn send(ui: &AppWindow, s: &mut State) {
    let lang = s.lang;
    let Some(r) = &s.report else {
        return;
    };
    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    let mut skipped = Vec::new();
    let mut take = |name: String, path: &Path| {
        let small = rustsimu_core::base::disk::metadata(path).is_ok_and(|m| m.len() <= MAX_FILE);
        match rustsimu_core::base::disk::read(path) {
            Ok(bytes) if small => {
                let mut name = name;
                if files.iter().any(|(n, _)| *n == name) {
                    name = format!("{}-{name}", files.len() + 1);
                }
                files.push((name, bytes));
            }
            _ => skipped.push(name),
        }
    };
    if ui.app().get_report_attach_file() {
        if let Some((name, path)) = &r.original {
            take(name.clone(), path);
        }
    }
    for image in &r.images {
        let name = image
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        take(name, image);
    }
    let attached: Vec<String> = files.iter().map(|(n, _)| n.clone()).collect();
    let comment = ui.app().get_report_comment();
    let body = rustsimu_core::files::report::issue_body(lang, &r.report, &comment, &attached);
    let title = lang.format("Relatório de conversão: {}", &[&r.report.title]);
    let url = rustsimu_core::files::report::issue_url(&title, &body);
    ui.app().set_report_open(false);
    if !skipped.is_empty() {
        let text = lang.format(
            "Ficaram de fora (grandes demais ou ilegíveis): {}",
            &[&skipped.join(", ")],
        );
        ui.app().set_status(text.into());
    }
    if files.is_empty() {
        open_url(ui, s, url);
        return;
    }
    files.insert(0, (lang.tr("relatório.md").to_string(), body.into_bytes()));
    let name = lang.format("RustSimu - relatório - {}.zip", &[&stem(&s.name)]);
    let path = export_dir(s).join(&name);
    let made = rustsimu_core::base::disk::create_dir_all(export_dir(s))
        .and_then(|()| rustsimu_core::base::archive::zip(&files))
        .and_then(|zip| rustsimu_core::base::disk::write(&path, zip));
    if let Err(e) = made {
        ui.app()
            .set_status(lang.format("Não salvou: {}", &[&e]).into());
        return;
    }
    ui.app().set_status(
        lang.tr("Salve o .zip e depois arraste-o para a issue que se abre.")
            .into(),
    );
    if s.folders.device {
        *s.open_after.borrow_mut() = Some(url);
        ui.app()
            .invoke_export_file(path.to_string_lossy().as_ref().into(), name.into());
        return;
    }
    #[cfg(not(target_os = "android"))]
    crate::app::desktop::hand_over(ui, lang, path, Some(url));
}

/// Abre a issue no navegador.
pub fn open_url(ui: &AppWindow, s: &State, url: String) {
    if s.folders.device {
        ui.app().invoke_open_url(url.into());
        return;
    }
    #[cfg(not(target_os = "android"))]
    if crate::app::desktop::open_address(&url).is_err() {
        ui.app()
            .set_status(s.lang.tr("Não foi possível abrir o navegador.").into());
    }
}

/// Liga a janela.
pub(crate) fn connect(ui: &AppWindow, link: &Link) {
    on!(ui.app(), link, on_report_send, |ui, s| send(ui, s));
    on!(ui.app(), link, on_report_pick_images, |ui, s| pick_images(
        ui, s
    ));
    on!(ui.app(), link, on_report_remove_image, |ui, s, i| {
        remove_image(ui, s, i.max(0) as usize)
    });
    on!(ui.app(), link, on_report_image, |ui, s, path| add_image(
        ui,
        s,
        PathBuf::from(path.as_str())
    ));
}
