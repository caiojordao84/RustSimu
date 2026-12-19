use iced::widget::{container, horizontal_space, row, text};
use iced::{Alignment, Element, Length, Padding};

use crate::app::{CadeSimuApp, Message};
use crate::canvas_view::EditorTool;
use crate::theme::{self, tokens, STATUS_H, UI};

/// Zoom como a barra o mostra (100 % = folha à escala do CADe_SIMU).
pub fn zoom_percent(zoom: f32) -> i32 {
    (zoom * 31.25).round() as i32
}

/// O que a ferramenta em uso espera do utilizador.
pub fn tool_hint(app: &CadeSimuApp) -> &'static str {
    if app.sim_running {
        return app
            .language
            .tr("Clique nos botões para acioná-los · F5 para parar");
    }
    if app.show_parts_list {
        return app
            .language
            .tr("Informe modelo, marca e preço · Cálculo automático");
    }
    match app.tool {
        EditorTool::Select => app
            .language
            .tr("Clique para selecionar · Arraste para mover · Espaço + arrastar desloca a folha"),
        EditorTool::DrawWire(crate::model::TUBO | crate::model::FERRAMENTA_TUBO_OLEO) => app
            .language
            .tr("Tubo · Clique na conexão e em cada curva · Esc para terminar"),
        EditorTool::DrawWire(_) | EditorTool::DrawWire3Phase { .. } => app
            .language
            .tr("Fio · Clique no borne e em cada canto · Esc para terminar"),
        EditorTool::PlaceJunction => app
            .language
            .tr("Nó · Clique em um fio · Esc volta a Selecionar"),
        EditorTool::PlaceSymbol(_) | EditorTool::PlaceCanonicalSymbol(_) => app
            .language
            .tr("Clique para inserir · R gira · H e V espelham · Esc cancela"),
        EditorTool::PlaceText | EditorTool::PlaceTextField => {
            app.language.tr("Clique para inserir texto · Esc cancela")
        }
        EditorTool::Pan => app
            .language
            .tr("Arraste para deslocar a folha · Esc volta a Selecionar"),
        EditorTool::ZoomWindow => app.language.tr("Arraste ao redor da área a ampliar"),
        EditorTool::Delete => app
            .language
            .tr("Clique para excluir · Esc volta a Selecionar"),
        _ => app
            .language
            .tr("Arraste na folha para desenhar · Esc volta a Selecionar"),
    }
}

pub fn view_statusbar<'a>(app: &'a CadeSimuApp) -> Element<'a, Message> {
    let t = tokens(&app.theme());
    let sim = app.sim_running;
    let fg = if sim { t.on_accent } else { t.text2 };
    let small = |s: String| text(s).size(11.5).font(UI).color(fg);

    let mut r = row![small(tool_hint(app).to_string())]
        .spacing(22)
        .align_y(Alignment::Center);
    if !app.status_msg.is_empty() && !sim {
        r = r.push(
            text(app.status_msg.clone())
                .size(11.5)
                .font(UI)
                .color(t.text2)
                .width(Length::Fill),
        );
    } else {
        r = r.push(horizontal_space());
    }
    r = r
        .push(small(format!(
            "X {} · Y {}",
            app.cursor_world.0, app.cursor_world.1
        )))
        .push(small(if app.snap_to_grid {
            app.language.tr("Ajuste ativo").to_string()
        } else {
            app.language.tr("Ajuste inativo").to_string()
        }))
        .push(small(format!("{} %", zoom_percent(app.zoom))));

    container(r)
        .style(if sim { theme::sim_band } else { theme::bar })
        .height(STATUS_H)
        .padding(Padding::from([0.0, 12.0]))
        .align_y(iced::alignment::Vertical::Center)
        .width(Length::Fill)
        .into()
}
