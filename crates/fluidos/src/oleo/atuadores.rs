//! Os atuadores de óleo: cilindros, rotativos de dois batentes e simuladores de carga.
//!
//! Todos são um êmbolo da [`crate::rede`] com as câmaras que tiverem: uma num cilindro de simples
//! efeito, duas num de duplo efeito, quatro em dois cilindros presos pela haste.

use super::montagem::{Montagem, RESISTENCIA};
use super::{PecaOleo, PistaoOleo};
use crate::rede::{condutancia_oleo, Camara, Embolo, Regra, Trava, PASSO_MAXIMO_S};

const GRAVIDADE: f64 = 9.81;
/// O binário em N·cm por N·m, e a massa a 1 cm do eixo por kg·m².
const N_CM: f64 = 100.0;
const KG_A_1_CM: f64 = 1e4;
/// O óleo (l/min) que 1 cm² leva a 1 cm/s.
const LPM: f64 = 0.06;
/// A agulha de um amortecimento, toda aberta, deixa ir o êmbolo a esta velocidade (cm/s) com esta
/// pressão na câmara (kPa).
const AGULHA: (f64, f64) = (100.0, 1000.0);
/// O passo mais curto a que obriga um amortecimento (s), e em quantos se faz.
const PASSO_NO_AMORTECIMENTO_S: f64 = 2e-4;
const PASSOS_NO_AMORTECIMENTO: f64 = 40.0;

/// O que fecha a saída do óleo perto do fim do curso.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AmortecimentoOleo {
    pub comprimento_cm: f64,
    /// Se amortece a chegar ao recuo e ao avanço.
    pub lados: [bool; 2],
    /// Quanto a agulha que fica está aberta, de 0 a 1.
    pub abertura: f64,
}

/// Um atuador com curso. Num que gira, a área é em cm³ por radiano, o curso em radianos, e as
/// forças são as que faria a 1 cm do eixo.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct AtuadorOleo {
    /// A área de cada câmara (cm²), pela ordem das vias: positiva se empurra para o avanço.
    pub faces_cm2: Vec<f64>,
    pub curso_cm: f64,
    /// A força da mola recolhido e avançado (N), positiva se recolhe.
    pub mola_n: [f64; 2],
    /// N·s/cm.
    pub viscoso: f64,
    /// O atrito que não depende da velocidade, e a força que o tira do lugar (N).
    pub seco_n: f64,
    pub partida_n: f64,
    pub massa_kg: f64,
    /// O que se opõe ao avanço, ande ele ou não (N).
    pub carga_n: f64,
    /// O que o trava só a avançar e só a recuar.
    pub sentidos: [Trava; 2],
    /// O que passa pelo êmbolo de uma câmara para a outra, ou para fora se só houver uma
    /// (l/(min·bar)).
    pub fuga_lpm_bar: f64,
    pub amortecimento: Option<AmortecimentoOleo>,
}

impl AtuadorOleo {
    /// Um cilindro com estas áreas, a do avanço e a do retorno (cm²), e este curso.
    pub fn cilindro(areas_cm2: [f64; 2], curso_cm: f64) -> Self {
        let [avanco, retorno] = areas_cm2;
        Self {
            faces_cm2: vec![avanco, -retorno],
            curso_cm,
            ..Self::default()
        }
    }

    /// Dois cilindros iguais presos pela haste, a do primeiro a avançar com a do segundo a recolher.
    /// As câmaras são a do êmbolo e a da haste do primeiro, e as mesmas do segundo.
    pub fn frente_a_frente(areas_cm2: [f64; 2], curso_cm: f64) -> Self {
        let [embolo, haste] = areas_cm2;
        Self {
            faces_cm2: vec![embolo, -haste, -embolo, haste],
            ..Self::cilindro(areas_cm2, curso_cm)
        }
    }

    /// Um que gira entre dois batentes: o que enche por volta (cm³), o ângulo todo (graus), o
    /// atrito (N·m·s/rad), a inércia (kg·m²) e o binário que se lhe opõe (N·m).
    pub fn rotativo(
        cm3_volta: f64,
        graus: f64,
        atrito: f64,
        inercia: f64,
        externo_n_m: f64,
    ) -> Self {
        let por_radiano = cm3_volta / std::f64::consts::TAU;
        Self {
            viscoso: atrito * N_CM,
            massa_kg: inercia * KG_A_1_CM,
            carga_n: externo_n_m * N_CM,
            ..Self::cilindro([por_radiano; 2], graus.to_radians())
        }
    }

    /// O peso do que anda com ele, com a haste a apontar `graus` acima da horizontal.
    pub fn inclinado(mut self, graus: f64) -> Self {
        self.carga_n += self.massa_kg * GRAVIDADE * graus.to_radians().sin();
        self
    }

    fn embolo(&self, volume: &dyn Fn(usize) -> Option<usize>, pistao: &PistaoOleo) -> Embolo {
        let camara = |(i, &area): (usize, &f64)| {
            let volume = volume(i)?;
            Some(match area >= 0.0 {
                true => Camara::avanco(volume, area),
                false => Camara::retorno(volume, -area, self.curso_cm),
            })
        };
        Embolo {
            camaras: self
                .faces_cm2
                .iter()
                .enumerate()
                .filter_map(camara)
                .collect(),
            curso: self.curso_cm,
            posicao: pistao.posicao,
            velocidade: pistao.velocidade,
            massa: self.massa_kg,
            mola: self.mola_n,
            atrito: [self.viscoso, 0.0],
            arranque: self.seco_n,
            preso: self.partida_n,
            carga: self.carga_n,
            sentidos: self.sentidos,
            ..Embolo::default()
        }
    }

    /// A condutância da agulha da câmara `i`, se o êmbolo já lhe tapou a saída larga.
    fn agulha(&self, i: usize, posicao: f64) -> Option<f64> {
        let a = self.amortecimento.as_ref()?;
        // A câmara de avanço despeja-se a recolher: fecha no princípio do curso.
        let falta = if i == 0 { posicao } else { 1.0 - posicao };
        let fechada = *a.lados.get(i)? && falta * self.curso_cm < a.comprimento_cm;
        let (velocidade, kpa) = AGULHA;
        let toda = LPM * velocidade * self.faces_cm2[i].abs() / kpa.sqrt();
        fechada.then_some(toda * a.abertura)
    }

    /// O maior passo com que não salta por cima do amortecimento (s).
    fn passo(&self, pistao: &PistaoOleo) -> f64 {
        let avanca = pistao.velocidade > 0.0;
        let Some(a) = self.amortecimento else {
            return f64::INFINITY;
        };
        // Parado, ainda não se sabe a que velocidade sai.
        if pistao.velocidade == 0.0 || !a.lados[usize::from(avanca)] {
            return PASSO_MAXIMO_S;
        }
        let falta = match avanca {
            true => 1.0 - pistao.posicao,
            false => pistao.posicao,
        } * self.curso_cm;
        let caminho = match falta > a.comprimento_cm {
            true => falta - a.comprimento_cm,
            false => a.comprimento_cm / PASSOS_NO_AMORTECIMENTO,
        };
        (caminho / pistao.velocidade.abs()).clamp(PASSO_NO_AMORTECIMENTO_S, PASSO_MAXIMO_S)
    }
}

impl PecaOleo {
    /// Um atuador recolhido, com o nó de cada câmara; uma sem nó não tem óleo.
    pub fn atuador(id: u32, vias: Vec<Option<u32>>, atuador: AtuadorOleo) -> Self {
        Self::Atuador {
            id,
            camaras: vec![None; vias.len()],
            vias,
            atuador: Box::new(atuador),
            pistao: PistaoOleo::default(),
        }
    }
}

/// O maior passo com que nenhum êmbolo salta por cima de um amortecimento (s).
pub(crate) fn passo_dos_amortecimentos(pecas: &[PecaOleo]) -> f64 {
    let passo = |p: &PecaOleo| match p {
        PecaOleo::Atuador {
            atuador, pistao, ..
        } => atuador.passo(pistao),
        _ => f64::INFINITY,
    };
    pecas.iter().map(passo).fold(f64::INFINITY, f64::min)
}

impl Montagem {
    /// Põe na rede o êmbolo, as entradas das câmaras com amortecimento e a fuga.
    pub(super) fn atuador(
        &mut self,
        k: usize,
        (id, atuador, pistao): (u32, &AtuadorOleo, &PistaoOleo),
        [vias, camaras]: [&[Option<u32>]; 2],
    ) {
        let camara = |i: usize| camaras[i].or(vias[i]);
        let livre = condutancia_oleo(RESISTENCIA);
        for (i, via) in vias.iter().enumerate() {
            let (Some(via), Some(dentro)) = (*via, camaras[i]) else {
                continue;
            };
            match atuador.agulha(i, pistao.posicao) {
                None => self.liga(id, via, dentro, livre, Regra::Livre),
                Some(agulha) => {
                    let retencao = Regra::Retencao { abre_kpa: 0.0 };
                    self.liga(id, via, dentro, livre, retencao);
                    if agulha > 0.0 {
                        self.liga(id, dentro, via, agulha, Regra::Livre);
                    }
                }
            }
        }
        if atuador.fuga_lpm_bar > 0.0 {
            let fuga = atuador.fuga_lpm_bar / 100.0;
            match (camara(0), camaras.get(1).and_then(|_| camara(1))) {
                (Some(a), Some(b)) => self.liga(id, a, b, fuga, Regra::Folga),
                (Some(a), None) | (None, Some(a)) => {
                    let fora = self.rede.atmosfera();
                    self.rede.liga(self.de[&a], fora, fuga, Regra::Folga);
                    self.donos.push((id, Some(a), None));
                }
                _ => {}
            }
        }
        let volume = |i: usize| camara(i).map(|n| self.de[&n]);
        let embolo = atuador.embolo(&volume, pistao);
        self.embolos.insert(k, self.rede.embolos.len());
        self.rede.embolos.push(embolo);
    }
}
