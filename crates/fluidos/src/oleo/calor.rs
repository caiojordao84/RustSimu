//! A temperatura do óleo: aquece onde a pressão se perde, e arrefece no reservatório, nos tubos e
//! nos permutadores.
//!
//! Vai de um troço para o outro com o óleo que passa, e mistura-se com o que lá está. Não muda as
//! pressões: a [`crate::rede`] conta com o óleo sempre igual, frio ou quente.

use std::collections::BTreeMap;

use super::montagem::Montagem;
use crate::rede::{Regra, PASSO_MAXIMO_S};

/// A temperatura da oficina, com que o óleo começa (°C).
pub const AMBIENTE_C: f64 = 25.0;
/// O que o óleo aquece por cada kPa que perde sem fazer trabalho (°C): 870 kg/m³ e 2 kJ/(kg·°C).
const AQUECE_C: f64 = 1.0 / 1740.0;
/// O óleo do reservatório (l). Os vários desenhos dele numa folha são o mesmo.
const RESERVATORIO_L: f64 = 20.0;
/// Em quanto tempo o óleo parado perde quase dois terços do calor (s), no reservatório e num tubo.
const PERDE_S: [f64; 2] = [1200.0, 120.0];
const MISTURAS: usize = 60;
const CERTO_C: f64 = 1e-6;

/// O óleo que entrou num volume durante um passo.
struct Entrada {
    de: usize,
    para: usize,
    litros: f64,
    /// O que aqueceu pelo caminho.
    aquece: f64,
    permutador: Option<(f64, bool)>,
}

impl Montagem {
    pub(super) fn muda_a_temperatura(&self) -> bool {
        !self.permutadores.is_empty()
    }

    /// Avança `dt`, com o óleo a levar o calor. Aos bocados: num passo inteiro um tubo enche-se
    /// várias vezes.
    pub(super) fn anda_com_o_calor(&mut self, temperaturas: &mut BTreeMap<u32, f64>, dt: f64) {
        let mut graus = vec![AMBIENTE_C; self.rede.volumes.len()];
        for (n, &v) in &self.de {
            if let Some(&t) = temperaturas.get(n) {
                graus[v] = t;
            }
        }
        // O interior de uma peça tem a temperatura do tubo dela.
        for (ramo, dono) in self.rede.ramos.iter().zip(&self.donos) {
            match dono {
                (_, Some(_), None) => graus[ramo.para] = graus[ramo.de],
                (_, None, Some(_)) => graus[ramo.de] = graus[ramo.para],
                _ => {}
            }
        }
        let vezes = (dt / PASSO_MAXIMO_S - 1e-6).ceil().max(0.0);
        for _ in 0..vezes as usize {
            let antes = self.rede.oleo();
            self.rede.passo(dt / vezes);
            graus = self.mistura(&antes, &graus, dt / vezes);
        }
        *temperaturas = self.de.iter().map(|(&n, &v)| (n, graus[v])).collect();
    }

    fn entradas(&self, dt: f64) -> Vec<Entrada> {
        let kpa = |n: usize| self.rede.volumes[n].kpa;
        let entrada = |[de, para]: [usize; 2], lpm: f64, perde, permutador| {
            let [de, para] = if lpm > 0.0 { [de, para] } else { [para, de] };
            let queda = if perde { kpa(de) - kpa(para) } else { 0.0 };
            (lpm != 0.0).then_some(Entrada {
                de,
                para,
                litros: lpm.abs() * dt / 60.0,
                aquece: queda.max(0.0) * AQUECE_C,
                permutador,
            })
        };
        let ramos = self.rede.ramos.iter().enumerate().filter_map(|(k, r)| {
            // Uma bomba dá pressão ao óleo, não a perde.
            let perde = !matches!(r.regra, Regra::Deslocamento { .. });
            let permutador = self.permutadores.get(&k).copied();
            entrada([r.de, r.para], self.rede.caudal(k), perde, permutador)
        });
        // O que um motor tira ao óleo é trabalho.
        let veios = self.veios.iter().filter_map(|v| {
            let lpm = v.litros_rad * self.rede.rotores[v.motor].velocidade * 60.0;
            entrada(v.lados.map(|n| self.de[&n]), lpm, false, None)
        });
        ramos.chain(veios).collect()
    }

    /// A temperatura de cada volume ao fim de um passo: a do que lá estava e do que entrou.
    fn mistura(&self, antes: &[f64], havia: &[f64], dt: f64) -> Vec<f64> {
        let entradas = self.entradas(dt);
        let fixo = |n: usize| self.rede.volumes[n].fixo;
        let mut fica = havia.to_vec();
        for _ in 0..MISTURAS {
            let mut somas: Vec<(f64, f64)> =
                antes.iter().zip(havia).map(|(&l, t)| (l, l * t)).collect();
            let mut tanque = (0.0, 0.0);
            for e in &entradas {
                let chega = fica[e.de] + e.aquece;
                let chega = match e.permutador {
                    Some((ate, true)) => chega.max(ate),
                    Some((ate, false)) => chega.min(ate),
                    None => chega,
                };
                let soma = if fixo(e.para) {
                    &mut tanque
                } else {
                    &mut somas[e.para]
                };
                soma.0 += e.litros;
                soma.1 += e.litros * chega;
            }
            let mut maior = 0.0_f64;
            for (n, (litros, soma)) in somas.into_iter().enumerate() {
                let nova = match fixo(n) {
                    true => (havia[n] * RESERVATORIO_L + tanque.1) / (RESERVATORIO_L + tanque.0),
                    false if litros > 0.0 => soma / litros,
                    false => havia[n],
                };
                maior = maior.max((nova - fica[n]).abs());
                fica[n] = nova;
            }
            if maior < CERTO_C {
                break;
            }
        }
        for (n, t) in fica.iter_mut().enumerate() {
            let demora = PERDE_S[usize::from(!fixo(n))];
            *t = AMBIENTE_C + (*t - AMBIENTE_C) * (-dt / demora).exp();
        }
        fica
    }
}
