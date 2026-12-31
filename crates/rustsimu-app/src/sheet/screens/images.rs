//! Pôr uma imagem ou a tabela de peças na folha.

use crate::app::state::State;
use crate::sheet::editor::Tool;
use crate::AppWindow;
use rustsimu_core::editing;
use rustsimu_core::model::SheetImage;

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

/// Põe a imagem `path` no centro da folha que está à vista; fica dentro do projeto.
pub fn sheet_image(ui: &AppWindow, s: &mut State, path: std::path::PathBuf) {
    if s.running {
        return;
    }
    let image = match SheetImage::read(&path) {
        Ok(image) => image,
        Err(e) => {
            let text = s.lang.format("Não abriu o arquivo: {}", &[&e]);
            ui.app().set_status(text.into());
            return;
        }
    };
    let name = image.name().to_string();
    let (w, h) = (ui.get_sheet_width(), ui.get_sheet_height());
    let center = s.view.to_world(w / 2.0, h / 2.0);
    let mut id = 0;
    s.editor.set_tool(Tool::Select);
    s.editor
        .edit(|doc| id = editing::place_image(doc, image, center));
    s.editor.select(Some(id));
    s.moved = true;
    crate::sheet::edit::edited(ui, s);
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
