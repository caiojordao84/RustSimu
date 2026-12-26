//! As bombas e os acumuladores de um mesmo ramo, e como repartem o óleo.

use std::collections::{BTreeMap, BTreeSet};

use super::consumo::{aplica, consumo, Consumo};
use super::passagens::{caudal_somado, Passagens};
use super::pressao::{poe_pressao, sob_pressao, Zonas};
use super::{
    enchimento, mm3, oleo_a_pressao, pressao_acumulador, PecaOleo, CAUDAL_ACUMULADOR,
    ENCHIMENTO_MAXIMO, EPS, LIVRE,
};

/// Divide `total` em partes iguais, sem dar a ninguém mais do que o seu limite.
fn reparte(total: f64, limites: &[f64]) -> Vec<f64> {
    let mut partes = vec![0.0; limites.len()];
    let mut ordem: Vec<usize> = (0..limites.len()).collect();
    ordem.sort_by(|&x, &y| limites[x].total_cmp(&limites[y]));
    let mut resta = total;
    for (k, &i) in ordem.iter().enumerate() {
        partes[i] = limites[i].min(resta / (ordem.len() - k) as f64);
        resta -= partes[i];
    }
    partes
}

/// Bomba ou acumulador que alimenta um ramo.
pub(super) struct Fonte {
    pub(super) peca: usize,
    pub(super) zona: u32,
    /// Caudal total e caudal que resta depois do que escapa para o reservatório.
    bruto: f64,
    debito: f64,
    /// Pressão até onde consegue empurrar o óleo (a do gás, num acumulador).
    pub(super) limite_kpa: f64,
    limitadora: Option<usize>,
    pub(super) alcance: BTreeSet<u32>,
    acumulador: bool,
}

/// O que um conjunto de fontes consegue entregar em cada zona.
pub(super) struct Alimentacao<'a> {
    debito: f64,
    /// Limite imposto só pelas passagens, e limite contando também com o caudal das fontes.
    pub(super) chega: BTreeMap<u32, f64>,
    bruto: BTreeMap<u32, f64>,
    pub(super) escoa: &'a BTreeMap<u32, f64>,
    pub(super) passagens: &'a Passagens,
}

impl<'a> Alimentacao<'a> {
    pub(super) fn nova(
        fontes: &[&Fonte],
        passagens: &'a Passagens,
        escoa: &'a BTreeMap<u32, f64>,
        reservatorios: &BTreeSet<u32>,
    ) -> Self {
        let zonas: BTreeSet<u32> = fontes
            .iter()
            .flat_map(|f| f.alcance.iter().copied())
            .collect();
        let livres: Vec<(u32, f64)> = fontes.iter().map(|f| (f.zona, LIVRE)).collect();
        let reais: Vec<(u32, f64)> = fontes.iter().map(|f| (f.zona, f.bruto)).collect();
        let mede = |origens: &[(u32, f64)]| {
            zonas
                .iter()
                .map(|&z| {
                    let q = caudal_somado(origens, z, &passagens.saidas, reservatorios);
                    (z, q)
                })
                .collect()
        };
        Self {
            debito: fontes.iter().map(|f| f.debito).sum(),
            chega: mede(&livres),
            bruto: mede(&reais),
            escoa,
            passagens,
        }
    }

    fn chega(&self, no: u32) -> f64 {
        let zona = self.passagens.zona(no);
        self.chega.get(&zona).copied().unwrap_or(0.0)
    }

    pub(super) fn escoa(&self, no: u32) -> f64 {
        let zona = self.passagens.zona(no);
        self.escoa.get(&zona).copied().unwrap_or(0.0)
    }

    /// Caudal disponível no nó, já descontado o que escapa para o reservatório.
    pub(super) fn entrega(&self, no: u32) -> f64 {
        let zona = self.passagens.zona(no);
        let bruto = self.bruto.get(&zona).copied().unwrap_or(0.0);
        (bruto - self.escoa(no)).min(self.debito).max(0.0)
    }
}

/// Bombas a debitar e acumuladores, com o que cada um alcança.
pub(super) fn fontes(
    pecas: &[PecaOleo],
    passagens: &Passagens,
    escoa: &BTreeMap<u32, f64>,
    reservatorios: &BTreeSet<u32>,
    excluidos: &BTreeSet<u32>,
) -> Vec<Fonte> {
    let mut lista = Vec::new();
    for (k, p) in pecas.iter().enumerate() {
        let (no, bruto, maximo, acumulador) = match p {
            PecaOleo::Bomba {
                succao,
                pressao,
                caudal,
                maxima_kpa,
                ligada: true,
                ..
            } if escoa.contains_key(&passagens.zona(*succao)) && *caudal > 0 => {
                (*pressao, f64::from(*caudal), f64::from(*maxima_kpa), false)
            }
            PecaOleo::Acumulador {
                no,
                volume_cm3,
                precarga_kpa,
                oleo_mm3,
                ..
            } => {
                let kpa = pressao_acumulador(*volume_cm3, *precarga_kpa, *oleo_mm3);
                let q = if *oleo_mm3 > 0 {
                    CAUDAL_ACUMULADOR
                } else {
                    0.0
                };
                (*no, q, kpa, true)
            }
            _ => continue,
        };
        if excluidos.contains(&no) {
            continue;
        }
        let zona = passagens.zona(no);
        let debito = (bruto - escoa.get(&zona).copied().unwrap_or(0.0)).max(0.0);
        if debito <= EPS && (!acumulador || escoa.contains_key(&zona)) {
            continue; // Circula livremente para o reservatório.
        }
        let alcance = Passagens::alcance(&[zona], &passagens.saidas, reservatorios);
        // A limitadora com o ajuste mais baixo fixa a pressão máxima da bomba.
        let limitadora = pecas
            .iter()
            .enumerate()
            .filter_map(|(i, p)| match p {
                PecaOleo::Limitadora {
                    p, t, ajuste_kpa, ..
                } if alcance.contains(&passagens.zona(*p))
                    && escoa.contains_key(&passagens.zona(*t)) =>
                {
                    Some((*ajuste_kpa, i))
                }
                _ => None,
            })
            .min()
            .filter(|&(ajuste, _)| f64::from(ajuste) < maximo);
        lista.push(Fonte {
            peca: k,
            zona,
            bruto,
            debito,
            limite_kpa: limitadora.map_or(maximo, |(ajuste, _)| f64::from(ajuste)),
            limitadora: limitadora.map(|(_, i)| i),
            alcance,
            acumulador,
        });
    }
    lista
}

/// Junta as fontes que chegam a um mesmo ramo sob pressão.
pub(super) fn agrupa<'a>(fontes: &'a [Fonte], escoa: &BTreeMap<u32, f64>) -> Vec<Vec<&'a Fonte>> {
    let sem_fuga = |z: &u32| escoa.get(z).is_none_or(|&q| q < LIVRE);
    let mut grupos: Vec<(BTreeSet<u32>, Vec<&Fonte>)> = Vec::new();
    for f in fontes {
        let mut zonas: BTreeSet<u32> = f.alcance.iter().copied().filter(sem_fuga).collect();
        let mut membros = vec![f];
        grupos.retain_mut(|(outras, m)| {
            let comum = !outras.is_disjoint(&zonas);
            if comum {
                zonas.append(outras);
                membros.append(m);
            }
            !comum
        });
        grupos.push((zonas, membros));
    }
    grupos.into_iter().map(|(_, m)| m).collect()
}

/// Fontes que trabalham em conjunto, e o circuito em que estão.
pub(super) struct Grupo<'a> {
    pub(super) fontes: &'a [&'a Fonte],
    pub(super) passagens: &'a Passagens,
    pub(super) escoa: &'a BTreeMap<u32, f64>,
    pub(super) reservatorios: &'a BTreeSet<u32>,
    pub(super) dt: f64,
}

impl<'a> Grupo<'a> {
    /// Distribui o óleo. Devolve as zonas cuja pressão ficou determinada pelo que se move ou pelas
    /// próprias fontes.
    pub(super) fn passo(&self, pecas: &mut [PecaOleo], zonas: &mut Zonas) -> BTreeSet<u32> {
        let a_encher = self.acumuladores_a_encher(pecas);
        let enche_a = a_encher
            .iter()
            .map(|a| a.limite_kpa)
            .fold(f64::INFINITY, f64::min);
        let consumos = self.consumos(pecas, enche_a);
        let carga = consumos.iter().map(|c| c.carga_kpa).fold(0.0, f64::max);

        // Só contribui quem consegue empurrar contra a carga.
        let ativas: Vec<&Fonte> = (self.fontes.iter().copied())
            .filter(|f| f.limite_kpa >= carga)
            .collect();
        let alim = self.alimentacao(&ativas);
        let (caudais, sobra) = self.reparte_caudal(pecas, &ativas, &alim, &consumos, carga);
        let (sobra, cheia) = self.enche(pecas, &a_encher, &alim, sobra);
        let geral = self.descarrega(pecas, sobra, carga, carga.max(cheia));
        self.poe_pressoes(zonas, geral);
        self.move_atuadores(pecas, zonas, &alim, &consumos, &caudais)
    }

    fn alimentacao(&self, fontes: &[&Fonte]) -> Alimentacao<'a> {
        Alimentacao::nova(fontes, self.passagens, self.escoa, self.reservatorios)
    }

    fn bombas(&self) -> impl Iterator<Item = &'a Fonte> {
        self.fontes.iter().copied().filter(|f| !f.acumulador)
    }

    /// Pressão a que as bombas conseguem levar uma zona.
    fn pressao_bombas(&self, zona: u32) -> f64 {
        self.bombas()
            .filter(|b| b.alcance.contains(&zona))
            .map(|b| b.limite_kpa)
            .fold(0.0, f64::max)
    }

    /// Acumuladores que as bombas ainda conseguem encher.
    fn acumuladores_a_encher(&self, pecas: &[PecaOleo]) -> Vec<&'a Fonte> {
        (self.fontes.iter().copied())
            .filter(|a| a.acumulador && a.limite_kpa < self.pressao_bombas(a.zona))
            .filter(|a| {
                !matches!(&pecas[a.peca], PecaOleo::Acumulador { volume_cm3, oleo_mm3, .. }
                if enchimento(*volume_cm3, *oleo_mm3) >= ENCHIMENTO_MAXIMO)
            })
            .collect()
    }

    /// Atuadores que se movem. Uma carga acima de `enche_a`, a pressão do acumulador mais baixo,
    /// espera que ele encha.
    fn consumos(&self, pecas: &[PecaOleo], enche_a: f64) -> Vec<Consumo> {
        let alim = self.alimentacao(self.fontes);
        let limite_kpa = |no: u32| {
            let zona = self.passagens.zona(no);
            self.fontes
                .iter()
                .filter(|f| f.debito > EPS && f.alcance.contains(&zona))
                .map(|f| f.limite_kpa)
                .fold(0.0, f64::max)
        };
        pecas
            .iter()
            .enumerate()
            .filter_map(|(k, p)| consumo(k, p, &alim, &limite_kpa))
            .filter(|c| c.carga_kpa <= enche_a)
            .collect()
    }

    /// Dá a cada consumo o seu caudal, primeiro o das bombas e depois o dos acumuladores. Devolve
    /// também o que sobra das bombas.
    fn reparte_caudal(
        &self,
        pecas: &mut [PecaOleo],
        ativas: &[&Fonte],
        alim: &Alimentacao<'_>,
        consumos: &[Consumo],
        carga: f64,
    ) -> (Vec<f64>, f64) {
        let das_bombas: f64 = ativas
            .iter()
            .filter(|f| !f.acumulador)
            .map(|f| f.debito)
            .sum();
        let reservas: Vec<(&Fonte, f64)> = ativas
            .iter()
            .filter(|f| f.acumulador && f.debito > EPS)
            .map(|f| (*f, f.debito.min(reserva(&pecas[f.peca], carga, self.dt))))
            .collect();
        let limites: Vec<f64> = consumos
            .iter()
            .map(|c| {
                alim.chega(c.entrada)
                    .min(c.limite_retorno)
                    .min(alim.entrega(c.entrada))
            })
            .collect();
        let caudais = reparte(
            das_bombas + reservas.iter().map(|r| r.1).sum::<f64>(),
            &limites,
        );
        let usado: f64 = caudais.iter().sum();

        let tira = reparte(
            (usado - das_bombas).max(0.0),
            &reservas.iter().map(|r| r.1).collect::<Vec<_>>(),
        );
        for ((f, _), q) in reservas.iter().zip(tira) {
            if let PecaOleo::Acumulador { oleo_mm3, .. } = &mut pecas[f.peca] {
                *oleo_mm3 = oleo_mm3.saturating_sub(mm3(q, self.dt));
            }
        }
        (caudais, (das_bombas - usado).max(0.0))
    }

    /// Enche os acumuladores com o que sobra. Devolve o que ainda resta e a pressão a que ficou o
    /// mais alto dos que encheram.
    fn enche(
        &self,
        pecas: &mut [PecaOleo],
        a_encher: &[&Fonte],
        alim: &Alimentacao<'_>,
        mut sobra: f64,
    ) -> (f64, f64) {
        let mut pressao = 0.0f64;
        if sobra <= EPS || a_encher.is_empty() {
            return (sobra, pressao);
        }
        let limites: Vec<f64> = a_encher.iter().map(|a| alim.chega(a.zona)).collect();
        for (a, q) in a_encher.iter().zip(reparte(sobra, &limites)) {
            if q <= EPS {
                continue;
            }
            sobra -= q;
            pressao = pressao.max(a.limite_kpa);
            if let PecaOleo::Acumulador {
                oleo_mm3,
                volume_cm3,
                precarga_kpa,
                ..
            } = &mut pecas[a.peca]
            {
                let cheio = oleo_a_pressao(*volume_cm3, *precarga_kpa, self.pressao_bombas(a.zona));
                *oleo_mm3 = (*oleo_mm3 + mm3(q, self.dt)).min(cheio);
            }
        }
        (sobra, pressao)
    }

    /// O que ainda sobra descarrega pelas limitadoras, da mais baixa para a mais alta. Devolve a
    /// pressão geral, que era `geral` e sobe para a da última limitadora que abriu.
    fn descarrega(&self, pecas: &mut [PecaOleo], sobra: f64, carga: f64, mut geral: f64) -> f64 {
        let mut por_limite: Vec<&Fonte> = self.bombas().collect();
        por_limite.sort_by(|x, y| x.limite_kpa.total_cmp(&y.limite_kpa));
        let mut a_descarregar = sobra;
        for f in por_limite {
            let contribui = f.limite_kpa >= carga;
            if contribui {
                if a_descarregar <= EPS {
                    break;
                }
                a_descarregar -= f.debito;
                geral = geral.max(f.limite_kpa);
            }
            match f.limitadora {
                Some(k) => {
                    if let PecaOleo::Limitadora { aberta, .. } = &mut pecas[k] {
                        *aberta = true;
                    }
                }
                None => {
                    if let PecaOleo::Bomba { sobrepressao, .. } = &mut pecas[f.peca] {
                        *sobrepressao = true;
                    }
                }
            }
        }
        geral
    }

    /// Põe sob pressão o que cada fonte alcança.
    fn poe_pressoes(&self, zonas: &mut Zonas, geral: f64) {
        let completa = self.alimentacao(self.fontes);
        for f in self.fontes {
            let kpa = if f.acumulador {
                f.limite_kpa
            } else {
                geral.min(f.limite_kpa)
            };
            for &z in &f.alcance {
                if f.debito > EPS && completa.entrega(z) > EPS {
                    poe_pressao(zonas, z, kpa);
                }
            }
        }
    }

    /// Move os atuadores e acerta a pressão junto de cada um.
    fn move_atuadores(
        &self,
        pecas: &mut [PecaOleo],
        zonas: &mut Zonas,
        alim: &Alimentacao<'_>,
        consumos: &[Consumo],
        caudais: &[f64],
    ) -> BTreeSet<u32> {
        let mut fixas: BTreeSet<u32> = self.fontes.iter().map(|f| f.zona).collect();
        for (c, &q) in consumos.iter().zip(caudais) {
            let entrada = self.passagens.zona(c.entrada);
            let kpa = zonas
                .get(&entrada)
                .map_or(0.0, |z| f64::from(z.pressao_kpa));
            let alimentacao = alim.chega(c.entrada);
            let preso_no_retorno = c.limite_retorno < alimentacao && q >= c.limite_retorno - EPS;
            if preso_no_retorno {
                if let Some((saida, relacao)) = c.retorno {
                    let contra = (kpa - c.carga_kpa).max(0.0) * relacao;
                    poe_pressao(zonas, self.passagens.zona(saida), contra);
                }
            } else if q >= alimentacao - EPS {
                // Depois da reguladora só há a pressão que a carga pede.
                zonas.insert(entrada, sob_pressao(c.carga_kpa.min(kpa)));
            }
            if q > EPS {
                fixas.extend(Passagens::alcance(
                    &[entrada],
                    &self.passagens.entradas,
                    self.reservatorios,
                ));
            }
            aplica(&mut pecas[c.peca], c, q, self.dt);
        }
        fixas
    }
}

/// Caudal que um acumulador sustenta durante `dt` segundos sem descer abaixo de `carga_kpa`.
fn reserva(peca: &PecaOleo, carga_kpa: f64, dt: f64) -> f64 {
    match peca {
        PecaOleo::Acumulador {
            oleo_mm3,
            volume_cm3,
            precarga_kpa,
            ..
        } if dt > 0.0 => {
            let fica = oleo_a_pressao(*volume_cm3, *precarga_kpa, carga_kpa);
            oleo_mm3.saturating_sub(fica) as f64 * 60.0 / 10_000.0 / dt
        }
        _ => LIVRE,
    }
}
