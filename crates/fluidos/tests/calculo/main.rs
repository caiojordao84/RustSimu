//! O cálculo do ar e do óleo: vias, pressões, caudais e movimento.

mod atuadores;
mod blocos;
mod bloqueio;
mod carretel;
mod cilindros_oleo;
mod circuitos;
mod contrato;
mod eletropneumatico;
mod motor;
mod oleo;
mod oleo_alimentacao;
mod oleo_atuadores;
mod oleo_valvulas;
mod pressao;
mod proporcionais;
mod proporcionais_no_circuito;
mod rede;
mod rotacao;
mod tratamento;
mod vacuo;

use fluidos::contrato::{CursoCilindro, EstadoCarretel, NoFluido};
use fluidos::motor::{Carretel, Comutacao, Dispositivo, Medidas, Meio, MotorDeAr, MotorFluidos};

/// Um pressostato que fecha com qualquer pressão que se note.
const QUALQUER_PRESSAO: Comutacao = Comutacao {
    kpa: 5.0,
    histerese_kpa: 0.0,
    abaixo: false,
};

/// Um cilindro de 32 × 200 mm com haste de 12, sem peso. Sem `retorno`, recolhe-o uma mola.
fn cilindro_32(id: u32, avanco: u32, retorno: Option<u32>) -> Dispositivo {
    let cilindro = Medidas {
        embolo_mm: 32.0,
        hastes_mm: [0.0, 12.0],
        massa_kg: 0.0,
        ..Medidas::default()
    }
    .cilindro();
    let cilindro = match retorno {
        Some(_) => cilindro,
        None => cilindro.recolhe_com_mola([50.0, 100.0]),
    };
    Dispositivo::cilindro(id, [Some(avanco), retorno], cilindro)
}

/// O motor de ar da ficha: 0,1 l por volta e 3 N·m·s/rad.
fn motor_de_ar(id: u32, a: u32, b: u32) -> Dispositivo {
    Dispositivo::Motor {
        id,
        a,
        b,
        escape: None,
        motor: MotorDeAr {
            litros_volta: 0.1,
            atrito: 3.0,
            inercia: 0.0001,
            externo: 0.0,
            freia: false,
        },
    }
}

/// O que os testes perguntam ao cálculo dos fluidos.
trait Leituras {
    /// Um passo de três segundos, que chega para um curso completo e para o ar assentar.
    fn passo(&mut self);
    /// Em que ponta do curso está o cilindro (a meio caminho conta como recolhido).
    fn curso_cilindro(&self, id: u32) -> Option<CursoCilindro>;
    /// O que passa no nó; `None` se não houver nada ou se houver mistura.
    fn meio(&self, no: u32) -> Option<Meio>;
}

impl Leituras for MotorFluidos {
    fn passo(&mut self) {
        self.passo_dt(3.0);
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

/// O carretel de uma válvula de solenoide com mola. Alimentado, o solenoide faz 70 N.
fn solenoide_e_mola() -> Box<Carretel> {
    let mut carretel = Carretel::default();
    carretel.direito.mola_n = 20.0;
    Box::new(carretel)
}

/// Se a direcional `id` está na posição da esquerda.
fn acionada(m: &MotorFluidos, id: u32) -> bool {
    m.dispositivos.iter().any(|d| {
        matches!(d, Dispositivo::Direcional { id: i, valvula, .. }
            if *i == id && valvula.estado == EstadoCarretel::Acionado)
    })
}
