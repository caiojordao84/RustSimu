//! Peças de ar e de óleo, e as válvulas configuráveis.

use super::{choice, field, tr, Input, Row};
use rustsimu_core::editing::properties::Change;
use rustsimu_core::model::SchematicItem;
use rustsimu_core::symbols::pneu;
use rustsimu_core::symbols::pneu::valvula::{
    casas_disponiveis, nome_da_casa, ConfigValvula, Eletro, Lado, LadoId, Manual, Mecanico, Meio,
    VIAS,
};
use rustsimu_core::text::i18n::AppLanguage;

/// Dados de uma peça de ar ou de óleo; `false` se não é das que os têm.
pub(super) fn fluid_rows(lang: AppLanguage, item: &SchematicItem, rows: &mut Vec<Row>) -> bool {
    if pneu::qet_hidraulico::simbolo_do_item(item).is_some_and(|symbol| symbol.is_err()) {
        let note = lang.tr("Apenas desenho. Este símbolo não participa da simulação.");
        rows.push(Row::Note(note.to_string()));
        return true;
    }
    let Some(class) = rustsimu_core::symbols::pneu::classe::fluidsim_class_of(item) else {
        return false;
    };
    let value = pneu::descricao_valor_in(lang, &class, &item.value);
    let links = pneu::vinculos_da_classe(&class);
    let valve = item.symbol_id_or_slug().and_then(ConfigValvula::de_codigo);
    if value.is_none() && links.is_none() && valve.is_none() {
        return false;
    }
    rows.push(Row::Divider);
    if let Some((label, reading)) = value {
        let hint = pneu::valor_inicial(&class);
        rows.push(field(tr(lang, label), &item.value, hint, Input::Value));
        rows.push(Row::Note(lang.format("Simula com: {}", &[&reading])));
    }
    if let Some((first, second)) = links {
        for (slot, label) in [(7, Some(first)), (8, second)] {
            if let Some(label) = label {
                let label = tr(lang, label);
                rows.push(field(label, &item.pins[slot], "TAG", Input::Pin(slot)));
            }
        }
        let note = "Informe a TAG do aparelho elétrico. Ele pode estar em outra folha.";
        rows.push(Row::Note(lang.tr(note).to_string()));
    }
    if let Some(cfg) = valve {
        valve_rows(lang, &cfg, rows);
    }
    true
}

/// A válvula configurável: corpo, posições e acionamento de cada lado.
fn valve_rows(lang: AppLanguage, cfg: &ConfigValvula, rows: &mut Vec<Row>) {
    let with = |edit: &dyn Fn(&mut ConfigValvula)| {
        let mut c = cfg.clone();
        edit(&mut c);
        Change::Valve(c.codigo())
    };
    rows.push(Row::Divider);
    let title = lang.tr("Válvula configurável");
    rows.push(Row::Heading(title.to_string()));
    let name = cfg.descricao.clone().unwrap_or_default();
    let hint = cfg.descricao_gerada_in(lang);
    let label = lang.tr("Descrição").to_string();
    rows.push(field(label, &name, &hint, Input::ValveName));
    rows.push(Row::Choices {
        label: lang.tr("Fluido").to_string(),
        choices: [("Ar", Meio::Ar), ("Óleo", Meio::Oleo)]
            .map(|(name, m)| choice(lang.tr(name), cfg.meio == m, with(&|c| c.meio = m)))
            .into(),
    });
    let ways = VIAS.iter().map(|v| {
        let change = Change::Valve(cfg.with_ways(*v).codigo());
        choice(v.to_string(), *v == cfg.vias, change)
    });
    rows.push(Row::Choices {
        label: lang.tr("Vias").to_string(),
        choices: ways.collect(),
    });
    rows.push(Row::Choices {
        label: lang.tr("Posições").to_string(),
        choices: [2, 3, 4]
            .map(|n| {
                let change = Change::Valve(cfg.with_positions(n).codigo());
                choice(n.to_string(), n == cfg.casas.len(), change)
            })
            .into(),
    });
    let cells = casas_disponiveis(cfg.vias);
    for (i, now) in cfg.casas.iter().enumerate() {
        let options = cells.iter().map(|(_, links)| {
            let name = nome_da_casa(cfg.vias, links);
            let change = with(&|c| c.casas[i] = links.clone());
            choice(lang.tr(&name), links == now, change)
        });
        rows.push(Row::Choices {
            label: format!("{} {}", lang.tr("Posição"), i + 1),
            choices: options.collect(),
        });
    }
    let initial = (0..cfg.casas.len()).map(|i| {
        let change = with(&|c| c.inicial = i);
        choice((i + 1).to_string(), cfg.inicial == i, change)
    });
    rows.push(Row::Choices {
        label: lang.tr("Inicial").to_string(),
        choices: initial.collect(),
    });
    side_rows(lang, "Esquerdo", &cfg.esquerdo, rows, &|edit| {
        with(&|c| edit(&mut c.esquerdo))
    });
    side_rows(lang, "Direito", &cfg.direito, rows, &|edit| {
        with(&|c| edit(&mut c.direito))
    });
    let sides = [
        ("Nenhum", None),
        ("Esquerdo", Some(LadoId::Esquerdo)),
        ("Direito", Some(LadoId::Direito)),
    ];
    rows.push(Row::Choices {
        label: lang.tr("Sinal dominante").to_string(),
        choices: sides
            .map(|(name, side)| {
                let change = with(&|c| c.dominante = side);
                choice(lang.tr(name), cfg.dominante == side, change)
            })
            .into(),
    });
    let flow = cfg.caudal_lpm.to_string();
    let label = lang.tr("Vazão nominal (L/min)").to_string();
    rows.push(field(label, &flow, "360", Input::ValveFlow));
}

/// Faz a alteração de um lado da válvula.
type SideEdit<'a> = &'a dyn Fn(&dyn Fn(&mut Lado)) -> Change;

fn side_rows(
    lang: AppLanguage,
    name: &'static str,
    side: &Lado,
    rows: &mut Vec<Row>,
    with: SideEdit,
) {
    let title = format!("{} · {}", lang.tr("Acionamento"), lang.tr(name));
    rows.push(Row::Heading(title));
    let mut check = |key: &'static str, on: bool, change: Change| {
        let label = lang.tr(key).to_string();
        rows.push(Row::Check { label, on, change });
    };
    let on = side.mola;
    check("Retorno por mola", on, with(&|s| s.mola = !on));
    let on = side.pilotada;
    let change = with(&|s| {
        s.pilotada = !on;
        s.pilotada_externa = false;
    });
    check("Pilotada", on, change);
    if on {
        let on = side.pilotada_externa;
        let change = with(&|s| s.pilotada_externa = !on);
        check("Alimentação externa", on, change);
    }
    let on = side.mola_pneumatica;
    let change = with(&|s| {
        s.mola_pneumatica = !on;
        s.mola_pneumatica_externa = false;
    });
    check("Mola pneumática", on, change);
    if on {
        let on = side.mola_pneumatica_externa;
        let change = with(&|s| s.mola_pneumatica_externa = !on);
        check("Alimentação externa", on, change);
    }
    macro_rules! commands {
        ($label:literal, $kind:ident, $slot:ident) => {{
            let none = std::iter::once(None);
            let all = none.chain($kind::TODOS.iter().copied().map(Some));
            let choices = all.map(|value| {
                let name = lang.tr(value.map($kind::nome).unwrap_or("—"));
                choice(name, side.$slot == value, with(&|s| s.$slot = value))
            });
            rows.push(Row::Choices {
                label: lang.tr($label).to_string(),
                choices: choices.collect(),
            });
        }};
    }
    commands!("Manual", Manual, manual);
    commands!("Mecânico", Mecanico, mecanico);
    commands!("Elétrico", Eletro, eletro);
}
