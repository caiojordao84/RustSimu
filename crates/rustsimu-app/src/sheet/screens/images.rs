//! Pôr uma imagem ou a tabela de peças na folha.

use crate::app::state::State;
use crate::sheet::editor::Tool;
use crate::AppWindow;
use rustsimu_core::editing;

/// Inserir › Imagem...: abre o seletor de imagens.
pub fn insert_image(ui: &AppWindow, s: &mut State) {
    if s.running {
        return;
    }
    #[cfg(not(target_os = "android"))]
    if !s.folders.device {
        crate::app::desktop::pick_sheet_image(ui, s.lang);
        return;
    }
    s.shelf.forget_picking();
    s.picking_sheet_image = true;
    ui.app().invoke_pick_image();
}

/// Extensões que contam como imagem a pôr na folha.
const IMAGE_TYPES: [&str; 6] = ["png", "jpg", "jpeg", "bmp", "svg", "webp"];

/// O ficheiro que o seletor do Android devolveu é a imagem pedida para a folha?
/// Cancelar o seletor não avisa a aplicação: um projeto que chegue depois abre-se.
pub fn wants_sheet_image(s: &mut State, path: &std::path::Path) -> bool {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default();
    std::mem::take(&mut s.picking_sheet_image)
        && IMAGE_TYPES.contains(&ext.to_ascii_lowercase().as_str())
}

/// Põe a imagem `path` no centro da folha que está à vista. No aparelho e no navegador, o
/// ficheiro do seletor é uma cópia temporária: guarda-se outra na pasta privada da aplicação.
pub fn sheet_image(ui: &AppWindow, s: &mut State, path: std::path::PathBuf) {
    if s.running {
        return;
    }
    let path = match (&s.folders.private, s.folders.inside()) {
        (Some(private), true) => {
            let dir = private.join("imagens");
            let kept = dir.join(path.file_name().unwrap_or_default());
            let copied = rustsimu_core::base::disk::create_dir_all(&dir)
                .and_then(|_| rustsimu_core::base::disk::copy(&path, &kept));
            if let Err(e) = copied {
                let text = s.lang.format("Não abriu o arquivo: {}", &[&e]);
                ui.app().set_status(text.into());
                return;
            }
            kept
        }
        _ => path,
    };
    let size = rustsimu_core::base::disk::read(&path)
        .map(|bytes| editing::image_size(&bytes))
        .unwrap_or((48, 36));
    let (cx, cy) = s
        .view
        .to_world(ui.get_sheet_width() / 2.0, ui.get_sheet_height() / 2.0);
    let at = s
        .editor
        .grid_point(cx - size.0 as f32 / 2.0, cy - size.1 as f32 / 2.0);
    let mut id = 0;
    s.editor.set_tool(Tool::Select);
    s.editor
        .edit(|doc| id = editing::place_image(doc, &path, at, size));
    s.editor.select(Some(id));
    s.moved = true;
    crate::sheet::edit::edited(ui, s);
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let text = s.lang.format("Imagem '{}' inserida na folha.", &[&name]);
    ui.app().set_status(text.into());
}

/// Inserir › Tabela de peças: põe-na no centro da folha que está à vista.
pub fn insert_parts_table(ui: &AppWindow, s: &mut State) {
    if s.running {
        return;
    }
    let (w, h) = (ui.get_sheet_width(), ui.get_sheet_height());
    let center = s.view.to_world(w / 2.0, h / 2.0);
    s.editor.insert_parts_table(center);
    s.moved = true;
    crate::sheet::edit::edited(ui, s);
    let text = "Tabela de peças inserida. Nas propriedades, escolha as peças que ela mostra.";
    ui.app().set_status(s.lang.tr(text).into());
}
