//! O que dá óleo ao circuito, na rede e de volta: bombas, motores, fugas e permutadores.

use std::f64::consts::TAU;

use super::montagem::{Montagem, Veio, RESISTENCIA};
use super::{DadosBombaDeAr, PecaOleo, PistaoOleo, Regulacao};
use crate::rede::{
    condutancia_oleo, Andar, Atraso, Camara, Comando, Embolo, Regra, Rotor, ATMOSFERA_KPA,
};

/// As folgas de uma bomba parada, em l/(min·kPa).
const FOLGA_BOMBA: f64 = 2e-5;
/// Uma bomba que chega a esta parte da pressão máxima não tem por onde deitar o óleo.
const SEM_SAIDA: f64 = 0.985;
/// O que sobra na câmara de óleo de uma bomba de pistão no fim do curso (l).
const CAMARA_L: f64 = 1e-5;
/// A pressão do ar que a mola dessa bomba segura, recolhida e no fim do curso (kPa).
const MOLA_KPA: [f64; 2] = [20.0, 30.0];
/// O que trava o pistão com a velocidade, por cm² do lado do ar (N·s/cm).
const VISCOSO: f64 = 0.1;
/// O que anda com o pistão (kg).
const MASSA_KG: f64 = 0.01;
/// Quanto a pressão passa da de rutura até o disco abrir todo (kPa).
const FAIXA_DO_DISCO_KPA: f64 = 50.0;
/// N por kPa·cm².
const FORCA: f64 = 0.1;

/// Litros por radiano de uma cilindrada em cm³.
fn por_radiano(cm3: f64) -> f64 {
    // Com a cilindrada a zero não há binário, e a conta não pode dividir por ele.
    cm3.max(1e-6) / 1000.0 / TAU
}

impl Montagem {
    pub(super) fn alimentacao(&mut self, k: usize, peca: &PecaOleo) {
        match peca {
            PecaOleo::Bomba {
                id,
                succao,
                pressao,
                ligada: false,
                ..
            } => self.liga(*id, *succao, *pressao, FOLGA_BOMBA, Regra::Folga),
            PecaOleo::Bomba {
                id,
                succao,
                pressao,
                lpm,
                maxima_kpa,
                regulacao,
                ..
            } => {
                let regra = Regra::Deslocamento {
                    lpm: *lpm,
                    maxima_kpa: *maxima_kpa,
                };
                self.liga(*id, *succao, *pressao, 0.0, regra);
                if let Some(r) = regulacao {
                    self.regula(k, r);
                }
            }
            PecaOleo::Fuga {
                id,
                de,
                para,
                lpm_bar,
            } => self.liga(*id, *de, *para, lpm_bar / 100.0, Regra::Folga),
            PecaOleo::Permutador {
                id,
                entrada,
                saida,
                resistencia,
                temperatura,
                aquece,
            } => {
                let condutancia = condutancia_oleo(*resistencia);
                (self.permutadores).insert(self.rede.ramos.len(), (*temperatura, *aquece));
                self.liga(*id, *entrada, *saida, condutancia, Regra::Livre);
            }
            PecaOleo::Rotativa {
                id,
                lados,
                cilindrada_cm3,
                atrito,
                inercia,
                externo,
                freio,
                acoplada,
                velocidade,
                ..
            } => {
                let veio = |lados: &[u32; 2], cm3: f64| (*id, *lados, por_radiano(cm3));
                self.liga_ao_veio(veio(lados, *cilindrada_cm3));
                if let Some((lados, cm3)) = acoplada {
                    self.liga_ao_veio(veio(lados, *cm3));
                }
                let volumes = |lados: &[u32; 2]| lados.map(|n| self.de[&n]);
                let rotor = Rotor {
                    lados: volumes(lados),
                    meio: None,
                    acoplado: acoplada.as_ref().map(|(lados, cm3)| Andar {
                        lados: volumes(lados),
                        litros_rad: por_radiano(*cm3),
                    }),
                    litros_rad: por_radiano(*cilindrada_cm3),
                    atrito: *atrito,
                    inercia: *inercia,
                    externo: *externo,
                    freio: *freio,
                    velocidade: *velocidade,
                };
                self.rotores.insert(k, self.rede.rotores.len());
                self.rede.rotores.push(rotor);
            }
            PecaOleo::BombaDeAr {
                id,
                succao,
                pressao,
                dados,
                ar_kpa,
                pistao,
                camara_kpa,
                rompida,
                ..
            } => {
                let camara = self.rede.volume(*camara_kpa, CAMARA_L);
                let empurra_kpa = *ar_kpa;
                let rutura = (!rompida).then_some(dados.rutura_kpa);
                self.pistao_a_ar(k, camara, (dados, empurra_kpa), pistao);
                self.valvulas_do_pistao(*id, [*succao, *pressao], camara, rutura);
            }
            _ => {}
        }
    }

    /// O óleo que o próximo motor a entrar na rede leva entre estes nós.
    pub(super) fn liga_ao_veio(&mut self, (id, lados, litros_rad): (u32, [u32; 2], f64)) {
        let motor = self.rede.rotores.len();
        self.veios.push(Veio {
            id,
            lados,
            litros_rad,
            motor,
        });
    }

    fn regula(&mut self, k: usize, r: &Regulacao) {
        for c in &r.comandos {
            self.comanda(c);
        }
        self.reguladas.insert(k, self.rede.ramos.len() - 1);
        if let Some(ramo) = self.rede.ramos.last_mut() {
            ramo.atraso = Some(Atraso {
                segundos: r.atraso_s,
                parte: r.parte,
            });
        }
    }

    fn pistao_a_ar(
        &mut self,
        k: usize,
        camara: usize,
        (dados, ar_kpa): (&DadosBombaDeAr, f64),
        pistao: &PistaoOleo,
    ) {
        let newtons = |kpa: f64| FORCA * kpa * dados.area_ar();
        // O ar que lá está também é uma mola: perde pressão à medida que o pistão lhe dá espaço.
        let cheia = dados.camara_do_ar_l(1.0) - dados.camara_do_ar_l(0.0);
        let agora = dados.camara_do_ar_l(pistao.posicao);
        let gas = (ar_kpa + ATMOSFERA_KPA).max(0.0) * cheia / agora;
        let [recolhida, avancada] = MOLA_KPA;
        let mola = [
            recolhida - gas * pistao.posicao,
            avancada + gas * (1.0 - pistao.posicao),
        ];
        self.embolos.insert(k, self.rede.embolos.len());
        self.rede.embolos.push(Embolo {
            camaras: vec![Camara::retorno(camara, dados.area_oleo(), dados.curso_cm)],
            curso: dados.curso_cm,
            posicao: pistao.posicao,
            velocidade: pistao.velocidade,
            massa: MASSA_KG,
            mola: mola.map(newtons),
            atrito: [VISCOSO * dados.area_ar(), 0.0],
            carga: -newtons(ar_kpa),
            ..Embolo::default()
        });
    }

    /// A retenção de cada lado, e o disco que descarrega para a sucção. Rebentado, já não fecha.
    fn valvulas_do_pistao(
        &mut self,
        id: u32,
        [succao, pressao]: [u32; 2],
        camara: usize,
        rutura_kpa: Option<f64>,
    ) {
        let livre = condutancia_oleo(RESISTENCIA);
        let retencao = Regra::Retencao { abre_kpa: 0.0 };
        let [entra, sai] = [succao, pressao].map(|n| self.de[&n]);
        self.rede.liga(entra, camara, livre, retencao);
        self.donos.push((id, Some(succao), None));
        self.rede.liga(camara, sai, livre, retencao);
        self.donos.push((id, None, Some(pressao)));
        self.rede.liga(camara, entra, livre, Regra::Livre);
        self.donos.push((id, None, Some(succao)));
        if let (Some(kpa), Some(disco)) = (rutura_kpa, self.rede.ramos.last_mut()) {
            disco.comandos.push(Comando {
                pesos: vec![(camara, 1.0)],
                limiar_kpa: kpa + ATMOSFERA_KPA,
                faixa_kpa: FAIXA_DO_DISCO_KPA,
            });
        }
    }

    pub(super) fn le_alimentacao(&self, k: usize, peca: &mut PecaOleo) {
        let kpa = |no: &u32| self.rede.volumes[self.de[no]].kpa - ATMOSFERA_KPA;
        match peca {
            PecaOleo::Bomba {
                pressao,
                maxima_kpa,
                ligada,
                sobrepressao,
                regulacao,
                ..
            } => {
                *sobrepressao = *ligada && kpa(pressao) >= *maxima_kpa * SEM_SAIDA;
                let atraso = self.reguladas.get(&k).map(|&r| self.rede.ramos[r].atraso);
                if let (Some(r), Some(Some(atraso))) = (regulacao, atraso) {
                    r.parte = atraso.parte;
                }
            }
            PecaOleo::Rotativa { velocidade, .. } => {
                let rotor = self.rotores.get(&k).map(|&r| &self.rede.rotores[r]);
                *velocidade = rotor.map_or(0.0, |r| r.velocidade);
            }
            PecaOleo::BombaDeAr {
                dados,
                pistao,
                camara_kpa,
                rompida,
                ..
            } => {
                let Some(e) = self.embolos.get(&k).map(|&e| &self.rede.embolos[e]) else {
                    return;
                };
                pistao.posicao = e.posicao;
                pistao.velocidade = e.velocidade;
                *camara_kpa = self.rede.volumes[e.camaras[0].volume].kpa;
                *rompida |= *camara_kpa - ATMOSFERA_KPA > dados.rutura_kpa;
            }
            _ => {}
        }
    }
}
