//! O ar ou o óleo numa rede de volumes: cada um tem uma pressão, e enche ou esvazia pelas
//! passagens.
//!
//! Pressões absolutas em kPa, volumes em litros, tempos em segundos e caudais em l/min (de ar
//! livre, a 100 kPa, ou de óleo). A temperatura não muda. Um passo é implícito: dá um resultado estável com um tubo
//! que enche em milésimos ao lado de um depósito que demora minutos.
//!
//! Não sabe de válvulas nem de peças: quem lhe diz que passagens estão abertas é o
//! [`crate::motor`].

mod caudal;
mod embolo;
mod liquido;
mod proporcional;
mod rotor;
mod sistema;

pub use caudal::{caudal_lpm, condutancia, condutancia_bocal, ATMOSFERA_KPA};
pub use embolo::{Camara, Embolo, Trava};
pub use liquido::{condutancia_oleo, condutancia_orificio, Gas, OLEO_MINERAL_KPA};
pub use proporcional::{
    absoluta_kpa, potencia_kw, Aresta, BombaProporcional, CarretelContinuo, Perfil, Ranhura,
    Redutora,
};
pub use rotor::{Andar, Meio, Rotor};

use sistema::Sistema;

/// O maior passo de tempo que se calcula de uma vez (s).
pub const PASSO_MAXIMO_S: f64 = 0.01;
/// Quantas vezes um passo que não acerta se parte ao meio.
const PARTIR: u32 = 6;

/// O que enche a rede.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Fluido {
    #[default]
    Ar,
    Oleo,
}

impl Fluido {
    /// O que 1 l/min leva num segundo, na mesma unidade.
    fn por_lpm(self) -> f64 {
        match self {
            Self::Ar => ATMOSFERA_KPA / 60.0,
            Self::Oleo => 1.0 / 60.0,
        }
    }
}

/// Um troço de tubo, um depósito ou a câmara de um cilindro.
#[derive(Debug, Clone, PartialEq)]
pub struct Volume {
    /// Pressão absoluta.
    pub kpa: f64,
    pub litros: f64,
    /// A pressão não muda, entre o que entrar: é a atmosfera.
    pub fixo: bool,
    /// O gás de um acumulador, numa rede de óleo.
    pub gas: Option<Gas>,
}

/// Por onde e como passa o ar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Regra {
    /// Nos dois sentidos.
    Livre,
    /// Só de `de` para `para`, e só com esta diferença de pressão a mais.
    Retencao { abre_kpa: f64 },
    /// De `de` para `para`, a fechar à medida que `para` chega à pressão do ajuste. Fecha toda no
    /// ajuste e está toda aberta `faixa_kpa` abaixo dele.
    Reguladora { ajuste_kpa: f64, faixa_kpa: f64 },
    /// Leva `para` à pressão do ajuste, a dar ou a tirar no máximo este caudal, e menos à medida
    /// que lá chega, a partir de `faixa_kpa` antes. `de` não conta: o ar vem de fora da rede.
    Bomba {
        ajuste_kpa: f64,
        maximo_lpm: f64,
        faixa_kpa: f64,
    },
    /// Aspira de `de` sempre o mesmo volume, e por isso menos ar quanto menos pressão lá houver, e
    /// empurra-o para `para` até à pressão do ajuste. A condutância é o caudal que dá a aspirar da
    /// atmosfera, a dividir por ela.
    Compressor { ajuste_kpa: f64 },
    /// Uma bomba de óleo: tira de `de` sempre o mesmo volume, seja qual for a pressão a que o
    /// entrega, e desiste ao chegar a `maxima_kpa`.
    Deslocamento { lpm: f64, maxima_kpa: f64 },
    /// Uma reguladora compensada: nos dois sentidos, deixa passar este caudal e não mais.
    Vazao { lpm: f64 },
    /// Uma folga: o caudal cresce a direito com a diferença de pressão. A condutância é em
    /// l/(min·kPa).
    Folga,
    /// Nos dois sentidos, por um bocal ideal, em vez da curva da ISO 6358. A condutância é a de
    /// [`condutancia_bocal`]. No óleo é igual a [`Regra::Livre`].
    Bocal,
    /// De `de` para `para`, este caudal enquanto a queda chegar à margem. Com menos, passa o que a
    /// abertura deixar; ao contrário também.
    Compensada { lpm: f64, margem_kpa: f64 },
}

impl Regra {
    /// Se uma reguladora de caudal já não tem queda que chegue para dar o do ajuste.
    pub fn perde_compensacao(&self, queda_kpa: f64) -> bool {
        matches!(self, Self::Compensada { margem_kpa, .. } if queda_kpa < *margem_kpa)
    }
}

/// O que abre uma passagem aos poucos: a soma das pressões que a empurram, cada uma com o peso
/// dela. Começa a abrir em `limiar_kpa` e fica toda aberta `faixa_kpa` acima.
#[derive(Debug, Clone, PartialEq)]
pub struct Comando<N> {
    pub pesos: Vec<(N, f64)>,
    pub limiar_kpa: f64,
    pub faixa_kpa: f64,
}

impl<N: Copy> Comando<N> {
    /// Quanto a soma das pressões passa do que a começa a abrir.
    pub fn excesso_kpa(&self, kpa: &dyn Fn(N) -> f64) -> f64 {
        let soma: f64 = self.pesos.iter().map(|&(n, peso)| peso * kpa(n)).sum();
        soma - self.limiar_kpa
    }
}

/// Uma passagem entre dois volumes.
#[derive(Debug, Clone, PartialEq)]
pub struct Ramo {
    pub de: usize,
    pub para: usize,
    /// Condutância, em l/(min·kPa). Ver [`condutancia`].
    pub condutancia: f64,
    pub regra: Regra,
    /// Manda o que mais a fecha. Sem nenhum, está toda aberta.
    pub comandos: Vec<Comando<usize>>,
    /// Se demora a obedecer-lhes.
    pub atraso: Option<Atraso>,
}

/// O que não abre nem fecha logo: a cilindrada de uma bomba variável.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Atraso {
    /// Em quanto tempo faz quase dois terços do caminho (s).
    pub segundos: f64,
    /// Quanto está aberta agora, de 0 a 1.
    pub parte: f64,
}

impl Atraso {
    /// Que parte do caminho que falta faz em `dt`.
    fn anda(&self, dt: f64) -> f64 {
        dt / (dt + self.segundos)
    }
}

/// Os volumes, as passagens abertas, os êmbolos e os motores.
#[derive(Debug, Clone, PartialEq)]
pub struct Rede {
    pub fluido: Fluido,
    /// O módulo de compressibilidade do óleo, já com o que as mangueiras cedem (kPa).
    pub modulo_kpa: f64,
    pub volumes: Vec<Volume>,
    pub ramos: Vec<Ramo>,
    pub embolos: Vec<Embolo>,
    pub rotores: Vec<Rotor>,
}

impl Default for Rede {
    fn default() -> Self {
        Self {
            fluido: Fluido::Ar,
            modulo_kpa: OLEO_MINERAL_KPA,
            volumes: Vec::new(),
            ramos: Vec::new(),
            embolos: Vec::new(),
            rotores: Vec::new(),
        }
    }
}

impl Rede {
    pub fn de_oleo() -> Self {
        Self {
            fluido: Fluido::Oleo,
            ..Self::default()
        }
    }

    /// Junta um volume e devolve o número dele.
    pub fn volume(&mut self, kpa: f64, litros: f64) -> usize {
        self.volumes.push(Volume {
            kpa,
            litros,
            fixo: false,
            gas: None,
        });
        self.volumes.len() - 1
    }

    /// Junta a atmosfera e devolve o número dela.
    pub fn atmosfera(&mut self) -> usize {
        let n = self.volume(ATMOSFERA_KPA, 0.0);
        self.volumes[n].fixo = true;
        n
    }

    pub fn liga(&mut self, de: usize, para: usize, condutancia: f64, regra: Regra) {
        self.ramos.push(Ramo {
            de,
            para,
            condutancia,
            regra,
            comandos: Vec::new(),
            atraso: None,
        });
    }

    /// Uma passagem nos dois sentidos, que as pressões abrem e fecham.
    pub fn liga_comandada(
        &mut self,
        de: usize,
        para: usize,
        condutancia: f64,
        comando: Comando<usize>,
    ) {
        self.liga(de, para, condutancia, Regra::Livre);
        let ramo = self.ramos.last_mut().expect("acabou de entrar");
        ramo.comandos.push(comando);
    }

    /// Avança `dt` segundos.
    pub fn passo(&mut self, dt: f64) {
        let vezes = (dt / PASSO_MAXIMO_S - 1e-6).ceil().max(0.0);
        for _ in 0..vezes as usize {
            self.avanca(dt / vezes, PARTIR);
        }
    }

    fn avanca(&mut self, dt: f64, partir: u32) {
        let (pressoes, certo) = Sistema::novo(self, dt).resolve();
        if !certo && partir > 0 {
            self.avanca(dt / 2.0, partir - 1);
            self.avanca(dt / 2.0, partir - 1);
            return;
        }
        let andam = Embolo::andam(&self.embolos, &pressoes, dt);
        for (embolo, fim) in self.embolos.iter_mut().zip(andam) {
            embolo.posicao = fim.posicao;
            embolo.velocidade = fim.velocidade;
        }
        for rotor in &mut self.rotores {
            rotor.velocidade = rotor.depois(&pressoes, dt).0;
        }
        for ramo in &mut self.ramos {
            let alvo = caudal::alvo(&ramo.comandos, &|n| pressoes[n]).0;
            if let Some(atraso) = &mut ramo.atraso {
                atraso.parte += (alvo - atraso.parte) * atraso.anda(dt);
            }
        }
        for (volume, kpa) in self.volumes.iter_mut().zip(pressoes) {
            volume.kpa = kpa;
        }
    }

    /// O óleo (l, sem pressão) que está em cada volume.
    pub fn oleo(&self) -> Vec<f64> {
        (0..self.volumes.len())
            .map(|n| self.conteudo(n, self.litros(n), self.volumes[n].kpa).0)
            .collect()
    }

    /// O ar livre (l) que está em cada volume.
    pub fn ar_livre(&self) -> Vec<f64> {
        (0..self.volumes.len())
            .map(|n| self.volumes[n].kpa * self.litros(n) / ATMOSFERA_KPA)
            .collect()
    }

    /// O que cabe num litro com esta pressão, e quanto isso muda com ela: kPa·l de ar, ou litros
    /// de óleo sem pressão.
    fn densidade(&self, kpa: f64) -> (f64, f64) {
        match self.fluido {
            Fluido::Ar => (kpa, 1.0),
            Fluido::Oleo => liquido::densidade(kpa, self.modulo_kpa),
        }
    }

    /// O que está no volume `n`, com `litros` e esta pressão, e quanto isso muda com ela.
    fn conteudo(&self, n: usize, litros: f64, kpa: f64) -> (f64, f64) {
        let (densidade, muda) = self.densidade(kpa);
        let (guarda, cresce) = self.volumes[n].gas.map_or((0.0, 0.0), |g| g.oleo(kpa));
        (litros * densidade + guarda, litros * muda + cresce)
    }

    /// O caudal de uma passagem com as pressões de agora, positivo de `de` para `para`.
    pub fn caudal(&self, ramo: usize) -> f64 {
        let kpa = |n: usize| self.volumes[n].kpa;
        let r = &self.ramos[ramo];
        r.caudal(self, kpa(r.de), kpa(r.para)).0 * r.abertura(&kpa)
    }

    /// O volume de `n` com os êmbolos onde estão.
    pub fn litros(&self, n: usize) -> f64 {
        let camaras = self.embolos.iter().map(|e| e.litros(n, e.posicao));
        self.volumes[n].litros + camaras.sum::<f64>()
    }
}
