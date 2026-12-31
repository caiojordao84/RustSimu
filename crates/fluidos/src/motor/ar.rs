//! O ar de um circuito: monta a [`Rede`] com os troços e as passagens abertas, fá-la andar e lê o
//! que ficou em cada nó.

use std::collections::BTreeMap;

use super::passagens::Passagem;
use super::trocos::Trocos;
use super::{Caudal, MotorFluidos};
use crate::contrato::NoFluido;
use crate::rede::{Comando, Rede, Regra, ATMOSFERA_KPA, PASSO_MAXIMO_S};

/// A partir desta pressão um troço está sob pressão.
const SOB_PRESSAO_KPA: f64 = 5.0;
/// O passo mais curto em que se corta outro (s).
pub(super) const PASSO_MINIMO_S: f64 = 1e-5;
/// O que sobra dos arredondamentos (s).
pub(super) const NADA_S: f64 = 1e-9;

/// A rede de um instante e de quem é cada passagem.
pub(super) struct Instante {
    pub rede: Rede,
    pub passagens: Vec<Passagem>,
}

impl MotorFluidos {
    /// Avança o ar `dt` segundos, com as válvulas a comutarem pelo caminho.
    pub(super) fn passo_ar(&mut self, dt: f64) {
        let trocos = self.trocos();
        let mut resta = dt;
        while resta > NADA_S {
            // Passos iguais até ao fim, cortados no instante em que um carretel chega.
            let vezes = (resta / PASSO_MAXIMO_S - 1e-6).ceil().max(1.0);
            let chega = self.empurra_carreteis().unwrap_or(f64::INFINITY);
            let h = (resta / vezes)
                .min(chega.max(PASSO_MINIMO_S))
                .min(self.passo_dos_amortecimentos())
                .min(self.passo_dos_continuos());
            resta -= h;
            self.atualiza_temporizadores(h);
            self.atualiza_contadores();
            self.atualiza_blocos();
            self.liga_compressores_e_drenos();
            let mut agora = self.instante(&trocos);
            let antes = self.tratamentos().then(|| agora.rede.ar_livre());
            agora.rede.passo(h);
            if let Some(antes) = antes {
                self.leva_o_ar(&trocos, &agora, &antes, h);
            }
            self.esvazia_copos(h);
            for (&n, &troco) in &trocos.de {
                self.pressoes.insert(n, agora.rede.volumes[troco].kpa);
            }
            self.move_atuadores(&agora.rede.embolos, h);
            self.roda_motores(&agora.rede.rotores, h);
            self.conta_o_ar(&agora, h);
            self.anda_carreteis(h);
            self.anda_continuos(h);
        }
        self.pressoes.retain(|n, _| trocos.de.contains_key(n));
        self.ar.retain(|n, _| trocos.de.contains_key(n));
        let agora = self.instante(&trocos);
        self.marca_nos(&trocos, &agora);
        self.caudais = (agora.passagens.iter().enumerate())
            .map(|(k, p)| Caudal {
                id: p.id,
                de: p.de,
                para: p.para,
                lpm: agora.rede.caudal(k),
            })
            .chain(self.caudais_dos_motores())
            .collect();
        self.atualiza_pressostatos();
    }

    /// O ar que passou por cada medidor de vazão neste passo.
    fn conta_o_ar(&mut self, agora: &Instante, h: f64) {
        for (k, p) in agora.passagens.iter().enumerate() {
            if let Some(total) = self.totais.get_mut(&p.id) {
                *total += agora.rede.caudal(k).abs() * h / 60.0;
            }
        }
    }

    fn instante(&self, trocos: &Trocos) -> Instante {
        let mut rede = Rede::default();
        let mut kpa: BTreeMap<usize, f64> = BTreeMap::new();
        for (n, &troco) in &trocos.de {
            let inicial = || self.pre_cargas.get(n).map(|kpa| kpa + ATMOSFERA_KPA);
            if let Some(p) = self.pressoes.get(n).copied().or_else(inicial) {
                // Só difere dentro de um troço quando se acaba de mexer nos tubos.
                let maior = kpa.entry(troco).or_insert(p);
                *maior = maior.max(p);
            }
        }
        for (troco, &aberto) in trocos.abertos.iter().enumerate() {
            if aberto {
                rede.atmosfera();
            } else {
                let p = kpa.get(&troco).copied().unwrap_or(ATMOSFERA_KPA);
                rede.volume(p, trocos.litros[troco]);
            }
        }
        let fora = rede.atmosfera();
        let volume = |no: Option<u32>| no.map_or(fora, |n| trocos.de[&n]);
        let mut passagens = {
            let volumes = &rede.volumes;
            self.passagens(&|n| volumes[volume(Some(n))].kpa, &trocos.ligados)
        };
        // Uma reguladora só se esvazia para trás se a entrada escapar, e pode ser por outra
        // reguladora: repete-se até não abrir mais nenhuma.
        let fixas = passagens.len();
        loop {
            rede.ramos.clear();
            for p in &passagens {
                rede.liga(volume(p.de), volume(p.para), p.condutancia, p.regra);
                if let (Some(c), Some(ramo)) = (&p.comando, rede.ramos.last_mut()) {
                    ramo.comandos.push(Comando {
                        pesos: (c.pesos.iter())
                            .map(|&(n, peso)| (volume(Some(n)), peso))
                            .collect(),
                        limiar_kpa: c.limiar_kpa,
                        faixa_kpa: c.faixa_kpa,
                    });
                }
            }
            let escapa = escapam(&rede);
            let voltas = self.voltas(&|n| escapa[volume(Some(n))]);
            if voltas.len() == passagens.len() - fixas {
                break;
            }
            passagens.truncate(fixas);
            passagens.extend(voltas);
        }
        rede.embolos = self.embolos(&|n| volume(Some(n)));
        rede.rotores = self.rotores(&|n| volume(Some(n)));
        Instante { rede, passagens }
    }

    /// O estado de cada nó: sob pressão, aberto à atmosfera ou nenhum dos dois, e se está em vácuo.
    fn marca_nos(&mut self, trocos: &Trocos, agora: &Instante) {
        let escapa = escapam(&agora.rede);
        self.nos_vacuo.clear();
        self.nos_pressao_kpa.clear();
        for no in self.nos.values_mut() {
            *no = NoFluido::SemPressao;
        }
        for (&n, &troco) in &trocos.de {
            let kpa = agora.rede.volumes[troco].kpa - ATMOSFERA_KPA;
            let estado = if self.nos_misturados.contains(&n) {
                NoFluido::SemPressao
            } else if kpa >= SOB_PRESSAO_KPA {
                self.nos_pressao_kpa.insert(n, kpa.round() as u32);
                NoFluido::Suprimento
            } else if escapa[troco] {
                NoFluido::Escape
            } else {
                NoFluido::SemPressao
            };
            if kpa <= -SOB_PRESSAO_KPA {
                self.nos_vacuo.insert(n);
            }
            self.nos.insert(n, estado);
        }
    }
}

/// Os volumes de onde o ar pode sair até à atmosfera, ou o óleo até ao reservatório.
pub(crate) fn escapam(rede: &Rede) -> Vec<bool> {
    let mut escapa: Vec<bool> = rede.volumes.iter().map(|v| v.fixo).collect();
    loop {
        let mut mudou = false;
        for ramo in &rede.ramos {
            if ramo.abertura(&|n| rede.volumes[n].kpa) <= 0.0 {
                continue;
            }
            let (ida, volta) = match ramo.regra {
                // Uma aresta fechada de um carretel é uma passagem sem condutância.
                Regra::Livre | Regra::Bocal => {
                    let aberta = ramo.condutancia > 0.0;
                    (aberta, aberta)
                }
                Regra::Retencao { abre_kpa } => (abre_kpa <= 0.0, false),
                Regra::Vazao { lpm } | Regra::Compensada { lpm, .. } => (lpm > 0.0, lpm > 0.0),
                Regra::Reguladora { .. }
                | Regra::Bomba { .. }
                | Regra::Compressor { .. }
                | Regra::Deslocamento { .. }
                | Regra::Folga => (false, false),
            };
            for (abre, de, para) in [(ida, ramo.de, ramo.para), (volta, ramo.para, ramo.de)] {
                if abre && escapa[para] && !escapa[de] {
                    escapa[de] = true;
                    mudou = true;
                }
            }
        }
        if !mudou {
            return escapa;
        }
    }
}
