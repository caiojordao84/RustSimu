//! Relatório de uma importação ou exportação: o que passou, o que ficou só como desenho e o
//! que ficou de fora. É calculado sobre o resultado, por isso serve a todos os formatos.

use crate::model::{ProjectPage, SchematicDocument, SchematicItem};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ConversionReport {
    /// Por exemplo "Importação de Partida.cad".
    pub title: String,
    /// Peças que passaram e funcionam na simulação.
    pub converted: usize,
    /// Peças que passaram mas o simulador não reconhece: aparecem, não funcionam.
    pub drawing_only: Vec<String>,
    /// O que não passou.
    pub dropped: Vec<String>,
    /// Outras perdas: folhas, lista de peças.
    pub notes: Vec<String>,
}

impl ConversionReport {
    pub fn is_clean(&self) -> bool {
        self.drawing_only.is_empty() && self.dropped.is_empty() && self.notes.is_empty()
    }

    /// Uma frase para a barra de estado.
    pub fn summary(&self) -> String {
        self.summary_in(Default::default())
    }

    pub(crate) fn summary_in(&self, lang: crate::i18n::AppLanguage) -> String {
        let mut parts = vec![lang.format("{} peça(s) convertida(s)", &[&self.converted])];
        if !self.drawing_only.is_empty() {
            parts.push(lang.format("{} só como desenho", &[&self.drawing_only.len()]));
        }
        if !self.dropped.is_empty() {
            parts.push(lang.format("{} de fora", &[&self.dropped.len()]));
        }
        let mut s = parts.join(", ");
        s.push('.');
        if !self.notes.is_empty() {
            s.push_str(lang.tr(" Veja o relatório."));
        }
        s
    }
}

/// "TAG: nome da peça", ou só o nome se não tiver TAG.
pub fn item_label(item: &SchematicItem) -> String {
    item_label_in(Default::default(), item)
}

pub(crate) fn item_label_in(lang: crate::i18n::AppLanguage, item: &SchematicItem) -> String {
    let name = lang.part_name(item);
    match item.tag.trim() {
        "" => name,
        tag => format!("{tag}: {name}"),
    }
}

/// A peça entra na simulação (e não é só um desenho).
pub fn simulates(item: &SchematicItem) -> bool {
    if crate::symbols_retired::is_retired_item(item) {
        return false;
    }
    if !matches!(item.tipo, 0 | 20000) {
        return crate::symbols::find_symbol(item.tipo).is_some();
    }
    if let Some(symbol) = crate::pneu::qet_hidraulico::simbolo_do_item(item) {
        return symbol.is_ok();
    }
    if crate::sim::fluids::fluidsim_class_of(item).is_some() {
        return true;
    }
    if crate::dictionary::global_concept_dictionary()
        .resolve_item(item)
        .is_some()
    {
        return true;
    }
    item.symbol_id_or_slug()
        .and_then(|s| crate::canonical::global_dictionary().and_then(|d| d.kind(s)))
        .is_some()
}

/// Relatório de um projeto que acabou de ser lido de outro programa.
pub fn after_import(
    title: String,
    pages: &[ProjectPage],
    dropped: Vec<String>,
) -> ConversionReport {
    after_import_in(Default::default(), title, pages, dropped)
}

pub(crate) fn after_import_in(
    lang: crate::i18n::AppLanguage,
    title: String,
    pages: &[ProjectPage],
    dropped: Vec<String>,
) -> ConversionReport {
    let mut report = ConversionReport {
        title,
        dropped,
        ..Default::default()
    };
    for page in pages {
        for item in page.doc.items.iter().filter(|i| crate::parts::is_part(i)) {
            if simulates(item) {
                report.converted += 1;
            } else {
                report.drawing_only.push(item_label_in(lang, item));
            }
        }
    }
    report
}

/// O `.cad` do CADe_SIMU só conhece as peças com tipo próprio do programa.
pub fn cad_representable(item: &SchematicItem) -> bool {
    if item.is_wire() || item.is_junction() || item.is_graphic() {
        return true;
    }
    // O próprio CADe_SIMU grava tipo 20000 sem símbolo; só as peças das bibliotecas do
    // RustSimu (com símbolo) é que o programa não conhece.
    if item.symbol_id_or_slug().is_none() {
        return true;
    }
    let tipo = crate::dictionary::global_concept_dictionary()
        .resolve_for_cade_export(item)
        .unwrap_or(item.tipo);
    !matches!(tipo, 0 | 20000)
}

/// Relatório de uma exportação para `.cad`: uma folha e só peças do CADe_SIMU.
pub fn for_cad_export(
    doc: &SchematicDocument,
    total_pages: usize,
    parts_filled: bool,
) -> ConversionReport {
    for_cad_export_in(Default::default(), doc, total_pages, parts_filled)
}

pub(crate) fn for_cad_export_in(
    lang: crate::i18n::AppLanguage,
    doc: &SchematicDocument,
    total_pages: usize,
    parts_filled: bool,
) -> ConversionReport {
    let mut report = ConversionReport {
        title: lang.tr("Exportação para CADe_SIMU (.cad)").into(),
        ..Default::default()
    };
    for item in doc.items.iter().filter(|i| crate::parts::is_part(i)) {
        if cad_representable(item) {
            report.converted += 1;
        } else {
            report.dropped.push(item_label_in(lang, item));
        }
    }
    if total_pages > 1 {
        report.notes.push(lang.format(
            "O .cad aceita uma única folha. As outras {} ficam de fora.",
            &[&(total_pages - 1)],
        ));
    }
    if parts_filled {
        report.notes.push(
            lang.tr("O .cad não salva a lista de peças (modelo, marca e preço).")
                .into(),
        );
    }
    report
}

/// Junta repetições: "Objeto X" ×3 fica "Objeto X (3)".
pub fn grouped(labels: impl IntoIterator<Item = String>) -> Vec<String> {
    let mut count: BTreeMap<String, usize> = BTreeMap::new();
    for l in labels {
        *count.entry(l).or_default() += 1;
    }
    count
        .into_iter()
        .map(|(l, n)| if n > 1 { format!("{l} ({n})") } else { l })
        .collect()
}
