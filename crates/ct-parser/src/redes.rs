//! A rede de uma página: que portas são o mesmo ponto.

use std::collections::BTreeMap;

use super::linhas::eh_conexao;
use super::Pagina;

/// Aresta da rede: porta N do componente ligada ao nó que contém a Connection `conn`.
#[derive(Debug, Clone)]
pub struct Aresta {
    pub componente: u32,
    pub tipo_comp: String,
    pub porta: u32,
    pub no: u32,
    pub conn: u32,
}

/// Rede de nós reconstruída.
///
/// Nó = fecho transitivo de `{CON a b} ∪ {gate com origem na classe linha}`
/// sobre as linhas-objeto — a classe linha inclui as Connection e as junções
/// `*Triconnection`, que costuram o nó pelos próprios gates (3-4 segmentos).
/// Aresta = componente + porta → nó da Connection destino.
#[derive(Debug)]
pub struct Rede {
    /// Raiz do union-find → ids das Connections membros (ordenados).
    pub nos: BTreeMap<u32, Vec<u32>>,
    pub arestas: Vec<Aresta>,
    /// Gates que referenciam componente inexistente (objeto deletado).
    pub gates_orfaos: u32,
}

impl Rede {}

/// Union-find com path halving (fidelidade ao Python de referência).
#[derive(Default)]
struct Uf {
    pai: BTreeMap<u32, u32>,
}

impl Uf {
    fn acha(&mut self, x: u32) -> u32 {
        self.pai.entry(x).or_insert(x);
        let mut atual: u32 = x;
        loop {
            // // RE: fidelidade ao Python de referência:
            // // RE:   while pai[x] != x: pai[x] = pai[pai[x]]; x = pai[x]
            let p = self.pai[&atual];
            if p == atual {
                break;
            }
            let avo = self.pai.get(&p).copied().unwrap_or(p);
            self.pai.insert(atual, avo);
            atual = avo;
        }
        atual
    }

    fn une(&mut self, a: u32, b: u32) {
        let ra = self.acha(a);
        let rb = self.acha(b);
        if ra != rb {
            self.pai.insert(rb, ra);
        }
    }
}

impl Pagina {
    /// Reconstrói a rede de nós (replicando a semântica validada do Python).
    pub fn rede(&self) -> Rede {
        // // RE: 0x4c9ec0 — uniões na ordem do parser/serializador original:
        // // RE: registro das Connections, uniões por CON, depois junções por gates.
        let mut uf = Uf::default();
        for (&oid, o) in &self.objetos {
            if eh_conexao(&o.tipo) {
                uf.acha(oid);
            }
        }
        for c in &self.cons {
            uf.une(c.a, c.b);
        }
        // passagem 1: gates cuja origem também é Connection (junções) unem nós
        for g in &self.gates {
            if let Some(o) = self.objetos.get(&g.comp) {
                if eh_conexao(&o.tipo) {
                    uf.une(g.comp, g.conn);
                }
            }
        }
        // passagem 2: nós finais e arestas de componentes
        let mut nos: BTreeMap<u32, Vec<u32>> = BTreeMap::new();
        let chaves: Vec<u32> = uf.pai.keys().copied().collect();
        for oid in chaves {
            nos.entry(uf.acha(oid)).or_default().push(oid);
        }
        for membros in nos.values_mut() {
            membros.sort_unstable();
        }
        let mut arestas = Vec::with_capacity(self.gates.len());
        let mut gates_orfaos = 0u32;
        for g in &self.gates {
            match self.objetos.get(&g.comp).map(|o| o.tipo.clone()) {
                None => gates_orfaos += 1,
                Some(t) if eh_conexao(&t) => {}
                Some(t) => arestas.push(Aresta {
                    componente: g.comp,
                    tipo_comp: t,
                    porta: g.porta,
                    no: uf.acha(g.conn),
                    conn: g.conn,
                }),
            }
        }
        Rede {
            nos,
            arestas,
            gates_orfaos,
        }
    }
}
