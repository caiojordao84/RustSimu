//! Que nós formam um só troço de tubo, e quais estão abertos à atmosfera.

use std::collections::{BTreeMap, BTreeSet};

use super::{Dispositivo, MotorFluidos};

/// O volume de um troço de tubo (l): cerca de 80 cm de tubo de 4 mm por dentro.
const TUBO_L: f64 = 0.01;
/// O que sobra numa câmara de cilindro com o êmbolo encostado (l).
const CAMARA_L: f64 = 0.0002;

/// Os troços de ar de um circuito. O número de um troço é o do volume dele na rede.
pub(super) struct Trocos {
    /// O troço de cada nó.
    pub de: BTreeMap<u32, usize>,
    /// Se o troço está aberto à atmosfera.
    pub abertos: Vec<bool>,
    /// O volume de cada um (l).
    pub litros: Vec<f64>,
    /// Os nós com um tubo ou com mais de uma peça.
    pub ligados: BTreeSet<u32>,
}

impl MotorFluidos {
    pub(super) fn trocos(&self) -> Trocos {
        // Os nós de cada peça que não é só um escape, com o `id` dela.
        let bornes: Vec<(u32, u32)> = (self.dispositivos.iter())
            .filter(|d| !matches!(d, Dispositivo::Escape { .. }))
            .flat_map(|d| d.nos().into_iter().map(|n| (d.id(), n)))
            .collect();
        let mut raiz = Raizes::default();
        for &n in self.nos_ar.iter().chain(&self.nos_misturados) {
            raiz.de(n);
        }
        for &(a, b) in &self.tubos {
            if self.nos_ar.contains(&a) || self.nos_misturados.contains(&a) {
                raiz.junta(a, b);
            }
        }
        let mut numeros = BTreeMap::new();
        let mut de = BTreeMap::new();
        for n in raiz.0.keys().copied().collect::<Vec<_>>() {
            let r = raiz.de(n);
            let proximo = numeros.len();
            de.insert(n, *numeros.entry(r).or_insert(proximo));
        }

        let mut abertos = vec![false; numeros.len()];
        let escapes: BTreeSet<(u32, u32)> = (self.dispositivos.iter())
            .filter_map(|d| match d {
                Dispositivo::Escape { id, no } => Some((*id, *no)),
                _ => None,
            })
            .collect();
        for &(id, no) in &escapes {
            // Uma via de escape com um tubo até outra peça descarrega por ela.
            let e_uma_via = bornes.contains(&(id, no));
            let leva_a_outra = (bornes.iter())
                .any(|borne| de.get(&borne.1) == de.get(&no) && !escapes.contains(borne));
            if let Some(&troco) = de.get(&no).filter(|_| !(e_uma_via && leva_a_outra)) {
                abertos[troco] = true;
            }
        }
        let mut proprios = self.litros.clone();
        for d in &self.dispositivos {
            if let Dispositivo::Atuador { camaras, .. } = d {
                proprios.extend(camaras.iter().flatten().map(|&n| (n, CAMARA_L)));
            }
        }
        // Um borne solto também está aberto, menos as tomadas, que se fecham ao desligar.
        let ligados = self.nos_ligados();
        for d in &self.dispositivos {
            for n in d.nos().iter().filter(|n| !ligados.contains(n)) {
                abertos[de[n]] |= !d.tomada(*n) && !proprios.contains_key(n);
            }
        }
        let mut litros = vec![0.0; abertos.len()];
        let mut com_tubo = vec![false; abertos.len()];
        for (n, &troco) in &de {
            match proprios.get(n) {
                Some(seus) => litros[troco] += seus,
                None => com_tubo[troco] = true,
            }
        }
        for (litros, _) in litros.iter_mut().zip(com_tubo).filter(|(_, tubo)| *tubo) {
            *litros += TUBO_L;
        }
        for n in &self.nos_misturados {
            abertos[de[n]] = true;
        }
        Trocos {
            de,
            abertos,
            litros,
            ligados,
        }
    }

    /// Se um nó tem um tubo ou outra peça.
    pub fn ligado(&self, no: u32) -> bool {
        self.nos_ligados().contains(&no)
    }

    /// Nós com um tubo ou com mais de uma peça.
    fn nos_ligados(&self) -> BTreeSet<u32> {
        let mut ligados: BTreeSet<u32> = self.tubos.iter().flat_map(|&(a, b)| [a, b]).collect();
        let mut de_quem = BTreeMap::new();
        for d in &self.dispositivos {
            for n in d.nos() {
                if *de_quem.entry(n).or_insert(d.id()) != d.id() {
                    ligados.insert(n);
                }
            }
        }
        ligados
    }
}

impl Dispositivo {
    /// Se este borne é uma tomada, que se fecha ao desligar o tubo: a de uma fonte, a saída de um
    /// compressor, a de um distribuidor ou a de um sequenciador.
    fn tomada(&self, no: u32) -> bool {
        match self {
            Self::Fonte { .. } => true,
            Self::Compressor { saida, .. } => *saida == no,
            Self::Distribuidor { saidas, .. } => saidas.contains(&no),
            Self::Sequenciador { sequencia, .. } => sequencia.passos.iter().any(|p| p[0] == no),
            _ => false,
        }
    }
}

/// O representante do troço de cada nó.
#[derive(Default)]
pub(crate) struct Raizes(BTreeMap<u32, u32>);

impl Raizes {
    pub(crate) fn de(&mut self, n: u32) -> u32 {
        let acima = *self.0.entry(n).or_insert(n);
        if acima == n {
            return n;
        }
        let raiz = self.de(acima);
        self.0.insert(n, raiz);
        raiz
    }

    pub(crate) fn junta(&mut self, a: u32, b: u32) {
        let (a, b) = (self.de(a), self.de(b));
        self.0.insert(a.max(b), a.min(b));
    }
}
