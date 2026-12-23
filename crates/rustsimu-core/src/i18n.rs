//! Interface do RustSimu. Cada janela tem o seu idioma. Os códigos e nomes
//! internos de símbolos, as TAGs e os textos do utilizador não são traduzidos.

use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fmt, sync::LazyLock};

mod catalog;
mod components;

/// RE: DAT_00bd9580 (`0=ES`, `1=EN`, `2=IT`, `3=FR`, `4=PT`)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum AppLanguage {
    #[serde(rename = "es-419", alias = "Es")]
    Es = 0,
    #[serde(rename = "en-US", alias = "En")]
    En = 1,
    It = 2,
    Fr = 3,
    #[default]
    #[serde(rename = "pt-BR", alias = "Pt")]
    Pt = 4,
    #[serde(rename = "pt-PT")]
    PtPt,
}

impl AppLanguage {
    /// Idiomas disponíveis nos dois seletores da interface.
    pub const ALL: [Self; 4] = [Self::Pt, Self::PtPt, Self::Es, Self::En];

    /// O CADe_SIMU original não distingue as duas variantes do português.
    pub const CADE: [Self; 5] = [Self::Es, Self::En, Self::It, Self::Fr, Self::Pt];

    /// A língua do sistema, ou inglês se não a temos. Sem saber qual é, fica a inicial.
    pub fn from_system() -> Self {
        sys_locale::get_locale().map_or(Self::default(), |tag| Self::from_locale(&tag))
    }

    /// Língua para um código como `pt-PT`, `es_AR.UTF-8` ou `en`.
    pub fn from_locale(tag: &str) -> Self {
        let tag = tag.to_ascii_lowercase();
        let mut parts = tag.split(['-', '_', '.', '@']);
        match (parts.next().unwrap_or(""), parts.next()) {
            ("pt", None | Some("br")) => Self::Pt,
            ("pt", _) => Self::PtPt,
            ("es", _) => Self::Es,
            ("" | "c" | "posix", _) => Self::default(),
            _ => Self::En,
        }
    }

    pub fn from_cade_code(code: i32) -> Self {
        Self::CADE.get(code as usize).copied().unwrap_or_default()
    }

    pub fn to_cade_code(self) -> i32 {
        match self {
            Self::PtPt => Self::Pt as i32,
            _ => self as i32,
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            Self::Pt => "pt-BR",
            Self::PtPt => "pt-PT",
            Self::Es => "es-419",
            Self::En => "en-US",
            Self::Fr => "fr",
            Self::It => "it",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Pt => "Português (Brasil)",
            Self::PtPt => "Português (Portugal)",
            Self::Es => "Español (Latinoamérica)",
            Self::En => "English (United States)",
            Self::Fr => "Français",
            Self::It => "Italiano",
        }
    }

    fn column(self) -> usize {
        match self {
            Self::PtPt => 1,
            Self::Es => 2,
            Self::En => 3,
            _ => 0,
        }
    }

    /// Texto de interface em pt-BR ou nome original de catálogo. As entradas
    /// externas sem tradução conservam o nome fornecido pela biblioteca.
    pub fn tr(self, key: &str) -> &str {
        MESSAGES.get(key).map_or(key, |row| row[self.column()])
    }

    /// O catálogo tem este texto?
    pub fn has_text(key: &str) -> bool {
        MESSAGES.contains_key(key)
    }

    /// Substitui cada {} uma vez, pela ordem dos argumentos. Um nome de ficheiro
    /// ou uma TAG que contenha chaves nunca é interpretado como parte do formato.
    pub fn format(self, key: &str, values: &[&dyn fmt::Display]) -> String {
        use fmt::Write;
        let mut parts = self.tr(key).split("{}");
        let mut output = parts.next().unwrap_or_default().to_owned();
        debug_assert_eq!(parts.clone().count(), values.len(), "argumentos para {key}");
        for (suffix, value) in parts.zip(values) {
            write!(output, "{value}{suffix}").unwrap();
        }
        output
    }

    pub fn qet_name(self, el: &crate::canonical::CanonicalElement) -> &str {
        if let Some(row) = MESSAGES.get(el.name_pt.as_str()) {
            row[self.column()]
        } else if (self == Self::En || el.name_pt.trim().is_empty())
            && !el.name_en.trim().is_empty()
        {
            &el.name_en
        } else {
            &el.name_pt
        }
    }
}

type Row = [&'static str; 4];

static MESSAGES: LazyLock<HashMap<&str, &Row>> = LazyLock::new(|| {
    catalog::MESSAGES
        .iter()
        .map(|row| (row[0], row))
        .chain(components::NAMES.iter().map(|(key, row)| (*key, row)))
        .collect()
});

impl fmt::Display for AppLanguage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label())
    }
}

/// Campos públicos mantidos para a API de compatibilidade do CADe_SIMU.
#[derive(Debug, Clone, Copy)]
pub struct I18n {
    pub menu_file: &'static str,
    pub menu_edit: &'static str,
    pub menu_project: &'static str,
    pub menu_view: &'static str,
    pub menu_settings: &'static str,
    pub menu_window: &'static str,
    pub menu_help: &'static str,
    pub new_schematic: &'static str,
    pub open_schematic: &'static str,
    pub recent_files: &'static str,
    pub save: &'static str,
    pub save_as: &'static str,
    pub export: &'static str,
    pub export_region_img: &'static str,
    pub print_preview: &'static str,
    pub print: &'static str,
    pub close: &'static str,
    pub undo: &'static str,
    pub redo: &'static str,
    pub cut: &'static str,
    pub copy: &'static str,
    pub paste: &'static str,
    pub delete: &'static str,
    pub zoom_in: &'static str,
    pub zoom_out: &'static str,
    pub zoom_fit: &'static str,
    pub zoom_reset: &'static str,
    pub zoom_window: &'static str,
    pub zoom_previous: &'static str,
    pub fill_bucket: &'static str,
    pub libraries_manager: &'static str,
    pub symbol_editor: &'static str,
    pub general_settings: &'static str,
    pub language_label: &'static str,
    pub show_grid: &'static str,
    pub snap_grid: &'static str,
    pub mode_edit: &'static str,
    pub mode_sim: &'static str,
    pub cancel: &'static str,
    pub apply: &'static str,
    pub save_btn: &'static str,
    pub close_btn: &'static str,
    pub print_btn: &'static str,
    pub properties_title: &'static str,
    pub tag_label: &'static str,
    pub value_label: &'static str,
    pub connections_label: &'static str,
    pub page_format_label: &'static str,
    pub cajetin_style_label: &'static str,
    pub print_preview_title: &'static str,
}

const FR: I18n = I18n {
    menu_file: "Fichier",
    menu_edit: "Édition",
    menu_project: "Projet",
    menu_view: "Affichage",
    menu_settings: "Configuration",
    menu_window: "Fenêtre",
    menu_help: "Aide",
    new_schematic: "Nouveau",
    open_schematic: "Ouvrir...",
    recent_files: "Fichiers Récents",
    save: "Enregistrer",
    save_as: "Enregistrer sous...",
    export: "Exporter...",
    export_region_img: "Exporter Image de Zone...",
    print_preview: "Aperçu avant impression...",
    print: "Imprimer...",
    close: "Fermer",
    undo: "Annuler",
    redo: "Rétablir",
    cut: "Couper",
    copy: "Copier",
    paste: "Coller",
    delete: "Supprimer",
    zoom_in: "Zoom +",
    zoom_out: "Zoom -",
    zoom_fit: "Zoom Tout",
    zoom_reset: "Zoom Normal",
    zoom_window: "Zoom Fenêtre",
    zoom_previous: "Zoom Précédent",
    fill_bucket: "Remplir Couleur",
    libraries_manager: "Bibliothèques (.lib)...",
    symbol_editor: "Éditeur de Symbole...",
    general_settings: "Configuration Générale...",
    language_label: "Langue de l'Interface",
    show_grid: "Grille",
    snap_grid: "Aligner sur la grille",
    mode_edit: "Édition",
    mode_sim: "Simulation",
    cancel: "Annuler",
    apply: "Appliquer",
    save_btn: "Enregistrer",
    close_btn: "Fermer",
    print_btn: "Imprimer",
    properties_title: "Propriétés",
    tag_label: "Repère",
    value_label: "Valeur",
    connections_label: "Connexions",
    page_format_label: "Format de Feuille:",
    cajetin_style_label: "Cartouche:",
    print_preview_title: "Aperçu avant impression",
};

const IT: I18n = I18n {
    menu_file: "File",
    menu_edit: "Modifica",
    menu_project: "Progetto",
    menu_view: "Visualizza",
    menu_settings: "Configurazione",
    menu_window: "Finestra",
    menu_help: "Aiuto",
    new_schematic: "Nuovo",
    open_schematic: "Apri...",
    recent_files: "File Recenti",
    save: "Salva",
    save_as: "Salva con nome...",
    export: "Esporta...",
    export_region_img: "Esporta Immagine Regione...",
    print_preview: "Anteprima di stampa...",
    print: "Stampa...",
    close: "Chiudi",
    undo: "Annulla",
    redo: "Ripeti",
    cut: "Taglia",
    copy: "Copia",
    paste: "Incolla",
    delete: "Elimina",
    zoom_in: "Zoom +",
    zoom_out: "Zoom -",
    zoom_fit: "Adatta al foglio",
    zoom_reset: "Zoom Normale",
    zoom_window: "Zoom Finestra",
    zoom_previous: "Zoom Precedente",
    fill_bucket: "Riempi Colore",
    libraries_manager: "Librerie (.lib)...",
    symbol_editor: "Editor Simboli...",
    general_settings: "Impostazioni Generali...",
    language_label: "Lingua Interfaccia",
    show_grid: "Mostra Griglia",
    snap_grid: "Aggancia alla griglia",
    mode_edit: "Modifica",
    mode_sim: "Simulazione",
    cancel: "Annulla",
    apply: "Applica",
    save_btn: "Salva",
    close_btn: "Chiudi",
    print_btn: "Stampa",
    properties_title: "Proprietà",
    tag_label: "Sigla",
    value_label: "Valore",
    connections_label: "Connessioni",
    page_format_label: "Formato Foglio:",
    cajetin_style_label: "Cartiglio:",
    print_preview_title: "Anteprima di Stampa",
};

fn translated(lang: AppLanguage) -> I18n {
    I18n {
        menu_file: lang.tr("Arquivo"),
        menu_edit: lang.tr("Editar"),
        menu_project: lang.tr("Projeto"),
        menu_view: lang.tr("Exibir"),
        menu_settings: lang.tr("Configurações"),
        menu_window: lang.tr("Janela"),
        menu_help: lang.tr("Ajuda"),
        new_schematic: lang.tr("Novo esquema"),
        open_schematic: lang.tr("Abrir esquema..."),
        recent_files: lang.tr("Arquivos recentes"),
        save: lang.tr("Salvar"),
        save_as: lang.tr("Salvar como..."),
        export: lang.tr("Exportar..."),
        export_region_img: lang.tr("Exportar área desenhada (PNG/BMP)..."),
        print_preview: lang.tr("Visualizar impressão"),
        print: lang.tr("Imprimir..."),
        close: lang.tr("Fechar folha"),
        undo: lang.tr("Desfazer"),
        redo: lang.tr("Refazer"),
        cut: lang.tr("Recortar"),
        copy: lang.tr("Copiar"),
        paste: lang.tr("Colar"),
        delete: lang.tr("Excluir"),
        zoom_in: lang.tr("Ampliar"),
        zoom_out: lang.tr("Reduzir"),
        zoom_fit: lang.tr("Ajustar à folha"),
        zoom_reset: "Zoom 100 %",
        zoom_window: lang.tr("Zoom em uma área"),
        zoom_previous: lang.tr("Zoom anterior"),
        fill_bucket: lang.tr("Preencher"),
        libraries_manager: lang.tr("Bibliotecas .lib..."),
        symbol_editor: lang.tr("Editor de símbolos..."),
        general_settings: lang.tr("Configurações gerais"),
        language_label: lang.tr("Idioma da interface"),
        show_grid: lang.tr("Mostrar grade"),
        snap_grid: lang.tr("Ajustar à grade"),
        mode_edit: lang.tr("Edição"),
        mode_sim: lang.tr("Simulação"),
        cancel: lang.tr("Cancelar"),
        apply: lang.tr("Aplicar"),
        save_btn: lang.tr("Salvar"),
        close_btn: lang.tr("Fechar"),
        print_btn: lang.tr("Imprimir"),
        properties_title: lang.tr("Propriedades"),
        tag_label: "TAG",
        value_label: lang.tr("Valor"),
        connections_label: lang.tr("Conexões"),
        page_format_label: lang.tr("Formato da folha"),
        cajetin_style_label: lang.tr("Carimbo"),
        print_preview_title: lang.tr("Visualizar impressão"),
    }
}

pub fn strings(lang: AppLanguage) -> &'static I18n {
    static TABLES: LazyLock<[I18n; 4]> = LazyLock::new(|| AppLanguage::ALL.map(translated));
    match lang {
        AppLanguage::Fr => &FR,
        AppLanguage::It => &IT,
        _ => &TABLES[lang.column()],
    }
}

impl AppLanguage {
    pub fn part_name(self, item: &crate::model::SchematicItem) -> String {
        self.localize_part(item, &crate::parts::part_name(item))
    }

    pub(crate) fn localize_part(self, item: &crate::model::SchematicItem, name: &str) -> String {
        // Uma peça nativa pode conservar a referência à biblioteca de origem após a importação.
        if !matches!(item.tipo, 0 | 20000) {
            return self.tr(name).to_owned();
        }
        if let Some(id) = item.symbol_id_or_slug() {
            if let Some(valve) = crate::pneu::valvula::ConfigValvula::de_codigo(id) {
                return valve.descricao_in(self);
            }
            if let Some(el) = crate::canonical::global_dictionary().and_then(|d| d.get(id)) {
                return self.qet_name(el).to_owned();
            }
        }
        self.tr(name).to_owned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lingua_do_sistema_escolhe_a_nossa() {
        for (tag, lang) in [
            ("pt-BR", AppLanguage::Pt),
            ("pt_BR.UTF-8", AppLanguage::Pt),
            ("pt", AppLanguage::Pt),
            ("pt-PT", AppLanguage::PtPt),
            ("es_AR.UTF-8", AppLanguage::Es),
            ("en-GB", AppLanguage::En),
            ("de-DE", AppLanguage::En),
            ("C.UTF-8", AppLanguage::Pt),
        ] {
            assert_eq!(AppLanguage::from_locale(tag), lang, "{tag}");
        }
    }
    use crate::symbols::{find_symbol_ref, symbol_catalog, SymbolCategory};

    #[test]
    fn catalogos_sem_duplicatas_lacunas_ou_perda_de_argumentos() {
        assert_eq!(
            MESSAGES.len(),
            catalog::MESSAGES.len() + components::NAMES.len()
        );
        for (key, row) in MESSAGES.iter() {
            for label in *row {
                assert!(!label.trim().is_empty(), "{key}");
                assert_eq!(
                    key.matches("{}").count(),
                    label.matches("{}").count(),
                    "{key}: {label}"
                );
            }
        }
        let check = |key: &str| assert!(MESSAGES.contains_key(key), "sem tradução: {key}");
        for category in SymbolCategory::ALL {
            check(category.title());
        }
        for symbol in symbol_catalog() {
            check(symbol.name);
        }
        for item in crate::pneu::palette::entradas_v1() {
            check(&item.name_pt);
        }
    }

    #[test]
    fn contatos_e_vazao_usam_a_convencao_regional() {
        let labels = |tipo| {
            let name = find_symbol_ref(tipo).unwrap().name;
            AppLanguage::ALL.map(|lang| lang.tr(name))
        };
        assert_eq!(
            labels(7000),
            [
                "Contato auxiliar NA",
                "Contacto auxiliar NA",
                "Contacto auxiliar NA",
                "Auxiliary contact NO"
            ]
        );
        assert_eq!(
            labels(7001),
            [
                "Contato auxiliar NF",
                "Contacto auxiliar NF",
                "Contacto auxiliar NC",
                "Auxiliary contact NC"
            ]
        );
        assert_eq!(
            AppLanguage::ALL.map(|lang| lang.tr("Vazão nominal (L/min)")),
            [
                "Vazão nominal (L/min)",
                "Caudal nominal (L/min)",
                "Caudal nominal (L/min)",
                "Rated flow (L/min)"
            ]
        );
        assert_eq!(
            AppLanguage::En.format("Entidade: {} · Data: {}", &[&"Linha {}-1", &"2026"]),
            "Company: Linha {}-1 · Date: 2026"
        );
    }

    #[test]
    fn preferencias_aceitam_cores_antigas_e_guardam_a_regiao() {
        use crate::prefs::Preferences;

        let mut prefs: Preferences =
            serde_json::from_str(r#"{"wire_colors":{"l1":1122867}}"#).unwrap();
        assert_eq!(prefs.language, AppLanguage::Pt);
        assert_eq!(prefs.wire_colors.l1, 0x112233);
        for (lang, code) in AppLanguage::ALL
            .into_iter()
            .zip(["pt-BR", "pt-PT", "es-419", "en-US"])
        {
            prefs.language = lang;
            let json = serde_json::to_value(&prefs).unwrap();
            assert_eq!(json["language"], code);
            assert_eq!(lang.code(), code);
            assert_eq!(serde_json::from_value::<Preferences>(json).unwrap(), prefs);
        }
        assert_eq!(AppLanguage::PtPt.to_cade_code(), 4);
    }
}
