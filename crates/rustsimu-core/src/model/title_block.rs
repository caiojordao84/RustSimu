//! A legenda da folha: o modelo com que se desenha e o lugar da folha no projeto.

mod logo;
mod template;

use std::sync::Arc;

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::model::{ProjectPage, SchematicDocument};

pub use logo::Logo;
pub use template::*;

/// Unidades da folha por décimo de milímetro: 297 mm são 330 unidades.
pub const UNITS: f32 = 330.0 / 2970.0;

/// O lugar da folha no projeto, que ela não sabe sozinha. Não se guarda nem conta para comparar
/// documentos: [`stamp`] escreve-o.
#[derive(Debug, Clone, Default)]
pub struct Place {
    pub number: usize,
    pub total: usize,
    pub name: String,
    /// O nome do ficheiro do projeto.
    pub file: String,
}

impl PartialEq for Place {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl Eq for Place {}

/// Diz a cada folha o número dela, quantas há e, com `file`, o ficheiro do projeto. Devolve se
/// alguma coisa mudou.
pub fn stamp(pages: &mut [ProjectPage], file: Option<&str>) -> bool {
    let total = pages.len();
    let mut changed = false;
    for (i, page) in pages.iter_mut().enumerate() {
        let place = &mut page.doc.place;
        if (place.number, place.total) != (i + 1, total) {
            (place.number, place.total) = (i + 1, total);
            changed = true;
        }
        if place.name != page.name {
            place.name.clone_from(&page.name);
            changed = true;
        }
        if let Some(file) = file.filter(|f| place.file != **f) {
            place.file = file.to_string();
            changed = true;
        }
    }
    changed
}

/// O modelo do utilizador que uma folha usa. Num ficheiro é só o nome, que se resolve com os
/// modelos do projeto ([`link`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link {
    name: Arc<str>,
    template: Option<Arc<Template>>,
}

impl Link {
    pub fn new(template: Arc<Template>) -> Self {
        Self {
            name: template.name.as_str().into(),
            template: Some(template),
        }
    }

    /// A ligação lida de um ficheiro, ainda por resolver.
    pub fn unresolved(name: &str) -> Self {
        Self {
            name: name.into(),
            template: None,
        }
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn template(&self) -> Option<&Arc<Template>> {
        self.template.as_ref()
    }
}

impl Serialize for Link {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.name)
    }
}

impl<'de> Deserialize<'de> for Link {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d).map(|name| Self::unresolved(&name))
    }
}

/// Os modelos do utilizador que as folhas usam, para guardar com elas. Dois diferentes com o mesmo
/// nome ficam os dois, e o segundo muda de nome.
pub fn gather(pages: &mut [ProjectPage]) -> Vec<Template> {
    let mut used: Vec<Arc<Template>> = Vec::new();
    for link in (pages.iter_mut()).filter_map(|p| p.doc.title_block.design.as_mut()) {
        let Some(template) = &link.template else {
            continue;
        };
        if used
            .iter()
            .any(|t| Arc::ptr_eq(t, template) || t == template)
        {
            continue;
        }
        let taken = |name: &str| used.iter().any(|t| t.name == name);
        if taken(&template.name) {
            let name = (2..)
                .map(|n| format!("{} ({n})", template.name))
                .find(|name| !taken(name))
                .unwrap_or_default();
            // Já lá está com o nome mudado, de outra folha?
            let same =
                |t: &&Arc<Template>| t.name.starts_with(&template.name) && t.same_design(template);
            if let Some(known) = used.iter().find(same).cloned() {
                *link = Link::new(known);
                continue;
            }
            *link = Link::new(Arc::new(Template {
                name,
                ..(**template).clone()
            }));
        }
        used.extend(link.template.clone());
    }
    used.iter().map(|t| (**t).clone()).collect()
}

/// Liga as folhas acabadas de ler aos modelos que vieram com o projeto. Sem o modelo dela, a folha
/// mostra o do programa.
pub fn link<'a>(docs: impl IntoIterator<Item = &'a mut SchematicDocument>, templates: &[Template]) {
    let known: Vec<Arc<Template>> = templates
        .iter()
        .filter(|t| t.is_sound())
        .map(|t| Arc::new(t.clone()))
        .collect();
    for doc in docs {
        let Some(link) = &mut doc.title_block.design else {
            continue;
        };
        if link.template.is_none() {
            link.template = known.iter().find(|t| *t.name == *link.name).cloned();
        }
    }
}
