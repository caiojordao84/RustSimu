//! Por onde o óleo pode passar, e quanto cabe em cada caminho.

use std::collections::{BTreeMap, BTreeSet};

use super::{PecaOleo, EPS, LIVRE};

/// Passagens orientadas, com o caudal máximo de cada uma.
#[derive(Default)]
pub(super) struct Passagens {
    /// Zona de cada nó: os nós ligados sem nenhum estrangulamento partilham a mesma pressão e
    /// contam como um só, representado pelo de número mais baixo.
    pub(super) zona: BTreeMap<u32, u32>,
    pub(super) saidas: BTreeMap<u32, Vec<(u32, f64)>>,
    pub(super) entradas: BTreeMap<u32, Vec<(u32, f64)>>,
}

impl Passagens {
    pub(super) fn zona(&self, no: u32) -> u32 {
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
    pub(super) fn alcance(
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
pub(super) fn caudal_maximo(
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

/// Caudal máximo até `destino`, somando todas as `fontes` `(zona, caudal)`.
pub(super) fn caudal_somado(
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

pub(super) fn passagens(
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
