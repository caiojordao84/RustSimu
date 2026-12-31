//! As peças de um circuito de óleo, com o que se lê e o que se muda em cada uma.

use super::{AtuadorOleo, Caudal};
use crate::contrato::{EstadoPistao, Valvula};
use crate::motor::{Carretel, Porta};
use crate::rede::{CarretelContinuo, Comando, Regra};

/// Onde está um êmbolo e a que velocidade anda.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct PistaoOleo {
    /// De 0 (recolhido) a 1 (avançado).
    pub posicao: f64,
    /// Positiva a avançar (cm/s).
    pub velocidade: f64,
}

impl PistaoOleo {
    pub fn avancado() -> Self {
        Self {
            posicao: 1.0,
            velocidade: 0.0,
        }
    }

    pub fn estado(self, curso_cm: f64) -> EstadoPistao {
        let ppm = (self.posicao * 1e6).round() as u32;
        let por_segundo = self.velocidade / curso_cm;
        EstadoPistao {
            pos_pm: (ppm / 1000) as u16,
            vel_pm_s: (por_segundo * 1000.0).round() as i32,
            resto_ppm: (ppm % 1000) as i32,
        }
    }
}

/// O que muda a cilindrada de uma bomba variável.
#[derive(Debug, Clone, PartialEq)]
pub struct Regulacao {
    /// As pressões que a deixam aberta, como numa [`PassagemOleo`]. Manda a que mais a fecha.
    pub comandos: Vec<Comando<u32>>,
    /// Em quanto tempo faz quase dois terços do caminho (s).
    pub atraso_s: f64,
    /// A parte da cilindrada em que está, de 0 a 1.
    pub parte: f64,
}

/// O que sobra na câmara de ar com o pistão recolhido (l).
const CAMARA_DO_AR_L: f64 = 0.002;

/// As medidas de uma bomba de óleo movida a ar.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct DadosBombaDeAr {
    /// O que empurra em cada curso (cm³).
    pub cilindrada_cm3: f64,
    pub curso_cm: f64,
    /// Quantas vezes a área do ar é a do óleo.
    pub relacao: f64,
    /// A pressão do óleo a que o disco rebenta (kPa).
    pub rutura_kpa: f64,
}

impl DadosBombaDeAr {
    pub(super) fn area_oleo(&self) -> f64 {
        self.cilindrada_cm3 / self.curso_cm
    }

    /// A do pistão de ar (cm²).
    pub fn area_ar(&self) -> f64 {
        self.area_oleo() * self.relacao
    }

    /// O volume da câmara de ar com o pistão em `posicao` (l).
    pub fn camara_do_ar_l(&self, posicao: f64) -> f64 {
        CAMARA_DO_AR_L + self.area_ar() * self.curso_cm * posicao / 1000.0
    }
}

/// Uma passagem de uma válvula de óleo, com o que a abre.
#[derive(Debug, Clone, PartialEq)]
pub struct PassagemOleo {
    pub de: u32,
    pub para: u32,
    /// Resistência hidráulica toda aberta (bar·min²/l²): a queda é ela vezes o quadrado do caudal.
    pub resistencia: f64,
    pub regra: Regra,
    /// As pressões que a abrem, medidas acima da atmosférica. Um piloto com mais área pesa mais.
    /// Sem ele, está sempre aberta.
    pub comando: Option<Comando<u32>>,
}

/// Peça do circuito de óleo, ligada a nós de tubo.
#[derive(Debug, Clone, PartialEq)]
pub enum PecaOleo {
    Reservatorio {
        id: u32,
        no: u32,
    },
    /// Bomba. Só debita se a sucção chegar a um reservatório.
    Bomba {
        id: u32,
        succao: u32,
        pressao: u32,
        /// O que dá em cada minuto com a cilindrada toda (l).
        lpm: f64,
        /// Pressão a que a bomba seria levada sem limitadora.
        maxima_kpa: f64,
        ligada: bool,
        /// Há óleo sem para onde ir e nenhuma limitadora no caminho.
        sobrepressao: bool,
        /// O que lhe muda a cilindrada. Sem isso, é constante.
        regulacao: Option<Regulacao>,
    },
    /// O óleo que passa pelas folgas de uma peça, a direito com a diferença de pressão.
    Fuga {
        id: u32,
        de: u32,
        para: u32,
        /// Por bar de diferença.
        lpm_bar: f64,
    },
    /// Uma máquina que roda com o óleo que a atravessa: um motor, um doseador, um multiplicador.
    Rotativa {
        id: u32,
        /// O óleo entra pelo primeiro quando a velocidade é positiva.
        lados: [u32; 2],
        /// O que leva em cada volta (cm³).
        cilindrada_cm3: f64,
        /// N·m·s/rad.
        atrito: f64,
        /// kg·m².
        inercia: f64,
        /// O binário de fora que se opõe à velocidade positiva (N·m).
        externo: f64,
        /// O que trava nos dois sentidos, sem nunca a fazer girar (N·m).
        freio: f64,
        /// Outra no mesmo veio: os lados e a cilindrada.
        acoplada: Option<([u32; 2], f64)>,
        /// rad/s.
        velocidade: f64,
    },
    /// Bomba de um só pistão, que o ar empurra e uma mola recolhe. Do lado do ar trata o
    /// [`crate::motor`].
    BombaDeAr {
        id: u32,
        succao: u32,
        pressao: u32,
        dados: DadosBombaDeAr,
        /// A câmara do ar e o respiro da mola, que são nós de ar.
        ar: [u32; 2],
        /// A diferença de pressão entre os dois (kPa).
        ar_kpa: f64,
        pistao: PistaoOleo,
        /// A pressão absoluta do óleo por cima do pistão (kPa).
        camara_kpa: f64,
        /// O disco de rutura já rebentou.
        rompida: bool,
    },
    /// Passagem em que o óleo arrefece ou aquece até uma temperatura.
    Permutador {
        id: u32,
        entrada: u32,
        saida: u32,
        /// Em bar·min²/l².
        resistencia: f64,
        /// Em graus Celsius.
        temperatura: f64,
        aquece: bool,
    },
    Direcional {
        id: u32,
        valvula: Valvula,
        portas: Vec<Porta>,
        /// A de cada passagem (bar·min²/l²).
        resistencia: f64,
        /// O que leva a válvula de uma posição a outra. Sem ele, muda-a quem estiver de fora.
        carretel: Option<Box<Carretel>>,
    },
    /// Uma válvula que abre aos poucos. As arestas do carretel vão entre estas vias.
    Proporcional {
        id: u32,
        vias: Vec<u32>,
        carretel: Box<CarretelContinuo>,
    },
    /// Reguladora de caudal entre `a` e `b`; com `retorno_livre`, só regula de `a` para `b`.
    Reguladora {
        id: u32,
        a: u32,
        b: u32,
        caudal: Caudal,
        retorno_livre: bool,
    },
    /// Um cilindro, um rotativo de dois batentes ou dois cilindros presos pela haste.
    Atuador {
        id: u32,
        /// O nó de cada câmara. Uma sem nó não tem óleo.
        vias: Vec<Option<u32>>,
        /// O nó de dentro das que têm um amortecimento entre a via e a câmara.
        camaras: Vec<Option<u32>>,
        atuador: Box<AtuadorOleo>,
        pistao: PistaoOleo,
    },
    Pressostato {
        id: u32,
        no: u32,
        /// A pressão que o fecha (kPa), que pode ser um vácuo.
        ajuste_kpa: f64,
        /// Quanto a pressão tem de descer daí para ele abrir.
        histerese_kpa: f64,
        fechado: bool,
    },
    /// Acumulador de gás: guarda óleo enquanto a pressão sobe e devolve-o quando ela desce.
    Acumulador {
        id: u32,
        no: u32,
        volume_cm3: u32,
        precarga_kpa: u32,
        /// O expoente politrópico do gás: 1 se tem tempo de arrefecer, 1,4 se não tem.
        expoente: f64,
        /// Óleo guardado, em mm³.
        oleo_mm3: f64,
    },
    /// Uma válvula que as pressões abrem e fecham: retenções pilotadas, contrabalanço,
    /// sequência, redutoras, compensadores, divisores.
    Passagens {
        id: u32,
        passagens: Vec<PassagemOleo>,
    },
}

/// Fração do volume do acumulador ocupada por óleo.
pub fn enchimento(volume_cm3: u32, oleo_mm3: f64) -> f64 {
    oleo_mm3 / (f64::from(volume_cm3.max(1)) * 1000.0)
}

impl PecaOleo {
    pub fn id(&self) -> u32 {
        match self {
            Self::Reservatorio { id, .. }
            | Self::Bomba { id, .. }
            | Self::Fuga { id, .. }
            | Self::Rotativa { id, .. }
            | Self::BombaDeAr { id, .. }
            | Self::Permutador { id, .. }
            | Self::Direcional { id, .. }
            | Self::Proporcional { id, .. }
            | Self::Reguladora { id, .. }
            | Self::Atuador { id, .. }
            | Self::Pressostato { id, .. }
            | Self::Acumulador { id, .. }
            | Self::Passagens { id, .. } => *id,
        }
    }

    /// Nós de tubo a que a peça está ligada.
    pub fn nos(&self) -> Vec<u32> {
        match self {
            Self::Reservatorio { no, .. }
            | Self::Pressostato { no, .. }
            | Self::Acumulador { no, .. } => vec![*no],
            Self::Atuador { vias, camaras, .. } => {
                vias.iter().chain(camaras).copied().flatten().collect()
            }
            Self::Bomba {
                succao,
                pressao,
                regulacao,
                ..
            } => {
                let comandos = regulacao.iter().flat_map(|r| &r.comandos);
                let pilotos = comandos.flat_map(|c| c.pesos.iter().map(|p| p.0));
                [*succao, *pressao].into_iter().chain(pilotos).collect()
            }
            Self::BombaDeAr {
                succao, pressao, ..
            } => vec![*succao, *pressao],
            Self::Fuga { de, para, .. } => vec![*de, *para],
            Self::Rotativa {
                lados, acoplada, ..
            } => (lados.iter().copied())
                .chain(acoplada.iter().flat_map(|a| a.0))
                .collect(),
            Self::Permutador { entrada, saida, .. } => vec![*entrada, *saida],
            Self::Direcional {
                portas, carretel, ..
            } => (portas.iter().map(|p| p.no))
                .chain(carretel.iter().flat_map(|c| c.pilotos()))
                .collect(),
            Self::Passagens { passagens, .. } => (passagens.iter())
                .flat_map(|p| {
                    let pilotos = p.comando.iter().flat_map(|c| c.pesos.iter().map(|p| p.0));
                    [p.de, p.para].into_iter().chain(pilotos)
                })
                .collect(),
            Self::Proporcional { vias, .. } => vias.clone(),
            Self::Reguladora { a, b, .. } => vec![*a, *b],
        }
    }
}
