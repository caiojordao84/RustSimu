//! As peças de ar da folha, no cálculo.

use crate::base::tables::HashMap;

use fluidos::motor::{Dispositivo, MotorFluidos, Porta};

use super::motor::internal_node;
use crate::model::SchematicItem;

fn portas_de(mapa: &HashMap<String, u32>, nomes: &[&str]) -> Vec<Porta> {
    nomes
        .iter()
        .filter_map(|n| mapa.get(*n).map(|&no| Porta::nova(*n, no)))
        .collect()
}

/// Vias de uma válvula de ar. Os escapes descarregam sempre na atmosfera; os que o símbolo não
/// traz como borne ficam num nó interno.
pub(super) fn valve_ports(
    m: &mut MotorFluidos,
    id: u32,
    mapa: &HashMap<String, u32>,
    nomes: &[&str],
) -> Vec<Porta> {
    let mut portas = portas_de(mapa, nomes);
    for escape in ["3", "5"].into_iter().filter(|e| nomes.contains(e)) {
        let no = match mapa.get(escape) {
            Some(&no) => no,
            None => {
                let no = internal_node(id, escape);
                portas.push(Porta::nova(escape, no));
                no
            }
        };
        m.dispositivos.push(Dispositivo::Escape { id, no });
    }
    portas
}

/// Um item de ar a caminho do cálculo.
pub(super) struct AirPart<'a> {
    pub item: &'a SchematicItem,
    pub class: &'a str,
    /// O nó de cada via, pelo nome.
    pub ports: &'a HashMap<String, u32>,
    /// O cálculo do passo anterior, de onde vêm as posições.
    pub previous: &'a MotorFluidos,
}

impl AirPart<'_> {
    pub(super) fn id(&self) -> u32 {
        self.item.id as u32
    }

    pub(super) fn port(&self, via: &str) -> Option<u32> {
        self.ports.get(via).copied()
    }

    /// O nó de uma via ou, se o símbolo não a traz, um só desta peça.
    pub(super) fn port_or_own(&self, via: &str) -> u32 {
        self.port(via)
            .unwrap_or_else(|| internal_node(self.id(), via))
    }

    /// Junta a peça ao cálculo.
    pub(super) fn add(&self, m: &mut MotorFluidos) {
        let family = self.add_proportional(m)
            || self.add_treatment(m)
            || self.add_flow(m)
            || self.add_vacuum(m)
            || self.add_blocks(m)
            || self.add_actuator(m)
            || self.add_meter(m);
        if !family {
            self.add_directional(m);
        }
    }
}
