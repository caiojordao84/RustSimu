//! Marca e modelo de cada peça, entre a lista de peças do projeto e os elementos do `.qet`.

use super::QetProject;

/// Campos do QElectroTech onde vão a marca e o modelo da lista de peças.
pub(super) const INFO_BRAND: &str = "manufacturer";
pub(super) const INFO_MODEL: &str = "manufacturer_reference";

/// Copia a marca e o modelo da lista de peças para os elementos com TAG.
pub(super) fn put_parts_in_elements(
    proj: &mut QetProject,
    pages: &[crate::model::ProjectPage],
    parts: &crate::model::parts_list::PartsList,
) {
    let keys = crate::project::parts::keys_by_tag(pages);
    for el in proj.diagrams.iter_mut().flat_map(|d| d.elements.iter_mut()) {
        el.infos
            .retain(|(name, _)| name != INFO_BRAND && name != INFO_MODEL);
        let Some(data) = el
            .labels
            .first()
            .and_then(|tag| keys.get(&crate::project::parts::tag_key(tag)))
            .and_then(|k| parts.entries.get(k))
        else {
            continue;
        };
        if !data.brand.trim().is_empty() {
            el.infos.push((INFO_BRAND.into(), data.brand.trim().into()));
        }
        if !data.model.trim().is_empty() {
            el.infos.push((INFO_MODEL.into(), data.model.trim().into()));
        }
    }
}

/// Lista de peças a partir da marca e do modelo escritos nos elementos (projeto de outro programa).
pub fn parts_from_elements(
    proj: &QetProject,
    pages: &[crate::model::ProjectPage],
) -> crate::model::parts_list::PartsList {
    let keys = crate::project::parts::keys_by_tag(pages);
    let mut list = crate::model::parts_list::PartsList::default();
    for el in proj.diagrams.iter().flat_map(|d| &d.elements) {
        let Some(key) = el
            .labels
            .first()
            .and_then(|t| keys.get(&crate::project::parts::tag_key(t)))
        else {
            continue;
        };
        for (name, value) in &el.infos {
            let value = value.trim();
            if value.is_empty() {
                continue;
            }
            let entry = list.entry_mut(key);
            match name.as_str() {
                INFO_BRAND if entry.brand.is_empty() => entry.brand = value.into(),
                INFO_MODEL if entry.model.is_empty() => entry.model = value.into(),
                _ => {}
            }
        }
    }
    list.prune();
    list
}
