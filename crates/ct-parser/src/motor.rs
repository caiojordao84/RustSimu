//! Motor de fluidos didático: ar (P3) com acoplamento eletropneumático (P4) e óleo.
//!
//! Os dois meios partilham os nós e os tubos, mas nunca se misturam: as peças de óleo vivem em
//! [`MotorFluidos::oleo`] e são calculadas em [`crate::oleo`]; um troço ligado a peças dos dois
//! meios fica sem pressão e é assinalado em [`MotorFluidos::nos_misturados`].
//!
//! Sem Iced e sem o solver elétrico do RustSimu. Cada tubo é um nó com
//! [`NoFluido`]. Válvulas direcionais ligam pares de vias; `PVS1`/`PVS3` são
//! lógica de pressão (OU/E). Cilindro: curso binário.
//!
//! P4: o bool `energizado` (A1–A2) entra de fora; o pressostato só exporta
//! `contato_fechado`. Este módulo **não** propaga `L1`/`N`.

use crate::contrato::{
    Acionamento, CursoCilindro, EstadoCarretel, EstadoPistao, NoFluido, ParVias, Valvula,
};
use crate::oleo::{self, PecaOleo};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Cursos por segundo à pressão e à vazão nominais (0,6 MPa e 1000 l/min), sem estrangulamentos.
const V_NOMINAL_CURSO_S: f32 = 1.0;
/// Parte da força que sobra a favor do avanço com as duas câmaras à mesma pressão (área da haste).
const FORCA_DIFERENCIAL: f32 = 0.15;
/// Amortecimento de 1ª ordem (1/s).
const AMORTECIMENTO: f32 = 25.0;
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

/// Abertura do caminho de cada câmara até uma fonte e até à atmosfera (`0` fechado, `1` livre).
#[derive(Default)]
struct Aberturas {
    alimentacao: BTreeMap<u32, f32>,
    escape: BTreeMap<u32, f32>,
    /// Ver [`MotorFluidos::nos_ligados`]; um borne solto está aberto à atmosfera.
    ligados: BTreeSet<u32>,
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

    /// Pressão efetiva no nó `id` em `MPa` (`0.60` no padrão FluidSIM, `0.00` em escape/sem pressão).
    pub fn pressao_mpa(&self, id: u32) -> f32 {
        self.pressao_kpa(id) as f32 / 1000.0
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

    /// Meio que circula no nó; `None` se não estiver ligado a nenhuma peça ou houver mistura.
    pub fn meio(&self, no: u32) -> Option<Meio> {
        if self.nos_misturados.contains(&no) {
            None
        } else if self.nos_oleo.contains(&no) {
            Some(Meio::Oleo)
        } else {
            (self.no(no) != NoFluido::SemPressao).then_some(Meio::Ar)
        }
    }

    /// Curso binário derivado dos limiares de [`EstadoPistao`].
    pub fn curso_cilindro(&self, id: u32) -> Option<CursoCilindro> {
        self.pistao(id).map(|p| p.curso())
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

    /// Um passo com `dt` grande (≈1 s): completa o curso sob força típica (compat P3–P6).
    pub fn passo(&mut self) {
        self.passo_dt(1.0);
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

    fn aplica_comando_eletrico(&mut self) {
        for d in &mut self.dispositivos {
            if let Dispositivo::Direcional {
                valvula, comando, ..
            } = d
            {
                match comando {
                    ComandoEletrico::Nenhum => {}
                    ComandoEletrico::Monoestavel { energizado } => {
                        valvula.estado = if *energizado {
                            EstadoCarretel::Acionado
                        } else {
                            EstadoCarretel::Repouso
                        };
                    }
                    ComandoEletrico::Impulso {
                        energizado,
                        anterior,
                    } => {
                        if *energizado && !*anterior {
                            valvula.estado = match valvula.estado {
                                EstadoCarretel::Repouso
                                | EstadoCarretel::Centro
                                | EstadoCarretel::Quarta => EstadoCarretel::Acionado,
                                EstadoCarretel::Acionado => EstadoCarretel::Repouso,
                            };
                        }
                        *anterior = *energizado;
                    }
                }
            }
        }
    }

    fn atualiza_pressostatos(&mut self) {
        let nos = self.nos.clone();
        for d in &mut self.dispositivos {
            if let Dispositivo::Pressostato {
                no_ar,
                contato_fechado,
                ..
            } = d
            {
                let ar = nos.get(no_ar).copied().unwrap_or(NoFluido::SemPressao);
                *contato_fechado = ar == NoFluido::Suprimento;
            }
        }
    }

    fn sincroniza_fins_de_curso(&mut self) {
        let pistoes: BTreeMap<u32, EstadoPistao> = self
            .dispositivos
            .iter()
            .filter_map(|d| match d {
                Dispositivo::CilindroDuplo { id, pistao, .. }
                | Dispositivo::CilindroSimples { id, pistao, .. } => Some((*id, *pistao)),
                _ => None,
            })
            .collect();

        for d in &mut self.dispositivos {
            if let Dispositivo::FimDeCurso {
                cilindro,
                ativo_em,
                ativo,
                valvula,
                ..
            } = d
            {
                let no_fim = pistoes.get(cilindro).is_some_and(|p| match *ativo_em {
                    CursoCilindro::Avancado => p.no_avancado(),
                    CursoCilindro::Recolhido => p.no_recolhido(),
                });
                *ativo = no_fim;
                valvula.estado = if no_fim {
                    EstadoCarretel::Acionado
                } else {
                    EstadoCarretel::Repouso
                };
            }
        }
    }

    /// Propaga o ar e comuta as válvulas pilotadas até deixarem de mudar (cadeias curtas).
    fn propaga_com_pilotos(&mut self) {
        self.propaga_ar();
        for _ in 0..8 {
            if !self.aplica_pilotos() {
                break;
            }
            self.propaga_ar();
        }
    }

    fn aplica_pilotos(&mut self) -> bool {
        let mut mudou = false;
        for p in &self.pilotos {
            let sob_pressao = |no: u32| self.nos.get(&no) == Some(&NoFluido::Suprimento);
            let novo = match (sob_pressao(p.aciona), p.retorna.map(sob_pressao)) {
                (true, None | Some(false)) => EstadoCarretel::Acionado,
                (false, None | Some(true)) => EstadoCarretel::Repouso,
                // Biestável sem sinal, ou com os dois: fica onde está.
                _ => continue,
            };
            for d in &mut self.dispositivos {
                if let Dispositivo::Direcional { id, valvula, .. } = d {
                    if *id == p.valvula && valvula.estado != novo {
                        valvula.estado = novo;
                        mudou = true;
                    }
                }
            }
        }
        mudou
    }

    fn propaga_ar(&mut self) {
        for no in self.nos.values_mut() {
            *no = NoFluido::SemPressao;
        }
        self.nos_pressao_kpa.clear();

        // 1) Injeções diretas.
        let mut fontes = Vec::new();
        let mut fontes_kpa = Vec::new();
        let mut escapes = Vec::new();
        let mut vacuo = Vec::new();
        let mut ejetores = Vec::new();
        let mut atmosfera = BTreeSet::new();
        for d in &self.dispositivos {
            match d {
                Dispositivo::BombaVacuo { no, .. } => {
                    escapes.push(*no);
                    vacuo.push(*no);
                }
                Dispositivo::Ejetor {
                    alimentacao,
                    succao,
                    escape,
                    ..
                } => {
                    // As duas vias descarregam por 3. Assim o bocal não retém pressão ao
                    // cortar o ar, e a pressão de 1 nunca se propaga para a sucção.
                    escapes.extend([*alimentacao, *succao, *escape]);
                    atmosfera.extend([*alimentacao, *escape]);
                    ejetores.push((*alimentacao, *succao, *escape));
                }
                Dispositivo::Escape { no, .. } => {
                    escapes.push(*no);
                    atmosfera.insert(*no);
                }
                Dispositivo::Fonte { id, no } => {
                    let (p_kpa, _) = self.fonte_config(*id);
                    if p_kpa > 0 {
                        fontes.push(*no);
                        fontes_kpa.push((*no, p_kpa));
                    }
                }
                _ => {}
            }
        }
        for &(n, p_kpa) in &fontes_kpa {
            self.garante_no(n);
            self.nos.insert(n, NoFluido::Suprimento);
            let cur = self.nos_pressao_kpa.entry(n).or_insert(0);
            *cur = (*cur).max(p_kpa);
        }
        for n in &escapes {
            self.garante_no(*n);
            // Escape só se ainda não for fonte no mesmo nó.
            if self.no(*n) != NoFluido::Suprimento {
                self.nos.insert(*n, NoFluido::Escape);
            }
        }

        // 2) Grafo: arestas pelas vias abertas das direcionais e fins de curso.
        let mut adj: BTreeMap<u32, BTreeSet<u32>> = BTreeMap::new();
        let liga = |a: u32, b: u32, adj: &mut BTreeMap<u32, BTreeSet<u32>>| {
            adj.entry(a).or_default().insert(b);
            adj.entry(b).or_default().insert(a);
        };

        for &(na, nb) in &self.tubos {
            liga(na, nb, &mut adj);
        }

        for d in &self.dispositivos {
            let (valvula, portas) = match d {
                Dispositivo::Direcional {
                    valvula, portas, ..
                }
                | Dispositivo::FimDeCurso {
                    valvula, portas, ..
                } => (valvula, portas),
                _ => continue,
            };
            let mapa: BTreeMap<&str, u32> =
                portas.iter().map(|p| (p.nome.as_str(), p.no)).collect();
            for par in valvula.pares_ligados() {
                if let (Some(&na), Some(&nb)) = (mapa.get(par.a.as_str()), mapa.get(par.b.as_str()))
                {
                    liga(na, nb, &mut adj);
                }
            }
        }

        // Temporizadores usam a mesma tabela 3/2 via `valvula`.
        for d in &self.dispositivos {
            if let Dispositivo::Temporizador {
                valvula, portas, ..
            } = d
            {
                let mapa: BTreeMap<&str, u32> =
                    portas.iter().map(|p| (p.nome.as_str(), p.no)).collect();
                for par in valvula.pares_ligados() {
                    if let (Some(&na), Some(&nb)) =
                        (mapa.get(par.a.as_str()), mapa.get(par.b.as_str()))
                    {
                        liga(na, nb, &mut adj);
                    }
                }
            }
        }

        for d in &self.dispositivos {
            if let Dispositivo::Estrangulamento { a, b, .. } = d {
                liga(*a, *b, &mut adj);
            }
        }

        // 3) Propagação BFS de suprimento e escape pelo grafo.
        self.propaga_rotulo(NoFluido::Suprimento, &fontes, &adj);
        self.propaga_pressao_kpa(&fontes_kpa, &adj);
        // Escape não sobrescreve suprimento.
        self.propaga_rotulo_fraco(NoFluido::Escape, &escapes, &adj);
        self.propaga_logica(&adj);
        if self.retem_pressao(&adj) {
            self.propaga_logica(&adj);
        }

        for n in &self.nos_misturados {
            self.nos.insert(*n, NoFluido::SemPressao);
            self.nos_pressao_kpa.remove(n);
        }
        // A alimentação pode chegar por uma retenção ou válvula lógica. Sem jato, a
        // sucção comunica com a atmosfera e desfaz o vácuo no troço.
        for (alimentacao, succao, escape) in ejetores {
            if self.no(alimentacao) == NoFluido::Suprimento && self.no(escape) == NoFluido::Escape {
                vacuo.push(succao);
            } else {
                atmosfera.insert(succao);
            }
        }
        self.marca_vacuo(&vacuo, &atmosfera, &adj);

        let do_ar: BTreeMap<u32, u32> = self
            .nos
            .iter()
            .filter(|(n, e)| **e == NoFluido::Suprimento && !self.nos_oleo.contains(n))
            .map(|(n, _)| (*n, self.pressao_kpa(*n)))
            .collect();
        self.retida.retain(|n, _| self.nos_oleo.contains(n));
        self.retida.extend(do_ar);
    }

    /// Troços em vácuo: o que a sucção alcança sem passar por uma fonte, desde que
    /// esse troço não tenha também uma saída para a atmosfera.
    fn marca_vacuo(
        &mut self,
        bombas: &[u32],
        atmosfera: &BTreeSet<u32>,
        adj: &BTreeMap<u32, BTreeSet<u32>>,
    ) {
        self.nos_vacuo.clear();
        for &bomba in bombas {
            if self.no(bomba) == NoFluido::Suprimento {
                continue;
            }
            let mut fila = VecDeque::from([bomba]);
            let mut troco = BTreeSet::from([bomba]);
            while let Some(n) = fila.pop_front() {
                for &v in adj.get(&n).into_iter().flatten() {
                    if self.no(v) != NoFluido::Suprimento && troco.insert(v) {
                        fila.push_back(v);
                    }
                }
            }
            if troco.is_disjoint(atmosfera) {
                self.nos_vacuo.extend(troco);
            }
        }
    }

    /// Motores, retenções e lógica `PVS1`/`PVS3`: itera até estabilizar (cadeias curtas).
    fn propaga_logica(&mut self, adj: &BTreeMap<u32, BTreeSet<u32>>) {
        for _ in 0..8 {
            let snapshot = self.nos.clone();
            let snap_kpa = self.nos_pressao_kpa.clone();
            let mut updates: Vec<(u32, NoFluido, u32)> = Vec::new();
            for d in &self.dispositivos {
                match d {
                    Dispositivo::MotorPneumatico { a, b, .. } => {
                        // O ar pode atravessar o motor, mas uma descarga ligada
                        // ao escape não pode receber a pressão da alimentação.
                        for (de, para) in [(*a, *b), (*b, *a)] {
                            let estado = self.no(de);
                            if estado != NoFluido::SemPressao
                                && self.no(para) == NoFluido::SemPressao
                            {
                                updates.push((para, estado, self.pressao_kpa(de)));
                            }
                        }
                    }
                    Dispositivo::Retencao { entrada, saida, .. } => {
                        let ve = snapshot
                            .get(entrada)
                            .copied()
                            .unwrap_or(NoFluido::SemPressao);
                        let pk = snap_kpa.get(entrada).copied().unwrap_or(PRESSAO_PADRAO_KPA);
                        // Unidirecional: só propaga suprimento para a frente.
                        // Sem pressão na entrada fica fechada, sem mexer no que houver à saída.
                        if ve == NoFluido::Suprimento {
                            updates.push((*saida, NoFluido::Suprimento, pk));
                        } else if ve == NoFluido::SemPressao
                            && snapshot.get(saida) == Some(&NoFluido::Escape)
                        {
                            updates.push((*entrada, NoFluido::Escape, 0));
                        }
                    }
                    Dispositivo::Alternancia { a, b, saida, .. } => {
                        let va = snapshot.get(a).copied().unwrap_or(NoFluido::SemPressao);
                        let vb = snapshot.get(b).copied().unwrap_or(NoFluido::SemPressao);
                        let pa = if va == NoFluido::Suprimento {
                            snap_kpa.get(a).copied().unwrap_or(PRESSAO_PADRAO_KPA)
                        } else {
                            0
                        };
                        let pb = if vb == NoFluido::Suprimento {
                            snap_kpa.get(b).copied().unwrap_or(PRESSAO_PADRAO_KPA)
                        } else {
                            0
                        };
                        let (out, out_kpa) =
                            if va == NoFluido::Suprimento || vb == NoFluido::Suprimento {
                                (NoFluido::Suprimento, pa.max(pb))
                            } else if va == NoFluido::Escape || vb == NoFluido::Escape {
                                (NoFluido::Escape, 0)
                            } else {
                                (NoFluido::SemPressao, 0)
                            };
                        updates.push((*saida, out, out_kpa));
                    }
                    Dispositivo::DuasPressoes { a, b, saida, .. } => {
                        let va = snapshot.get(a).copied().unwrap_or(NoFluido::SemPressao);
                        let vb = snapshot.get(b).copied().unwrap_or(NoFluido::SemPressao);
                        let pa = snap_kpa.get(a).copied().unwrap_or(PRESSAO_PADRAO_KPA);
                        let pb = snap_kpa.get(b).copied().unwrap_or(PRESSAO_PADRAO_KPA);
                        let (out, out_kpa) =
                            if va == NoFluido::Suprimento && vb == NoFluido::Suprimento {
                                (NoFluido::Suprimento, pa.min(pb))
                            } else if va == NoFluido::Escape && vb == NoFluido::Escape {
                                (NoFluido::Escape, 0)
                            } else {
                                // AND incompleto ou ambas vazias → sem pressão na saída.
                                (NoFluido::SemPressao, 0)
                            };
                        updates.push((*saida, out, out_kpa));
                    }
                    _ => {}
                }
            }
            let mut mudou = false;
            for (saida, out, out_kpa) in updates {
                self.garante_no(saida);
                if self.no(saida) != out {
                    self.nos.insert(saida, out);
                    mudou = true;
                }
                if out == NoFluido::Suprimento && out_kpa > 0 {
                    let cur = self.nos_pressao_kpa.entry(saida).or_insert(0);
                    if *cur != (*cur).max(out_kpa) {
                        *cur = (*cur).max(out_kpa);
                        mudou = true;
                    }
                }
            }
            if !mudou {
                break;
            }
            // Repropaga pelos tubos após lógica (saída pode alimentar outra válvula).
            let seeds_s: Vec<u32> = self
                .nos
                .iter()
                .filter(|(_, e)| **e == NoFluido::Suprimento)
                .map(|(k, _)| *k)
                .collect();
            let seeds_kpa: Vec<(u32, u32)> = seeds_s
                .iter()
                .map(|&k| {
                    let pk = self
                        .nos_pressao_kpa
                        .get(&k)
                        .copied()
                        .unwrap_or(PRESSAO_PADRAO_KPA);
                    (k, pk)
                })
                .collect();
            let seeds_e: Vec<u32> = self
                .nos
                .iter()
                .filter(|(_, e)| **e == NoFluido::Escape)
                .map(|(k, _)| *k)
                .collect();
            self.propaga_rotulo(NoFluido::Suprimento, &seeds_s, adj);
            self.propaga_pressao_kpa(&seeds_kpa, adj);
            self.propaga_rotulo_fraco(NoFluido::Escape, &seeds_e, adj);
        }
    }

    /// Um troço sem fonte nem escape conserva a pressão que tinha. Devolve `true` se houver algum.
    ///
    /// A saída das válvulas de duas pressões fica de fora: esvazia-se pela própria válvula.
    fn retem_pressao(&mut self, adj: &BTreeMap<u32, BTreeSet<u32>>) -> bool {
        if self.retida.is_empty() {
            return false;
        }
        let saidas_logicas: BTreeSet<u32> = self
            .dispositivos
            .iter()
            .filter_map(|d| match d {
                Dispositivo::DuasPressoes { saida, .. }
                | Dispositivo::Alternancia { saida, .. } => Some(*saida),
                _ => None,
            })
            .collect();
        let ligados = self.nos_ligados();
        let mut vistos: BTreeSet<u32> = BTreeSet::new();
        let mut reteve = false;
        for &inicio in self.retida.keys() {
            if self.nos_oleo.contains(&inicio)
                || self.nos.get(&inicio) != Some(&NoFluido::SemPressao)
                || !vistos.insert(inicio)
            {
                continue;
            }
            let mut troco = vec![inicio];
            let mut k = 0;
            while k < troco.len() {
                for &v in adj.get(&troco[k]).into_iter().flatten() {
                    if vistos.insert(v) {
                        troco.push(v);
                    }
                }
                k += 1;
            }
            // Um borne solto está aberto à atmosfera.
            let solto = troco.len() == 1 && !ligados.contains(&inicio);
            if solto || troco.iter().any(|n| saidas_logicas.contains(n)) {
                continue;
            }
            let kpa = troco.iter().filter_map(|n| self.retida.get(n)).max();
            let kpa = kpa.copied().unwrap_or(0);
            if kpa > 0 {
                for n in troco {
                    self.nos.insert(n, NoFluido::Suprimento);
                    self.nos_pressao_kpa.insert(n, kpa);
                }
                reteve = true;
            }
        }
        reteve
    }

    /// Nós com um tubo ou com mais de uma peça.
    fn nos_ligados(&self) -> BTreeSet<u32> {
        let mut ligados: BTreeSet<u32> = self.tubos.iter().flat_map(|&(a, b)| [a, b]).collect();
        let mut uma_peca = BTreeSet::new();
        for n in self.dispositivos.iter().flat_map(Dispositivo::nos) {
            if !uma_peca.insert(n) {
                ligados.insert(n);
            }
        }
        ligados
    }

    /// Abertura até às fontes e aos escapes. Para avaliar um motor, não se pode
    /// passar por ele próprio e assim contar a mesma fonte nas duas vias.
    fn aberturas(&self, motor_excluido: Option<u32>) -> Aberturas {
        // `alimenta[n]`: para onde o ar segue a partir de `n`; `esvazia[n]`: de onde vem o que
        // sai por `n`.
        let mut alimenta: BTreeMap<u32, Vec<(u32, f32)>> = BTreeMap::new();
        let mut esvazia: BTreeMap<u32, Vec<(u32, f32)>> = BTreeMap::new();
        let mut sentido = |de: u32, para: u32, abertura: f32| {
            alimenta.entry(de).or_default().push((para, abertura));
            esvazia.entry(para).or_default().push((de, abertura));
        };
        for &(a, b) in &self.tubos {
            sentido(a, b, 1.0);
            sentido(b, a, 1.0);
        }
        let mut fontes = Vec::new();
        let mut escapes = Vec::new();
        let mut logicas = Vec::new();
        for d in &self.dispositivos {
            match d {
                Dispositivo::Fonte { id, no } => {
                    let (pressao, vazao) = self.fonte_config(*id);
                    if motor_excluido.is_none() || (pressao > 0 && vazao > 0) {
                        fontes.push(*no);
                    }
                }
                Dispositivo::Escape { no, .. } | Dispositivo::BombaVacuo { no, .. } => {
                    escapes.push(*no)
                }
                Dispositivo::Ejetor {
                    alimentacao,
                    succao,
                    escape,
                    ..
                } => {
                    escapes.push(*escape);
                    sentido(*alimentacao, *escape, 1.0);
                    sentido(*succao, *escape, 1.0);
                }
                Dispositivo::Direcional {
                    valvula, portas, ..
                }
                | Dispositivo::FimDeCurso {
                    valvula, portas, ..
                }
                | Dispositivo::Temporizador {
                    valvula, portas, ..
                } => {
                    let no = |nome: &str| portas.iter().find(|p| p.nome == nome).map(|p| p.no);
                    for par in valvula.pares_ligados() {
                        if let (Some(a), Some(b)) = (no(&par.a), no(&par.b)) {
                            sentido(a, b, 1.0);
                            sentido(b, a, 1.0);
                        }
                    }
                }
                Dispositivo::Estrangulamento {
                    a,
                    b,
                    abertura,
                    retorno_livre,
                    ..
                } => {
                    let regulado = f32::from((*abertura).clamp(1, 100)) / 100.0;
                    sentido(*a, *b, regulado);
                    sentido(*b, *a, if *retorno_livre { 1.0 } else { regulado });
                }
                Dispositivo::MotorPneumatico { id, a, b, .. } if Some(*id) != motor_excluido => {
                    sentido(*a, *b, 1.0);
                    sentido(*b, *a, 1.0);
                }
                Dispositivo::Retencao { entrada, saida, .. } => sentido(*entrada, *saida, 1.0),
                Dispositivo::Alternancia { a, b, saida, .. }
                | Dispositivo::DuasPressoes { a, b, saida, .. } => logicas.push((*a, *b, *saida)),
                _ => {}
            }
        }
        // As válvulas lógicas alimentam a saída e esvaziam-na pelas entradas.
        for (a, b, saida) in logicas {
            for entrada in [a, b] {
                alimenta.entry(entrada).or_default().push((saida, 1.0));
                esvazia.entry(entrada).or_default().push((saida, 1.0));
            }
        }
        let alcanca = |origens: &[u32], vizinhos: &BTreeMap<u32, Vec<(u32, f32)>>| {
            let mut melhor: BTreeMap<u32, f32> = origens.iter().map(|&n| (n, 1.0)).collect();
            let mut fila = origens.to_vec();
            while let Some(n) = fila.pop() {
                let aqui = melhor[&n];
                for &(v, abertura) in vizinhos.get(&n).into_iter().flatten() {
                    let chega = aqui.min(abertura);
                    if chega > melhor.get(&v).copied().unwrap_or(0.0) {
                        melhor.insert(v, chega);
                        fila.push(v);
                    }
                }
            }
            melhor
        };
        Aberturas {
            alimentacao: alcanca(&fontes, &alimenta),
            escape: alcanca(&escapes, &esvazia),
            ligados: self.nos_ligados(),
        }
    }

    fn propaga_pressao_kpa(&mut self, sementes: &[(u32, u32)], adj: &BTreeMap<u32, BTreeSet<u32>>) {
        let mut fila: VecDeque<(u32, u32)> = sementes.iter().copied().collect();
        while let Some((n, pk)) = fila.pop_front() {
            let cur = self.nos_pressao_kpa.entry(n).or_insert(0);
            if pk > *cur {
                *cur = pk;
            }
            let p_atual = *cur;
            if let Some(viz) = adj.get(&n) {
                for &v in viz {
                    let vp = self.nos_pressao_kpa.get(&v).copied().unwrap_or(0);
                    if p_atual > vp {
                        self.nos_pressao_kpa.insert(v, p_atual);
                        fila.push_back((v, p_atual));
                    }
                }
            }
        }
    }

    fn propaga_rotulo(
        &mut self,
        rotulo: NoFluido,
        sementes: &[u32],
        adj: &BTreeMap<u32, BTreeSet<u32>>,
    ) {
        let mut fila: VecDeque<u32> = sementes.iter().copied().collect();
        let mut visto: BTreeSet<u32> = sementes.iter().copied().collect();
        while let Some(n) = fila.pop_front() {
            self.garante_no(n);
            self.nos.insert(n, rotulo);
            if let Some(viz) = adj.get(&n) {
                for &v in viz {
                    if visto.insert(v) {
                        fila.push_back(v);
                    }
                }
            }
        }
    }

    /// Como [`propaga_rotulo`], mas não sobrescreve [`NoFluido::Suprimento`].
    fn propaga_rotulo_fraco(
        &mut self,
        rotulo: NoFluido,
        sementes: &[u32],
        adj: &BTreeMap<u32, BTreeSet<u32>>,
    ) {
        let mut fila: VecDeque<u32> = sementes.iter().copied().collect();
        let mut visto: BTreeSet<u32> = sementes.iter().copied().collect();
        while let Some(n) = fila.pop_front() {
            self.garante_no(n);
            if self.no(n) != NoFluido::Suprimento {
                self.nos.insert(n, rotulo);
            }
            if let Some(viz) = adj.get(&n) {
                for &v in viz {
                    if visto.insert(v) {
                        fila.push_back(v);
                    }
                }
            }
        }
    }

    fn atualiza_cilindros(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let vazao_fator =
            (self.vazao_efetiva_lpm() as f32 / VAZAO_PADRAO_LPM as f32).clamp(0.0, 5.0);
        let aberturas = self.aberturas(None);
        // Pressão na câmara e aberturas por onde enche e esvazia.
        let camara = |n: u32| {
            if !aberturas.ligados.contains(&n) && self.no(n) != NoFluido::Suprimento {
                return Camara {
                    pressao: 0.0,
                    enche: 0.0,
                    esvazia: 1.0,
                };
            }
            let abre = |de: &BTreeMap<u32, f32>, estado| {
                if self.no(n) == estado {
                    de.get(&n).copied().unwrap_or(0.0)
                } else {
                    0.0
                }
            };
            Camara {
                pressao: (self.pressao_kpa(n) as f32 / PRESSAO_PADRAO_KPA as f32).min(3.5),
                enche: abre(&aberturas.alimentacao, NoFluido::Suprimento),
                esvazia: abre(&aberturas.escape, NoFluido::Escape),
            }
        };
        let velocidades: Vec<f32> = self
            .dispositivos
            .iter()
            .map(|d| match d {
                Dispositivo::CilindroDuplo {
                    avanco, retorno, ..
                } => {
                    let (a, r) = (camara(*avanco), camara(*retorno));
                    vazao_fator
                        * if a.enche > 0.0 && r.enche > 0.0 {
                            // Área maior do lado do êmbolo: com a mesma pressão avança devagar.
                            let forca = a.pressao - r.pressao * (1.0 - FORCA_DIFERENCIAL);
                            forca * if forca > 0.0 { a.enche } else { r.enche }
                        } else {
                            a.pressao * a.enche.min(r.esvazia) - r.pressao * r.enche.min(a.esvazia)
                        }
                }
                Dispositivo::CilindroSimples { camara: no, .. } => {
                    let c = camara(*no);
                    // Sem pressão para vencer a mola, é ela que recua o êmbolo.
                    if c.enche > 0.0 && c.pressao > 0.10 {
                        vazao_fator * c.pressao * c.enche
                    } else {
                        -c.esvazia
                    }
                }
                _ => 0.0,
            })
            .collect();
        for (d, velocidade) in self.dispositivos.iter_mut().zip(velocidades) {
            if let Dispositivo::CilindroDuplo { pistao, .. }
            | Dispositivo::CilindroSimples { pistao, .. } = d
            {
                integra_pistao(pistao, velocidade, dt);
            }
        }
    }

    fn atualiza_temporizadores(&mut self, dt: f32) {
        if dt <= 0.0 {
            return;
        }
        let dt_ms = (dt * 1000.0).round().max(0.0) as u32;
        let nos = self.nos.clone();
        for d in &mut self.dispositivos {
            if let Dispositivo::Temporizador {
                valvula,
                normalmente_aberto,
                atraso_ms,
                acumulado_ms,
                sinal,
                ..
            } = d
            {
                let sinal_ok =
                    nos.get(sinal).copied().unwrap_or(NoFluido::SemPressao) == NoFluido::Suprimento;
                if sinal_ok {
                    *acumulado_ms = (*acumulado_ms).saturating_add(dt_ms).min(*atraso_ms + 1000);
                } else {
                    *acumulado_ms = 0;
                }
                let disparou = *acumulado_ms >= *atraso_ms;
                // 3/2 NC: Repouso=2↔3, Acionado=1↔2. NF abre após atraso; NA fecha após.
                let acionado = if *normalmente_aberto {
                    !disparou
                } else {
                    disparou
                };
                valvula.estado = if acionado {
                    EstadoCarretel::Acionado
                } else {
                    EstadoCarretel::Repouso
                };
            }
        }
    }

    fn atualiza_motores(&mut self) {
        for i in 0..self.dispositivos.len() {
            let Dispositivo::MotorPneumatico { id, a, b, .. } = self.dispositivos[i] else {
                continue;
            };
            let vias = self.aberturas(Some(id));
            // Pressão retida num centro fechado não sustenta rotação. Uma via
            // livre descarrega na atmosfera, como nos cilindros de ar.
            let alimentada = |n| self.pressao_kpa(n) > 0 && vias.alimentacao.contains_key(&n);
            let descarga = |n| vias.escape.contains_key(&n) || !vias.ligados.contains(&n);
            let roda = match (alimentada(a), alimentada(b)) {
                (true, false) => descarga(b),
                (false, true) => descarga(a),
                _ => false,
            };
            if let Dispositivo::MotorPneumatico { girando, .. } = &mut self.dispositivos[i] {
                *girando = roda;
            }
        }
    }
}

/// Câmara de um cilindro de ar.
#[derive(Clone, Copy)]
struct Camara {
    /// Fração da pressão nominal.
    pressao: f32,
    enche: f32,
    esvazia: f32,
}

fn integra_pistao(p: &mut EstadoPistao, forca: f32, dt: f32) {
    let vel_alvo = forca.clamp(-3.5, 3.5) * V_NOMINAL_CURSO_S;
    let mut vel = p.vel_pm_s as f32 / 1000.0;
    let alpha = (AMORTECIMENTO * dt).min(1.0);
    vel += (vel_alvo - vel) * alpha;
    if vel_alvo == 0.0 && vel.abs() < 0.005 {
        vel = 0.0; // Senão o arredondamento deixava-o a deslizar para sempre.
    }
    let mut pos = (f32::from(p.pos_pm) + p.resto_ppm as f32 / 1000.0) / 1000.0 + vel * dt;
    if pos <= 0.0 {
        pos = 0.0;
        vel = 0.0;
    } else if pos >= 1.0 {
        pos = 1.0;
        vel = 0.0;
    }
    let ppm = (pos * 1_000_000.0).round().clamp(0.0, 1_000_000.0) as i32;
    p.pos_pm = (ppm / 1000) as u16;
    p.resto_ppm = ppm % 1000;
    p.vel_pm_s = (vel * 1000.0).round() as i32;
}

/// Tabela ISO usual de 5/2: repouso 1–2 e 4–5; acionado 1–4 e 2–3.
pub fn valvula_5_2(estado: EstadoCarretel, acionamentos: Vec<Acionamento>) -> Valvula {
    Valvula::nova(
        estado,
        vec![
            (
                EstadoCarretel::Repouso,
                vec![ParVias::novo("1", "2"), ParVias::novo("4", "5")],
            ),
            (
                EstadoCarretel::Acionado,
                vec![ParVias::novo("1", "4"), ParVias::novo("2", "3")],
            ),
        ],
        acionamentos,
    )
}

/// Tabela ISO usual de 3/2 (via 1→2 em acionado; 2→3 em repouso — normalmente fechada).
pub fn valvula_3_2_nc(estado: EstadoCarretel, acionamentos: Vec<Acionamento>) -> Valvula {
    Valvula::nova(
        estado,
        vec![
            (EstadoCarretel::Repouso, vec![ParVias::novo("2", "3")]),
            (EstadoCarretel::Acionado, vec![ParVias::novo("1", "2")]),
        ],
        acionamentos,
    )
}

/// Ligações da posição central de uma 5/3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Centro53 {
    /// Vias fechadas: o ar fica preso nas câmaras e o cilindro para onde está.
    Fechado,
    /// Câmaras à atmosfera: o cilindro fica solto.
    Escape,
    /// Câmaras sob pressão: o cilindro avança devagar, pela diferença de áreas.
    Pressao,
}

/// Direcional 5/3 centrada por molas: `Acionado` é o lado do solenoide `a` (1–4, 2–3) e
/// `Repouso` o do `b` (1–2, 4–5); sem nenhum, `Centro`.
pub fn valvula_5_3(estado: EstadoCarretel, centro: Centro53) -> Valvula {
    let meio = match centro {
        Centro53::Fechado => Vec::new(),
        Centro53::Escape => vec![ParVias::novo("4", "5"), ParVias::novo("2", "3")],
        Centro53::Pressao => vec![ParVias::novo("1", "4"), ParVias::novo("1", "2")],
    };
    Valvula::nova(
        estado,
        vec![
            (EstadoCarretel::Centro, meio),
            (
                EstadoCarretel::Repouso,
                vec![ParVias::novo("1", "2"), ParVias::novo("4", "5")],
            ),
            (
                EstadoCarretel::Acionado,
                vec![ParVias::novo("1", "4"), ParVias::novo("2", "3")],
            ),
        ],
        Vec::new(),
    )
}
