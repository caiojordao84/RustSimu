//! O cálculo do ar e do óleo: vias, pressões, caudais e movimento.

mod circuitos;
mod contrato;
mod eletropneumatico;
mod motor;
mod oleo;

use fluidos::contrato::{CursoCilindro, NoFluido};
use fluidos::motor::{Meio, MotorFluidos};

/// O que os testes perguntam ao cálculo dos fluidos.
trait Leituras {
    /// Um passo de um segundo, que chega para um curso completo.
    fn passo(&mut self);
    /// Em que ponta do curso está o cilindro (a meio caminho conta como recolhido).
    fn curso_cilindro(&self, id: u32) -> Option<CursoCilindro>;
    /// O que passa no nó; `None` se não houver nada ou se houver mistura.
    fn meio(&self, no: u32) -> Option<Meio>;
}

impl Leituras for MotorFluidos {
    fn passo(&mut self) {
        self.passo_dt(1.0);
    }

    fn curso_cilindro(&self, id: u32) -> Option<CursoCilindro> {
        self.pistao(id).map(|p| {
            if p.no_avancado() {
                CursoCilindro::Avancado
            } else {
                CursoCilindro::Recolhido
            }
        })
    }

    fn meio(&self, no: u32) -> Option<Meio> {
        if self.nos_misturados.contains(&no) {
            None
        } else if self.nos_oleo.contains(&no) {
            Some(Meio::Oleo)
        } else {
            (self.no(no) != NoFluido::SemPressao).then_some(Meio::Ar)
        }
    }
}
