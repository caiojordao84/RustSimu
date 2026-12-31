//! De que peça cada parte elétrica recebe a leitura.

use super::{is_one, CONVERTER, ENCODER, TRANSMITTER};
use crate::model::sensors::{Measured, Sensor, Trouble};
use crate::model::{SchematicDocument, SchematicItem, SimState};
use crate::sim::fluids::{along, measured, supply};
use crate::sim::solver::signals::{self, Body, LinkFault, Unit};
use crate::sim::solver::ExternalSimContext;
use crate::symbols::params::oil_meters::{HIGHEST_VOLTS, LOWEST_VOLTS};
use crate::symbols::params::sensors::{HIGHEST_AMPS, LOWEST_AMPS};
use crate::symbols::pneu::sensores as v;

/// O que uma parte elétrica sem leitura pede à alimentação: o mesmo que a de um sensor por ajustar.
const UNREAD: (f64, f64) = (13.0, 750.0);

/// As peças que medem para cada parte elétrica. Vazio num cilindro.
fn bodies_for(tipo: i32) -> &'static [&'static str] {
    match tipo {
        1125 => &[v::DE_PRESSAO, v::DE_PRESSAO_COM_INDICADOR],
        1126 => &[v::DE_PRESSAO_DE_OLEO],
        1127 => &[v::PRESSOSTATO_DE_OLEO],
        1128 => &[v::DE_VAZAO],
        1129 => &[v::DE_VAZAO_DE_OLEO],
        1130 => &[v::DUAS_SAIDAS],
        1131 => &[v::COM_VISOR],
        1132 => &[v::VAZAO_E_VOLUME],
        _ => &[""],
    }
}

/// O âmbito de uma folha, das propriedades dela: a função e a localização.
pub(in crate::sim::solver) fn scope_of(doc: &SchematicDocument) -> String {
    let block = &doc.title_block;
    let part = |sign: char, text: &str| match text.trim().trim_start_matches(sign) {
        "" => String::new(),
        name => format!("{sign}{name}"),
    };
    part('=', &block.function) + &part('+', &block.location)
}

/// A peça que mede para a TAG de `item`: o lugar dela em `all`.
pub(super) fn body_at(
    item: &SchematicItem,
    scope: &str,
    all: &[Measured],
) -> Result<usize, LinkFault> {
    // O que cada uma mede vê-se pela classe, e não pela unidade.
    let bodies: Vec<Body> = (all.iter().enumerate())
        .map(|(id, m)| Body {
            id,
            scope: &m.scope,
            tag: &m.tag,
            unit: Unit::Bar,
        })
        .collect();
    let found = signals::link(&bodies, scope, &item.tag, Unit::Bar)?;
    match bodies_for(item.tipo).contains(&&*all[found].class) {
        true => Ok(found),
        false => Err(LinkFault::Unlike(found)),
    }
}

fn body_of<'a>(
    item: &SchematicItem,
    scope: &str,
    all: &'a [Measured],
) -> Result<&'a Measured, Trouble> {
    match body_at(item, scope, all) {
        Ok(k) => Ok(&all[k]),
        Err(LinkFault::Ambiguous(ids)) => Err(Trouble::Ambiguous(ids.len())),
        Err(LinkFault::Missing(tag)) => Err(Trouble::Missing(tag)),
        Err(LinkFault::Unlike(k) | LinkFault::Taken(k)) => Err(Trouble::Unlike(all[k].tag.clone())),
    }
}

/// O que a parte elétrica tem, com a leitura da peça a que está ligada.
fn linked(item: &SchematicItem, body: Result<&Measured, Trouble>) -> Sensor {
    let own = supply(item);
    let mut out = match body {
        Ok(body) => body.sensor.clone(),
        Err(trouble) => Sensor {
            least_supply: UNREAD.0,
            supply_ohms: UNREAD.1,
            trouble: Some(trouble),
            ..Sensor::default()
        },
    };
    if matches!(item.tipo, ENCODER | TRANSMITTER) {
        (out.least_supply, out.supply_ohms) = own;
        if out.trouble.is_none() {
            out.volts = along(item, [LOWEST_VOLTS, HIGHEST_VOLTS], out.level);
            let milliamps = along(item, [LOWEST_AMPS, HIGHEST_AMPS], out.level);
            out.amps = milliamps.map(|ma| ma / 1000.0);
        }
    }
    out
}

/// Leva às partes elétricas a leitura mais recente. Diz se alguma mudou.
pub(in crate::sim::solver) fn link(
    items: &[SchematicItem],
    sim: &mut SimState,
    ext: Option<&ExternalSimContext>,
) -> bool {
    let electric = || items.iter().filter(|item| is_one(item));
    if electric().next().is_none() {
        return false;
    }
    let scope = ext.map_or("", |ext| ext.scope.as_str());
    let mut all = measured(items, sim, scope);
    all.extend(ext.into_iter().flat_map(|ext| ext.measured.iter().cloned()));
    let mut changed = false;
    for item in electric() {
        let before = sim.sensors.remove(&item.id).unwrap_or_default();
        let mut now = match item.tipo {
            CONVERTER => {
                let (least_supply, supply_ohms) = supply(item);
                Sensor {
                    least_supply,
                    supply_ohms,
                    ..before.clone()
                }
            }
            _ => linked(item, body_of(item, scope, &all)),
        };
        now.powered = before.powered;
        changed |= now != before;
        sim.sensors.insert(item.id, now);
    }
    changed
}
