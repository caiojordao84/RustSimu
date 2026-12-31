//! O cálculo de um circuito, passo a passo: o ar, o óleo e o que os comanda.
//!
//! Os dois meios partilham os nós e os tubos, mas nunca se misturam: as peças de óleo vivem em
//! [`MotorFluidos::oleo`] e são calculadas em [`crate::oleo`]; um troço ligado a peças dos dois
//! meios fica sem pressão e é assinalado em [`MotorFluidos::nos_misturados`].
//!
//! Sem interface e sem o solver elétrico do RustSimu. Os nós ligados por tubos formam um troço, e
//! cada troço de ar é um volume da [`crate::rede`]; as peças abrem e fecham as passagens entre eles.
//! O [`NoFluido`] de cada nó lê-se da pressão com que ficou.
//!
//! A força de cada solenoide entra de fora; o pressostato só exporta `contato_fechado`. Este módulo **não** propaga `L1`/`N`.

mod ar;
mod atuadores;
mod blocos;
mod bomba_de_ar;
mod carretel;
mod comandos;
mod passagens;
mod proporcional;
mod qualidade;
mod retencao;
mod tratamento;
mod trocos;
mod vacuo;
mod valvulas;

use std::collections::{BTreeMap, BTreeSet};

pub(crate) use ar::escapam;
use ar::{NADA_S, PASSO_MINIMO_S};
pub(crate) use proporcional::abertas;
pub(crate) use trocos::Raizes;

use crate::contrato::{EstadoPistao, NoFluido, Valvula};
use crate::oleo::{self, PecaOleo};

use crate::rede::CarretelContinuo;
pub use crate::rede::Comando;
pub use atuadores::{
    Amortecimento, Atrito, Atuador, Braco, Cilindro, Medidas, MotorDeAr, Musculo, Posicoes,
    Vazamentos, CONTRACAO_MAXIMA,
};
pub use blocos::Sequencia;
pub use carretel::{Carretel, Face, Haste, Lado, PASSAGEM_PM};
pub use passagens::{ALTERNANCIA_LPM, DUAS_PRESSOES_LPM, ENGATE_LPM, RETENCAO_LPM};
pub use qualidade::{saturacao, Ar};
pub use retencao::{Assento, Mola, Piloto};
pub use tratamento::{Trata, COPO_ML};
pub use vacuo::{Economia, Ejecao, Ventosa};
pub use valvulas::{valvula_3_2_na, valvula_3_2_nc, valvula_5_2, valvula_5_3, Centro53};

/// Pressão operacional padrão FluidSIM em kPa (0,60 MPa = 600 kPa).
pub const PRESSAO_PADRAO_KPA: u32 = 600;
/// Vazão máxima padrão FluidSIM em l/min (1000 l/min).
pub const VAZAO_PADRAO_LPM: u32 = 1000;

/// Porta nomeada ligada a um nó de tubo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Porta {
    pub nome: String,
    pub no: u32,
}

impl Porta {
    pub fn nova(nome: impl Into<String>, no: u32) -> Self {
        Self {
            nome: nome.into(),
            no,
        }
    }
}

/// Dispositivo pneumático no circuito. Uma peça da folha pode ser vários, com o mesmo `id`.
#[derive(Debug, Clone, PartialEq)]
pub enum Dispositivo {
    /// Mantém o nó à pressão dela, até ao caudal que consegue dar.
    Fonte {
        id: u32,
        no: u32,
    },
    /// Abre o nó à atmosfera. Se for uma via da peça `id` com um tubo até outra peça, o ar sai
    /// por essa.
    Escape {
        id: u32,
        no: u32,
    },
    /// Direcional: tabela de vias do [`Valvula`].
    Direcional {
        id: u32,
        valvula: Valvula,
        portas: Vec<Porta>,
        /// O que move a válvula. Sem ele, fica onde a põem.
        carretel: Option<Box<Carretel>>,
    },
    /// Uma válvula que abre aos poucos. As arestas do carretel vão entre estas vias.
    Proporcional {
        id: u32,
        vias: Vec<u32>,
        carretel: Box<CarretelContinuo>,
    },
    /// `PVS1` — a saída fica ligada à entrada com mais pressão (OU).
    Alternancia {
        id: u32,
        a: u32,
        b: u32,
        saida: u32,
    },
    /// `PVS3` — a saída fica ligada à entrada com menos pressão (E).
    DuasPressoes {
        id: u32,
        a: u32,
        b: u32,
        saida: u32,
    },
    /// Um cilindro, um atuador rotativo ou um músculo.
    Atuador {
        id: u32,
        /// As vias dele, pela ordem do [`Atuador`]. A que falta não tem ar.
        vias: Vec<Option<u32>>,
        /// O nó de dentro de cada câmara, se não for o da via: precisa dele quem tem amortecimento.
        camaras: Vec<Option<u32>>,
        atuador: Box<Atuador>,
        pistao: EstadoPistao,
    },
    /// Retenção: passa ar só da entrada para a saída, se a mola e o piloto dela deixarem.
    Retencao {
        id: u32,
        entrada: u32,
        saida: u32,
        nominal_lpm: f64,
        assento: Assento,
    },
    /// `PVS2` — da entrada para a saída; sem pressão na entrada, a saída descarrega logo ali.
    EscapeRapido {
        id: u32,
        entrada: u32,
        saida: u32,
        escape: u32,
        /// O caudal nominal da entrada para a saída, e o desta para o escape.
        nominais_lpm: [f64; 2],
    },
    /// Reguladora de pressão: passa o ar da entrada para a saída, até à pressão do ajuste. Nunca
    /// dá ar por si nem o devolve à entrada; se a entrada escapa, a saída escapa por ela.
    Regulador {
        id: u32,
        entrada: u32,
        saida: u32,
        /// Com `0` está fechada, e o ar da saída sai por ela.
        ajuste_kpa: u32,
        /// Quanto a saída desce até ela abrir toda.
        faixa_kpa: f64,
        nominal_lpm: f64,
        alivio: Alivio,
    },
    /// Compensador: a diferença de pressão entre dois pilotos abre ou fecha a passagem de `a`
    /// para `b`.
    Compensador {
        id: u32,
        a: u32,
        b: u32,
        /// O piloto que empurra contra a mola, e o que a ajuda.
        pilotos: [u32; 2],
        /// Em repouso está fechado, e a pressão abre-o; senão, é ao contrário.
        abre: bool,
        ajuste_kpa: f64,
        faixa_kpa: f64,
        nominal_lpm: f64,
    },
    /// Aspira de um lado e comprime para o outro. Para ao chegar à pressão, e volta a arrancar
    /// quando ela desce ([`MotorFluidos::a_trabalhar`]).
    Compressor {
        id: u32,
        succao: u32,
        saida: u32,
        ajuste_kpa: f64,
        maximo_lpm: f64,
    },
    /// Um volume de ar ([`MotorFluidos::litros`]) com uma ou mais vias.
    Deposito {
        id: u32,
        vias: Vec<u32>,
        interior: u32,
    },
    /// Uma resistência à passagem do ar, que lhe faz alguma coisa.
    Tratamento {
        id: u32,
        entrada: u32,
        saida: u32,
        nominal_lpm: f64,
        trata: Trata,
    },
    /// O dreno do copo da peça `id`: primeiro sai a água, depois o ar.
    Dreno {
        id: u32,
        copo: u32,
        fora: u32,
        /// Abre e fecha sozinho, pelo nível da água.
        automatico: bool,
        /// O manual, aberto à mão.
        aberto: bool,
    },
    /// Uma entrada e várias saídas com engate: uma saída sem tubo fica tapada.
    Distribuidor {
        id: u32,
        entrada: u32,
        saidas: Vec<u32>,
        nominal_lpm: f64,
    },
    /// Estrangulamento: a mesma passagem nos dois sentidos.
    Estrangulamento {
        id: u32,
        a: u32,
        b: u32,
        /// Abertura em percentagem.
        abertura: f64,
        nominal_lpm: f64,
    },
    /// Contador 3/2: desconta os impulsos do piloto e atua quando não falta nenhum.
    Contador {
        id: u32,
        valvula: Valvula,
        portas: Vec<Porta>,
        sinal: u32,
        rearme: u32,
        /// Alguém carrega no rearme.
        a_mao: bool,
        contagem: u32,
        faltam: u32,
        /// O piloto ainda tem a pressão do último impulso.
        com_sinal: bool,
    },
    /// Sensor de anel: o ar da alimentação sai pelo anel, e um objeto manda-o para o sinal.
    SensorDeAnel {
        id: u32,
        alimentacao: u32,
        sinal: u32,
        ocupado: bool,
    },
    /// Uma válvula que as pressões comutam: a de sequência, a de um temporizador com reservatório.
    Comutada {
        id: u32,
        valvula: Valvula,
        portas: Vec<Porta>,
        /// A soma que a comuta; a faixa é quanto tem de descer para ela voltar.
        sinal: Comando<u32>,
        /// O ar que move a gaveta, se não for o do sinal. Sem ele, fica em repouso.
        servo: Option<u32>,
        nominal_lpm: f64,
    },
    /// Um sequenciador de passos.
    Sequenciador {
        id: u32,
        sequencia: Sequencia,
    },
    /// As vias de um bloco redundante: só ficam na posição atuada com todas as direcionais da
    /// peça atuadas.
    Redundante {
        id: u32,
        valvula: Valvula,
        portas: Vec<Porta>,
        nominal_lpm: f64,
    },
    /// Temporizador 3/2 de tempo certo: o NF abre passado o atraso, e o NA fecha.
    Temporizador {
        id: u32,
        valvula: Valvula,
        portas: Vec<Porta>,
        normalmente_aberto: bool,
        atraso_ms: u32,
        acumulado_ms: f64,
        sinal: u32,
    },
    /// Bomba de vácuo independente, sem alimentação pneumática.
    BombaVacuo {
        id: u32,
        no: u32,
    },
    /// O jato de ar de 1 para 3 aspira pela via 2.
    Ejetor {
        id: u32,
        alimentacao: u32,
        succao: u32,
        escape: u32,
        ejecao: Ejecao,
    },
    Ventosa {
        id: u32,
        no: u32,
        ventosa: Ventosa,
    },
    /// Entre o gerador de vácuo e uma ventosa: fecha quase toda se ela ficar livre.
    Economizadora {
        id: u32,
        gerador: u32,
        ventosa: u32,
        economia: Economia,
    },
    /// Um motor de ar: gira num sentido com ar em `a` e no outro com ar em `b`.
    Motor {
        id: u32,
        a: u32,
        b: u32,
        /// Por onde sai a maior parte do ar, a meio da volta.
        escape: Option<u32>,
        motor: MotorDeAr,
    },
    /// Um contato elétrico que a pressão fecha.
    Pressostato {
        id: u32,
        no_ar: u32,
        /// Contra que pressão se mede; sem isto, é a atmosférica.
        contra: Option<u32>,
        comuta: Comutacao,
        contato_fechado: bool,
    },
}

/// Por onde sai o ar que passa do ajuste de uma reguladora.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Alivio {
    /// Não sai: a saída fica com a pressão que tiver.
    Nenhum,
    Atmosfera,
    Via(u32),
}

/// A pressão com que um pressostato atua.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Comutacao {
    pub kpa: f64,
    /// Quanto a pressão tem de voltar atrás para ele desatuar.
    pub histerese_kpa: f64,
    /// Vacuostato: atua abaixo da pressão, e não acima.
    pub abaixo: bool,
}

/// Meio que circula num nó de tubo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Meio {
    Ar,
    Oleo,
}

/// O ar que passa por uma peça.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Caudal {
    /// A peça.
    pub id: u32,
    /// De que nó para que nó; `None` é a atmosfera.
    pub de: Option<u32>,
    pub para: Option<u32>,
    /// Em l/min de ar livre, negativo se passar ao contrário.
    pub lpm: f64,
}

/// Circuito de fluidos e estado dos nós.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct MotorFluidos {
    pub nos: BTreeMap<u32, NoFluido>,
    /// Pressão manométrica em cada nó em kPa (`600` = `0.60 MPa`, `0` = `0.00 MPa`).
    pub nos_pressao_kpa: BTreeMap<u32, u32>,
    /// Configuração de pressão (`kPa`) e vazão (`l/min`) por `id` de `Dispositivo::Fonte`.
    pub fontes_config: BTreeMap<u32, (f64, f64)>,
    /// O volume de um nó que é mais do que um troço de tubo: um depósito, ou o interior de uma
    /// peça. Nunca está aberto à atmosfera.
    pub litros: BTreeMap<u32, f64>,
    /// A pressão (kPa) com que um nó começa a simulação, se não for a atmosférica.
    pub pre_cargas: BTreeMap<u32, f64>,
    /// O caudal nominal (l/min) das direcionais, das lógicas, dos temporizadores e dos contadores
    /// que têm um próprio.
    pub nominais: BTreeMap<u32, f64>,
    /// Os compressores a comprimir e os drenos automáticos abertos.
    pub a_trabalhar: BTreeSet<u32>,
    /// A água (ml) no copo de cada filtro ou separador.
    pub condensado: BTreeMap<u32, f64>,
    /// O que o ar de cada nó leva consigo. Só se calcula se houver uma peça que o mude.
    pub ar: BTreeMap<u32, Ar>,
    pub dispositivos: Vec<Dispositivo>,
    pub tubos: Vec<(u32, u32)>,
    /// Peças do circuito de óleo.
    pub oleo: Vec<PecaOleo>,
    /// Nós de troços só com óleo.
    pub nos_oleo: BTreeSet<u32>,
    /// Nós de troços só com peças de ar.
    pub nos_ar: BTreeSet<u32>,
    /// Nós de troços ligados por engano a peças de ar e de óleo.
    pub nos_misturados: BTreeSet<u32>,
    /// A pressão absoluta (kPa) de cada nó de óleo. Um troço que fica fechado conserva-a.
    pub pressoes_oleo: BTreeMap<u32, f64>,
    /// A temperatura (°C) do óleo de cada nó. Só se calcula se houver uma peça que a mude.
    pub temperaturas_oleo: BTreeMap<u32, f64>,
    /// A pressão absoluta (kPa) de cada nó de ar, que passa de um passo para o outro.
    pub pressoes: BTreeMap<u32, f64>,
    /// A posição exata de cada êmbolo de ar (0 a 1), pela peça e pelo número dele nela.
    pub posicoes: BTreeMap<(u32, u8), f64>,
    /// A velocidade de cada êmbolo de ar (cm/s) e de cada motor (rad/s).
    pub velocidades: BTreeMap<(u32, u8), f64>,
    /// As voltas que cada motor de ar e cada máquina de óleo já deu.
    pub voltas_dadas: BTreeMap<u32, f64>,
    /// O ar livre ou o óleo (l) que passou por cada medidor de vazão. Só se conta o dos que cá estão.
    pub totais: BTreeMap<u32, f64>,
    /// O ar que passa por cada peça.
    pub caudais: Vec<Caudal>,
    /// Nós de ar com menos pressão do que a atmosfera.
    pub nos_vacuo: BTreeSet<u32>,
}

impl Dispositivo {
    /// A peça da folha a que pertence.
    pub fn id(&self) -> u32 {
        match self {
            Self::Fonte { id, .. }
            | Self::Escape { id, .. }
            | Self::Direcional { id, .. }
            | Self::Proporcional { id, .. }
            | Self::Alternancia { id, .. }
            | Self::DuasPressoes { id, .. }
            | Self::Atuador { id, .. }
            | Self::Retencao { id, .. }
            | Self::EscapeRapido { id, .. }
            | Self::Regulador { id, .. }
            | Self::Compensador { id, .. }
            | Self::Contador { id, .. }
            | Self::SensorDeAnel { id, .. }
            | Self::Compressor { id, .. }
            | Self::Deposito { id, .. }
            | Self::Tratamento { id, .. }
            | Self::Dreno { id, .. }
            | Self::Distribuidor { id, .. }
            | Self::Estrangulamento { id, .. }
            | Self::Temporizador { id, .. }
            | Self::BombaVacuo { id, .. }
            | Self::Ejetor { id, .. }
            | Self::Ventosa { id, .. }
            | Self::Economizadora { id, .. }
            | Self::Comutada { id, .. }
            | Self::Sequenciador { id, .. }
            | Self::Redundante { id, .. }
            | Self::Motor { id, .. }
            | Self::Pressostato { id, .. } => *id,
        }
    }

    /// Nós de tubo a que o dispositivo está ligado.
    pub fn nos(&self) -> Vec<u32> {
        match self {
            Self::Fonte { no, .. }
            | Self::Escape { no, .. }
            | Self::BombaVacuo { no, .. }
            | Self::Ventosa { no, .. } => vec![*no],
            Self::Proporcional { vias, .. } => vias.clone(),
            Self::Economizadora {
                gerador, ventosa, ..
            } => vec![*gerador, *ventosa],
            Self::Comutada {
                portas,
                sinal,
                servo,
                ..
            } => (portas.iter().map(|p| p.no))
                .chain(sinal.pesos.iter().map(|p| p.0))
                .chain(*servo)
                .collect(),
            Self::Sequenciador { sequencia: s, .. } => {
                [s.alimentacao, s.manual, s.automatico, s.rearme]
                    .into_iter()
                    .chain(s.passos.iter().flatten().copied())
                    .collect()
            }
            Self::Ejetor {
                alimentacao,
                succao,
                escape,
                ..
            } => vec![*alimentacao, *succao, *escape],
            // Um piloto conta: pode encostar à via de outra peça, sem tubo.
            Self::Direcional {
                portas, carretel, ..
            } => (portas.iter().map(|p| p.no))
                .chain(carretel.iter().flat_map(|c| c.pilotos()))
                .collect(),
            Self::Temporizador { portas, .. } | Self::Redundante { portas, .. } => {
                portas.iter().map(|p| p.no).collect()
            }
            Self::Alternancia { a, b, saida, .. } | Self::DuasPressoes { a, b, saida, .. } => {
                vec![*a, *b, *saida]
            }
            Self::Atuador { vias, camaras, .. } => {
                vias.iter().chain(camaras).copied().flatten().collect()
            }
            Self::Retencao {
                entrada,
                saida,
                assento,
                ..
            } => [*entrada, *saida]
                .into_iter()
                .chain(assento.piloto.map(|p| p.no))
                .collect(),
            Self::Regulador {
                entrada,
                saida,
                alivio,
                ..
            } => match alivio {
                Alivio::Via(no) => vec![*entrada, *saida, *no],
                _ => vec![*entrada, *saida],
            },
            Self::Compensador { a, b, pilotos, .. } => vec![*a, *b, pilotos[0], pilotos[1]],
            Self::Contador {
                portas,
                sinal,
                rearme,
                ..
            } => (portas.iter().map(|p| p.no))
                .chain([*sinal, *rearme])
                .collect(),
            Self::SensorDeAnel {
                alimentacao, sinal, ..
            } => vec![*alimentacao, *sinal],
            Self::Tratamento { entrada, saida, .. } => {
                vec![*entrada, *saida]
            }
            Self::Compressor { succao, saida, .. } => vec![*succao, *saida],
            Self::Deposito { vias, interior, .. } => [&[*interior], vias.as_slice()].concat(),
            Self::Dreno { copo, fora, .. } => vec![*copo, *fora],
            Self::Distribuidor {
                entrada, saidas, ..
            } => [&[*entrada], saidas.as_slice()].concat(),
            Self::EscapeRapido {
                entrada,
                saida,
                escape,
                ..
            } => vec![*entrada, *saida, *escape],
            Self::Estrangulamento { a, b, .. } => vec![*a, *b],
            Self::Motor { a, b, escape, .. } => [*a, *b].into_iter().chain(*escape).collect(),
            Self::Pressostato { no_ar, contra, .. } => {
                [*no_ar].into_iter().chain(*contra).collect()
            }
        }
    }
}

impl MotorFluidos {
    pub fn novo() -> Self {
        Self::default()
    }

    pub fn garante_no(&mut self, id: u32) {
        self.nos.entry(id).or_insert(NoFluido::SemPressao);
    }

    pub fn no(&self, id: u32) -> NoFluido {
        self.nos.get(&id).copied().unwrap_or(NoFluido::SemPressao)
    }

    /// Define a pressão (`kPa`, negativa em vácuo) e a vazão máxima (`l/min`) de uma fonte.
    pub fn set_fonte_config(&mut self, id: u32, pressao_kpa: f64, vazao_lpm: f64) {
        let config = (
            pressao_kpa.clamp(-100.0, 2000.0),
            vazao_lpm.clamp(0.0, 5000.0),
        );
        self.fontes_config.insert(id, config);
    }

    /// Retorna `(pressao_kpa, vazao_lpm)` configurados para a fonte `id` (padrão: `600 kPa`, `1000 l/min`).
    pub fn fonte_config(&self, id: u32) -> (f64, f64) {
        self.fontes_config
            .get(&id)
            .copied()
            .unwrap_or((PRESSAO_PADRAO_KPA.into(), VAZAO_PADRAO_LPM.into()))
    }

    /// Pressão efetiva no nó `id` em `kPa` (`600` = `0.60 MPa`, `0` em escape/sem pressão).
    pub fn pressao_kpa(&self, id: u32) -> u32 {
        if self.no(id) == NoFluido::Suprimento {
            self.nos_pressao_kpa
                .get(&id)
                .copied()
                .unwrap_or(PRESSAO_PADRAO_KPA)
        } else {
            0
        }
    }

    /// Pressão manométrica de um nó de ar em kPa, negativa em vácuo.
    pub fn manometrica_kpa(&self, no: u32) -> f64 {
        self.pressoes
            .get(&no)
            .map_or(0.0, |p| p - crate::rede::ATMOSFERA_KPA)
    }

    /// O ar que entra na peça `id` pelo nó `no`, em l/min. Negativo se sair.
    pub fn caudal_lpm(&self, id: u32, no: u32) -> f64 {
        (self.caudais.iter().filter(|c| c.id == id))
            .map(|c| {
                let entra = if c.de == Some(no) { c.lpm } else { 0.0 };
                let sai = if c.para == Some(no) { c.lpm } else { 0.0 };
                entra - sai
            })
            .sum()
    }

    pub fn pistao(&self, id: u32) -> Option<EstadoPistao> {
        self.dispositivos
            .iter()
            .find_map(|d| match d {
                Dispositivo::Atuador { id: i, pistao, .. } if *i == id => Some(*pistao),
                _ => None,
            })
            .or_else(|| {
                self.peca_oleo(id).and_then(|p| match p {
                    PecaOleo::Atuador {
                        pistao, atuador, ..
                    } => Some(pistao.estado(atuador.curso_cm)),
                    _ => None,
                })
            })
    }

    /// Não há nenhuma peça de ar nem de óleo.
    pub fn sem_pecas(&self) -> bool {
        self.dispositivos.is_empty() && self.oleo.is_empty()
    }

    pub fn peca_oleo(&self, id: u32) -> Option<&PecaOleo> {
        self.oleo.iter().find(|p| p.id() == id)
    }

    /// As peças de óleo com este `id`: uma peça da folha pode ser várias.
    pub fn pecas_oleo(&self, id: u32) -> impl Iterator<Item = &PecaOleo> {
        self.oleo.iter().filter(move |p| p.id() == id)
    }

    /// A pressão de um nó de óleo acima da atmosférica, em kPa.
    pub fn oleo_kpa(&self, no: u32) -> f64 {
        let absoluta = self.pressoes_oleo.get(&no);
        absoluta.map_or(0.0, |p| p - crate::rede::ATMOSFERA_KPA)
    }

    /// Contato elétrico de saída de um [`Dispositivo::Pressostato`].
    pub fn contato_fechado(&self, id: u32) -> Option<bool> {
        self.dispositivos.iter().find_map(|d| match d {
            Dispositivo::Pressostato {
                id: i,
                contato_fechado,
                ..
            } if *i == id => Some(*contato_fechado),
            _ => None,
        })
    }

    /// Passo com integração contínua do pistão (`dt` em segundos).
    pub fn passo_dt(&mut self, dt: f32) {
        self.separa_meios();
        let dt = f64::from(dt.max(0.0));
        let vezes = self.vezes(dt);
        for _ in 0..vezes {
            self.passo_ar(dt / f64::from(vezes));
            self.empurra_as_bombas();
            self.passo_oleo(dt / f64::from(vezes));
            self.enche_as_bombas();
        }
    }

    /// Descobre que troços têm só óleo e quais misturam os dois meios.
    fn separa_meios(&mut self) {
        self.nos_oleo.clear();
        self.nos_ar.clear();
        self.nos_misturados.clear();
        // Vias da mesma peça contam como ligadas, qualquer que seja a posição da válvula.
        let de_ar: Vec<Vec<u32>> = self.dispositivos.iter().map(Dispositivo::nos).collect();
        let de_oleo: Vec<Vec<u32>> = self.oleo.iter().map(PecaOleo::nos).collect();
        let mut adj: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        let mut liga = |a: u32, b: u32| {
            adj.entry(a).or_default().insert(b);
            adj.entry(b).or_default().insert(a);
        };
        for &(a, b) in &self.tubos {
            liga(a, b);
        }
        for nos in de_ar.iter().chain(&de_oleo) {
            for &n in nos {
                liga(nos[0], n);
            }
        }
        let alcanca = |sementes: &[Vec<u32>]| {
            let mut visto: BTreeSet<u32> = sementes.iter().flatten().copied().collect();
            let mut fila: Vec<u32> = visto.iter().copied().collect();
            while let Some(n) = fila.pop() {
                for &v in adj.get(&n).into_iter().flatten() {
                    if visto.insert(v) {
                        fila.push(v);
                    }
                }
            }
            visto
        };
        let (ar, oleo) = (alcanca(&de_ar), alcanca(&de_oleo));
        self.nos_misturados = ar.intersection(&oleo).copied().collect();
        self.nos_oleo = oleo.difference(&ar).copied().collect();
        self.nos_ar = ar.difference(&oleo).copied().collect();
    }

    fn passo_oleo(&mut self, dt: f64) {
        if self.oleo.is_empty() {
            return;
        }
        // Corta o passo no instante em que um carretel chega.
        let (mut resta, mut ultimo) = (dt, None);
        while ultimo.is_none() || resta > NADA_S {
            let chega = self.empurra_carreteis_de_oleo().unwrap_or(f64::INFINITY);
            let h = (resta.min(chega.max(PASSO_MINIMO_S)))
                .min(oleo::passo_dos_amortecimentos(&self.oleo))
                .min(self.passo_dos_continuos_de_oleo());
            resta -= h;
            let andou = self.anda_o_oleo(h);
            self.conta_o_oleo(&andou.1, h);
            ultimo = Some(andou);
            self.anda_carreteis_de_oleo(h);
            self.anda_continuos_de_oleo(h);
        }
        let Some((estados, caudais)) = ultimo else {
            return;
        };
        self.caudais.extend(caudais);
        for &n in &self.nos_oleo {
            let (estado, kpa) = (estados.get(&n).copied()).unwrap_or((NoFluido::SemPressao, 0.0));
            self.nos.insert(n, estado);
            self.nos_pressao_kpa.insert(n, kpa.max(0.0).round() as u32);
        }
    }

    /// O óleo que passou por cada medidor de vazão, e as voltas de cada máquina que roda.
    fn conta_o_oleo(&mut self, caudais: &[Caudal], h: f64) {
        for c in caudais {
            if let Some(total) = self.totais.get_mut(&c.id) {
                *total += c.lpm.abs() * h / 60.0;
            }
        }
        for p in &self.oleo {
            if let PecaOleo::Rotativa { id, velocidade, .. } = p {
                *self.voltas_dadas.entry(*id).or_default() +=
                    velocidade * h / std::f64::consts::TAU;
            }
        }
    }

    fn anda_o_oleo(&mut self, dt: f64) -> (BTreeMap<u32, (NoFluido, f64)>, Vec<Caudal>) {
        let tubagem = oleo::Tubagem {
            tubos: &self.tubos,
            excluidos: &self.nos_misturados,
            pressoes: &mut self.pressoes_oleo,
            temperaturas: &mut self.temperaturas_oleo,
        };
        oleo::passo(&mut self.oleo, tubagem, dt)
    }
}
