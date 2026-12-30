//! Circuito de óleo: caudal, pressão e retorno ao reservatório.
//!
//! O óleo anda na mesma [`Rede`] do ar, mas quase não se comprime: uma bomba empurra sempre o
//! mesmo caudal, e a pressão é a que for precisa para ele passar. Daí sai tudo o resto, sem regras
//! à parte: a velocidade de um cilindro, a pressão da carga enquanto ele anda, a da limitadora no
//! fim do curso, a multiplicação numa câmara fechada e a pressão que fica presa num troço.
//!
//! Cada peça diz que passagens, êmbolos e motores põe na rede ([`montagem`]) e lê o que ela lhes
//! fez.

mod alimentacao;
mod atuadores;
mod calor;
mod montagem;
mod pecas;
mod valvulas;

use std::collections::{BTreeMap, BTreeSet};

use crate::contrato::NoFluido;
use crate::motor::{escapam, Caudal as Passou};
use crate::rede::ATMOSFERA_KPA;

pub(crate) use atuadores::passo_dos_amortecimentos;
pub use atuadores::{AmortecimentoOleo, AtuadorOleo};
pub use calor::AMBIENTE_C;
pub use montagem::RESISTENCIA;
pub use pecas::{enchimento, DadosBombaDeAr, PassagemOleo, PecaOleo, PistaoOleo, Regulacao};
pub use valvulas::{valvula_4_2, valvula_4_3, Centro43};

/// Caudal em centésimos de l/min.
pub type Caudal = u32;

/// A partir desta pressão um troço fechado está sob pressão (kPa).
const SOB_PRESSAO_KPA: f64 = 20.0;
/// Até esta pressão, um troço por onde o óleo chega ao reservatório é um retorno (kPa).
const RETORNO_KPA: f64 = 100.0;

/// O circuito fora das peças: os tubos, e a pressão que cada nó traz do passo anterior.
pub(crate) struct Tubagem<'a> {
    pub tubos: &'a [(u32, u32)],
    /// Nós com ar e óleo misturados: não conduzem.
    pub excluidos: &'a BTreeSet<u32>,
    /// A pressão absoluta de cada nó (kPa).
    pub pressoes: &'a mut BTreeMap<u32, f64>,
    /// A temperatura de cada nó. Só se calcula se houver uma peça que a mude.
    pub temperaturas: &'a mut BTreeMap<u32, f64>,
}

/// Avança o circuito `dt` segundos. Devolve o estado de cada nó com a pressão dele, e o caudal de
/// cada passagem.
pub(crate) fn passo(
    pecas: &mut [PecaOleo],
    tubagem: Tubagem<'_>,
    dt: f64,
) -> (BTreeMap<u32, (NoFluido, f64)>, Vec<Passou>) {
    let mut m = montagem::monta(pecas, &tubagem);
    if m.muda_a_temperatura() {
        m.anda_com_o_calor(tubagem.temperaturas, dt);
    } else {
        m.rede.passo(dt);
    }
    *tubagem.pressoes = (m.de.iter())
        .map(|(&n, &troco)| (n, m.rede.volumes[troco].kpa))
        .collect();
    m.le(pecas);

    let escapa = escapam(&m.rede);
    let estado = |troco: usize| {
        let kpa = m.rede.volumes[troco].kpa - ATMOSFERA_KPA;
        if escapa[troco] && kpa < RETORNO_KPA {
            (NoFluido::Escape, kpa)
        } else if kpa >= SOB_PRESSAO_KPA {
            (NoFluido::Suprimento, kpa)
        } else {
            (NoFluido::SemPressao, kpa)
        }
    };
    let nos = m.de.iter().map(|(&n, &t)| (n, estado(t))).collect();
    (nos, m.caudais())
}
