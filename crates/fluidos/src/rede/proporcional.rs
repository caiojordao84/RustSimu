//! O que abre aos poucos: o carretel de uma válvula proporcional, com a área de cada aresta, a
//! redutora com um ajuste que muda e a bomba de cilindrada comandada.
//!
//! O carretel tem uma posição de −1 a 1, que persegue a pedida. Cada aresta abre para um dos lados,
//! e o caudal sai da rede, com a condutância dela na parte aberta.

use super::{Comando, Rede, Regra, ATMOSFERA_KPA};

/// Como a área cresce com o caminho do carretel.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Ranhura {
    /// A direito.
    #[default]
    Retangular,
    /// Com o quadrado: fina ao princípio.
    Triangular,
}

/// Quanto uma aresta está aberta em cada posição.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Perfil {
    /// O caminho até começar a abrir, em parte do curso. Negativa se já está aberta ao centro.
    pub sobreposicao: f64,
    pub ranhura: Ranhura,
}

impl Perfil {
    /// Uma aresta a direito, com esta parte aberta ao centro.
    pub fn aberto_ao_centro(parte: f64) -> Self {
        Self {
            sobreposicao: -parte / (1.0 - parte),
            ranhura: Ranhura::Retangular,
        }
    }

    /// De 0 a 1, com o carretel a `caminho` do centro para o lado que abre.
    pub fn aberta(&self, caminho: f64) -> f64 {
        let parte = (caminho - self.sobreposicao) / (1.0 - self.sobreposicao);
        let parte = parte.clamp(0.0, 1.0);
        match self.ranhura {
            Ranhura::Retangular => parte,
            Ranhura::Triangular => parte * parte,
        }
    }
}

/// Uma passagem entre duas vias da válvula.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Aresta {
    pub de: usize,
    pub para: usize,
    /// Se abre com o carretel do lado positivo.
    pub positiva: bool,
    pub perfil: Perfil,
    /// A condutância toda aberta.
    pub cheia: f64,
    /// O que passa com ela fechada, em l/(min·kPa).
    pub fuga: f64,
    pub regra: Regra,
}

/// O carretel de uma válvula proporcional.
#[derive(Debug, Clone, PartialEq)]
pub struct CarretelContinuo {
    pub arestas: Vec<Aresta>,
    /// Onde devia estar, de −1 a 1.
    pub pedido: f64,
    /// Em quanto tempo faz quase dois terços do caminho (s).
    pub segundos: f64,
    /// Avaria: ficou preso onde está.
    pub preso: bool,
    posicao: f64,
}

impl CarretelContinuo {
    pub fn novo(segundos: f64, arestas: Vec<Aresta>) -> Self {
        Self {
            arestas,
            pedido: 0.0,
            segundos,
            preso: false,
            posicao: 0.0,
        }
    }

    /// Uma 4/3 com as arestas iguais e as vias P, T, A e B, por esta ordem. O lado positivo liga
    /// P a A e B a T.
    pub fn quatro_tres(segundos: f64, igual: Aresta) -> Self {
        let aresta = |(de, para, positiva)| Aresta {
            de,
            para,
            positiva,
            ..igual
        };
        let [p, t, a, b] = [0, 1, 2, 3];
        let vias = [(p, a, true), (b, t, true), (p, b, false), (a, t, false)];
        Self::novo(segundos, vias.map(aresta).into())
    }

    /// Uma 5/3 com as arestas iguais e as vias de 1 a 5, por esta ordem. O lado positivo liga 1 a 4
    /// e 2 a 3.
    pub fn cinco_tres(segundos: f64, igual: Aresta) -> Self {
        let aresta = |(de, para, positiva): (usize, usize, bool)| Aresta {
            de: de - 1,
            para: para - 1,
            positiva,
            ..igual
        };
        let vias = [(1, 4, true), (2, 3, true), (1, 2, false), (4, 5, false)];
        Self::novo(segundos, vias.map(aresta).into())
    }

    /// Onde está mesmo, que não é onde se pediu.
    pub fn posicao(&self) -> f64 {
        self.posicao
    }

    /// Começa nesta posição.
    pub fn poe(&mut self, posicao: f64) {
        self.posicao = posicao.clamp(-1.0, 1.0);
    }

    pub fn anda(&mut self, dt: f64) {
        if self.preso {
            return;
        }
        let pedido = self.pedido.clamp(-1.0, 1.0);
        let falta = match self.segundos > 0.0 {
            true => (-dt / self.segundos).exp(),
            false => 0.0,
        };
        self.posicao = pedido + (self.posicao - pedido) * falta;
    }

    /// Que parte da aresta `n` está aberta.
    pub fn aberta(&self, n: usize) -> f64 {
        let aresta = &self.arestas[n];
        let sentido = if aresta.positiva { 1.0 } else { -1.0 };
        aresta.perfil.aberta(sentido * self.posicao)
    }

    /// Junta as arestas à rede, com o volume de cada via, e devolve o número da primeira passagem.
    /// As outras vêm a seguir, pela ordem delas; as fugas, no fim.
    pub fn liga(&self, rede: &mut Rede, vias: &[usize]) -> usize {
        let primeira = rede.ramos.len();
        for a in &self.arestas {
            rede.liga(vias[a.de], vias[a.para], 0.0, a.regra);
        }
        for a in self.arestas.iter().filter(|a| a.fuga > 0.0) {
            rede.liga(vias[a.de], vias[a.para], a.fuga, Regra::Folga);
        }
        self.aplica(rede, primeira);
        primeira
    }

    /// Leva à rede a abertura de agora.
    pub fn aplica(&self, rede: &mut Rede, primeira: usize) {
        for (n, aresta) in self.arestas.iter().enumerate() {
            rede.ramos[primeira + n].condutancia = aresta.cheia * self.aberta(n);
        }
    }
}

/// Uma redutora já na rede, com um ajuste que se pode mudar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Redutora {
    alimenta: usize,
    alivia: Option<usize>,
}

impl Rede {
    /// Leva `saida` à pressão do ajuste (absoluta), a partir de `entrada`. Com `escape`, também
    /// deixa sair o que lá houver a mais.
    pub fn liga_redutora(
        &mut self,
        [entrada, saida]: [usize; 2],
        escape: Option<usize>,
        condutancia: f64,
        [ajuste_kpa, faixa_kpa]: [f64; 2],
    ) -> Redutora {
        let regra = Regra::Reguladora {
            ajuste_kpa,
            faixa_kpa,
        };
        self.liga(entrada, saida, condutancia, regra);
        let alimenta = self.ramos.len() - 1;
        let alivia = escape.map(|fora| {
            let comando = Comando {
                pesos: vec![(saida, 1.0)],
                limiar_kpa: ajuste_kpa,
                faixa_kpa,
            };
            self.liga_comandada(saida, fora, condutancia, comando);
            self.ramos.len() - 1
        });
        Redutora { alimenta, alivia }
    }
}

impl Redutora {
    pub fn ajusta(&self, rede: &mut Rede, kpa: f64) {
        if let Regra::Reguladora { ajuste_kpa, .. } = &mut rede.ramos[self.alimenta].regra {
            *ajuste_kpa = kpa;
        }
        if let Some(alivia) = self.alivia {
            for comando in &mut rede.ramos[alivia].comandos {
                comando.limiar_kpa = kpa;
            }
        }
    }

    /// Se a entrada tem pressão que chegue para o ajuste.
    pub fn alcanca(&self, rede: &Rede) -> bool {
        let ramo = &rede.ramos[self.alimenta];
        match ramo.regra {
            Regra::Reguladora { ajuste_kpa, .. } => rede.volumes[ramo.de].kpa >= ajuste_kpa,
            _ => true,
        }
    }
}

/// Uma bomba de cilindrada comandada. Com o comando negativo, troca o sentido.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct BombaProporcional {
    /// Com a cilindrada toda (cm³ por volta).
    pub cm3_volta: f64,
    /// A parte do volume que chega à saída.
    pub rendimento: f64,
    pub maxima_kpa: f64,
}

impl BombaProporcional {
    /// O caudal (l/min) com o comando de −1 a 1.
    pub fn lpm(&self, rpm: f64, comando: f64) -> f64 {
        self.cm3_volta / 1000.0 * rpm * comando.clamp(-1.0, 1.0) * self.rendimento
    }

    /// O binário (N·m) que pede ao veio, sem contar com o atrito dela.
    pub fn binario(&self, kpa: f64, comando: f64) -> f64 {
        // kPa·cm³ são 10⁻³ N·m.
        let cm3 = self.cm3_volta * comando.clamp(-1.0, 1.0);
        kpa * cm3 / 1000.0 / std::f64::consts::TAU
    }

    /// Junta-a à rede e devolve o número da passagem.
    pub fn liga(&self, rede: &mut Rede, lados: [usize; 2]) -> usize {
        let ramo = rede.ramos.len();
        rede.liga(lados[0], lados[1], 0.0, Regra::Folga);
        self.comanda(rede, ramo, lados, 0.0, 0.0);
        ramo
    }

    /// Dá-lhe outra rotação ou outro comando. O primeiro dos `lados` é o que aspira com o comando
    /// positivo.
    pub fn comanda(
        &self,
        rede: &mut Rede,
        ramo: usize,
        [de, para]: [usize; 2],
        rpm: f64,
        comando: f64,
    ) {
        let lpm = self.lpm(rpm, comando);
        let ramo = &mut rede.ramos[ramo];
        (ramo.de, ramo.para) = if lpm < 0.0 { (para, de) } else { (de, para) };
        ramo.regra = Regra::Deslocamento {
            lpm: lpm.abs(),
            maxima_kpa: self.maxima_kpa,
        };
    }
}

/// A potência (kW) de um caudal com esta diferença de pressão.
pub fn potencia_kw(lpm: f64, kpa: f64) -> f64 {
    lpm * kpa / 60_000.0
}

/// Uma pressão manométrica em bar, como as dos ajustes, em absoluta e kPa.
pub fn absoluta_kpa(bar: f64) -> f64 {
    bar * 100.0 + ATMOSFERA_KPA
}
