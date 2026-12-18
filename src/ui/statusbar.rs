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
        return "A simular: clique nos botões para os premir · F5 para parar";
    }
    if app.show_parts_list {
        return "Lista de peças: preencha modelo, marca e preço; as contas são automáticas";
    }
    match app.tool {
        EditorTool::Select => {
            "Selecionar: clique numa peça · arraste para mover · Espaço + arrastar desloca a folha"
        }
        EditorTool::DrawWire(crate::model::TUBO | crate::model::FERRAMENTA_TUBO_OLEO) => {
            "Tubo: clique num borne para começar e em cada canto · Esc larga o tubo"
        }
        EditorTool::DrawWire(_) | EditorTool::DrawWire3Phase { .. } => {
            "Fio: clique num borne para começar e em cada canto · Esc larga o fio"
        }
        EditorTool::PlaceJunction => "Nó: clique num fio · Esc volta a Selecionar",
        EditorTool::PlaceSymbol(_) | EditorTool::PlaceCanonicalSymbol(_) => {
            "Clique na folha para colocar · R roda · H e V espelham · Esc cancela"
        }
        EditorTool::PlaceText | EditorTool::PlaceTextField => {
            "Texto: clique onde o quer · Esc cancela"
        }
        EditorTool::Pan => "Arraste para deslocar a folha · Esc volta a Selecionar",
        EditorTool::ZoomWindow => "Arraste à volta da zona a ampliar",
        EditorTool::Delete => "Clique no que quer apagar · Esc volta a Selecionar",
        _ => "Arraste na folha para desenhar · Esc volta a Selecionar",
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
            "Grelha: encaixa".to_string()
        } else {
            "Grelha: livre".to_string()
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
