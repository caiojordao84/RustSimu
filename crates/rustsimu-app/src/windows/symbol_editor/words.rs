//! O que o editor de símbolos escreve à volta do desenho: os títulos, o que fazer a seguir e as
//! medidas.

use rustsimu_core::library::libraries::editor::{Kind, Look, Measure, SymbolEditor, Tool};
use rustsimu_core::text::i18n::AppLanguage;

pub fn tool_name(lang: AppLanguage, tool: Tool) -> &'static str {
    match tool {
        Tool::Select => lang.tr("Símbolo"),
        Tool::Line => lang.tr("Linha"),
        Tool::Polyline => lang.tr("Polilinha"),
        Tool::Rect => lang.tr("Retângulo"),
        Tool::Circle => lang.tr("Círculo"),
        Tool::Arc => lang.tr("Arco"),
        Tool::Text => lang.tr("Texto"),
        Tool::Terminal => lang.tr("Borne"),
    }
}

fn kind_name(lang: AppLanguage, kind: Kind) -> &'static str {
    match kind {
        Kind::Line => lang.tr("Linha"),
        Kind::Polyline => lang.tr("Polilinha"),
        Kind::Arc => lang.tr("Arco"),
        Kind::Polygon => lang.tr("Figura"),
        Kind::Circle => lang.tr("Círculo"),
        Kind::Ellipse => lang.tr("Elipse"),
        Kind::Rect => lang.tr("Retângulo"),
        Kind::Text => lang.tr("Texto"),
    }
}

/// O título das propriedades.
pub fn heading(lang: AppLanguage, e: &SymbolEditor, look: &Look) -> String {
    match (look.shapes + look.terminals, look.kind, look.terminal) {
        (0, ..) => tool_name(lang, e.tool()).to_string(),
        (_, Some(kind), _) => kind_name(lang, kind).to_string(),
        (_, _, Some(_)) => lang.tr("Borne").to_string(),
        (n, ..) => lang.format("Selecionados: {}", &[&n]),
    }
}

/// O que fazer a seguir, na barra de baixo.
pub fn hint(lang: AppLanguage, desktop: bool, e: &SymbolEditor, look: &Look) -> String {
    let started = e.is_drawing();
    let text = match e.tool() {
        _ if !e.is_editable() => lang.tr("Escolha como começa o desenho da peça acionada."),
        Tool::Select if e.is_blank() => lang.tr("Escolha uma ferramenta para começar a desenhar."),
        Tool::Select if look.shapes + look.terminals == 0 => match desktop {
            true => {
                lang.tr("Clique em uma linha para selecioná-la, ou arraste em volta de várias.")
            }
            false => lang
                .tr("Toque em uma linha para selecioná-la. Um toque longo seleciona mais de uma."),
        },
        Tool::Select if look.kind == Some(Kind::Arc) => {
            lang.tr("Puxe o ponto do meio para abrir ou fechar o arco.")
        }
        Tool::Select if e.handles().is_empty() => lang.tr("Arraste para mover."),
        Tool::Select => lang.tr("Arraste para mover. Puxe os pontos azuis para mudar a forma."),
        Tool::Line if started => lang.tr("Marque o fim da linha."),
        Tool::Line => lang.tr("Marque o início e o fim da linha, ou arraste."),
        Tool::Polyline if started => {
            lang.tr("Marque o canto seguinte. No último, conclui; no primeiro, fecha a figura.")
        }
        Tool::Polyline => lang.tr("Marque os cantos, um de cada vez."),
        Tool::Rect if started => lang.tr("Marque o canto oposto."),
        Tool::Rect => lang.tr("Marque dois cantos opostos, ou arraste."),
        Tool::Circle if started => lang.tr("Marque até onde vai o círculo."),
        Tool::Circle => lang.tr("Marque o centro e a borda, ou arraste do centro para fora."),
        Tool::Arc if started => lang.tr("Marque a outra ponta do arco."),
        Tool::Arc => lang.tr("Marque as duas pontas do arco. Depois puxe o ponto do meio."),
        Tool::Text => lang.tr("Marque onde fica o texto."),
        Tool::Terminal => match e.may_add_terminal() {
            Ok(()) => lang.tr("Marque onde fica o borne."),
            Err(e) => return e.text_in(lang),
        },
    };
    text.to_string()
}

/// Um número sem casas a mais.
fn number(v: f32) -> String {
    match (v - v.round()).abs() < 0.05 {
        true => format!("{:.0}", v.round() + 0.0),
        false => format!("{v:.1}"),
    }
}

/// As medidas, na barra de baixo.
pub fn measure(e: &SymbolEditor) -> String {
    match e.measure() {
        Some(Measure::At((x, y))) => format!("x {}  y {}", number(x), number(y)),
        Some(Measure::Size((w, h))) => format!("{} × {}", number(w), number(h)),
        None => String::new(),
    }
}
