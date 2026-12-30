//! Relatório de uma importação ou exportação: o que passou, o que ficou só como desenho e o
//! que ficou de fora. É calculado sobre o resultado, por isso serve a todos os formatos.

use std::collections::BTreeMap;

use crate::model::{ProjectPage, SchematicDocument, SchematicItem};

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

    pub fn summary_in(&self, lang: crate::text::i18n::AppLanguage) -> String {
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
pub fn item_label_in(lang: crate::text::i18n::AppLanguage, item: &SchematicItem) -> String {
    let name = lang.part_name(item);
    match item.tag.trim() {
        "" => name,
        tag => format!("{tag}: {name}"),
    }
}

/// A peça entra na simulação (e não é só um desenho).
pub fn simulates(item: &SchematicItem) -> bool {
    if crate::symbols::symbols_retired::is_retired_item(item) {
        return false;
    }
    if !matches!(item.tipo, 0 | 20000) {
        return crate::symbols::symbol_of(item).is_some();
    }
    if let Some(symbol) = crate::symbols::pneu::qet_hidraulico::simbolo_do_item(item) {
        return symbol.is_ok();
    }
    if crate::symbols::pneu::classe::fluidsim_class_of(item).is_some() {
        return crate::sim::fluids::takes_part(item);
    }
    if crate::symbols::dictionary::global_concept_dictionary()
        .resolve_item(item)
        .is_some()
    {
        return true;
    }
    item.symbol_id_or_slug()
        .and_then(crate::symbols::canonical::kind_of)
        .is_some()
}

/// Relatório de um projeto que acabou de ser lido de outro programa.
pub fn after_import_in(
    lang: crate::text::i18n::AppLanguage,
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
        for item in page
            .doc
            .items
            .iter()
            .filter(|i| crate::symbols::identity::is_part(i))
        {
            if simulates(item) {
                report.converted += 1;
            } else {
                report.drawing_only.push(item_label_in(lang, item));
            }
        }
    }
    report
}

/// O que ficou de fora de um projeto do QElectroTech; `None` se foi feito pelo RustSimu
/// (não há nada a relatar: são as nossas peças).
pub fn qet_dropped(
    lang: crate::text::i18n::AppLanguage,
    project: &crate::files::qet::QetProject,
) -> Option<Vec<String>> {
    let ours = project
        .diagrams
        .iter()
        .any(|d| d.raw_attributes.contains_key("cade_scale"));
    if ours {
        return None;
    }
    let dangling = crate::files::qet::dangling_conductors(project);
    Some(if dangling > 0 {
        vec![lang.format(
            "{} conexão(ões) com uma ponta em um elemento inexistente",
            &[&dangling],
        )]
    } else {
        Vec::new()
    })
}

/// O que ficou de fora ao abrir `path`, se veio de outro programa (`.cad`, `.ct`, `.qet`
/// que não foi feito pelo RustSimu); `None` para os nossos formatos.
pub fn import_dropped(
    lang: crate::text::i18n::AppLanguage,
    path: &std::path::Path,
) -> Option<Vec<String>> {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    match ext.as_str() {
        "cad" => Some(Vec::new()),
        "ct" => Some(
            crate::base::disk::read(path)
                .map(|b| crate::files::ct::dropped_objects(lang, &b))
                .unwrap_or_default(),
        ),
        "qet" => crate::files::qet::load_qet_file(path)
            .ok()
            .and_then(|p| qet_dropped(lang, &p)),
        _ => None,
    }
}

/// O relatório de abrir `path`, se veio de outro programa e alguma coisa não passou.
pub fn after_opening(
    lang: crate::text::i18n::AppLanguage,
    path: &std::path::Path,
    pages: &[ProjectPage],
) -> Option<ConversionReport> {
    let dropped = import_dropped(lang, path)?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let title = lang.format("Importação de {}", &[&name]);
    Some(after_import_in(lang, title, pages, dropped))
}

/// O aviso de que o projeto tem peças que o programa já não suporta: ficam guardadas e
/// aparecem só desenhadas. `None` se não tiver nenhuma.
pub fn retired_note(lang: crate::text::i18n::AppLanguage, pages: &[ProjectPage]) -> Option<String> {
    let items = pages.iter().flat_map(|p| &p.doc.items);
    let count = (items.filter(|i| crate::symbols::symbols_retired::is_retired_item(i))).count();
    (count > 0).then(|| {
        lang.format(
            "Atenção: {} peça(s) já não suportada(s) aparecem só como bloco e ficam guardadas no projeto.",
            &[&count],
        )
    })
}

/// O `.cad` do CADe_SIMU só conhece as peças com tipo próprio do programa.
pub fn cad_representable(item: &SchematicItem) -> bool {
    if item.is_wire() || item.is_junction() || item.is_graphic() {
        return true;
    }
    if crate::symbols::identity::is_drawing(item) {
        return false;
    }
    // O próprio CADe_SIMU grava tipo 20000 sem símbolo; só as peças das bibliotecas do
    // RustSimu (com símbolo) é que o programa não conhece.
    if item.symbol_id_or_slug().is_none() {
        return true;
    }
    let tipo = crate::symbols::dictionary::global_concept_dictionary()
        .resolve_for_cade_export(item)
        .unwrap_or(item.tipo);
    !matches!(tipo, 0 | 20000)
}

/// Relatório de uma exportação para `.cad`: uma folha e só peças do CADe_SIMU.
pub fn for_cad_export_in(
    lang: crate::text::i18n::AppLanguage,
    doc: &SchematicDocument,
    total_pages: usize,
    parts_filled: bool,
) -> ConversionReport {
    let mut report = ConversionReport {
        title: lang.tr("Exportação para CADe_SIMU (.cad)").into(),
        ..Default::default()
    };
    for item in doc
        .items
        .iter()
        .filter(|i| crate::symbols::identity::is_part(i))
    {
        if cad_representable(item) {
            report.converted += 1;
        } else {
            report.dropped.push(item_label_in(lang, item));
        }
    }
    if doc.items.iter().any(SchematicItem::is_parts_table) {
        report.notes.push(
            lang.tr("No .cad, a tabela de peças passa a linhas e textos, que já não se atualizam.")
                .into(),
        );
    }
    if (doc.items.iter()).any(|i| i.library.is_some() && !crate::symbols::identity::is_drawing(i)) {
        report.notes.push(
            lang.tr("No .cad, as peças desenhadas com símbolos das suas bibliotecas levam os do programa.")
                .into(),
        );
    }
    if doc.items.iter().any(SchematicItem::is_cable) {
        report.notes.push(
            lang.tr("No .cad, os cabos passam a linhas e textos, sem os condutores.")
                .into(),
        );
    }
    if (doc.items.iter().filter(|i| i.is_wire()))
        .any(|i| i.section.is_some() || i.length_cm.is_some())
    {
        report.notes.push(
            lang.tr("O .cad não salva a seção nem o comprimento dos fios.")
                .into(),
        );
    }
    // As que ficam de fora já estão na lista.
    if (doc.items.iter()).any(|i| !i.params.is_empty() && cad_representable(i)) {
        report.notes.push(
            lang.tr("O .cad não salva os ajustes nem as falhas das peças.")
                .into(),
        );
    }
    let block = &doc.title_block;
    if !(block.location.is_empty() && block.function.is_empty()) {
        report.notes.push(
            lang.tr("O .cad não salva o local nem a função da folha.")
                .into(),
        );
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
