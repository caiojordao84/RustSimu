//! O carretel que abre aos poucos dentro do circuito: onde está em cada instante e o que deixa passar.

use super::passagens::Abre;
use super::{Dispositivo, MotorFluidos};
use crate::oleo::PecaOleo;
use crate::rede::{CarretelContinuo, Regra};

/// A partir daqui diz-se que chegou, em parte do curso.
const CHEGOU: f64 = 1e-4;
/// Enquanto anda, corta-se o passo nesta parte do tempo dele.
const PARTE_DO_TEMPO: f64 = 0.2;
/// O passo mais curto em que se corta outro (s).
const PASSO_S: f64 = 5e-4;

/// Uma passagem do carretel com a abertura de agora: os nós, a condutância e a regra.
type Aberta = (u32, u32, f64, Regra);

/// O que o carretel deixa passar entre os nós das vias dele. Uma aresta fechada não é passagem.
pub(crate) fn abertas<'a>(
    vias: &'a [u32],
    carretel: &'a CarretelContinuo,
) -> impl Iterator<Item = Aberta> + 'a {
    let arestas = carretel.arestas.iter().enumerate();
    arestas.flat_map(move |(n, a)| {
        let nos = (vias[a.de], vias[a.para]);
        let passa = a.cheia * carretel.aberta(n);
        let aberta = (passa > 0.0).then_some((nos.0, nos.1, passa, a.regra));
        let fuga = (a.fuga > 0.0).then_some((nos.0, nos.1, a.fuga, Regra::Folga));
        aberta.into_iter().chain(fuga)
    })
}

/// O passo com que se segue um carretel; nenhum se ele está parado.
fn passo_de(c: &CarretelContinuo) -> Option<f64> {
    let falta = (c.pedido.clamp(-1.0, 1.0) - c.posicao()).abs();
    (!c.preso && falta > CHEGOU).then(|| (c.segundos * PARTE_DO_TEMPO).max(PASSO_S))
}

fn o_mais_curto<'a>(todos: impl Iterator<Item = &'a CarretelContinuo>) -> f64 {
    todos.filter_map(passo_de).fold(f64::INFINITY, f64::min)
}

impl Abre<'_> {
    pub(super) fn proporcional(&mut self, vias: &[u32], carretel: &CarretelContinuo) {
        for (de, para, condutancia, regra) in abertas(vias, carretel) {
            self.com_regra([de, para], condutancia, regra);
        }
    }
}

impl MotorFluidos {
    fn continuos_de_ar(&self) -> impl Iterator<Item = (u32, &CarretelContinuo)> {
        self.dispositivos.iter().filter_map(|d| match d {
            Dispositivo::Proporcional { id, carretel, .. } => Some((*id, &**carretel)),
            _ => None,
        })
    }

    fn continuos_de_oleo(&self) -> impl Iterator<Item = (u32, &CarretelContinuo)> {
        self.oleo.iter().filter_map(|p| match p {
            PecaOleo::Proporcional { id, carretel, .. } => Some((*id, &**carretel)),
            _ => None,
        })
    }

    /// Os carretéis da peça `id`, pela ordem por que lá os puseram.
    pub fn carreteis_continuos(&self, id: u32) -> impl Iterator<Item = &CarretelContinuo> {
        let todos = self.continuos_de_ar().chain(self.continuos_de_oleo());
        todos.filter(move |c| c.0 == id).map(|c| c.1)
    }

    /// Os mesmos, para lhes mudar o pedido.
    pub fn carreteis_continuos_mut(
        &mut self,
        id: u32,
    ) -> impl Iterator<Item = &mut CarretelContinuo> {
        let de_ar = self.dispositivos.iter_mut().filter_map(move |d| match d {
            Dispositivo::Proporcional {
                id: i, carretel, ..
            } if *i == id => Some(&mut **carretel),
            _ => None,
        });
        let de_oleo = self.oleo.iter_mut().filter_map(move |p| match p {
            PecaOleo::Proporcional {
                id: i, carretel, ..
            } if *i == id => Some(&mut **carretel),
            _ => None,
        });
        de_ar.chain(de_oleo)
    }

    pub(super) fn passo_dos_continuos(&self) -> f64 {
        o_mais_curto(self.continuos_de_ar().map(|c| c.1))
    }

    pub(super) fn passo_dos_continuos_de_oleo(&self) -> f64 {
        o_mais_curto(self.continuos_de_oleo().map(|c| c.1))
    }

    pub(super) fn anda_continuos(&mut self, dt: f64) {
        for d in &mut self.dispositivos {
            if let Dispositivo::Proporcional { carretel, .. } = d {
                carretel.anda(dt);
            }
        }
    }

    pub(super) fn anda_continuos_de_oleo(&mut self, dt: f64) {
        for p in &mut self.oleo {
            if let PecaOleo::Proporcional { carretel, .. } = p {
                carretel.anda(dt);
            }
        }
    }
}
