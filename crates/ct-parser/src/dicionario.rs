//! Que peça nossa é cada classe do FluidSIM.
//!
//! `simular: true` nas que o programa simula.
//! Os `concept_id` reaproveitam as sementes de `rustsimu-core/src/symbols/dictionary.rs`
//! quando há equivalente (`pneu.valve.3_2`, `pneu.cylinder.double`, …).

mod ar;
mod bornes;
mod eletricas;
mod principais;
mod sensores;

use ar::AR;
use eletricas::ELETRICAS;
use principais::PRINCIPAIS;
use sensores::SENSORES;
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
            seed(
                "PressureSwitchE",
                "PressureSwitchE",
                "el.det.air_pressure.no",
                Dominio::ElectricCommand,
                bornes::BD3,
                "-B",
                false,
                "Pressostato eletrônico de ar",
            ),
            // A saída da nossa peça, que esta não tem, fica por ligar.
            seed(
                "Comparator",
                "Comparator",
                "el.instr.comparator",
                Dominio::ElectricCommand,
                &["24V", "0V", "x"],
                "-K",
                true,
                "Comparador",
            ),
            // Com ou sem a segunda via: quem importa escolhe a peça.
            seed(
                "AccPneu2",
                "AccPneu2",
                "pneu.reservoir.inline",
                Dominio::Pneumatic,
                &["1", "2"],
                "-Z",
                true,
                "Reservatório de ar",
            ),
            // Os bornes são os da nossa peça, pela ordem das portas do ficheiro.
            seed(
                "CheckValvePilotOperatedP",
                "CheckValvePilotOperatedP",
                "pneu.valve.check.pilot_open",
                Dominio::Pneumatic,
                &["2", "1", "12"],
                "-V",
                true,
                "Válvula de retenção pilotada para abrir",
            ),
            seed(
                "DV_P1",
                "DV_P1",
                "pneu.throttle",
                Dominio::Pneumatic,
                bornes::B2,
                "-V",
                true,
                "Válvula estranguladora",
            ),
            seed(
                "TimerClosedP",
                "TimerClosedP",
                "pneu.timer.nc",
                Dominio::Pneumatic,
                bornes::B3,
                "-V",
                true,
                "Temporizador pneumático, NF",
            ),
            seed(
                "QuickStepper",
                "QuickStepper",
                "pneu.logic.sequencer",
                Dominio::Pneumatic,
                bornes::BSEQ,
                "-V",
                true,
                "Sequenciador de 12 passos",
            ),
            // As duas só se sabem ler pela configuração inteira: não há nenhuma nossa fixa.
            seed(
                "WV_2",
                "WV_2",
                "pneu.valve.2_n",
                Dominio::Pneumatic,
                &["2", "1"],
                "-V",
                true,
                "Válvula de 2 vias configurável",
            ),
            seed(
                "WV_4",
                "WV_4",
                "pneu.valve.4_n",
                Dominio::Pneumatic,
                &["4", "2", "1", "3"],
                "-V",
                true,
                "Válvula de 4 vias configurável",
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
    let extras = catalogo_extensao().iter().chain(SENSORES);
    extras.into_iter().find(|c| c.classe == classe)
}
