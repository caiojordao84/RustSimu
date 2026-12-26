//! Circuito de óleo: caudal, pressão e retorno ao reservatório.
//!
//! No ar basta saber se um nó tem pressão. No óleo a velocidade vem do **caudal** e a pressão
//! aparece como resposta à carga, por isso este módulo calcula:
//!
//! 1. por onde o óleo pode passar (tubos, válvulas, retenções e reguladoras com limite de caudal);
//! 2. quanto chega a cada nó a partir da bomba e quanto escoa para o reservatório;
//! 3. o movimento dos atuadores, que só andam com alimentação **e** retorno livres;
//! 4. a pressão: a da carga enquanto tudo é consumido, a da limitadora quando sobra caudal.
//!
//! As bombas e os acumuladores que chegam a um mesmo ramo trabalham em conjunto: somam caudais, e
//! quando sobra óleo descarrega primeiro a limitadora de ajuste mais baixo.
//!
//! Modelo quase-estático: o óleo não é compressível. Um ramo que fica fechado conserva a pressão
//! que tinha, exceto do lado de uma bomba parada, que a perde pelas folgas internas.

mod consumo;
mod grupos;
mod passagens;
mod pressao;
mod valvulas;

use std::collections::{BTreeMap, BTreeSet};

use grupos::{agrupa, fontes, Grupo};
use passagens::{caudal_maximo, passagens};
use pressao::{camaras_fechadas, conserva_pressao, nos_soltos, Zonas};

use crate::contrato::{EstadoPistao, NoFluido, Valvula};
use crate::motor::Porta;

pub use valvulas::{valvula_4_2, valvula_4_3, Centro43};

/// Caudal em centésimos de l/min.
pub type Caudal = u32;

const LIVRE: f64 = f64::INFINITY;
const EPS: f64 = 1e-6;
/// Pressão para vencer o atrito no recuo de um cilindro de duplo efeito.
const ATRITO_KPA: u32 = 500;
/// Caudal de retorno imposto pela mola de um cilindro de simples efeito (cl/min).
const CAUDAL_MOLA: f64 = 1000.0;
/// O pressostato abre abaixo desta fração do ajuste.
const HISTERESE_PRESSOSTATO: f64 = 0.85;

/// Caudal máximo que um acumulador entrega (cl/min).
const CAUDAL_ACUMULADOR: f64 = 3000.0;
/// Parte do volume do acumulador que o óleo pode ocupar.
const ENCHIMENTO_MAXIMO: f64 = 0.95;
const ATMOSFERA_KPA: f64 = 100.0;

/// Dimensões e carga de um cilindro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DadosCilindro {
    pub embolo_mm: u32,
    pub haste_mm: u32,
    pub curso_mm: u32,
    /// Pressão no êmbolo necessária para avançar contra a carga.
    pub carga_kpa: u32,
}

impl Default for DadosCilindro {
    fn default() -> Self {
        Self {
            embolo_mm: 40,
            haste_mm: 25,
            curso_mm: 200,
            carga_kpa: 3000,
        }
    }
}

impl DadosCilindro {
    fn area_cm2(mm: u32) -> f64 {
        let cm = f64::from(mm.max(1)) / 10.0;
        std::f64::consts::PI * cm * cm / 4.0
    }

    fn area_embolo(&self) -> f64 {
        Self::area_cm2(self.embolo_mm)
    }

    fn area_haste(&self) -> f64 {
        Self::area_cm2(self.haste_mm.min(self.embolo_mm.saturating_sub(1)))
    }

    fn area_anular(&self) -> f64 {
        self.area_embolo() - self.area_haste()
    }
}

/// Posição do êmbolo em milionésimos do curso, para que caudais muito pequenos não se percam no
/// arredondamento de cada passo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct PistaoOleo {
    pub pos_ppm: u32,
    pub vel_ppm_s: i32,
}

impl PistaoOleo {
    pub fn avancado() -> Self {
        Self {
            pos_ppm: 1_000_000,
            vel_ppm_s: 0,
        }
    }

    pub fn estado(self) -> EstadoPistao {
        EstadoPistao {
            pos_pm: (self.pos_ppm / 1000) as u16,
            vel_pm_s: self.vel_ppm_s / 1000,
            resto_ppm: (self.pos_ppm % 1000) as i32,
        }
    }

    fn move_se(&mut self, vel_ppm_s: f64, dt: f64) {
        let pos = (f64::from(self.pos_ppm) + vel_ppm_s * dt).clamp(0.0, 1_000_000.0);
        self.pos_ppm = pos.round() as u32;
        self.vel_ppm_s = vel_ppm_s.round() as i32;
    }
}

/// Peça do circuito de óleo, ligada a nós de tubo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PecaOleo {
    Reservatorio {
        id: u32,
        no: u32,
    },
    /// Bomba de caudal constante. Só debita se a sucção chegar a um reservatório.
    Bomba {
        id: u32,
        succao: u32,
        pressao: u32,
        caudal: Caudal,
        /// Pressão a que a bomba seria levada sem limitadora.
        maxima_kpa: u32,
        ligada: bool,
        /// Há caudal sem para onde ir e nenhuma limitadora no caminho.
        sobrepressao: bool,
    },
    /// Limitadora de pressão: descarrega para o reservatório o caudal que sobra.
    Limitadora {
        id: u32,
        p: u32,
        t: u32,
        ajuste_kpa: u32,
        aberta: bool,
    },
    Direcional {
        id: u32,
        valvula: Valvula,
        portas: Vec<Porta>,
    },
    Retencao {
        id: u32,
        entrada: u32,
        saida: u32,
    },
    /// Reguladora de caudal entre `a` e `b`; com `retorno_livre`, só regula de `a` para `b`.
    Reguladora {
        id: u32,
        a: u32,
        b: u32,
        caudal: Caudal,
        retorno_livre: bool,
    },
    CilindroDuplo {
        id: u32,
        a: u32,
        b: u32,
        dados: DadosCilindro,
        pistao: PistaoOleo,
    },
    CilindroSimples {
        id: u32,
        a: u32,
        dados: DadosCilindro,
        pistao: PistaoOleo,
    },
    Motor {
        id: u32,
        a: u32,
        b: u32,
        cilindrada_cm3: u32,
        carga_kpa: u32,
        /// `1` de A para B, `-1` de B para A, `0` parado.
        sentido: i8,
        rpm: u32,
    },
    Pressostato {
        id: u32,
        no: u32,
        ajuste_kpa: u32,
        fechado: bool,
    },
    /// Acumulador de gás: guarda óleo enquanto a pressão sobe e devolve-o quando ela desce.
    Acumulador {
        id: u32,
        no: u32,
        volume_cm3: u32,
        precarga_kpa: u32,
        /// Óleo guardado, em mm³.
        oleo_mm3: u64,
    },
}

/// Pressão (kPa) de um acumulador pelo óleo que tem dentro, a temperatura constante.
pub fn pressao_acumulador(volume_cm3: u32, precarga_kpa: u32, oleo_mm3: u64) -> f64 {
    let ocupado = enchimento(volume_cm3, oleo_mm3).min(ENCHIMENTO_MAXIMO);
    (f64::from(precarga_kpa) + ATMOSFERA_KPA) / (1.0 - ocupado) - ATMOSFERA_KPA
}

/// Óleo (mm³) que um acumulador tem dentro quando está a `kpa`.
fn oleo_a_pressao(volume_cm3: u32, precarga_kpa: u32, kpa: f64) -> u64 {
    let gas = (f64::from(precarga_kpa) + ATMOSFERA_KPA) / (kpa + ATMOSFERA_KPA);
    (f64::from(volume_cm3) * 1000.0 * (1.0 - gas).clamp(0.0, ENCHIMENTO_MAXIMO)).round() as u64
}

/// Fração do volume do acumulador ocupada por óleo.
pub fn enchimento(volume_cm3: u32, oleo_mm3: u64) -> f64 {
    oleo_mm3 as f64 / (f64::from(volume_cm3.max(1)) * 1000.0)
}

impl PecaOleo {
    pub fn id(&self) -> u32 {
        match self {
            Self::Reservatorio { id, .. }
            | Self::Bomba { id, .. }
            | Self::Limitadora { id, .. }
            | Self::Direcional { id, .. }
            | Self::Retencao { id, .. }
            | Self::Reguladora { id, .. }
            | Self::CilindroDuplo { id, .. }
            | Self::CilindroSimples { id, .. }
            | Self::Motor { id, .. }
            | Self::Pressostato { id, .. }
            | Self::Acumulador { id, .. } => *id,
        }
    }

    /// Nós de tubo a que a peça está ligada.
    pub fn nos(&self) -> Vec<u32> {
        match self {
            Self::Reservatorio { no, .. }
            | Self::Pressostato { no, .. }
            | Self::Acumulador { no, .. } => vec![*no],
            Self::CilindroSimples { a, .. } => vec![*a],
            Self::Bomba {
                succao, pressao, ..
            } => vec![*succao, *pressao],
            Self::Limitadora { p, t, .. } => vec![*p, *t],
            Self::Direcional { portas, .. } => portas.iter().map(|p| p.no).collect(),
            Self::Retencao { entrada, saida, .. } => vec![*entrada, *saida],
            Self::Reguladora { a, b, .. }
            | Self::CilindroDuplo { a, b, .. }
            | Self::Motor { a, b, .. } => vec![*a, *b],
        }
    }
}

/// Estado de um nó de óleo depois do cálculo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NoOleo {
    pub estado: NoFluido,
    pub pressao_kpa: u32,
}

/// Avança o circuito `dt` segundos e devolve o estado de cada nó alcançado.
///
/// Nós em `excluidos` (mistura de ar e óleo) não conduzem. `retida` é a pressão de cada nó no
/// passo anterior, que os ramos fechados conservam.
pub(crate) fn passo(
    pecas: &mut [PecaOleo],
    tubos: &[(u32, u32)],
    excluidos: &BTreeSet<u32>,
    retida: &BTreeMap<u32, u32>,
    dt: f64,
) -> BTreeMap<u32, NoOleo> {
    let reservatorios: BTreeSet<u32> = pecas
        .iter()
        .filter_map(|p| match p {
            PecaOleo::Reservatorio { no, .. } if !excluidos.contains(no) => Some(*no),
            _ => None,
        })
        .collect();
    let passagens = passagens(pecas, tubos, excluidos, &reservatorios);
    let origens: Vec<u32> = reservatorios.iter().copied().collect();
    let escoa = caudal_maximo(&origens, &passagens.entradas, &BTreeSet::new());

    let mut zonas: Zonas = escoa
        .keys()
        .map(|&n| {
            (
                n,
                NoOleo {
                    estado: NoFluido::Escape,
                    pressao_kpa: 0,
                },
            )
        })
        .collect();

    for p in pecas.iter_mut() {
        match p {
            PecaOleo::Bomba { sobrepressao, .. } => *sobrepressao = false,
            PecaOleo::Limitadora { aberta, .. } => *aberta = false,
            PecaOleo::CilindroDuplo { pistao, .. } | PecaOleo::CilindroSimples { pistao, .. } => {
                pistao.vel_ppm_s = 0
            }
            PecaOleo::Motor { sentido, rpm, .. } => {
                *sentido = 0;
                *rpm = 0;
            }
            _ => {}
        }
    }

    let fontes = fontes(pecas, &passagens, &escoa, &reservatorios, excluidos);
    let mut alimentadas = BTreeSet::new();
    for grupo in agrupa(&fontes, &escoa) {
        let grupo = Grupo {
            fontes: &grupo,
            passagens: &passagens,
            escoa: &escoa,
            reservatorios: &reservatorios,
            dt,
        };
        alimentadas.extend(grupo.passo(pecas, &mut zonas));
    }
    let soltos = nos_soltos(pecas, tubos);
    camaras_fechadas(pecas, &passagens, &escoa, &soltos, &mut zonas);
    conserva_pressao(
        pecas,
        &passagens,
        &escoa,
        &reservatorios,
        &alimentadas,
        retida,
        &mut zonas,
    );

    let mut nos = zonas.clone();
    for (&n, z) in &passagens.zona {
        if let Some(&estado) = zonas.get(z) {
            nos.insert(n, estado);
        }
    }

    for p in pecas.iter_mut() {
        match p {
            // A mola devolve o óleo da câmara ao reservatório.
            PecaOleo::CilindroSimples {
                a, dados, pistao, ..
            } if pistao.pos_ppm > 0 && nos.get(a).is_some_and(|n| n.estado == NoFluido::Escape) => {
                let q = escoa[&passagens.zona(*a)].min(CAUDAL_MOLA);
                let volume = dados.area_embolo() * f64::from(dados.curso_mm.max(1)) / 10.0;
                pistao.move_se(-fracao_ppm_s(q, volume), dt);
            }
            // Aberto ao reservatório e sem quem o alimente, esvazia-se.
            PecaOleo::Acumulador { no, oleo_mm3, .. } => {
                let zona = passagens.zona(*no);
                if let Some(q) = escoa.get(&zona).filter(|_| !alimentadas.contains(&zona)) {
                    let sai = mm3(q.min(CAUDAL_ACUMULADOR), dt);
                    *oleo_mm3 = oleo_mm3.saturating_sub(sai);
                }
            }
            PecaOleo::Pressostato {
                no,
                ajuste_kpa,
                fechado,
                ..
            } => {
                let kpa = nos.get(no).map_or(0, |n| n.pressao_kpa);
                let limiar = if *fechado {
                    (f64::from(*ajuste_kpa) * HISTERESE_PRESSOSTATO).round() as u32
                } else {
                    *ajuste_kpa
                };
                *fechado = kpa > 0 && kpa >= limiar;
            }
            _ => {}
        }
    }
    nos
}

/// Volume (mm³) que passa em `dt` segundos a um caudal em cl/min.
fn mm3(caudal: f64, dt: f64) -> u64 {
    (caudal * 10_000.0 / 60.0 * dt).round() as u64
}

/// Caudal (cl/min) num volume (cm³) → milionésimos do curso por segundo.
fn fracao_ppm_s(caudal: f64, volume_cm3: f64) -> f64 {
    caudal * 10.0 / 60.0 / volume_cm3 * 1_000_000.0
}
