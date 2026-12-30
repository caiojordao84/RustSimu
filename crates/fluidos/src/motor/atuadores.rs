//! Os atuadores de ar: o que põem na rede e o que ela lhes faz.
//!
//! Todos acabam num ou dois êmbolos da [`crate::rede`]; os números de cada um estão em
//! [`cilindro`], [`musculo`] e [`rotacao`].

mod cilindro;
mod musculo;
mod rotacao;

pub use cilindro::{Amortecimento, Atrito, Braco, Cilindro, Medidas, Posicoes, Vazamentos};
pub use musculo::{Musculo, CONTRACAO_MAXIMA};
pub use rotacao::MotorDeAr;

use super::passagens::Abre;
use super::{Caudal, Dispositivo, MotorFluidos};
use crate::contrato::EstadoPistao;
use crate::rede::{Embolo, Rotor, ATMOSFERA_KPA};

/// Abaixo desta velocidade, um motor está parado (rad/s): uma volta em vinte minutos.
const PARADO_RAD_S: f64 = std::f64::consts::TAU / 1200.0;
/// O passo mais curto a que obriga um amortecimento (s).
const PASSO_NO_AMORTECIMENTO_S: f64 = 2e-4;

/// Um atuador com um curso: tem uma posição, de recolhido a avançado.
#[derive(Debug, Clone, PartialEq)]
pub enum Atuador {
    /// Também os rotativos de dois batentes.
    Cilindro(Cilindro),
    Posicoes(Posicoes),
    Musculo(Musculo),
}

type Travado<'a> = (&'a Amortecimento, Vec<[usize; 2]>, [f64; 2], f64);

impl Atuador {
    /// Os êmbolos dele, por ordem; a posição que se mostra é a do último. `volume` dá o de cada
    /// câmara.
    fn embolos(&self, volume: &dyn Fn(usize) -> Option<usize>, posicao: f64) -> Vec<Embolo> {
        match self {
            Self::Cilindro(c) => vec![c.embolo(volume, posicao)],
            Self::Posicoes(c) => c.embolos(volume, posicao),
            Self::Musculo(m) => vec![m.embolo(volume, posicao)],
        }
    }

    /// O amortecimento, as câmaras de avanço e de retorno que ele fecha e as áreas delas, e o curso.
    fn amortecimento(&self) -> Option<Travado<'_>> {
        match self {
            Self::Cilindro(c) => {
                (c.amortecimento.as_ref()).map(|a| (a, vec![[0, 1]], a.areas, c.curso_cm))
            }
            Self::Musculo(m) => {
                let a = m.cilindro.amortecimento.as_ref()?;
                // A haste recolhe quando o músculo contrai: as câmaras trocam de papel.
                let pares = (0..m.cilindros).map(|n| [2 + 2 * n, 1 + 2 * n]);
                let [avanco, retorno] = a.areas;
                Some((a, pares.collect(), [retorno, avanco], m.curso_cm()))
            }
            Self::Posicoes(_) => None,
        }
    }
}

impl Abre<'_> {
    /// As passagens de um atuador: as fugas e, com amortecimento, as entradas das câmaras.
    pub(super) fn atuador(
        &mut self,
        (atuador, vias): (&Atuador, &[Option<u32>]),
        camaras: &[Option<u32>],
        posicao: f64,
    ) {
        let camara = |i: usize| camara(vias, camaras, i);
        let amortecimento = atuador.amortecimento();
        // A agulha da câmara `i`, se o êmbolo já lhe tapou a saída larga.
        let agulha = |i: usize| {
            let (a, pares, areas, curso) = amortecimento.as_ref()?;
            let lado = pares.iter().find_map(|p| p.iter().position(|&c| c == i))?;
            // A câmara de avanço despeja-se a recolher: fecha no princípio do curso.
            let falta = if lado == 0 { posicao } else { 1.0 - posicao };
            let fechada = a.lados[lado] && falta * curso < a.comprimento_cm;
            fechada.then(|| a.agulha(areas[lado]))
        };
        for (i, via) in vias.iter().enumerate() {
            if let (Some(via), Some(dentro)) = (*via, camara(i)) {
                if via != dentro {
                    self.entrada(via, dentro, agulha(i));
                }
            }
        }
        if let Atuador::Cilindro(c) = atuador {
            let [a, b] = [camara(0), camara(1)];
            for (de, para, fuga) in [
                (a.or(b), b.filter(|_| a.is_some()), c.vazamentos.interno),
                (a, None, c.vazamentos.via_a),
                (b, None, c.vazamentos.via_b),
            ] {
                if let Some(de) = de.filter(|_| fuga > 0.0) {
                    // Uma fuga por bar é a condutância.
                    self.com_condutancia(de, para, fuga / 100.0);
                }
            }
        }
    }
}

fn camara(vias: &[Option<u32>], camaras: &[Option<u32>], i: usize) -> Option<u32> {
    let propria = camaras.get(i).copied().flatten();
    propria.or(vias.get(i).copied().flatten())
}

impl MotorFluidos {
    /// Os êmbolos de todos os atuadores, pela ordem das peças.
    pub(super) fn embolos(&self, volume: &dyn Fn(u32) -> usize) -> Vec<Embolo> {
        let mut todos: Vec<Embolo> = Vec::new();
        for d in &self.dispositivos {
            let Dispositivo::Atuador {
                id,
                vias,
                camaras,
                atuador,
                pistao,
            } = d
            else {
                continue;
            };
            let da_camara = |i: usize| camara(vias, camaras, i).map(volume);
            let mut seus = atuador.embolos(&da_camara, self.posicao(*id, *pistao));
            let ultimo = seus.len() - 1;
            for (n, embolo) in seus.iter_mut().enumerate() {
                let chave = (*id, n as u8);
                if n < ultimo {
                    if let Some(&posicao) = self.posicoes.get(&chave) {
                        embolo.posicao = posicao;
                    }
                    embolo.empurra = Some(todos.len() + n + 1);
                }
                embolo.velocidade = self.velocidades.get(&chave).copied().unwrap_or(0.0);
            }
            todos.extend(seus);
        }
        todos
    }

    /// A posição exata, sem o arredondamento da que se mostra. Se alguém mexeu nessa, vale ela.
    pub(super) fn posicao(&self, id: u32, pistao: EstadoPistao) -> f64 {
        let vista = f64::from(pistao.pos_pm) / 1e3 + f64::from(pistao.resto_ppm) / 1e6;
        let n = self.atuador(id).map_or(0, Atuador::ultimo);
        (self.posicoes.get(&(id, n)).copied())
            .filter(|exata| (exata - vista).abs() < 2e-6)
            .unwrap_or(vista)
    }

    pub fn atuador(&self, id: u32) -> Option<&Atuador> {
        self.dispositivos.iter().find_map(|d| match d {
            Dispositivo::Atuador { id: i, atuador, .. } if *i == id => Some(&**atuador),
            _ => None,
        })
    }

    pub(super) fn move_atuadores(&mut self, embolos: &[Embolo], dt: f64) {
        let mut embolos = embolos.iter();
        for d in &mut self.dispositivos {
            let Dispositivo::Atuador {
                id,
                atuador,
                pistao,
                ..
            } = d
            else {
                continue;
            };
            for n in 0..=atuador.ultimo() {
                let Some(embolo) = embolos.next() else {
                    return;
                };
                self.posicoes.insert((*id, n), embolo.posicao);
                self.velocidades.insert((*id, n), embolo.velocidade);
                if n == atuador.ultimo() {
                    let antes = f64::from(pistao.pos_pm) / 1e3 + f64::from(pistao.resto_ppm) / 1e6;
                    let ppm = (embolo.posicao * 1e6).round() as i32;
                    pistao.pos_pm = (ppm / 1000) as u16;
                    pistao.resto_ppm = ppm % 1000;
                    pistao.vel_pm_s = ((embolo.posicao - antes) / dt * 1e3).round() as i32;
                }
            }
        }
    }

    /// O maior passo com que nenhum êmbolo salta por cima de um amortecimento (s).
    pub(super) fn passo_dos_amortecimentos(&self) -> f64 {
        let mut maior = f64::INFINITY;
        for d in &self.dispositivos {
            let Dispositivo::Atuador { id, atuador, .. } = d else {
                continue;
            };
            let Some((a, _, _, curso)) = atuador.amortecimento() else {
                continue;
            };
            let velocidade = self.velocidades.get(&(*id, 0)).copied().unwrap_or(0.0);
            if velocidade == 0.0 || !a.lados[usize::from(velocidade > 0.0)] {
                continue;
            }
            let posicao = self.posicoes.get(&(*id, 0)).copied().unwrap_or(0.0);
            let andado = if velocidade > 0.0 {
                1.0 - posicao
            } else {
                posicao
            };
            let falta = andado * curso;
            // Até lá, e depois em quarenta passos.
            let caminho = match falta > a.comprimento_cm {
                true => falta - a.comprimento_cm,
                false => a.comprimento_cm / 40.0,
            };
            maior = maior.min(caminho / velocidade.abs());
        }
        maior.max(PASSO_NO_AMORTECIMENTO_S)
    }

    /// Os motores de ar, pela ordem das peças.
    pub(super) fn rotores(&self, volume: &dyn Fn(u32) -> usize) -> Vec<Rotor> {
        (self.dispositivos.iter())
            .filter_map(|d| match d {
                Dispositivo::Motor {
                    id,
                    a,
                    b,
                    escape,
                    motor,
                } => {
                    let lados = [volume(*a), volume(*b)];
                    let velocidade = self.velocidades.get(&(*id, 0)).copied().unwrap_or(0.0);
                    Some(motor.rotor(lados, escape.map(volume), velocidade))
                }
                _ => None,
            })
            .collect()
    }

    pub(super) fn roda_motores(&mut self, rotores: &[Rotor], dt: f64) {
        let motores = self.dispositivos.iter().filter_map(|d| match d {
            Dispositivo::Motor { id, .. } => Some(*id),
            _ => None,
        });
        for (id, rotor) in motores.zip(rotores) {
            self.velocidades.insert((id, 0), rotor.velocidade);
            *self.voltas_dadas.entry(id).or_default() +=
                rotor.velocidade * dt / std::f64::consts::TAU;
        }
    }

    /// O ar que passa por cada motor, em l/min de ar livre.
    pub(super) fn caudais_dos_motores(&self) -> Vec<Caudal> {
        let mut out = Vec::new();
        for d in &self.dispositivos {
            let Dispositivo::Motor {
                id,
                a,
                b,
                escape,
                motor,
            } = d
            else {
                continue;
            };
            let velocidade = self.velocidades.get(&(*id, 0)).copied().unwrap_or(0.0);
            let (de, para) = if velocidade >= 0.0 { (a, b) } else { (b, a) };
            let kpa = self.pressoes.get(de).copied().unwrap_or(ATMOSFERA_KPA);
            let lpm = motor.litros_volta * velocidade.abs() / std::f64::consts::TAU * 60.0 * kpa
                / ATMOSFERA_KPA;
            let pelo_meio = if escape.is_some() {
                rotacao::PELO_MEIO
            } else {
                0.0
            };
            let mut passa = |para: Option<u32>, lpm: f64| {
                out.push(Caudal {
                    id: *id,
                    de: Some(*de),
                    para,
                    lpm,
                });
            };
            passa(Some(*para), lpm * (1.0 - pelo_meio));
            if escape.is_some() {
                passa(*escape, lpm * pelo_meio);
            }
        }
        out
    }

    /// A velocidade de um motor de ar (rpm), positiva com o ar a entrar pela via 1.
    pub fn motor_rpm(&self, id: u32) -> Option<f64> {
        let e_motor = |d: &Dispositivo| matches!(d, Dispositivo::Motor { id: i, .. } if *i == id);
        self.dispositivos.iter().any(e_motor).then(|| {
            let velocidade = self.velocidades.get(&(id, 0)).copied().unwrap_or(0.0);
            match velocidade.abs() < PARADO_RAD_S {
                true => 0.0,
                false => velocidade * 60.0 / std::f64::consts::TAU,
            }
        })
    }

    /// Se o motor de ar está a girar.
    pub fn motor_girando(&self, id: u32) -> Option<bool> {
        self.motor_rpm(id).map(|rpm| rpm != 0.0)
    }
}

impl Atuador {
    /// O número do último êmbolo.
    fn ultimo(&self) -> u8 {
        u8::from(matches!(self, Self::Posicoes(_)))
    }
}

impl Dispositivo {
    /// Um cilindro com as vias de avanço e de retorno; sem uma delas, é a mola que o leva.
    pub fn cilindro(id: u32, vias: [Option<u32>; 2], cilindro: Cilindro) -> Self {
        Self::Atuador {
            id,
            vias: vias.to_vec(),
            camaras: Vec::new(),
            atuador: Box::new(Atuador::Cilindro(cilindro)),
            pistao: EstadoPistao::recolhido(),
        }
    }
}
