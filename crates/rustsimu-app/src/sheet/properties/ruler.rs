//! As linhas da régua de distâncias: o cilindro dela, o lugar e o sensor de cada marca.

use super::params::param_row;
use super::{field, text_field, Input, Row, TextField};
use crate::sheet::editor::Editor;
use rustsimu_core::model::SchematicItem;
use rustsimu_core::symbols::params::{self, ruler};
use rustsimu_core::symbols::pneu::regua::{self, Marca, LUGARES};
use rustsimu_core::text::i18n::AppLanguage;

const LONE: &str = "Arraste a régua para junto de um cilindro.";
const OWNER: &str = "Do cilindro {}, com {} mm de curso.";
const HOW: &str =
    "Cada sensor atua enquanto o cilindro está entre o início e o fim. Só com o início, atua nesse ponto. O contato ou a válvula de rolete com a mesma TAG obedece à régua.";

/// Um comprimento, com a vírgula da língua.
fn shown(lang: AppLanguage, mm: f64) -> String {
    match lang {
        AppLanguage::En => mm.to_string(),
        _ => mm.to_string().replace('.', ","),
    }
}

pub(super) fn ruler_rows(lang: AppLanguage, e: &Editor, item: &SchematicItem, rows: &mut Vec<Row>) {
    let cylinder = regua::cilindro_de(&e.doc().items, item);
    rows.push(Row::Note(match cylinder {
        Some(c) => lang.format(OWNER, &[&c.tag, &shown(lang, regua::curso_mm(item))]),
        None => lang.tr(LONE).to_string(),
    }));
    let places = |c: &SchematicItem| {
        let has = |place: &&&str| regua::ancora(c, place).is_some();
        LUGARES.iter().filter(has).count()
    };
    if cylinder.is_some_and(|c| places(c) > 1) {
        let place = params::of(item).and_then(|p| p.param(ruler::PLACE));
        rows.extend(place.map(|p| param_row(lang, item, p)));
    }
    rows.push(Row::Divider);
    rows.push(Row::Heading(lang.tr("Sensores").to_string()));
    let marks = regua::linhas(item);
    for (k, mark) in &marks {
        mark_rows(lang, *k, Some(mark), rows);
    }
    // Uma linha vazia para o sensor seguinte, enquanto houver lugar.
    let empty = (0..ruler::NAME.len()).find(|k| marks.iter().all(|(used, _)| used != k));
    if let Some(k) = empty {
        mark_rows(lang, k, None, rows);
    }
    rows.push(Row::Note(lang.tr(HOW).to_string()));
}

fn mark_rows(lang: AppLanguage, k: usize, mark: Option<&Marca>, rows: &mut Vec<Row>) {
    let name = mark.map_or("", |m| m.nome.as_str());
    let hint = lang.tr("TAG de mais um sensor");
    let label = lang.tr("TAG do sensor").to_string();
    rows.push(field(label, name, hint, Input::Param(ruler::NAME[k])));
    let Some(mark) = mark else {
        return;
    };
    let mm = |name: &'static str, value: f64, key: &'static str| -> TextField {
        let label = format!("{} (mm)", lang.tr(name));
        text_field(label, &shown(lang, value), "0", Input::Param(key))
    };
    rows.push(Row::Pair(
        mm("Início", mark.de_mm, ruler::START[k]),
        mm("Fim", mark.ate_mm, ruler::END[k]),
    ));
}
