//! O cálculo de um circuito, passo a passo: o ar, o óleo e o que os comanda.
//!
//! Os dois meios partilham os nós e os tubos, mas nunca se misturam: as peças de óleo vivem em
//! [`MotorFluidos::oleo`] e são calculadas em [`crate::oleo`]; um troço ligado a peças dos dois
//! meios fica sem pressão e é assinalado em [`MotorFluidos::nos_misturados`].
//!
//! Sem interface e sem o solver elétrico do RustSimu. Cada tubo é um nó com
//! [`NoFluido`]. Válvulas direcionais ligam pares de vias; `PVS1`/`PVS3` são
//! lógica de pressão (OU/E). Cilindro: curso binário.
//!
//! O bool `energizado` (A1–A2) entra de fora; o pressostato só exporta
//! `contato_fechado`. Este módulo **não** propaga `L1`/`N`.

mod ar;
mod atuadores;
mod comandos;
mod valvulas;

use std::collections::{BTreeMap, BTreeSet};

use crate::contrato::{CursoCilindro, EstadoPistao, NoFluido, Valvula};
use crate::oleo::{self, PecaOleo};

pub use valvulas::{valvula_3_2_nc, valvula_5_2, valvula_5_3, Centro53};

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

/// Comando elétrico externo (bool vindo do solver elétrico no merge).
///
/// A válvula **não** é uma bobina: só consome o estado A1–A2.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum ComandoEletrico {
    #[default]
    Nenhum,
    /// `PVWE*` monoestável: energizado → Acionado; senão mola → Repouso.
    Monoestavel { energizado: bool },
    /// `PVWE3` / `PVWP4` impulso: borda false→true alterna e retém.
    Impulso { energizado: bool, anterior: bool },
}

/// Dispositivo pneumático no circuito.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Dispositivo {
    /// Injeta [`NoFluido::Suprimento`] no nó.
    Fonte { id: u32, no: u32 },
    /// Marca o nó como atmosfera ([`NoFluido::Escape`]).
    Escape { id: u32, no: u32 },
    /// Direcional: tabela de vias do [`Valvula`].
    Direcional {
        id: u32,
        valvula: Valvula,
        portas: Vec<Porta>,
        comando: ComandoEletrico,
    },
    /// `PVS1` — saída = OU das entradas.
    Alternancia { id: u32, a: u32, b: u32, saida: u32 },
    /// `PVS3` — saída = E das entradas.
    DuasPressoes { id: u32, a: u32, b: u32, saida: u32 },
    /// Cilindro dupla ação: câmaras avanço/retorno + pistão contínuo.
    CilindroDuplo {
        id: u32,
        avanco: u32,
        retorno: u32,
        pistao: EstadoPistao,
    },
    /// Cilindro simples ação: câmara + mola de retorno + pistão contínuo.
    CilindroSimples {
        id: u32,
        camara: u32,
        pistao: EstadoPistao,
    },
    /// Fim de curso: ativo só no curso associado; comuta a 3/2 embutida.
    FimDeCurso {
        id: u32,
        cilindro: u32,
        ativo_em: CursoCilindro,
        ativo: bool,
        valvula: Valvula,
        portas: Vec<Porta>,
    },

    /// Retenção: passa suprimento só entrada→saída.
    Retencao { id: u32, entrada: u32, saida: u32 },
    /// `PVS4` — estrangulamento: regula de `a` para `b`; com `retorno_livre`, de `b` para `a` não.
    Estrangulamento {
        id: u32,
        a: u32,
        b: u32,
        /// Abertura em percentagem (1 a 100).
        abertura: u8,
        retorno_livre: bool,
    },
    /// `PVG2`/`PVG3` — temporizador 3/2 (NF=false abre após atraso; NA=true fecha após).
    Temporizador {
        id: u32,
        valvula: Valvula,
        portas: Vec<Porta>,
        /// true = NA (PVG3); false = NF (PVG2).
        normalmente_aberto: bool,
        atraso_ms: u32,
        acumulado_ms: u32,
        sinal: u32,
    },
    /// Bomba de vácuo independente, sem alimentação pneumática.
    BombaVacuo { id: u32, no: u32 },
    /// `PAV1` — o jato de ar de 1 para 3 aspira pela via 2.
    Ejetor {
        id: u32,
        alimentacao: u32,
        succao: u32,
        escape: u32,
    },
    /// `PAR2` — conduta 1↔2. Gira com alimentação de um lado e descarga pelo outro.
    MotorPneumatico {
        id: u32,
        a: u32,
        b: u32,
        girando: bool,
    },

    /// `PSW1` / `PEW`: suprimento no nó de ar fecha o contato elétrico de saída.
    Pressostato {
        id: u32,
        no_ar: u32,
        contato_fechado: bool,
    },
}

/// Comando por pressão de uma direcional de ar.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Piloto {
    /// `id` da [`Dispositivo::Direcional`].
    pub valvula: u32,
    /// Via 12/14: leva o carretel a [`EstadoCarretel::Acionado`].
    pub aciona: u32,
    /// Via de retorno; sem ela volta por mola.
    pub retorna: Option<u32>,
}

/// Meio que circula num nó de tubo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Meio {
    Ar,
    Oleo,
}

/// Circuito de fluidos e estado dos nós.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MotorFluidos {
    pub nos: BTreeMap<u32, NoFluido>,
    /// Pressão manométrica em cada nó em kPa (`600` = `0.60 MPa`, `0` = `0.00 MPa`).
    pub nos_pressao_kpa: BTreeMap<u32, u32>,
    /// Configuração de pressão (`kPa`) e vazão (`l/min`) por `id` de `Dispositivo::Fonte`.
    pub fontes_config: BTreeMap<u32, (u32, u32)>,
    pub dispositivos: Vec<Dispositivo>,
    pub tubos: Vec<(u32, u32)>,
    /// Comandos por pressão das direcionais.
    pub pilotos: Vec<Piloto>,
    /// Peças do circuito de óleo.
    pub oleo: Vec<PecaOleo>,
    /// Nós de troços só com óleo.
    pub nos_oleo: BTreeSet<u32>,
    /// Nós de troços só com peças de ar.
    pub nos_ar: BTreeSet<u32>,
    /// Nós de troços ligados por engano a peças de ar e de óleo.
    pub nos_misturados: BTreeSet<u32>,
    /// Última pressão (kPa) de cada nó. Um troço que fica fechado conserva-a.
    pub retida: BTreeMap<u32, u32>,
    /// Nós ligados à sucção de uma bomba ou de um ejetor ativo, sem passagem para a atmosfera
    /// nem para uma fonte de ar comprimido.
    pub nos_vacuo: BTreeSet<u32>,
}

impl Dispositivo {
    /// Nós de tubo a que o dispositivo está ligado.
    fn nos(&self) -> Vec<u32> {
        match self {
            Self::Fonte { no, .. } | Self::Escape { no, .. } | Self::BombaVacuo { no, .. } => {
                vec![*no]
            }
            Self::Ejetor {
                alimentacao,
                succao,
                escape,
                ..
            } => vec![*alimentacao, *succao, *escape],
            Self::Direcional { portas, .. }
            | Self::FimDeCurso { portas, .. }
            | Self::Temporizador { portas, .. } => portas.iter().map(|p| p.no).collect(),
            Self::Alternancia { a, b, saida, .. } | Self::DuasPressoes { a, b, saida, .. } => {
                vec![*a, *b, *saida]
            }
            Self::CilindroDuplo {
                avanco, retorno, ..
            } => vec![*avanco, *retorno],
            Self::CilindroSimples { camara, .. } => vec![*camara],
            Self::Retencao { entrada, saida, .. } => vec![*entrada, *saida],
            Self::Estrangulamento { a, b, .. } => vec![*a, *b],
            Self::MotorPneumatico { a, b, .. } => vec![*a, *b],
            Self::Pressostato { no_ar, .. } => vec![*no_ar],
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

    /// Define a pressão operacional (`kPa`, ex: `600` = `0.60 MPa`) e vazão máxima (`l/min`) de uma fonte.
    pub fn set_fonte_config(&mut self, id: u32, pressao_kpa: u32, vazao_lpm: u32) {
        self.fontes_config
            .insert(id, (pressao_kpa.min(2000), vazao_lpm.min(5000)));
    }

    /// Retorna `(pressao_kpa, vazao_lpm)` configurados para a fonte `id` (padrão: `600 kPa`, `1000 l/min`).
    pub fn fonte_config(&self, id: u32) -> (u32, u32) {
        self.fontes_config
            .get(&id)
            .copied()
            .unwrap_or((PRESSAO_PADRAO_KPA, VAZAO_PADRAO_LPM))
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

    /// Vazão máxima efetiva do circuito em `l/min` (padrão `1000 l/min`).
    pub fn vazao_efetiva_lpm(&self) -> u32 {
        let mut tem_fonte = false;
        let mut max_q = 0u32;
        for d in &self.dispositivos {
            if let Dispositivo::Fonte { id, .. } = d {
                tem_fonte = true;
                let (_, q) = self.fonte_config(*id);
                max_q = max_q.max(q);
            }
        }
        if tem_fonte {
            max_q
        } else {
            VAZAO_PADRAO_LPM
        }
    }

    pub fn pistao(&self, id: u32) -> Option<EstadoPistao> {
        self.dispositivos
            .iter()
            .find_map(|d| match d {
                Dispositivo::CilindroDuplo { id: i, pistao, .. } if *i == id => Some(*pistao),
                Dispositivo::CilindroSimples { id: i, pistao, .. } if *i == id => Some(*pistao),
                _ => None,
            })
            .or_else(|| {
                self.peca_oleo(id).and_then(|p| match p {
                    PecaOleo::CilindroDuplo { pistao, .. }
                    | PecaOleo::CilindroSimples { pistao, .. } => Some(pistao.estado()),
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

    pub fn fim_de_curso_ativo(&self, id: u32) -> Option<bool> {
        self.dispositivos.iter().find_map(|d| match d {
            Dispositivo::FimDeCurso { id: i, ativo, .. } if *i == id => Some(*ativo),
            _ => None,
        })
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

    /// Indicação de movimento do motor pneumático (`PAR2`).
    pub fn motor_girando(&self, id: u32) -> Option<bool> {
        self.dispositivos.iter().find_map(|d| match d {
            Dispositivo::MotorPneumatico { id: i, girando, .. } if *i == id => Some(*girando),
            _ => None,
        })
    }

    /// Define o bool A1–A2 de uma direcional com comando elétrico.
    ///
    /// Retorna `false` se o id não for direcional elétrica.
    pub fn set_energizado(&mut self, id: u32, energizado: bool) -> bool {
        for d in &mut self.dispositivos {
            if let Dispositivo::Direcional { id: i, comando, .. } = d {
                if *i != id {
                    continue;
                }
                match comando {
                    ComandoEletrico::Monoestavel { energizado: e } => {
                        *e = energizado;
                        return true;
                    }
                    ComandoEletrico::Impulso { energizado: e, .. } => {
                        *e = energizado;
                        return true;
                    }
                    ComandoEletrico::Nenhum => return false,
                }
            }
        }
        false
    }

    /// Passo com integração contínua do pistão (`dt` em segundos).
    pub fn passo_dt(&mut self, dt: f32) {
        self.separa_meios();
        self.aplica_comando_eletrico();
        self.atualiza_temporizadores(dt.max(0.0));
        self.sincroniza_fins_de_curso();
        self.propaga_com_pilotos();
        self.atualiza_cilindros(dt.max(0.0));
        self.sincroniza_fins_de_curso();
        self.propaga_com_pilotos();
        self.atualiza_pressostatos();
        self.atualiza_motores();
        self.passo_oleo(dt.max(0.0));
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

    fn passo_oleo(&mut self, dt: f32) {
        if self.oleo.is_empty() {
            return;
        }
        let estados = oleo::passo(
            &mut self.oleo,
            &self.tubos,
            &self.nos_misturados,
            &self.retida,
            f64::from(dt),
        );
        for &n in &self.nos_oleo {
            let (estado, kpa) = estados
                .get(&n)
                .map_or((NoFluido::SemPressao, 0), |e| (e.estado, e.pressao_kpa));
            self.nos.insert(n, estado);
            self.nos_pressao_kpa.insert(n, kpa);
            if estado == NoFluido::Suprimento && kpa > 0 {
                self.retida.insert(n, kpa);
            } else {
                self.retida.remove(&n);
            }
        }
    }
}
