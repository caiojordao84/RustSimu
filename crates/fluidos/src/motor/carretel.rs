//! O carretel de uma válvula direcional, de ar ou de óleo: as forças que o empurram, para que posição vai e
//! quanto demora a lá chegar.
//!
//! As posições contam-se da esquerda para a direita, a partir de 0. O que empurra do lado
//! esquerdo leva o carretel à primeira, e o que empurra do direito à última. Áreas em cm², forças
//! em N, pressões em kPa manométricos e tempos em segundos.

use std::collections::BTreeMap;

use super::{Dispositivo, MotorFluidos};
use crate::contrato::{EstadoCarretel, EstadoPistao, Valvula, CURSO_LIMIAR_PM};
use crate::oleo::PecaOleo;

/// Um kPa sobre um cm² são 0,1 N.
const N_POR_KPA_CM2: f64 = 0.1;
/// Uma força quase igual à que se lhe opõe já chega.
const FOLGA_N: f64 = 1e-9;
/// O que falta de um tempo e já não conta (s).
const FOLGA_S: f64 = 1e-9;
/// Nos últimos 15 % do curso a haste passa por cima de um rolete escamoteável.
pub const PASSAGEM_PM: u16 = 150;

/// A haste de um cilindro que empurra o acionamento de uma válvula.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Haste {
    pub cilindro: u32,
    /// O troço do curso em que lhe toca, em milésimos: do mais recolhido ao mais avançado.
    pub zona_pm: [u16; 2],
    /// Rolete escamoteável: só atua enquanto a haste vai para esse lado (`1` avança, `-1` recua).
    pub so_para: Option<i32>,
    pub forca_n: f64,
}

impl Haste {
    /// O acionamento está numa ponta do curso. Um escamoteável começa a atuar mais cedo, e só com a
    /// haste a ir para lá.
    pub fn na_ponta(cilindro: u32, avancado: bool, so_a_passar: bool, forca_n: f64) -> Self {
        let perto = if so_a_passar {
            PASSAGEM_PM
        } else {
            CURSO_LIMIAR_PM
        };
        Self {
            cilindro,
            zona_pm: if avancado {
                [1000 - perto, 1000]
            } else {
                [0, perto]
            },
            so_para: so_a_passar.then_some(if avancado { 1 } else { -1 }),
            forca_n,
        }
    }

    fn empurra(&self, pistao: EstadoPistao) -> bool {
        let [de, ate] = self.zona_pm;
        (de..=ate).contains(&pistao.pos_pm.min(1000))
            && (self.so_para).is_none_or(|lado| pistao.vel_pm_s.signum() == lado)
    }
}

/// A pressão de um nó sobre uma face do carretel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Face {
    pub no: u32,
    pub area_cm2: f64,
}

/// O que há de um lado do carretel.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Lado {
    /// A mola, que o traz para este lado quando ninguém o empurra.
    pub mola_n: f64,
    /// Faz de mola enquanto tiver ar.
    pub mola_pneumatica: Option<Face>,
    /// O que a mão, a came e o solenoide lhe fazem agora. Vem de fora a cada passo.
    pub comando_n: f64,
    pub haste: Option<Haste>,
    /// A via de pilotagem (12 ou 14).
    pub piloto: Option<Face>,
    /// Servopilotado: o comando só abre a passagem a este ar, e é ele que empurra o carretel.
    pub servo: Option<Face>,
}

/// O carretel de uma válvula direcional.
#[derive(Debug, Clone, PartialEq)]
pub struct Carretel {
    pub posicoes: usize,
    /// A posição de repouso.
    pub inicial: usize,
    pub esquerdo: Lado,
    pub direito: Lado,
    /// O lado que vence se os dois empurrarem: `true` é o esquerdo. Sem ele, vence o mais forte.
    pub domina_esquerdo: Option<bool>,
    /// O atrito: com menos força não anda.
    pub minima_n: f64,
    /// A força que abre a pilotagem de um lado servopilotado.
    pub minima_piloto_n: f64,
    /// Quanto demora a sair da posição de repouso, e a voltar a ela.
    pub ida_s: f64,
    pub volta_s: f64,
    /// A posição em que alguém o segura, sejam quais forem as forças.
    pub desejada: Option<usize>,
    /// Onde está uma alavanca com um entalhe por posição: leva-o para lá e segura-o, se a força
    /// dela ([`Lado::comando_n`] do esquerdo) vencer o atrito.
    pub entalhe: Option<usize>,
    /// Avaria: não sai de onde está.
    pub preso: bool,
    /// Avaria: o caudal nominal (l/min) que foge da via 1 para a 3.
    pub fuga_lpm: Option<f64>,
    /// Avaria: o centro dá pressão às duas saídas. Numa válvula de duas posições, o carretel ficou
    /// a meio.
    pub centro_com_pressao: bool,
    /// Avaria de uma de quatro vias: na segunda posição a contar da esquerda, todas comunicam.
    pub segunda_aberta: bool,
    /// Para onde vai e há quanto tempo.
    pub em_curso: Option<(usize, f64)>,
}

impl Default for Carretel {
    /// Duas posições, em repouso na da direita, com os valores iniciais das fichas e sem nada que
    /// o empurre.
    fn default() -> Self {
        Self {
            posicoes: 2,
            inicial: 1,
            esquerdo: Lado::default(),
            direito: Lado::default(),
            domina_esquerdo: None,
            minima_n: 15.0,
            minima_piloto_n: 15.0,
            ida_s: 0.02,
            volta_s: 0.03,
            desejada: None,
            entalhe: None,
            preso: false,
            fuga_lpm: None,
            centro_com_pressao: false,
            segunda_aberta: false,
            em_curso: None,
        }
    }
}

/// O que o carretel sente à volta dele.
struct Fora<'a> {
    kpa: &'a dyn Fn(u32) -> f64,
    pistoes: &'a BTreeMap<u32, EstadoPistao>,
}

impl Fora<'_> {
    fn forca(&self, face: Face) -> f64 {
        (self.kpa)(face.no).max(0.0) * face.area_cm2 * N_POR_KPA_CM2
    }
}

impl Lado {
    /// O que a mola e a mola pneumática fazem.
    fn retorno_n(&self, fora: &Fora) -> f64 {
        self.mola_n + self.mola_pneumatica.map_or(0.0, |f| fora.forca(f))
    }

    /// O que os comandos fazem ao carretel.
    fn empurra_n(&self, fora: &Fora, minima_piloto_n: f64) -> f64 {
        let haste = (self.haste)
            .filter(|h| fora.pistoes.get(&h.cilindro).is_some_and(|p| h.empurra(*p)))
            .map_or(0.0, |h| h.forca_n);
        let piloto = self.piloto.map_or(0.0, |f| fora.forca(f));
        let comando = self.comando_n + haste + piloto;
        match self.servo {
            None => comando,
            Some(ar) if chega(comando, minima_piloto_n) => fora.forca(ar),
            Some(_) => 0.0,
        }
    }
}

fn chega(forca: f64, precisa: f64) -> bool {
    forca > 0.0 && forca >= precisa - FOLGA_N
}

impl Carretel {
    /// Os nós de onde vem o ar que o empurra.
    pub fn pilotos(&self) -> impl Iterator<Item = u32> + '_ {
        [&self.esquerdo, &self.direito]
            .into_iter()
            .flat_map(|lado| [lado.piloto, lado.servo, lado.mola_pneumatica])
            .flatten()
            .map(|face| face.no)
    }

    /// Para onde as forças levam o carretel que está em `atual`.
    fn alvo(&self, atual: usize, fora: &Fora) -> usize {
        if self.preso {
            return atual;
        }
        if let Some(posicao) = self.desejada.filter(|&p| p < self.posicoes) {
            return posicao;
        }
        if let Some(posicao) = self.entalhe.filter(|&p| p < self.posicoes) {
            let puxa = chega(self.esquerdo.comando_n, self.minima_n);
            return if puxa { posicao } else { atual };
        }
        let ultima = self.posicoes - 1;
        let (esq, dir) = (&self.esquerdo, &self.direito);
        let retorno = [esq.retorno_n(fora), dir.retorno_n(fora)];
        let comando = [esq, dir].map(|l| l.empurra_n(fora, self.minima_piloto_n));
        // Cada lado tem de vencer o atrito e a mola do outro.
        let vence = |forca: f64, mola: f64| chega(forca, self.minima_n.max(mola));
        let (e, d) = (vence(comando[0], retorno[1]), vence(comando[1], retorno[0]));
        if let (true, true, Some(esquerdo)) = (e, d, self.domina_esquerdo) {
            return if esquerdo { 0 } else { ultima };
        }
        let liquida = comando[0] - comando[1];
        if vence(liquida, retorno[1]) {
            return 0;
        }
        if vence(-liquida, retorno[0]) {
            return ultima;
        }
        match retorno.map(|n| chega(n, self.minima_n)) {
            [true, true] if self.posicoes == 3 => 1,
            [true, true] => self.inicial,
            [true, false] => 0,
            [false, true] => ultima,
            [false, false] => atual,
        }
    }

    fn demora(&self, alvo: usize) -> f64 {
        if alvo == self.inicial {
            self.volta_s
        } else {
            self.ida_s
        }
    }
}

/// Para onde vai um carretel com estas forças. Devolve o tempo que lhe falta, se for para algum lado.
fn empurra(valvula: &Valvula, c: &mut Carretel, fora: &Fora) -> Option<f64> {
    let atual = valvula.estado.posicao(c.posicoes);
    let alvo = c.alvo(atual, fora);
    if alvo == atual {
        c.em_curso = None;
        return None;
    }
    let ha = match c.em_curso {
        Some((para, ha)) if para == alvo => ha,
        _ => 0.0,
    };
    c.em_curso = Some((alvo, ha));
    Some((c.demora(alvo) - ha).max(0.0))
}

/// Passam `dt` segundos: se já chegou, fica na posição nova.
fn anda(valvula: &mut Valvula, c: &mut Carretel, dt: f64) {
    let Some((alvo, ha)) = c.em_curso else {
        return;
    };
    if ha + dt >= c.demora(alvo) - FOLGA_S {
        valvula.estado = EstadoCarretel::na_posicao(alvo, c.posicoes);
        c.em_curso = None;
    } else {
        c.em_curso = Some((alvo, ha + dt));
    }
}

/// O menor dos tempos que faltam.
fn primeiro(faltas: impl Iterator<Item = f64>) -> Option<f64> {
    faltas.reduce(f64::min)
}

impl MotorFluidos {
    /// Os carretéis de ar e de óleo, com a peça de cada um.
    fn carreteis(&self) -> impl Iterator<Item = (u32, &Carretel)> {
        let de_ar = self.dispositivos.iter().filter_map(|d| match d {
            Dispositivo::Direcional { id, carretel, .. } => Some((*id, carretel.as_deref()?)),
            _ => None,
        });
        let de_oleo = self.oleo.iter().filter_map(|p| match p {
            PecaOleo::Direcional { id, carretel, .. } => Some((*id, carretel.as_deref()?)),
            _ => None,
        });
        de_ar.chain(de_oleo)
    }

    /// O carretel de cada direcional da peça `id`, para lhe mudar as forças.
    fn carreteis_da_peca(&mut self, id: u32) -> impl Iterator<Item = &mut Carretel> {
        let de_ar = self.dispositivos.iter_mut().filter_map(move |d| match d {
            Dispositivo::Direcional {
                id: i, carretel, ..
            } if *i == id => carretel.as_deref_mut(),
            _ => None,
        });
        let de_oleo = self.oleo.iter_mut().filter_map(move |p| match p {
            PecaOleo::Direcional {
                id: i, carretel, ..
            } if *i == id => carretel.as_deref_mut(),
            _ => None,
        });
        de_ar.chain(de_oleo)
    }

    /// As hastes que tocam nalguma válvula. Um cilindro de ar pode atuar uma de óleo, e ao
    /// contrário.
    fn hastes(&self) -> BTreeMap<u32, EstadoPistao> {
        (self.carreteis())
            .flat_map(|(_, c)| [&c.esquerdo, &c.direito])
            .filter_map(|lado| lado.haste)
            .filter_map(|h| Some((h.cilindro, self.pistao(h.cilindro)?)))
            .collect()
    }

    /// Vê para onde vai cada carretel de ar, e devolve o tempo que falta ao primeiro que chega.
    pub(super) fn empurra_carreteis(&mut self) -> Option<f64> {
        let pistoes = self.hastes();
        let mut dispositivos = std::mem::take(&mut self.dispositivos);
        let kpa = |no: u32| self.manometrica_kpa(no);
        let fora = Fora {
            kpa: &kpa,
            pistoes: &pistoes,
        };
        let falta = primeiro(dispositivos.iter_mut().filter_map(|d| match d {
            Dispositivo::Direcional {
                valvula,
                carretel: Some(c),
                ..
            } => empurra(valvula, c, &fora),
            _ => None,
        }));
        self.dispositivos = dispositivos;
        falta
    }

    /// O mesmo para os de óleo.
    pub(super) fn empurra_carreteis_de_oleo(&mut self) -> Option<f64> {
        let pistoes = self.hastes();
        let mut pecas = std::mem::take(&mut self.oleo);
        let kpa = |no: u32| self.oleo_kpa(no);
        let fora = Fora {
            kpa: &kpa,
            pistoes: &pistoes,
        };
        let falta = primeiro(pecas.iter_mut().filter_map(|p| match p {
            PecaOleo::Direcional {
                valvula,
                carretel: Some(c),
                ..
            } => empurra(valvula, c, &fora),
            _ => None,
        }));
        self.oleo = pecas;
        falta
    }

    /// Passam `dt` segundos: os que chegaram ficam na posição nova.
    pub(super) fn anda_carreteis(&mut self, dt: f64) {
        for d in &mut self.dispositivos {
            if let Dispositivo::Direcional {
                valvula,
                carretel: Some(c),
                ..
            } = d
            {
                anda(valvula, c, dt);
            }
        }
    }

    pub(super) fn anda_carreteis_de_oleo(&mut self, dt: f64) {
        for p in &mut self.oleo {
            if let PecaOleo::Direcional {
                valvula,
                carretel: Some(c),
                ..
            } = p
            {
                anda(valvula, c, dt);
            }
        }
    }

    /// Põe a haste de um cilindro a empurrar um dos lados das direcionais da peça `id`.
    pub fn encosta(&mut self, id: u32, esquerdo: bool, haste: Haste) {
        for c in self.carreteis_da_peca(id) {
            let lado = if esquerdo {
                &mut c.esquerdo
            } else {
                &mut c.direito
            };
            lado.haste = Some(haste);
        }
    }

    /// Diz o que a mão, a came e o solenoide fazem agora aos dois lados das direcionais da peça
    /// `id` (N).
    pub fn comanda(&mut self, id: u32, esquerdo_n: f64, direito_n: f64) {
        for c in self.carreteis_da_peca(id) {
            c.esquerdo.comando_n = esquerdo_n;
            c.direito.comando_n = direito_n;
        }
    }

    /// Diz em que entalhe está a alavanca da peça `id`, e com que força a mão a leva para lá (N).
    pub fn poe_alavanca(&mut self, id: u32, entalhe: usize, forca_n: f64) {
        for c in self.carreteis_da_peca(id) {
            c.entalhe = Some(entalhe);
            c.esquerdo.comando_n = forca_n;
        }
    }
}
