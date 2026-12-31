//! O que a simulação sabe da rede: os nós elétricos e o ar ou o óleo de cada tubo.

use crate::base::tables::HashMap;

use fluidos::contrato::NoFluido;

/// Grafo elétrico e topológico estático pré-calculado de uma folha de circuito.
/// Armazena todos os pontos mundiais únicos (pontas de fios, nós 4001 e pinos de componentes),
/// mapeamentos de pinos por componente e a matriz de adjacência base formada pelos condutores.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NetworkGraph {
    /// Hash criptográfico/numérico dos elementos geométricos e conexões que geraram esta topologia.
    pub topology_hash: u64,
    /// Lista indexada de coordenadas globais únicas `(x, y)` dos nós elétricos.
    pub all_points: Vec<(i32, i32)>,
    /// Mapeamento reverso `(x, y) -> node_index`.
    pub pt_map: HashMap<(i32, i32), usize>,
    /// Índices dos fios: `(item_idx, node1, node2)`.
    pub wire_nodes: Vec<(usize, usize, usize)>,
    /// Mapeamento de pinos por índice de item no vetor `items`: `item_idx -> [node_a, node_b, ...]`.
    pub item_pin_nodes: HashMap<usize, Vec<usize>>,
    /// Lista de adjacência base formada exclusivamente por cabos e derivações de condutores.
    pub base_adj: Vec<Vec<usize>>,
    /// Os veios, à parte dos fios: por peça, o número do veio em que está cada encaixe dela. Dois
    /// encaixes no mesmo ponto, ou unidos por uma ligação mecânica, são o mesmo veio.
    pub shafts: HashMap<usize, Vec<usize>>,
}

impl NetworkGraph {
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.all_points.is_empty() && self.shafts.is_empty()
    }

    #[inline]
    pub fn num_nodes(&self) -> usize {
        self.all_points.len()
    }

    #[inline]
    pub fn node_at(&self, x: i32, y: i32) -> Option<usize> {
        self.pt_map.get(&(x, y)).copied()
    }

    /// As outras peças que estão no mesmo veio que o encaixe `port` da peça `idx`.
    pub fn on_shaft(&self, idx: usize, port: usize) -> impl Iterator<Item = usize> + '_ {
        let mine = self.shafts.get(&idx).and_then(|s| s.get(port)).copied();
        (self.shafts.iter())
            .filter(move |(&other, all)| other != idx && mine.is_some_and(|m| all.contains(&m)))
            .map(|(&other, _)| other)
    }
}

/// O que a simulação sabe de um tubo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeituraTubo {
    pub oleo: bool,
    pub estado: NoFluido,
    pub kpa: u32,
    pub vacuo: bool,
    pub misturado: bool,
}

/// Uma tensão ou uma corrente: a parte contínua e a alternada, em valor eficaz, na parte real e
/// na imaginária.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Level {
    pub dc: f64,
    pub re: f64,
    pub im: f64,
}

impl Level {
    pub const fn dc(value: f64) -> Self {
        Self {
            dc: value,
            re: 0.0,
            im: 0.0,
        }
    }

    /// Uma alternada com este valor eficaz, atrasada `degrees` em relação a L1.
    pub fn ac(rms: f64, degrees: f64) -> Self {
        let (sin, cos) = (-degrees.to_radians()).sin_cos();
        Self {
            dc: 0.0,
            re: rms * cos,
            im: rms * sin,
        }
    }

    pub fn scaled(self, by: f64) -> Self {
        Self {
            dc: self.dc * by,
            re: self.re * by,
            im: self.im * by,
        }
    }

    pub fn alternating(self) -> f64 {
        self.re.hypot(self.im)
    }

    pub fn is_ac(self) -> bool {
        self.alternating() > 1e-9
    }

    /// O que um aparelho mostra: com sinal em contínua, e eficaz total se houver alternada.
    pub fn shown(self) -> f64 {
        if self.is_ac() {
            self.dc.hypot(self.alternating())
        } else {
            self.dc
        }
    }
}

impl std::ops::Add for Level {
    type Output = Self;
    fn add(self, o: Self) -> Self {
        Self {
            dc: self.dc + o.dc,
            re: self.re + o.re,
            im: self.im + o.im,
        }
    }
}

impl std::ops::Sub for Level {
    type Output = Self;
    fn sub(self, o: Self) -> Self {
        self + o.scaled(-1.0)
    }
}

/// Os valores eficazes e a potência de uma onda que não é um seno nem contínua.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Wave {
    pub volts: f64,
    pub amps: f64,
    pub watts: f64,
}

/// A tensão e a corrente de um polo de uma peça, do primeiro borne para o segundo.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct BranchReading {
    pub volts: Level,
    pub amps: Level,
    /// O que se mediu ao longo do tempo. Então `volts` e `amps` só têm a média e a frequência
    /// principal.
    pub wave: Option<Wave>,
}

impl BranchReading {
    /// A tensão que um aparelho mostra (V).
    pub fn shown_volts(&self) -> f64 {
        self.wave.map_or(self.volts.shown(), |w| w.volts)
    }

    /// A corrente que um aparelho mostra (A).
    pub fn shown_amps(&self) -> f64 {
        self.wave.map_or(self.amps.shown(), |w| w.amps)
    }

    /// A potência que o polo absorve (W).
    pub fn watts(&self) -> f64 {
        if let Some(wave) = self.wave {
            return wave.watts;
        }
        let (u, i) = (self.volts, self.amps);
        u.dc * i.dc + u.re * i.re + u.im * i.im
    }
}

/// O que se passou num polo, ponto a ponto, para um aparelho que mostra a onda.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Track {
    pub stretches: Vec<Stretch>,
    /// O sinal é rápido de mais para se seguir pelo tempo que o aparelho pediu.
    pub missed: bool,
}

/// Um troço seguido, sem falhas.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Stretch {
    /// O instante em que começa (s).
    pub from: f64,
    /// O instante, a tensão e a corrente no fim de cada intervalo.
    pub points: Vec<(f64, f64, f64)>,
}

/// Um polo: o id da peça e os lugares dos dois bornes dele.
pub type Pole = (i32, u8, u8);

/// O que a conta da rede deu no último passo.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ElectricReading {
    /// A tensão de cada nó e a referência em relação à qual se mede. Vazio onde não há conta.
    pub nodes: Vec<Option<(usize, Level)>>,
    /// Os polos das cargas e das resistências, pelo id da peça.
    pub branches: HashMap<i32, Vec<BranchReading>>,
    /// A corrente que cada fonte de dois bornes fornece, se for possível sabê-la.
    pub sources: HashMap<i32, BranchReading>,
    /// A energia de cada bobina e condensador no fim do passo, pelo id da peça e pela parte dela:
    /// a tensão (V) de um condensador ou a corrente (A) de uma bobina.
    pub stored: HashMap<(i32, u8), f64>,
    /// Pares de fontes que querem tensões diferentes no mesmo ponto.
    pub conflicts: Vec<(i32, i32)>,
    /// A leitura de cada polo, para quem precisa de saber qual é.
    pub poles: HashMap<Pole, BranchReading>,
    /// Nos polos de corrente de um wattímetro, a corrente deles com a tensão da outra bobina.
    pub powers: HashMap<Pole, BranchReading>,
    pub tracks: HashMap<Pole, Track>,
    /// O que os polos de um aparelho mediram ao longo do passo, se ele não acabou como começou: a
    /// média e o valor eficaz.
    pub during: HashMap<Pole, BranchReading>,
    /// A tensão entre as pontas de um ohmímetro se ele não desse corrente nenhuma (V).
    pub untested: HashMap<i32, f64>,
}

/// De onde parte a conta das bobinas e dos condensadores em cada passo.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Energy {
    /// O que estava guardado no início do passo.
    pub start: HashMap<(i32, u8), f64>,
    /// O tempo da simulação no fim do passo, e quanto o passo dura (s).
    pub seconds: f64,
    pub step: f64,
}

impl ElectricReading {
    /// A tensão entre dois nós. Vazia se a conta não a sabe.
    pub fn between(&self, a: usize, b: usize) -> Option<Level> {
        let (frame, u) = (*self.nodes.get(a)?)?;
        let (other, v) = (*self.nodes.get(b)?)?;
        (frame == other).then(|| u - v)
    }
}
