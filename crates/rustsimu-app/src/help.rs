//! Ajuda: a lista dos atalhos e "Sobre o RustSimu". A lista é a do núcleo
//! (`rustsimu_core::help`), a mesma do Iced; no tablet e no telemóvel começa pelos gestos
//! dos dedos e não mostra o rato.

use std::rc::Rc;

use rustsimu_core::help::{self, ShortcutSection, SHORTCUTS, TOUCH};
use rustsimu_core::i18n::AppLanguage;
use slint::{ModelRc, VecModel};

use crate::state::State;
use crate::{AppWindow, HelpRow};

fn rows(lang: AppLanguage, desktop: bool) -> Vec<HelpRow> {
    let mut sections: Vec<&ShortcutSection> = Vec::new();
    if !desktop {
        sections.push(&TOUCH);
    }
    sections.extend(
        SHORTCUTS
            .iter()
            .filter(|sec| desktop || sec.title != "Mouse"),
    );
    let mut rows = Vec::new();
    for sec in sections {
        rows.push(HelpRow {
            heading: true,
            keys: "".into(),
            text: lang.tr(sec.title).to_uppercase().into(),
        });
        // A procura fica com a edição, a seguir à área de transferência.
        let extra = (sec.title == "Arquivo e área de transferência").then_some(&help::XREF_SEARCH);
        for item in sec.items.iter().chain(extra) {
            rows.push(HelpRow {
                heading: false,
                keys: lang.tr(item.keys).into(),
                text: lang.tr(item.action).into(),
            });
        }
    }
    rows
}

/// Parte a lista em duas colunas de altura parecida, sem separar um grupo.
fn columns(mut rows: Vec<HelpRow>) -> (Vec<HelpRow>, Vec<HelpRow>) {
    let half = rows.len() / 2;
    let cut = (1..rows.len())
        .filter(|&i| rows[i].heading)
        .min_by_key(|i| i.abs_diff(half))
        .unwrap_or(rows.len());
    let second = rows.split_off(cut);
    (rows, second)
}

pub fn open_help(ui: &AppWindow, s: &State) {
    let (first, second) = columns(rows(s.lang, ui.get_desktop()));
    let model = |rows| ModelRc::from(Rc::new(VecModel::from(rows)));
    ui.set_help_rows(model(first));
    ui.set_help_more_rows(model(second));
    ui.set_help_open(true);
}

pub fn open_about(ui: &AppWindow, s: &State) {
    let lang = s.lang;
    let lines: Vec<slint::SharedString> = [
        help::ABOUT_TAGLINE,
        help::ABOUT_HEADING,
        help::ABOUT_FEATURES,
    ]
    .iter()
    .map(|key| lang.tr(key).into())
    .chain([help::version_line(lang, env!("CARGO_PKG_VERSION")).into()])
    .collect();
    ui.set_about_lines(ModelRc::from(Rc::new(VecModel::from(lines))));
    ui.set_about_open(true);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_tablet_comeca_pelo_toque_e_tira_o_rato() {
        let lang = AppLanguage::Pt;
        let desktop = rows(lang, true);
        assert!(desktop.iter().any(|r| r.keys == "F1"));
        assert!(desktop.iter().any(|r| r.keys == "Ctrl + F"));
        assert!(desktop.iter().any(|r| r.keys == "Alt + clique"));
        assert!(desktop.iter().any(|r| r.keys == "Ctrl + clique"));
        let tablet = rows(lang, false);
        assert!(tablet[0].heading, "começa pelo toque");
        assert_eq!(tablet[1].keys, lang.tr(TOUCH.items[0].keys));
        let mouse = lang.tr("Mouse").to_uppercase();
        assert!(!tablet.iter().any(|r| r.heading && r.text == mouse.as_str()));
    }

    #[test]
    fn as_colunas_da_ajuda_comecam_por_um_grupo() {
        for desktop in [true, false] {
            let all = rows(AppLanguage::Pt, desktop);
            let (first, second) = columns(all.clone());
            assert!(first[0].heading && second[0].heading);
            assert_eq!([first, second].concat(), all);
        }
    }
}
