//! Um passo da rede: as pressões com que o que entra em cada volume é o que ele ganha.
//!
//! Resolve-se por Newton. As linhas são esparsas, porque cada troço só toca em dois ou três.

use std::collections::BTreeMap;

use super::caudal::alvo;
use super::{Comando, Embolo, Fluido, Ramo, Rede, Regra};

/// Quando a correção desce abaixo disto, está certo (kPa).
const CERTO_KPA: f64 = 1e-4;
const TENTATIVAS: usize = 25;
/// O óleo quase não cede: as válvulas abrem e fecham mais vezes até a conta assentar.
const TENTATIVAS_DO_OLEO: usize = 100;
/// A partir daqui a conta anda às voltas: os saltos que trocam de lado ficam cada vez mais curtos.
const ANDA_AS_VOLTAS: usize = 20;
/// E a partir daqui também crescem mais devagar entre duas trocas.
const NAO_ASSENTA: usize = 60;
/// Nunca há vácuo perfeito, nem uma pressão negativa (kPa). Tem de ser pouco: quem aspira de um
/// volume que chegou aqui continua a receber algum ar.
const MINIMO_KPA: f64 = 0.001;

type Linha = BTreeMap<usize, f64>;

pub(super) struct Sistema<'a> {
    rede: &'a Rede,
    dt: f64,
    /// O que cada volume tinha.
    antes: Vec<f64>,
    /// Os comandos das passagens que o próprio óleo abre, com a pressão que o faz já decidida.
    decididas: Vec<Option<Vec<Comando<usize>>>>,
}

impl<'a> Sistema<'a> {
    pub(super) fn novo(rede: &'a Rede, dt: f64) -> Self {
        let antes = (0..rede.volumes.len())
            .map(|n| rede.conteudo(n, rede.litros(n), rede.volumes[n].kpa).0)
            .collect();
        let kpa = |n: usize| rede.volumes[n].kpa;
        let decidida = |r: &Ramo| match rede.fluido {
            Fluido::Oleo => r.com_o_que_a_abre(&kpa),
            Fluido::Ar => None,
        };
        Self {
            rede,
            dt,
            antes,
            decididas: rede.ramos.iter().map(decidida).collect(),
        }
    }

    /// As pressões ao fim do passo, e se a conta fechou.
    pub(super) fn resolve(&self) -> (Vec<f64>, bool) {
        let mut p: Vec<f64> = self.rede.volumes.iter().map(|v| v.kpa).collect();
        let mut ultimas = vec![0.0_f64; p.len()];
        let mut limites = vec![f64::INFINITY; p.len()];
        let oleo = self.rede.fluido == Fluido::Oleo;
        let tentativas = match self.rede.fluido {
            Fluido::Ar => TENTATIVAS,
            Fluido::Oleo => TENTATIVAS_DO_OLEO,
        };
        let salto = self.maior_salto();
        for tentativa in 0..tentativas {
            let cresce = if tentativa < NAO_ASSENTA { 2.0 } else { 1.3 };
            let (matriz, falta) = self.linhas(&p);
            let correcao = elimina(matriz, falta);
            let mut maior = 0.0_f64;
            for (n, (kpa, pedida)) in p.iter_mut().zip(correcao).enumerate() {
                // Uma fonte que ora dá tudo ora nada faz a conta saltar de um lado para o outro
                // da solução: encurta-se o salto até cair ao pé dela.
                let ultima = ultimas[n];
                let mut c = pedida;
                if c * ultima < 0.0 && c.abs() > ultima.abs() / 2.0 {
                    c = -ultima / 2.0;
                    limites[n] = c.abs();
                } else {
                    limites[n] *= cresce;
                }
                if oleo && tentativa >= ANDA_AS_VOLTAS {
                    c = c.clamp(-limites[n], limites[n]);
                }
                c = c.min(salto);
                ultimas[n] = c;
                // Perto do vácuo desce-se a meio do caminho de cada vez.
                let novo = (*kpa + c).max(*kpa / 2.0).max(MINIMO_KPA);
                // Um salto encurtado ainda não está certo, por pequeno que seja.
                let muda = match oleo && c != pedida {
                    true => pedida,
                    false => novo - *kpa,
                };
                maior = maior.max(muda.abs());
                *kpa = novo;
            }
            if maior < CERTO_KPA {
                return (p, true);
            }
        }
        (p, false)
    }

    /// Uma bomba dá o mesmo com qualquer pressão até à máxima dela, e o óleo quase não cede: sem
    /// este limite, a conta subia mil vezes mais do que a pressão a que a bomba deixa de dar.
    fn maior_salto(&self) -> f64 {
        let maximas = self.rede.ramos.iter().filter_map(|r| match r.regra {
            Regra::Deslocamento { maxima_kpa, .. } if self.rede.fluido == Fluido::Oleo => {
                Some(maxima_kpa)
            }
            _ => None,
        });
        maximas.max_by(f64::total_cmp).unwrap_or(f64::INFINITY)
    }

    /// O que falta em cada volume para a conta fechar, e como isso muda com cada pressão.
    fn linhas(&self, p: &[f64]) -> (Vec<Linha>, Vec<f64>) {
        let rede = self.rede;
        let n = p.len();
        let mut litros: Vec<f64> = rede.volumes.iter().map(|v| v.litros).collect();
        let mut matriz: Vec<Linha> = vec![Linha::new(); n];
        let andam = Embolo::andam(&rede.embolos, p, self.dt);
        for (embolo, fim) in rede.embolos.iter().zip(&andam) {
            for (camara, volume, cresce) in embolo.cheias(fim.posicao) {
                litros[camara] += volume;
                let densidade = rede.fluido.densidade(p[camara]).0;
                for &(n, muda) in &fim.muda {
                    *matriz[camara].entry(n).or_default() += densidade * cresce * muda;
                }
            }
        }
        let mut falta = self.antes.clone();
        for (i, linha) in matriz.iter_mut().enumerate() {
            let (tem, muda) = rede.conteudo(i, litros[i], p[i]);
            falta[i] -= tem;
            *linha.entry(i).or_default() += muda;
        }
        for (ramo, decidida) in rede.ramos.iter().zip(&self.decididas) {
            let (cheio, d_de, d_para) = ramo.caudal(rede.fluido, p[ramo.de], p[ramo.para]);
            let comandos = decidida.as_ref().unwrap_or(&ramo.comandos);
            let (alvo, manda) = alvo(comandos, &|n| p[n]);
            // O que demora a obedecer só faz parte do caminho.
            let (abertura, anda) = ramo.atraso.map_or((alvo, 1.0), |a| {
                let anda = a.anda(self.dt);
                (a.parte + (alvo - a.parte) * anda, anda)
            });
            let (q, d_de, d_para) = (cheio * abertura, d_de * abertura, d_para * abertura);
            let t = self.dt * rede.fluido.por_lpm();
            falta[ramo.de] -= q * t;
            falta[ramo.para] += q * t;
            for (linha, sinal) in [(ramo.de, 1.0), (ramo.para, -1.0)] {
                *matriz[linha].entry(ramo.de).or_default() += sinal * d_de * t;
                *matriz[linha].entry(ramo.para).or_default() += sinal * d_para * t;
            }
            let Some(comando) = manda.filter(|_| alvo % 1.0 != 0.0) else {
                continue;
            };
            for &(n, peso) in &comando.pesos {
                let muda = cheio * anda * peso / comando.faixa_kpa;
                // Uma passagem que se abre a si própria não segura a conta: fica para a volta
                // seguinte.
                if (n == ramo.de && muda < 0.0) || (n == ramo.para && muda > 0.0) {
                    continue;
                }
                *matriz[ramo.de].entry(n).or_default() += muda * t;
                *matriz[ramo.para].entry(n).or_default() -= muda * t;
            }
        }
        for rotor in &rede.rotores {
            for (volume, entra, muda) in rotor.trocas(rede.fluido, p, self.dt) {
                falta[volume] += entra * self.dt;
                for (n, m) in muda {
                    *matriz[volume].entry(n).or_default() -= m * self.dt;
                }
            }
        }
        for (i, volume) in rede.volumes.iter().enumerate() {
            if volume.fixo {
                matriz[i] = Linha::from([(i, 1.0)]);
                falta[i] = 0.0;
            }
        }
        (matriz, falta)
    }
}

/// Resolve `matriz · x = b`, a começar pelas linhas mais curtas para não as encher.
///
/// Não troca linhas: com o volume na diagonal e os caudais a equilibrarem-se, ela nunca é zero.
fn elimina(mut matriz: Vec<Linha>, mut b: Vec<f64>) -> Vec<f64> {
    let n = b.len();
    // Quem tem cada coluna, para não procurar em todas as linhas.
    let mut colunas: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, linha) in matriz.iter().enumerate() {
        for &j in linha.keys() {
            colunas[j].push(i);
        }
    }
    let mut ordem: Vec<usize> = (0..n).collect();
    ordem.sort_by_key(|&i| matriz[i].len());
    let mut feita = vec![false; n];
    for &k in &ordem {
        feita[k] = true;
        let pivo = std::mem::take(&mut matriz[k]);
        let diagonal = pivo[&k];
        for i in std::mem::take(&mut colunas[k]) {
            if feita[i] {
                continue;
            }
            let Some(valor) = matriz[i].remove(&k) else {
                continue;
            };
            let fator = valor / diagonal;
            for (&j, &v) in pivo.iter().filter(|(&j, _)| j != k) {
                *matriz[i].entry(j).or_insert_with(|| {
                    colunas[j].push(i);
                    0.0
                }) -= fator * v;
            }
            b[i] -= fator * b[k];
        }
        matriz[k] = pivo;
    }
    for &k in ordem.iter().rev() {
        let resto: f64 = (matriz[k].iter())
            .filter(|(&j, _)| j != k)
            .map(|(&j, v)| v * b[j])
            .sum();
        b[k] = (b[k] - resto) / matriz[k][&k];
    }
    b
}
