//! Desvia os tubos e os fios que passam por cima do que não é deles.
//!
//! No FluidSIM o que está ligado diz-se à parte, e um tubo pode passar sobre a ponta, o borne ou o
//! tubo de outra rede sem lhe tocar. Na nossa folha tocar é ligar. Cada rede é aqui um conjunto de
//! passos da grelha: tiram-se os que pisam outra rede e juntam-se os bocados que sobram pelo
//! caminho livre mais curto.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet};

use super::import::{simplify_wire_segments, Troco};
use crate::model::SUB_GRID_UNITS;

type Point = (i32, i32);
/// Um passo da grelha, do ponto menor para o maior.
type Passo = (Point, Point);

const PASSO: i32 = SUB_GRID_UNITS as i32;
/// Quanto um canto pesa no caminho, em passos.
const CUSTO_CANTO: u32 = 3;
/// Quanto o desvio se pode afastar do que a rede já ocupa, em passos.
const MARGEM: i32 = 10;

/// O que está ligado entre si no ficheiro, com o seu desenho.
#[derive(Default)]
pub(super) struct Rede {
    pub trocos: Vec<Troco>,
    /// Os bornes dela: não podem sair do sítio.
    pub bornes: BTreeSet<Point>,
}

/// Desvia o que for preciso para nenhuma rede tocar noutra nem nos bornes `soltos`.
pub(super) fn desvia<'a>(
    redes: impl Iterator<Item = &'a mut Rede>,
    soltos: impl Iterator<Item = Point>,
) {
    let mut redes: Vec<&mut Rede> = redes.collect();
    let soltos: Vec<Point> = soltos.collect();
    // À segunda volta passam as redes que só ficaram com caminho depois de outra sair da frente.
    for i in (0..redes.len()).chain(0..redes.len()) {
        let mut alheio = Alheio::default();
        alheio.pontas.extend(&soltos);
        for outra in redes.iter().enumerate().filter(|(j, _)| *j != i) {
            alheio.junta(outra.1);
        }
        // Dois bornes no mesmo sítio não se separam com desvios.
        alheio.pontas.retain(|p| !redes[i].bornes.contains(p));
        if let Some(trocos) = redesenha(redes[i], &alheio) {
            redes[i].trocos = trocos;
        }
    }
}

/// O que as outras redes ocupam.
#[derive(Default)]
struct Alheio {
    /// Pontas, cantos e bornes: não se lhes pode tocar.
    pontas: HashSet<Point>,
    passos: HashSet<Passo>,
    /// Pontos por onde passam a direito: só se cruzam de lado a lado.
    ocupados: HashSet<Point>,
}

impl Alheio {
    fn junta(&mut self, rede: &Rede) {
        self.pontas.extend(&rede.bornes);
        for &(a, b) in &rede.trocos {
            self.pontas.extend([a, b]);
            for (p, q) in passos(a, b) {
                self.passos.insert((p, q));
                self.ocupados.extend([p, q]);
            }
        }
    }

    fn pisado(&self, passo: &Passo) -> bool {
        self.passos.contains(passo)
            || self.pontas.contains(&passo.0)
            || self.pontas.contains(&passo.1)
    }

    /// Se um caminho pode ter aqui um canto ou uma ponta.
    fn livre(&self, p: Point) -> bool {
        !self.pontas.contains(&p) && !self.ocupados.contains(&p)
    }
}

fn passos(a: Point, b: Point) -> impl Iterator<Item = Passo> {
    let (a, b) = (a.min(b), a.max(b));
    let (dx, dy) = ((b.0 - a.0).signum() * PASSO, (b.1 - a.1).signum() * PASSO);
    let n = ((b.0 - a.0) + (b.1 - a.1)).abs() / PASSO;
    // Só os troços direitos têm passos.
    let n = if a.0 == b.0 || a.1 == b.1 { n } else { 0 };
    (0..n).map(move |k| {
        let p = (a.0 + dx * k, a.1 + dy * k);
        (p, (p.0 + dx, p.1 + dy))
    })
}

/// O desenho novo da rede, ou `None` se não pisa nada ou se não há por onde desviar.
fn redesenha(rede: &Rede, alheio: &Alheio) -> Option<Vec<Troco>> {
    let todos: BTreeSet<Passo> = (rede.trocos.iter())
        .flat_map(|&(a, b)| passos(a, b))
        .collect();
    let mut nossos: BTreeSet<Passo> = (todos.iter())
        .filter(|p| !alheio.pisado(p))
        .copied()
        .collect();
    if nossos.len() == todos.len() {
        return None;
    }
    // Ficam onde estão os bornes e as pontas soltas, que acabavam numa peça que não veio. Uma ponta
    // solta em cima do que é de outra rede recua.
    let mut presos = rede.bornes.clone();
    let tocam = vizinhos(&todos);
    let pontas = tocam
        .iter()
        .filter(|(p, v)| v.len() == 1 && !rede.bornes.contains(p));
    for (&ponta, v) in pontas {
        presos.insert(if alheio.livre(ponta) { ponta } else { v[0] });
    }

    loop {
        let mut bocados = bocados(&nossos, &presos);
        // Nunca fica sem nada: um borne sozinho também é um bocado.
        let primeiro = bocados.pop()?;
        if bocados.is_empty() {
            break;
        }
        let resto: HashSet<Point> = bocados.into_iter().flatten().collect();
        nossos.extend(caminho(&primeiro, &resto, alheio)?);
    }
    // O que ficou pendurado, porque o caminho novo já não passa por lá.
    loop {
        let soltos: Vec<Point> = (vizinhos(&nossos).into_iter())
            .filter_map(|(p, v)| (v.len() == 1 && !presos.contains(&p)).then_some(p))
            .collect();
        if soltos.is_empty() {
            break;
        }
        nossos.retain(|(a, b)| !soltos.contains(a) && !soltos.contains(b));
    }
    Some(simplify_wire_segments(nossos.into_iter().collect()))
}

fn vizinhos(passos: &BTreeSet<Passo>) -> BTreeMap<Point, Vec<Point>> {
    let mut feitos: BTreeMap<Point, Vec<Point>> = BTreeMap::new();
    for &(a, b) in passos {
        feitos.entry(a).or_default().push(b);
        feitos.entry(b).or_default().push(a);
    }
    feitos
}

/// Os bocados em que a rede está partida.
fn bocados(passos: &BTreeSet<Passo>, presos: &BTreeSet<Point>) -> Vec<BTreeSet<Point>> {
    let vizinhos = vizinhos(passos);
    let mut faltam: BTreeSet<Point> = vizinhos.keys().chain(presos).copied().collect();
    let mut feitos = Vec::new();
    while let Some(p) = faltam.pop_first() {
        let mut bocado = BTreeSet::from([p]);
        let mut fila = vec![p];
        while let Some(p) = fila.pop() {
            for q in vizinhos.get(&p).into_iter().flatten() {
                if faltam.remove(q) {
                    bocado.insert(*q);
                    fila.push(*q);
                }
            }
        }
        feitos.push(bocado);
    }
    feitos
}

/// O caminho livre mais curto, com poucos cantos, entre um bocado da rede e os outros.
fn caminho(de: &BTreeSet<Point>, ate: &HashSet<Point>, alheio: &Alheio) -> Option<Vec<Passo>> {
    let todos = || de.iter().chain(ate);
    let folga = MARGEM * PASSO;
    let xs = (
        todos().map(|p| p.0).min()? - folga,
        todos().map(|p| p.0).max()? + folga,
    );
    let ys = (
        todos().map(|p| p.1).min()? - folga,
        todos().map(|p| p.1).max()? + folga,
    );
    const LADOS: [Point; 4] = [(PASSO, 0), (0, PASSO), (-PASSO, 0), (0, -PASSO)];

    let mut fila: BinaryHeap<Reverse<(u32, Point, usize)>> = BinaryHeap::new();
    let mut custos: HashMap<(Point, usize), u32> = HashMap::new();
    let mut vindo: HashMap<(Point, usize), (Point, usize)> = HashMap::new();
    for &p in de.iter().filter(|p| alheio.livre(**p)) {
        for lado in 0..LADOS.len() {
            custos.insert((p, lado), 0);
            fila.push(Reverse((0, p, lado)));
        }
    }
    while let Some(Reverse((custo, p, lado))) = fila.pop() {
        if custos[&(p, lado)] < custo {
            continue;
        }
        if ate.contains(&p) && alheio.livre(p) {
            let mut feito = Vec::new();
            let mut aqui = (p, lado);
            while let Some(&antes) = vindo.get(&aqui) {
                feito.push((antes.0.min(aqui.0), antes.0.max(aqui.0)));
                aqui = antes;
            }
            return Some(feito);
        }
        for (novo, d) in LADOS.iter().enumerate() {
            let q = (p.0 + d.0, p.1 + d.1);
            let volta = novo != lado;
            let fora = q.0 < xs.0 || q.0 > xs.1 || q.1 < ys.0 || q.1 > ys.1;
            let para_tras = novo == (lado + 2) % LADOS.len();
            if fora || para_tras || (volta && !alheio.livre(p)) {
                continue;
            }
            if alheio.pisado(&(p.min(q), p.max(q))) {
                continue;
            }
            let custo = custo + 1 + if volta { CUSTO_CANTO } else { 0 };
            if custos.get(&(q, novo)).is_none_or(|c| custo < *c) {
                custos.insert((q, novo), custo);
                vindo.insert((q, novo), (p, lado));
                fila.push(Reverse((custo, q, novo)));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests;
