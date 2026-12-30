//! Os modelos de legenda do utilizador: um ficheiro `.toml` por modelo, numa pasta do programa.

use std::path::Path;

use super::exchange;
use crate::base::shelf::Kept;
use crate::model::title_block::Template;
use crate::text::failure::Failure;

pub type Shelf = crate::base::shelf::Shelf<Template>;

impl Kept for Template {
    const STEM: &'static str = "legenda";

    fn name(&self) -> &str {
        &self.name
    }

    fn set_name(&mut self, name: String) {
        self.name = name;
    }

    fn read(path: &Path) -> Result<Self, Failure> {
        read(path)
    }

    fn write(&self, path: &Path) -> Result<(), Failure> {
        write(path, self)
    }
}

/// Lê um modelo de um ficheiro (`.toml` nosso ou `.titleblock`).
pub fn read(path: &Path) -> Result<Template, Failure> {
    let text = crate::base::disk::read_to_string(path)?;
    let foreign = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(exchange::EXTENSION));
    let template = match foreign {
        true => exchange::from_titleblock(&text),
        false => toml::from_str(&text).ok(),
    };
    template
        .filter(Template::is_sound)
        .ok_or_else(|| crate::failure!("Não é um modelo de carimbo que se consiga ler."))
}

/// Escreve um modelo num ficheiro, no formato que a extensão disser.
pub fn write(path: &Path, template: &Template) -> Result<(), Failure> {
    let foreign = path
        .extension()
        .is_some_and(|e| e.eq_ignore_ascii_case(exchange::EXTENSION));
    let text = match foreign {
        true => exchange::to_titleblock(template),
        false => toml::to_string(template)
            .map_err(|_| crate::failure!("Não é um modelo de carimbo que se consiga ler."))?,
    };
    // Por um ficheiro ao lado: uma falha a meio não estraga o que lá está.
    let aside = path.with_extension("parte");
    crate::base::disk::write(&aside, text)?;
    crate::base::disk::rename(&aside, path)?;
    Ok(())
}
