//! Que peça nossa é cada classe do FluidSIM.
//!
//! `simular: true` nas que o programa simula.
//! Os `concept_id` reaproveitam as sementes de `rustsimu-core/src/symbols/dictionary.rs`
//! quando há equivalente (`pneu.valve.3_2`, `pneu.cylinder.double`, …).

mod ar;
mod bornes;
mod eletricas;
mod principais;

use ar::AR;
use eletricas::ELETRICAS;
use principais::PRINCIPAIS;
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Espelho de `SimulationDomain` no RustSimu (`symbols/dictionary.rs`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Dominio {
    ElectricCommand,
    Pneumatic,
    Electropneumatic,
}

/// Uma linha do catálogo: classe do `ep.kb` → conceito.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Conceito {
    pub classe: &'static str,
    pub nome_kb: &'static str,
    pub concept_id: &'static str,
    pub dominio: Dominio,
    pub bornes: &'static [&'static str],
    pub tag_prefix: &'static str,
    pub simular: bool,
    pub name_pt: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn seed(
    classe: &'static str,
    nome_kb: &'static str,
    concept_id: &'static str,
    dominio: Dominio,
    bornes: &'static [&'static str],
    tag_prefix: &'static str,
    simular: bool,
    name_pt: &'static str,
) -> Conceito {
    Conceito {
        classe,
        nome_kb,
        concept_id,
        dominio,
        bornes,
        tag_prefix,
        simular,
        name_pt,
    }
}

/// Catálogo completo: 72 classes `OCO(...)` do `ep.kb`.
pub fn catalogo() -> &'static [Conceito] {
    static CAT: OnceLock<Vec<Conceito>> = OnceLock::new();
    CAT.get_or_init(|| [PRINCIPAIS, AR, ELETRICAS].concat())
}

fn catalogo_extensao() -> &'static [Conceito] {
    static EXT: OnceLock<Vec<Conceito>> = OnceLock::new();
    EXT.get_or_init(|| {
        vec![
            seed(
                "Generator",
                "Generator",
                "el.instr.generator",
                Dominio::ElectricCommand,
                &["1", "2"],
                "-G",
                true,
                "Gerador de sinal",
            ),
            seed(
                "VMeter",
                "VMeter",
                "el.instr.voltmeter",
                Dominio::ElectricCommand,
                &["1", "2"],
                "-P",
                true,
                "Voltímetro",
            ),
            seed(
                "LoopController",
                "LoopController",
                "el.instr.loop_controller",
                Dominio::ElectricCommand,
                &["24V", "0V", "w", "x", "y"],
                "-A",
                true,
                "Controlador de malha",
            ),
            seed(
                "LoopControllerPID",
                "LoopControllerPID",
                "el.instr.loop_controller_pid",
                Dominio::ElectricCommand,
                &["24V", "0V", "w", "x", "y"],
                "-A",
                true,
                "Controlador PID",
            ),
        ]
    })
}

fn indice() -> &'static BTreeMap<&'static str, usize> {
    static IDX: OnceLock<BTreeMap<&'static str, usize>> = OnceLock::new();
    IDX.get_or_init(|| {
        catalogo()
            .iter()
            .enumerate()
            .map(|(i, c)| (c.classe, i))
            .collect()
    })
}

pub fn por_classe(classe: &str) -> Option<&'static Conceito> {
    if let Some(&i) = indice().get(classe) {
        return Some(&catalogo()[i]);
    }
    catalogo_extensao().iter().find(|c| c.classe == classe)
}
