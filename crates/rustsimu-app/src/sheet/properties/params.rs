//! Os ajustes e as falhas que a peça declara (`rustsimu_core::symbols::params`).

use super::{choice, field, swatch, text_field, Band, Input, Row, TextField};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::SchematicItem;
use rustsimu_core::symbols::bands;
use rustsimu_core::symbols::params::{self, passives, Kind, Param};
use rustsimu_core::text::i18n::AppLanguage;

const NO_CODE: &str = "Nenhuma combinação de cores diz este valor.";
const NEAREST_CODE: &str =
    "As cores mostram a resistência mais próxima: estes valores não têm código com este número de faixas.";

pub(super) fn param_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let Some(part) = params::of(item) else {
        return;
    };
    // A pressão e a vazão de uma fonte têm linhas próprias, com a escolha da unidade.
    let mut own = (part.params.iter()).filter(|p| !params::has_own_rows(p.key));
    if let Some(first) = own.next() {
        rows.push(Row::Divider);
        rows.push(Row::Heading(lang.tr("Ajustes").to_string()));
        for param in std::iter::once(first).chain(own) {
            rows.push(param_row(lang, item, param));
            if param.key == passives::BANDS {
                band_rows(lang, item, rows);
            }
        }
    }
    if part.faults.is_empty() {
        return;
    }
    rows.push(Row::Divider);
    rows.push(Row::Heading(lang.tr("Falhas").to_string()));
    for fault in part.faults {
        let on = params::has_fault(item, fault.key);
        rows.push(Row::Check {
            label: lang.tr(fault.name).to_string(),
            on,
            change: Change::Fault(fault.key, !on),
        });
        if on {
            rows.extend(fault.params.iter().map(|p| param_row(lang, item, p)));
        }
    }
}

/// As faixas de uma resistência e, se não dizem o valor certo, o aviso.
fn band_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) {
    let Some(found) = bands::of(item) else {
        rows.push(Row::Note(lang.tr(NO_CODE).to_string()));
        return;
    };
    let roles = bands::roles(found.colours.len());
    let all = (roles.iter().zip(&found.colours).enumerate())
        .map(|(i, (role, now))| Band {
            name: lang.tr(role.name()).to_string(),
            choices: (bands::options(item, i).into_iter())
                .map(|c| {
                    let colour = bands::COLOURS[c];
                    let change = Change::Band(i, c);
                    swatch(colour.rgb, lang.tr(colour.name), *now == Some(c), change)
                })
                .collect(),
        })
        .collect();
    rows.push(Row::Bands(all));
    if !found.exact {
        rows.push(Row::Note(lang.tr(NEAREST_CODE).to_string()));
    }
}

pub(super) fn param_row(lang: AppLanguage, item: &SchematicItem, param: &'static Param) -> Row {
    let name = lang.tr(param.name);
    let now = params::text(item, param);
    match param.kind {
        Kind::Switch(_) => {
            let on = now == "1";
            Row::Check {
                label: name.to_string(),
                on,
                change: Change::Param(param.key, u8::from(!on).to_string()),
            }
        }
        Kind::Number { unit, min, max, .. } => {
            let label = match unit {
                "" => name.to_string(),
                unit => format!("{name} ({})", params::shown_unit(unit)),
            };
            let shown = |text: String| match lang {
                AppLanguage::En => text,
                _ => text.replace('.', ","),
            };
            let limits = [shown(min.to_string()), shown(max.to_string())];
            let hint = lang.format("De {} a {}", &[&limits[0], &limits[1]]);
            Row::Text(TextField {
                // Os nomes são frases, e o valor cabe em poucas letras.
                long_label: true,
                ..text_field(label, &shown(now), &hint, Input::Param(param.key))
            })
        }
        Kind::Text(_) => field(name.to_string(), &now, "", Input::Param(param.key)),
        Kind::Choice { options, .. } => Row::Choices {
            label: name.to_string(),
            choices: (options.iter())
                .map(|(key, text)| {
                    let change = Change::Param(param.key, key.to_string());
                    choice(lang.tr(text), *key == now, change)
                })
                .collect(),
        },
    }
}
