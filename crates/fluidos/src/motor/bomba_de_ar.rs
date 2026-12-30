//! A bomba de óleo movida a ar: o ar e o óleo calculam-se cada um na sua rede, e o pistão é o que
//! as une. O ar dá-lhe a força, e o caminho que ele faz muda o volume da câmara do ar.

use super::MotorFluidos;
use crate::oleo::PecaOleo;

/// De quanto em quanto tempo o pistão troca a força e o volume com o ar (s).
const PASSO_S: f64 = 0.01;
impl MotorFluidos {
    /// Em quantas partes se faz um passo.
    pub(super) fn vezes(&self, dt: f64) -> u32 {
        let ha = (self.oleo.iter()).any(|p| matches!(p, PecaOleo::BombaDeAr { .. }));
        match ha {
            true => (dt / PASSO_S - 1e-6).ceil().max(1.0) as u32,
            false => 1,
        }
    }

    /// Diz a cada bomba a pressão do ar que a empurra.
    pub(super) fn empurra_as_bombas(&mut self) {
        let pressoes = &self.pressoes;
        for p in &mut self.oleo {
            if let PecaOleo::BombaDeAr { ar, ar_kpa, .. } = p {
                let de =
                    |n: u32| (pressoes.get(&n)).map_or(0.0, |p| p - crate::rede::ATMOSFERA_KPA);
                *ar_kpa = de(ar[0]) - de(ar[1]);
            }
        }
    }

    /// Dá à câmara de ar o volume que o pistão lhe deixa. O ar que lá está é o mesmo.
    pub(super) fn enche_as_bombas(&mut self) {
        for p in &self.oleo {
            let PecaOleo::BombaDeAr {
                ar, dados, pistao, ..
            } = p
            else {
                continue;
            };
            let agora = dados.camara_do_ar_l(pistao.posicao);
            let antes = self.litros.insert(ar[0], agora);
            if let (Some(antes), Some(kpa)) = (antes, self.pressoes.get_mut(&ar[0])) {
                *kpa *= antes / agora;
            }
        }
    }
}
