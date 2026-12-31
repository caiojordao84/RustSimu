//! O que cada peça de óleo põe na rede, e o que lê dela no fim do passo.

use std::collections::BTreeMap;

use super::{PecaOleo, PistaoOleo, Tubagem};
use crate::motor::{abertas, Caudal as Passou, Raizes};
use crate::rede::{condutancia_oleo, Comando, Gas, Rede, Regra, ATMOSFERA_KPA};

/// O volume de um troço de tubo (l).
const TUBO_L: f64 = 0.02;
/// O que sobra num acumulador vazio (l).
const ACUMULADOR_L: f64 = 0.001;
/// A resistência das peças que não trazem a sua (bar·min²/l²): 0,05 bar a 10 l/min e 1,8 a 60.
pub const RESISTENCIA: f64 = 0.0005;
/// A da boca de um acumulador: 10 bar a 30 l/min.
const RESISTENCIA_ACUMULADOR: f64 = 0.011;

/// A folga com que a pressão chega ao ajuste de um pressostato.
const FOLGA_PRESSOSTATO_KPA: f64 = 0.5;

/// O óleo que um motor leva de um nó para outro.
pub(super) struct Veio {
    pub id: u32,
    pub lados: [u32; 2],
    pub litros_rad: f64,
    /// O número do motor na rede.
    pub motor: usize,
}

type Dono = (u32, Option<u32>, Option<u32>);

pub(super) struct Montagem {
    pub rede: Rede,
    /// O volume de cada nó.
    pub de: BTreeMap<u32, usize>,
    /// De que peça é cada passagem, e entre que nós; `None` é o interior dela.
    pub(super) donos: Vec<Dono>,
    /// O êmbolo, o motor ou o acumulador da peça com este número na lista.
    pub(super) embolos: BTreeMap<usize, usize>,
    pub(super) rotores: BTreeMap<usize, usize>,
    pub(super) veios: Vec<Veio>,
    /// A bomba variável com este número na lista, e a passagem dela.
    pub(super) reguladas: BTreeMap<usize, usize>,
    /// As passagens que mudam a temperatura do óleo: para qual, e se aquecem.
    pub(super) permutadores: BTreeMap<usize, (f64, bool)>,
    acumuladores: BTreeMap<usize, usize>,
}

pub(super) fn monta(pecas: &[PecaOleo], tubagem: &Tubagem<'_>) -> Montagem {
    let mut raiz = Raizes::default();
    let conduz = |n: &u32| !tubagem.excluidos.contains(n);
    let nos = || pecas.iter().flat_map(PecaOleo::nos);
    for n in nos() {
        raiz.de(n);
    }
    for &(a, b) in tubagem.tubos {
        if conduz(&a) && conduz(&b) {
            raiz.junta(a, b);
        }
    }
    let mut m = Montagem {
        rede: Rede::de_oleo(),
        de: BTreeMap::new(),
        donos: Vec::new(),
        embolos: BTreeMap::new(),
        rotores: BTreeMap::new(),
        veios: Vec::new(),
        acumuladores: BTreeMap::new(),
        reguladas: BTreeMap::new(),
        permutadores: BTreeMap::new(),
    };
    let mut volumes: BTreeMap<u32, usize> = BTreeMap::new();
    for n in nos().chain(tubagem.tubos.iter().flat_map(|&(a, b)| [a, b])) {
        let rede = &mut m.rede;
        let volume = *volumes
            .entry(raiz.de(n))
            .or_insert_with(|| rede.volume(ATMOSFERA_KPA, TUBO_L));
        m.de.insert(n, volume);
        // Só difere dentro de um troço quando se acaba de mexer nos tubos.
        if let Some(&kpa) = tubagem.pressoes.get(&n) {
            let v = &mut rede.volumes[volume];
            v.kpa = if v.kpa == ATMOSFERA_KPA {
                kpa
            } else {
                v.kpa.max(kpa)
            };
        }
    }
    for p in pecas {
        if let PecaOleo::Reservatorio { no, .. } = p {
            if conduz(no) {
                let v = &mut m.rede.volumes[m.de[no]];
                (v.kpa, v.fixo) = (ATMOSFERA_KPA, true);
            }
        }
    }
    for (k, p) in pecas.iter().enumerate() {
        if p.nos().iter().all(conduz) {
            m.poe(k, p);
        }
    }
    m.para_as_secas();
    m
}

/// Um comando com as pressões acima da atmosférica, para os volumes da rede. Duas áreas ligadas ao
/// mesmo tubo contam como uma só.
fn absoluto(c: &Comando<u32>, volume: impl Fn(u32) -> usize) -> Comando<usize> {
    let soma: f64 = c.pesos.iter().map(|p| p.1).sum();
    let mut pesos: BTreeMap<usize, f64> = BTreeMap::new();
    for &(n, peso) in &c.pesos {
        *pesos.entry(volume(n)).or_default() += peso;
    }
    Comando {
        pesos: pesos.into_iter().collect(),
        limiar_kpa: c.limiar_kpa + soma * ATMOSFERA_KPA,
        faixa_kpa: c.faixa_kpa,
    }
}

impl Montagem {
    pub(super) fn liga(&mut self, id: u32, de: u32, para: u32, condutancia: f64, regra: Regra) {
        self.rede
            .liga(self.de[&de], self.de[&para], condutancia, regra);
        self.donos.push((id, Some(de), Some(para)));
    }

    pub(super) fn comanda(&mut self, comando: &Comando<u32>) {
        let comando = absoluto(comando, |n| self.de[&n]);
        if let Some(ramo) = self.rede.ramos.last_mut() {
            ramo.comandos.push(comando);
        }
    }

    /// Uma bomba a que não chega óleo do reservatório não dá nenhum.
    fn para_as_secas(&mut self) {
        let mut tem: Vec<bool> = self.rede.volumes.iter().map(|v| v.fixo).collect();
        let mut mudou = true;
        while std::mem::take(&mut mudou) {
            for ramo in &self.rede.ramos {
                let volta = matches!(ramo.regra, Regra::Livre | Regra::Vazao { .. });
                for (de, para, passa) in [(ramo.de, ramo.para, true), (ramo.para, ramo.de, volta)] {
                    if passa && tem[de] && !tem[para] {
                        tem[para] = true;
                        mudou = true;
                    }
                }
            }
        }
        for ramo in &mut self.rede.ramos {
            if let Regra::Deslocamento { lpm, .. } = &mut ramo.regra {
                *lpm *= f64::from(u8::from(tem[ramo.de]));
            }
        }
    }

    fn poe(&mut self, k: usize, peca: &PecaOleo) {
        let livre = condutancia_oleo(RESISTENCIA);
        let retencao = Regra::Retencao { abre_kpa: 0.0 };
        match peca {
            PecaOleo::Reservatorio { .. } | PecaOleo::Pressostato { .. } => {}
            PecaOleo::Bomba { .. }
            | PecaOleo::Fuga { .. }
            | PecaOleo::Rotativa { .. }
            | PecaOleo::BombaDeAr { .. }
            | PecaOleo::Permutador { .. } => self.alimentacao(k, peca),
            PecaOleo::Direcional {
                id,
                valvula,
                portas,
                resistencia,
                carretel,
            } => {
                let no = |nome: &str| portas.iter().find(|p| p.nome == nome).map(|p| p.no);
                let condutancia = condutancia_oleo(*resistencia);
                let mut passa = |a: &str, b: &str| {
                    if let (Some(a), Some(b)) = (no(a), no(b)) {
                        self.liga(*id, a, b, condutancia, Regra::Livre);
                    }
                };
                let aberta = carretel
                    .as_ref()
                    .is_some_and(|c| c.segunda_aberta && valvula.estado.posicao(c.posicoes) == 1);
                if aberta {
                    // As quatro arestas do carretel ficam destapadas.
                    for (a, b) in [("P", "A"), ("P", "B"), ("A", "T"), ("B", "T")] {
                        passa(a, b);
                    }
                } else {
                    for par in valvula.pares_ligados() {
                        passa(&par.a, &par.b);
                    }
                }
            }
            PecaOleo::Proporcional { id, vias, carretel } => {
                for (de, para, condutancia, regra) in abertas(vias, carretel) {
                    self.liga(*id, de, para, condutancia, regra);
                }
            }
            PecaOleo::Reguladora {
                id,
                a,
                b,
                caudal,
                retorno_livre,
            } => {
                let lpm = f64::from(*caudal) / 100.0;
                self.liga(*id, *a, *b, 0.0, Regra::Vazao { lpm });
                if *retorno_livre {
                    self.liga(*id, *b, *a, livre, retencao);
                }
            }
            PecaOleo::Passagens { id, passagens } => {
                for p in passagens {
                    let condutancia = condutancia_oleo(p.resistencia);
                    self.liga(*id, p.de, p.para, condutancia, p.regra);
                    if let Some(c) = &p.comando {
                        self.comanda(c);
                    }
                }
            }
            PecaOleo::Atuador {
                id,
                vias,
                camaras,
                atuador,
                pistao,
            } => self.atuador(k, (*id, atuador, pistao), [vias, camaras]),
            PecaOleo::Acumulador {
                no,
                volume_cm3,
                precarga_kpa,
                expoente,
                oleo_mm3,
                ..
            } => {
                let gas = Gas {
                    litros: f64::from((*volume_cm3).max(1)) / 1000.0,
                    pre_carga_kpa: f64::from(*precarga_kpa) + ATMOSFERA_KPA,
                    expoente: *expoente,
                };
                let boca = self.de[no];
                // Vazio, tem a válvula encostada: a pressão é a de quem lá chega.
                let kpa = if *oleo_mm3 > 0.0 {
                    gas.kpa(oleo_mm3 / 1e6)
                } else {
                    self.rede.volumes[boca].kpa.min(gas.pre_carga_kpa)
                };
                let dentro = self.rede.volume(kpa, ACUMULADOR_L);
                self.rede.volumes[dentro].gas = Some(gas);
                self.rede.liga(
                    boca,
                    dentro,
                    condutancia_oleo(RESISTENCIA_ACUMULADOR),
                    Regra::Livre,
                );
                self.donos.push((peca.id(), Some(*no), None));
                self.acumuladores.insert(k, dentro);
            }
        }
    }

    /// Passa para as peças o que a rede lhes fez.
    pub(super) fn le(&self, pecas: &mut [PecaOleo]) {
        let kpa = |no: &u32| self.rede.volumes[self.de[no]].kpa - ATMOSFERA_KPA;
        for (k, p) in pecas.iter_mut().enumerate() {
            match p {
                PecaOleo::Atuador { pistao, .. } => {
                    let e = self.embolos.get(&k).map(|&e| &self.rede.embolos[e]);
                    *pistao = PistaoOleo {
                        posicao: e.map_or(pistao.posicao, |e| e.posicao),
                        velocidade: e.map_or(0.0, |e| e.velocidade),
                    };
                }
                PecaOleo::Acumulador { oleo_mm3, .. } => {
                    let v = self.acumuladores.get(&k).map(|&v| &self.rede.volumes[v]);
                    if let Some((gas, kpa)) = v.and_then(|v| Some((v.gas?, v.kpa))) {
                        *oleo_mm3 = gas.oleo(kpa).0 * 1e6;
                    }
                }
                PecaOleo::Pressostato {
                    no,
                    ajuste_kpa,
                    histerese_kpa,
                    fechado,
                    ..
                } => {
                    let desce = if *fechado { *histerese_kpa } else { 0.0 };
                    *fechado = kpa(no) + FOLGA_PRESSOSTATO_KPA >= *ajuste_kpa - desce;
                }
                p => self.le_alimentacao(k, p),
            }
        }
    }

    /// O óleo que passa em cada passagem.
    pub(super) fn caudais(&self) -> Vec<Passou> {
        (self.donos.iter().enumerate())
            .map(|(ramo, &(id, de, para))| Passou {
                id,
                de,
                para,
                lpm: self.rede.caudal(ramo),
            })
            .chain(self.veios.iter().map(|v| Passou {
                id: v.id,
                de: Some(v.lados[0]),
                para: Some(v.lados[1]),
                lpm: v.litros_rad * self.rede.rotores[v.motor].velocidade * 60.0,
            }))
            .collect()
    }
}
