//! O movimento dos cilindros e dos motores de ar.

use std::collections::{BTreeMap, BTreeSet};

use super::{Dispositivo, MotorFluidos, PRESSAO_PADRAO_KPA, VAZAO_PADRAO_LPM};
use crate::contrato::{EstadoPistao, NoFluido};

/// Cursos por segundo à pressão e à vazão nominais (0,6 MPa e 1000 l/min), sem estrangulamentos.
const V_NOMINAL_CURSO_S: f32 = 1.0;
/// Parte da força que sobra a favor do avanço com as duas câmaras à mesma pressão (área da haste).
const FORCA_DIFERENCIAL: f32 = 0.15;
/// Amortecimento de 1ª ordem (1/s).
const AMORTECIMENTO: f32 = 25.0;

/// Abertura do caminho de cada câmara até uma fonte e até à atmosfera (`0` fechado, `1` livre).
#[derive(Default)]
struct Aberturas {
    pub(super) alimentacao: BTreeMap<u32, f32>,
    pub(super) escape: BTreeMap<u32, f32>,
    /// Ver [`MotorFluidos::nos_ligados`]; um borne solto está aberto à atmosfera.
    pub(super) ligados: BTreeSet<u32>,
}

impl MotorFluidos {
    /// Nós com um tubo ou com mais de uma peça.
    pub(super) fn nos_ligados(&self) -> BTreeSet<u32> {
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

    pub(super) fn atualiza_cilindros(&mut self, dt: f32) {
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

    pub(super) fn atualiza_motores(&mut self) {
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
