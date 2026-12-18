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

use crate::contrato::{CursoCilindro, EstadoCarretel, EstadoPistao, NoFluido, ParVias, Valvula};
use crate::motor::Porta;
use std::collections::{BTreeMap, BTreeSet};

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

/// Passagens orientadas, com o caudal máximo de cada uma.
#[derive(Default)]
struct Passagens {
    /// Zona de cada nó: os nós ligados sem nenhum estrangulamento partilham a mesma pressão e
    /// contam como um só, representado pelo de número mais baixo.
    zona: BTreeMap<u32, u32>,
    saidas: BTreeMap<u32, Vec<(u32, f64)>>,
    entradas: BTreeMap<u32, Vec<(u32, f64)>>,
}

impl Passagens {
    fn zona(&self, no: u32) -> u32 {
        self.zona.get(&no).copied().unwrap_or(no)
    }

    /// Junta numa só zona os nós ligados por `pares`.
    fn junta_zonas(&mut self, pares: &[(u32, u32)]) {
        let mut vizinhos: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        for &(a, b) in pares {
            vizinhos.entry(a).or_default().push(b);
            vizinhos.entry(b).or_default().push(a);
        }
        for &inicio in vizinhos.keys() {
            if self.zona.contains_key(&inicio) {
                continue;
            }
            self.zona.insert(inicio, inicio);
            let mut fila = vec![inicio];
            while let Some(n) = fila.pop() {
                for &v in &vizinhos[&n] {
                    if let std::collections::btree_map::Entry::Vacant(e) = self.zona.entry(v) {
                        e.insert(inicio);
                        fila.push(v);
                    }
                }
            }
        }
    }

    /// Zonas alcançadas a partir de `inicio` seguindo `vizinhos`, incluindo a própria.
    fn alcance(
        inicio: &[u32],
        vizinhos: &BTreeMap<u32, Vec<(u32, f64)>>,
        barreira: &BTreeSet<u32>,
    ) -> BTreeSet<u32> {
        caudal_maximo(inicio, vizinhos, barreira)
            .into_keys()
            .collect()
    }

    fn sentido(&mut self, de: u32, para: u32, limite: f64) {
        let (de, para) = (self.zona(de), self.zona(para));
        if de == para {
            return;
        }
        self.saidas.entry(de).or_default().push((para, limite));
        self.entradas.entry(para).or_default().push((de, limite));
    }

    fn dois_sentidos(&mut self, a: u32, b: u32, limite: f64) {
        self.sentido(a, b, limite);
        self.sentido(b, a, limite);
    }
}

/// Maior caudal que chega a cada nó a partir das `origens`, sem atravessar os nós `barreira`.
fn caudal_maximo(
    origens: &[u32],
    vizinhos: &BTreeMap<u32, Vec<(u32, f64)>>,
    barreira: &BTreeSet<u32>,
) -> BTreeMap<u32, f64> {
    let mut melhor: BTreeMap<u32, f64> = origens.iter().map(|&n| (n, LIVRE)).collect();
    let mut fila: Vec<u32> = origens.to_vec();
    while let Some(n) = fila.pop() {
        if barreira.contains(&n) {
            continue;
        }
        let aqui = melhor[&n];
        for &(v, limite) in vizinhos.get(&n).into_iter().flatten() {
            let chega = aqui.min(limite);
            if chega > melhor.get(&v).copied().unwrap_or(0.0) {
                melhor.insert(v, chega);
                fila.push(v);
            }
        }
    }
    melhor
}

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

#[derive(Clone, Copy)]
enum Movimento {
    Avanco,
    Recuo,
    RotacaoAB,
    RotacaoBA,
}

/// Atuador com condições para se mover neste passo.
struct Consumo {
    peca: usize,
    movimento: Movimento,
    entrada: u32,
    /// Nó por onde o óleo sai e relação entre o caudal que entra e o que sai.
    retorno: Option<(u32, f64)>,
    limite_retorno: f64,
    carga_kpa: f64,
    /// Área efetiva (cm²) vezes o curso (cm), ou a cilindrada do motor (cm³).
    volume_cm3: f64,
}

/// Bomba ou acumulador que alimenta um ramo.
struct Fonte {
    peca: usize,
    zona: u32,
    /// Caudal total e caudal que resta depois do que escapa para o reservatório.
    bruto: f64,
    debito: f64,
    /// Pressão até onde consegue empurrar o óleo (a do gás, num acumulador).
    limite_kpa: f64,
    limitadora: Option<usize>,
    alcance: BTreeSet<u32>,
    acumulador: bool,
}

/// Caudal máximo até `destino`, somando todas as `fontes` `(zona, caudal)`.
fn caudal_somado(
    fontes: &[(u32, f64)],
    destino: u32,
    saidas: &BTreeMap<u32, Vec<(u32, f64)>>,
    barreira: &BTreeSet<u32>,
) -> f64 {
    const ORIGEM: u64 = u64::MAX;
    // Capacidade que ainda sobra em cada passagem; as paralelas somam-se.
    let mut resta: BTreeMap<u64, BTreeMap<u64, f64>> = BTreeMap::new();
    let mut liga = |de: u64, para: u64, limite: f64| {
        *resta.entry(de).or_default().entry(para).or_insert(0.0) += limite;
        resta.entry(para).or_default().entry(de).or_insert(0.0);
    };
    for &(zona, caudal) in fontes {
        liga(ORIGEM, u64::from(zona), caudal);
    }
    for (&de, vizinhos) in saidas.iter().filter(|(n, _)| !barreira.contains(n)) {
        for &(para, limite) in vizinhos {
            liga(u64::from(de), u64::from(para), limite);
        }
    }
    let destino = u64::from(destino);
    let mut total = 0.0;
    loop {
        let mut anterior: BTreeMap<u64, u64> = BTreeMap::new();
        let mut fila = std::collections::VecDeque::from([ORIGEM]);
        while let Some(n) = fila.pop_front() {
            if n == destino {
                break;
            }
            for (&v, &capacidade) in resta.get(&n).into_iter().flatten() {
                if capacidade > EPS && v != ORIGEM && !anterior.contains_key(&v) {
                    anterior.insert(v, n);
                    fila.push_back(v);
                }
            }
        }
        if !anterior.contains_key(&destino) {
            return total;
        }
        let mut caminho = Vec::new();
        let mut n = destino;
        while n != ORIGEM {
            let de = anterior[&n];
            caminho.push((de, n));
            n = de;
        }
        let passa = caminho
            .iter()
            .map(|(de, para)| resta[de][para])
            .fold(LIVRE, f64::min);
        if passa == LIVRE {
            return LIVRE;
        }
        total += passa;
        for (de, para) in caminho {
            if let Some(c) = resta.get_mut(&de).and_then(|m| m.get_mut(&para)) {
                *c -= passa;
            }
            if let Some(c) = resta.get_mut(&para).and_then(|m| m.get_mut(&de)) {
                *c += passa;
            }
        }
    }
}

/// O que um conjunto de fontes consegue entregar em cada zona.
struct Alimentacao<'a> {
    debito: f64,
    /// Limite imposto só pelas passagens, e limite contando também com o caudal das fontes.
    chega: BTreeMap<u32, f64>,
    bruto: BTreeMap<u32, f64>,
    escoa: &'a BTreeMap<u32, f64>,
    passagens: &'a Passagens,
}

impl<'a> Alimentacao<'a> {
    fn nova(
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

    fn escoa(&self, no: u32) -> f64 {
        let zona = self.passagens.zona(no);
        self.escoa.get(&zona).copied().unwrap_or(0.0)
    }

    /// Caudal disponível no nó, já descontado o que escapa para o reservatório.
    fn entrega(&self, no: u32) -> f64 {
        let zona = self.passagens.zona(no);
        let bruto = self.bruto.get(&zona).copied().unwrap_or(0.0);
        (bruto - self.escoa(no)).min(self.debito).max(0.0)
    }
}

/// Pressão de cada zona enquanto o passo é calculado.
type Zonas = BTreeMap<u32, NoOleo>;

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
        alimentadas.extend(passo_grupo(
            pecas,
            &grupo,
            &passagens,
            &escoa,
            &reservatorios,
            &mut zonas,
            dt,
        ));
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

/// Bombas a debitar e acumuladores, com o que cada um alcança.
fn fontes(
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
fn agrupa<'a>(fontes: &'a [Fonte], escoa: &BTreeMap<u32, f64>) -> Vec<Vec<&'a Fonte>> {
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

/// Distribui o óleo de um grupo de fontes. Devolve as zonas cuja pressão ficou determinada pelo
/// que se move ou pelas próprias fontes.
fn passo_grupo(
    pecas: &mut [PecaOleo],
    grupo: &[&Fonte],
    passagens: &Passagens,
    escoa: &BTreeMap<u32, f64>,
    reservatorios: &BTreeSet<u32>,
    zonas: &mut Zonas,
    dt: f64,
) -> BTreeSet<u32> {
    let (acumuladores, bombas): (Vec<&Fonte>, Vec<&Fonte>) =
        grupo.iter().copied().partition(|f| f.acumulador);
    let alimentacao =
        |fontes: &[&Fonte]| Alimentacao::nova(fontes, passagens, escoa, reservatorios);
    let mut fixas: BTreeSet<u32> = grupo.iter().map(|f| f.zona).collect();

    // Acumuladores que as bombas ainda conseguem encher, e a pressão a que o fazem.
    let pressao_bombas = |zona: u32| {
        bombas
            .iter()
            .filter(|b| b.alcance.contains(&zona))
            .map(|b| b.limite_kpa)
            .fold(0.0, f64::max)
    };
    let a_encher: Vec<&Fonte> = acumuladores
        .iter()
        .copied()
        .filter(|a| a.limite_kpa < pressao_bombas(a.zona))
        .filter(|a| {
            !matches!(&pecas[a.peca], PecaOleo::Acumulador { volume_cm3, oleo_mm3, .. }
            if enchimento(*volume_cm3, *oleo_mm3) >= ENCHIMENTO_MAXIMO)
        })
        .collect();
    let enche_a = a_encher
        .iter()
        .map(|a| a.limite_kpa)
        .fold(f64::INFINITY, f64::min);

    let alim = alimentacao(grupo);
    let limite_kpa = |no: u32| {
        let zona = passagens.zona(no);
        grupo
            .iter()
            .filter(|f| f.debito > EPS && f.alcance.contains(&zona))
            .map(|f| f.limite_kpa)
            .fold(0.0, f64::max)
    };
    // Uma carga mais alta do que a pressão do acumulador espera que ele encha.
    let consumos: Vec<Consumo> = pecas
        .iter()
        .enumerate()
        .filter_map(|(k, p)| consumo(k, p, &alim, &limite_kpa))
        .filter(|c| c.carga_kpa <= enche_a)
        .collect();
    let carga = consumos.iter().map(|c| c.carga_kpa).fold(0.0, f64::max);

    // Só contribui quem consegue empurrar contra a carga.
    let ativas: Vec<&Fonte> = grupo
        .iter()
        .copied()
        .filter(|f| f.limite_kpa >= carga)
        .collect();
    let alim = alimentacao(&ativas);
    let das_bombas: f64 = ativas
        .iter()
        .filter(|f| !f.acumulador)
        .map(|f| f.debito)
        .sum();
    let reservas: Vec<(&Fonte, f64)> = ativas
        .iter()
        .filter(|f| f.acumulador && f.debito > EPS)
        .map(|f| (*f, f.debito.min(reserva(&pecas[f.peca], carga, dt))))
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
            *oleo_mm3 = oleo_mm3.saturating_sub(mm3(q, dt));
        }
    }

    let mut sobra = (das_bombas - usado).max(0.0);
    let mut pressao_geral = carga;
    if sobra > EPS && !a_encher.is_empty() {
        let limites: Vec<f64> = a_encher.iter().map(|a| alim.chega(a.zona)).collect();
        for (a, q) in a_encher.iter().zip(reparte(sobra, &limites)) {
            if q <= EPS {
                continue;
            }
            sobra -= q;
            pressao_geral = pressao_geral.max(a.limite_kpa);
            if let PecaOleo::Acumulador {
                oleo_mm3,
                volume_cm3,
                precarga_kpa,
                ..
            } = &mut pecas[a.peca]
            {
                let cheio = oleo_a_pressao(*volume_cm3, *precarga_kpa, pressao_bombas(a.zona));
                *oleo_mm3 = (*oleo_mm3 + mm3(q, dt)).min(cheio);
            }
        }
    }

    // O que ainda sobra descarrega pelas limitadoras, da mais baixa para a mais alta.
    let mut por_limite: Vec<&Fonte> = bombas.clone();
    por_limite.sort_by(|x, y| x.limite_kpa.total_cmp(&y.limite_kpa));
    let mut a_descarregar = sobra;
    for f in por_limite {
        let contribui = f.limite_kpa >= carga;
        if contribui {
            if a_descarregar <= EPS {
                break;
            }
            a_descarregar -= f.debito;
            pressao_geral = pressao_geral.max(f.limite_kpa);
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

    let completa = alimentacao(grupo);
    for f in grupo {
        let kpa = if f.acumulador {
            f.limite_kpa
        } else {
            pressao_geral.min(f.limite_kpa)
        };
        for &z in &f.alcance {
            if f.debito > EPS && completa.entrega(z) > EPS {
                poe_pressao(zonas, z, kpa);
            }
        }
    }

    for (c, &q) in consumos.iter().zip(&caudais) {
        let entrada = passagens.zona(c.entrada);
        let kpa = zonas
            .get(&entrada)
            .map_or(0.0, |z| f64::from(z.pressao_kpa));
        let alimentacao = alim.chega(c.entrada);
        let preso_no_retorno = c.limite_retorno < alimentacao && q >= c.limite_retorno - EPS;
        if preso_no_retorno {
            if let Some((saida, relacao)) = c.retorno {
                let contra = (kpa - c.carga_kpa).max(0.0) * relacao;
                poe_pressao(zonas, passagens.zona(saida), contra);
            }
        } else if q >= alimentacao - EPS {
            // Depois da reguladora só há a pressão que a carga pede.
            zonas.insert(entrada, sob_pressao(c.carga_kpa.min(kpa)));
        }
        if q > EPS {
            fixas.extend(Passagens::alcance(
                &[entrada],
                &passagens.entradas,
                reservatorios,
            ));
        }
        aplica(&mut pecas[c.peca], c, q, dt);
    }
    fixas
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

/// Bornes sem tubo e sem outra peça encostada.
fn nos_soltos(pecas: &[PecaOleo], tubos: &[(u32, u32)]) -> BTreeSet<u32> {
    let mut ligacoes: BTreeMap<u32, u32> = BTreeMap::new();
    for n in pecas.iter().flat_map(PecaOleo::nos) {
        *ligacoes.entry(n).or_default() += 1;
    }
    for &(a, b) in tubos {
        *ligacoes.entry(a).or_default() += 1;
        *ligacoes.entry(b).or_default() += 1;
    }
    ligacoes
        .into_iter()
        .filter_map(|(n, k)| (k < 2).then_some(n))
        .collect()
}

/// Com a saída fechada o êmbolo não anda, e comprime o óleo da câmara oposta.
fn camaras_fechadas(
    pecas: &[PecaOleo],
    passagens: &Passagens,
    escoa: &BTreeMap<u32, f64>,
    soltos: &BTreeSet<u32>,
    zonas: &mut Zonas,
) {
    for p in pecas {
        let PecaOleo::CilindroDuplo {
            a,
            b,
            dados,
            pistao,
            ..
        } = p
        else {
            continue;
        };
        let (za, zb) = (passagens.zona(*a), passagens.zona(*b));
        let kpa = |z: &u32| {
            zonas
                .get(z)
                .filter(|n| n.estado == NoFluido::Suprimento)
                .map(|n| f64::from(n.pressao_kpa))
        };
        let fechada = |z: &u32| !escoa.contains_key(z) && kpa(z).is_none();
        if let (Some(p), true) = (kpa(&za), fechada(&zb)) {
            let sobra = p - f64::from(dados.carga_kpa);
            // Um borne sem tubo não é uma câmara fechada: ali o óleo sairia.
            if sobra > 0.0 && pistao.pos_ppm < 1_000_000 && !soltos.contains(b) {
                let relacao = dados.area_embolo() / dados.area_anular();
                poe_pressao(zonas, zb, sobra * relacao);
            }
        }
    }
}

/// Dá aos ramos fechados a pressão que tinham.
///
/// Uma zona perde-a se puder escoar para o reservatório ou para uma zona de pressão mais baixa
/// imposta por uma fonte ou por um atuador em movimento.
fn conserva_pressao(
    pecas: &[PecaOleo],
    passagens: &Passagens,
    escoa: &BTreeMap<u32, f64>,
    reservatorios: &BTreeSet<u32>,
    alimentadas: &BTreeSet<u32>,
    retida: &BTreeMap<u32, u32>,
    zonas: &mut Zonas,
) {
    let mut fixas = alimentadas.clone();
    fixas.extend(pecas.iter().filter_map(|p| match p {
        PecaOleo::Bomba { pressao, .. } => Some(passagens.zona(*pressao)),
        _ => None,
    }));
    let mut tinha: BTreeMap<u32, u32> = BTreeMap::new();
    for (&n, &kpa) in retida {
        let z = passagens.zona(n);
        if kpa > 0 && !escoa.contains_key(&z) && !fixas.contains(&z) {
            let maior = tinha.entry(z).or_insert(0);
            *maior = (*maior).max(kpa);
        }
    }
    let kpa_de = |zonas: &Zonas, z: &u32| zonas.get(z).map_or(0, |n| n.pressao_kpa);
    let mut sobe: Vec<(u32, u32)> = Vec::new();
    for (&z, &kpa) in &tinha {
        let alcance = Passagens::alcance(&[z], &passagens.saidas, reservatorios);
        let fica = alcance
            .iter()
            .filter(|v| fixas.contains(v))
            .map(|v| kpa_de(zonas, v))
            .fold(kpa, u32::min);
        // Através de uma retenção, o que está a jusante fica pelo menos à mesma pressão.
        sobe.extend(
            alcance
                .into_iter()
                .filter(|v| !fixas.contains(v))
                .map(|v| (v, fica)),
        );
    }
    for (z, kpa) in sobe {
        if kpa > 0 {
            poe_pressao(zonas, z, f64::from(kpa));
        }
    }
}

fn sob_pressao(kpa: f64) -> NoOleo {
    NoOleo {
        estado: NoFluido::Suprimento,
        pressao_kpa: kpa.round() as u32,
    }
}

fn poe_pressao(nos: &mut BTreeMap<u32, NoOleo>, no: u32, kpa: f64) {
    let novo = sob_pressao(kpa);
    let atual = nos.entry(no).or_insert(novo);
    if atual.estado != NoFluido::Suprimento || atual.pressao_kpa < novo.pressao_kpa {
        *atual = novo;
    }
}

/// Caudal (cl/min) num volume (cm³) → milionésimos do curso por segundo.
fn fracao_ppm_s(caudal: f64, volume_cm3: f64) -> f64 {
    caudal * 10.0 / 60.0 / volume_cm3 * 1_000_000.0
}

fn passagens(
    pecas: &[PecaOleo],
    tubos: &[(u32, u32)],
    excluidos: &BTreeSet<u32>,
    reservatorios: &BTreeSet<u32>,
) -> Passagens {
    let mut g = Passagens::default();
    let conduz = |a: u32, b: u32| !excluidos.contains(&a) && !excluidos.contains(&b);
    let mut livres: Vec<(u32, u32)> = tubos
        .iter()
        .copied()
        .filter(|&(a, b)| conduz(a, b))
        .collect();
    for p in pecas {
        if let PecaOleo::Direcional {
            valvula, portas, ..
        } = p
        {
            let no = |nome: &str| portas.iter().find(|p| p.nome == nome).map(|p| p.no);
            for par in valvula.pares_ligados() {
                if let (Some(a), Some(b)) = (no(&par.a), no(&par.b)) {
                    if conduz(a, b) {
                        livres.push((a, b));
                    }
                }
            }
        }
    }
    // O reservatório fica sempre à parte: por ele o óleo sai, não passa.
    let (ao_reservatorio, entre_nos): (Vec<_>, Vec<_>) = livres
        .into_iter()
        .partition(|(a, b)| reservatorios.contains(a) || reservatorios.contains(b));
    g.junta_zonas(&entre_nos);
    for (a, b) in ao_reservatorio {
        g.dois_sentidos(a, b, LIVRE);
    }
    for p in pecas {
        match p {
            PecaOleo::Retencao { entrada, saida, .. } if conduz(*entrada, *saida) => {
                g.sentido(*entrada, *saida, LIVRE);
            }
            PecaOleo::Reguladora {
                a,
                b,
                caudal,
                retorno_livre,
                ..
            } if conduz(*a, *b) => {
                let limite = f64::from(*caudal);
                if limite > 0.0 {
                    g.sentido(*a, *b, limite);
                }
                if *retorno_livre {
                    g.sentido(*b, *a, LIVRE);
                } else if limite > 0.0 {
                    g.sentido(*b, *a, limite);
                }
            }
            _ => {}
        }
    }
    g
}

fn consumo(
    indice: usize,
    peca: &PecaOleo,
    alim: &Alimentacao<'_>,
    limite_kpa: &dyn Fn(u32) -> f64,
) -> Option<Consumo> {
    // `(entrada, saída, área de entrada, área de saída)` de um movimento com retorno.
    let com_retorno =
        |movimento, entrada: u32, saida: u32, a_in: f64, a_out: f64, carga, volume| {
            let escoa = alim.escoa(saida);
            (alim.entrega(entrada) > EPS && escoa > EPS && limite_kpa(entrada) >= carga).then(
                || Consumo {
                    peca: indice,
                    movimento,
                    entrada,
                    retorno: Some((saida, a_in / a_out)),
                    limite_retorno: escoa * a_in / a_out,
                    carga_kpa: carga,
                    volume_cm3: volume,
                },
            )
        };
    let sem_retorno = |entrada: u32, carga, volume| Consumo {
        peca: indice,
        movimento: Movimento::Avanco,
        entrada,
        retorno: None,
        limite_retorno: LIVRE,
        carga_kpa: carga,
        volume_cm3: volume,
    };

    match peca {
        PecaOleo::CilindroDuplo {
            a,
            b,
            dados,
            pistao,
            ..
        } => {
            let curso = f64::from(dados.curso_mm.max(1)) / 10.0;
            let (embolo, anular) = (dados.area_embolo(), dados.area_anular());
            let pode_avancar = pistao.pos_ppm < 1_000_000;
            if alim.entrega(*a) > EPS && alim.entrega(*b) > EPS {
                // Ligação diferencial: as duas câmaras alimentadas, avança pela área da haste.
                let haste = dados.area_haste();
                let carga = f64::from(dados.carga_kpa) * embolo / haste;
                return (pode_avancar && limite_kpa(*a) >= carga)
                    .then(|| sem_retorno(*a, carga, haste * curso));
            }
            let carga = f64::from(dados.carga_kpa);
            if pode_avancar {
                let avanco = com_retorno(
                    Movimento::Avanco,
                    *a,
                    *b,
                    embolo,
                    anular,
                    carga,
                    embolo * curso,
                );
                if avanco.is_some() {
                    return avanco;
                }
            }
            if pistao.pos_ppm == 0 {
                return None;
            }
            com_retorno(
                Movimento::Recuo,
                *b,
                *a,
                anular,
                embolo,
                f64::from(ATRITO_KPA),
                anular * curso,
            )
        }
        PecaOleo::CilindroSimples {
            a, dados, pistao, ..
        } => {
            let carga = f64::from(dados.carga_kpa);
            let curso = f64::from(dados.curso_mm.max(1)) / 10.0;
            (pistao.pos_ppm < 1_000_000 && alim.entrega(*a) > EPS && limite_kpa(*a) >= carga)
                .then(|| sem_retorno(*a, carga, dados.area_embolo() * curso))
        }
        PecaOleo::Motor {
            a,
            b,
            cilindrada_cm3,
            carga_kpa,
            ..
        } => {
            let carga = f64::from(*carga_kpa);
            let volume = f64::from((*cilindrada_cm3).max(1));
            com_retorno(Movimento::RotacaoAB, *a, *b, 1.0, 1.0, carga, volume)
                .or_else(|| com_retorno(Movimento::RotacaoBA, *b, *a, 1.0, 1.0, carga, volume))
        }
        _ => None,
    }
}

fn aplica(peca: &mut PecaOleo, c: &Consumo, caudal: f64, dt: f64) {
    match peca {
        PecaOleo::CilindroDuplo { pistao, .. } | PecaOleo::CilindroSimples { pistao, .. } => {
            let vel = fracao_ppm_s(caudal, c.volume_cm3);
            let recua = matches!(c.movimento, Movimento::Recuo);
            pistao.move_se(if recua { -vel } else { vel }, dt);
        }
        PecaOleo::Motor { sentido, rpm, .. } => {
            *sentido = if matches!(c.movimento, Movimento::RotacaoBA) {
                -1
            } else {
                1
            };
            *rpm = (caudal * 10.0 / c.volume_cm3).round() as u32;
        }
        _ => {}
    }
}

/// Curso binário de um cilindro de óleo.
pub fn curso(pistao: PistaoOleo) -> CursoCilindro {
    pistao.estado().curso()
}

fn paralelo() -> Vec<ParVias> {
    vec![ParVias::novo("P", "A"), ParVias::novo("B", "T")]
}

fn cruzado() -> Vec<ParVias> {
    vec![ParVias::novo("P", "B"), ParVias::novo("A", "T")]
}

/// Direcional 4/2: em repouso P–B e A–T; acionada P–A e B–T.
pub fn valvula_4_2(estado: EstadoCarretel) -> Valvula {
    Valvula::nova(
        estado,
        vec![
            (EstadoCarretel::Repouso, cruzado()),
            (EstadoCarretel::Acionado, paralelo()),
        ],
        Vec::new(),
    )
}

/// Ligações da posição central de uma 4/3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Centro43 {
    /// As quatro vias fechadas: o cilindro fica preso e a bomba descarrega pela limitadora.
    Fechado,
    /// P–T aberto: o cilindro fica preso e a bomba circula sem pressão.
    Circulacao,
}

/// Direcional 4/3 centrada por molas: `Acionado` é o lado do solenoide `a` (P–A, B–T) e
/// `Repouso` o do `b` (P–B, A–T); sem nenhum, `Centro`.
pub fn valvula_4_3(estado: EstadoCarretel, centro: Centro43) -> Valvula {
    let meio = match centro {
        Centro43::Fechado => Vec::new(),
        Centro43::Circulacao => vec![ParVias::novo("P", "T")],
    };
    Valvula::nova(
        estado,
        vec![
            (EstadoCarretel::Centro, meio),
            (EstadoCarretel::Repouso, cruzado()),
            (EstadoCarretel::Acionado, paralelo()),
        ],
        Vec::new(),
    )
}
