//! O que o ar leva consigo: o calor da compressão, a água da atmosfera e o óleo do lubrificador.
//!
//! Vai de um volume para o outro com o ar que passa, e mistura-se com o que lá está. Não muda as
//! pressões: a [`crate::rede`] continua a contar o ar sempre à mesma temperatura.

use super::ar::Instante;
use super::trocos::Trocos;
use super::{Dispositivo, MotorFluidos, Trata, COPO_ML};
use crate::rede::ATMOSFERA_KPA;

/// O que o ar de um volume leva consigo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ar {
    /// Em graus Celsius.
    pub temperatura: f64,
    /// Toda a água, em vapor e em gotas, em g por m³ de ar livre.
    pub agua: f64,
    /// Névoa de óleo, em mg por m³ de ar livre.
    pub oleo: f64,
}

/// O da oficina: 25 °C e 70 % de humidade.
const AMBIENTE: Ar = Ar {
    temperatura: 25.0,
    agua: 16.1,
    oleo: 0.0,
};
/// A que temperatura o ar sai de um arrefecedor.
const ARREFECIDO: f64 = 35.0;
/// O ponto de orvalho de um secador por refrigeração, à pressão da linha.
const ORVALHO: f64 = 3.0;
/// Duas gotas por cada m³ de ar.
const NEVOA: f64 = 50.0;
/// Quanto o ar aquece ao comprimir, com o cilindro do compressor arrefecido: `(n − 1) / n`, com
/// `n = 1,2`.
const AQUECE: f64 = 1.0 / 6.0;
/// Em quanto tempo o ar parado perde quase dois terços do calor (s).
const PERDE_CALOR_S: f64 = 30.0;
const MISTURAS: usize = 60;

/// A água que o ar consegue levar em vapor a esta temperatura e pressão absoluta (kPa), em g por m³
/// de ar livre. O resto vai em gotas.
pub fn saturacao(temperatura: f64, kpa: f64) -> f64 {
    let hpa = 6.112 * (17.62 * temperatura / (243.12 + temperatura)).exp();
    216.7 * hpa / (273.15 + temperatura) * ATMOSFERA_KPA / kpa.max(1.0)
}

impl Default for Ar {
    fn default() -> Self {
        AMBIENTE
    }
}

impl Ar {
    /// O ar depois de passar por uma peça, vindo de `kpa` para `depois` (pressões absolutas).
    fn tratado(self, trata: Trata, kpa: f64, depois: f64, copo_cheio: bool) -> Self {
        let mut ar = self;
        match trata {
            Trata::Filtra => {}
            Trata::Separa if copo_cheio => {}
            Trata::Separa => ar.agua = ar.agua.min(saturacao(ar.temperatura, kpa)),
            Trata::Arrefece => ar.temperatura = ar.temperatura.min(ARREFECIDO),
            Trata::Seca => {
                ar.temperatura = ar.temperatura.min(AMBIENTE.temperatura);
                ar.agua = ar.agua.min(saturacao(ORVALHO, kpa));
            }
            Trata::Lubrifica => ar.oleo = ar.oleo.max(NEVOA),
            Trata::Comprime => {
                let vezes = (depois / kpa.max(1.0)).clamp(1.0, 30.0);
                ar.temperatura = (ar.temperatura + 273.15) * vezes.powf(AQUECE) - 273.15;
            }
        }
        ar
    }
}

/// O ar que entrou num volume durante um passo.
struct Entrada {
    de: usize,
    para: usize,
    /// Em litros de ar livre.
    litros: f64,
    /// A passagem.
    por: usize,
}

impl MotorFluidos {
    /// Se há alguma peça a quem interesse o que o ar leva.
    pub(super) fn tratamentos(&self) -> bool {
        self.dispositivos.iter().any(|d| {
            matches!(
                d,
                Dispositivo::Compressor { .. }
                    | Dispositivo::Tratamento { .. }
                    | Dispositivo::Dreno { .. }
            )
        })
    }

    /// Leva com o ar o que ele tem. `antes` é o ar livre que estava em cada volume no princípio do
    /// passo, e `agora` a rede no fim dele.
    pub(super) fn leva_o_ar(&mut self, trocos: &Trocos, agora: &Instante, antes: &[f64], dt: f64) {
        let rede = &agora.rede;
        let mut havia = vec![AMBIENTE; rede.volumes.len()];
        for (n, &troco) in &trocos.de {
            if let Some(ar) = self.ar.get(n).filter(|_| !rede.volumes[troco].fixo) {
                havia[troco] = *ar;
            }
        }
        let entradas: Vec<Entrada> = (rede.ramos.iter().enumerate())
            .filter_map(|(por, ramo)| {
                let litros = rede.caudal(por) * dt / 60.0;
                let (de, para) = match litros > 0.0 {
                    true => (ramo.de, ramo.para),
                    false => (ramo.para, ramo.de),
                };
                (litros != 0.0).then_some(Entrada {
                    de,
                    para,
                    litros: litros.abs(),
                    por,
                })
            })
            .collect();
        let mut fica = havia.clone();
        // Um tubo enche-se várias vezes num passo: o que entra é já o que o de trás tem no fim.
        for _ in 0..MISTURAS {
            let nova = self.mistura(agora, antes, &havia, &fica, &entradas);
            let muda = (nova.iter().zip(&fica))
                .map(|(a, b)| (a.temperatura - b.temperatura).abs() + (a.agua - b.agua).abs())
                .fold(0.0, f64::max);
            fica = nova;
            if muda < 1e-6 {
                break;
            }
        }
        for e in &entradas {
            let passagem = &agora.passagens[e.por];
            if passagem.trata == Some(Trata::Separa) {
                let depois = self.passa(agora, e, &fica);
                let ml = e.litros / 1000.0 * (fica[e.de].agua - depois.agua);
                let copo = self.condensado.get(&passagem.id).copied().unwrap_or(0.0);
                if ml > 0.0 {
                    self.condensado
                        .insert(passagem.id, (copo + ml).min(COPO_ML));
                }
            }
        }
        let guarda = (-dt / PERDE_CALOR_S).exp();
        for (&n, &troco) in &trocos.de {
            let mut ar = fica[troco];
            ar.temperatura =
                AMBIENTE.temperatura + (ar.temperatura - AMBIENTE.temperatura) * guarda;
            self.ar.insert(n, ar);
        }
    }

    /// O ar que chega ao outro lado de uma passagem.
    fn passa(&self, agora: &Instante, e: &Entrada, ar: &[Ar]) -> Ar {
        let passagem = &agora.passagens[e.por];
        let kpa = |n: usize| agora.rede.volumes[n].kpa;
        let copo = self.condensado.get(&passagem.id).copied().unwrap_or(0.0);
        match passagem.trata {
            Some(trata) => ar[e.de].tratado(trata, kpa(e.de), kpa(e.para), copo >= COPO_ML),
            None => ar[e.de],
        }
    }

    /// O que fica em cada volume: o que lá estava mais o que entrou.
    fn mistura(
        &self,
        agora: &Instante,
        antes: &[f64],
        havia: &[Ar],
        fica: &[Ar],
        entradas: &[Entrada],
    ) -> Vec<Ar> {
        let mut somas: Vec<(f64, [f64; 3])> = (antes.iter().zip(havia))
            .map(|(&l, ar)| (l, [ar.temperatura * l, ar.agua * l, ar.oleo * l]))
            .collect();
        for e in entradas {
            let ar = self.passa(agora, e, fica);
            let (litros, soma) = &mut somas[e.para];
            *litros += e.litros;
            for (total, parte) in soma.iter_mut().zip([ar.temperatura, ar.agua, ar.oleo]) {
                *total += parte * e.litros;
            }
        }
        (somas.into_iter().enumerate())
            .map(|(n, (litros, soma))| {
                if agora.rede.volumes[n].fixo || litros <= 0.0 {
                    return havia[n];
                }
                let [temperatura, agua, oleo] = soma.map(|s| s / litros);
                Ar {
                    temperatura,
                    agua,
                    oleo,
                }
            })
            .collect()
    }
}
