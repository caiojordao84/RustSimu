//! Parser do corpo `.ct` do FluidSIM (pós-descompressão) para o modelo do RustSimu.
//!
//! Consome o corpo já decifrado (saída de `decifra_ct.py` — arquivo `*.ct.corpo.txt`)
//! e reconstrói objetos, propriedades LISP, gates (portas), conexões (CON), DSD,
//! símbolos por estado (SYM) e a rede de nós (union-find sobre `CON` e gates de junção).
//!
//! Especificação de referência: `analise/scripts/parse_ct.py` (validado, 4/4 corpus)
//! e `analise/NOTAS.md` (gramática + semântica da rede).
//!
//! O módulo irmão [`pic`] decifra o `PIC.BIN` (catálogo de símbolos vetoriais)
//! e o [`sym`] renderiza os desenhos por estado (`SYM`) do corpo `.ct`.
//! O [`contrato`] fixa os tipos da integração (ar, válvula, cilindro, esquema)
//! no formato que o RustSimu vai receber. O [`dicionario`] mapeia cada classe
//! do `ep.kb` para um `concept_id`. O [`escala`] converte unidades do FluidSIM
//! para a grade de 48 px e posiciona bornes a partir dos opcodes 10–15.
//! O [`motor`] propaga pressão de ar (P3) e o acoplamento elétrico (P4); o [`oleo`] calcula
//! caudal e pressão nos circuitos hidráulicos que partilham os mesmos tubos.
//! O [`adaptador`] traduz a página `.ct` para o [`contrato::Esquema`] (P5).
//!
//! // RE: 0x4c9ec0 serializador do .ct (LAB_004cb04d grava gates por objeto)
//! // RE: 0x4cd180 parser principal; 0x4c80a0 leitor de linha
//! // RE: 0x5cbb00-0x5cbe90 strings de formato (" S %s %c %ld", "gate%ld", "CON %s"...)
//! // RE: ad_sym.dll nomeia as propriedades: "all_gates", "gate1..3", "gate_pos1", "con_descr%ld"

pub mod adaptador;
pub mod contrato;
pub mod dicionario;
pub mod escala;
pub mod motor;
pub mod oleo;
pub mod pic;
pub mod sym;

use std::collections::BTreeMap;

/// Propriedade LISP: `S <nome> <tipo> <valor>` ou `F <ctx> <nome> <tipo> <valor>`.
///
/// Tipos: `I` inteiro, `F` ponto flutuante, `S` string (pode conter TAB/espaços),
/// `B` booleano (`T`/`F`), `V` lista, `N` nulo.
#[derive(Debug, Clone)]
pub struct Propriedade {
    pub nome: String,
    pub tipo: char,
    pub valor: String,
    /// Contexto de propriedades `F` (`con_descr1`, `label_pos`, ...).
    pub contexto: Option<String>,
}

/// Objeto da página: `<Tipo> O<id> <x1> <y1> <x2> <y2> <flag> <ang> <cor>`.
#[derive(Debug, Clone)]
pub struct Objeto {
    pub id: u32,
    pub tipo: String,
    /// Caixa delimitadora em unidades internas (grade de 10240).
    pub bbox: [i64; 4],
    pub flag: i64,
    pub angulo: i64,
    pub cor: i64,
    pub props: Vec<Propriedade>,
    /// Geometria local `L x1 y1 x2 y2` (polilinhas relativas ao bbox).
    pub linhas: Vec<[i64; 4]>,
}

impl Objeto {
    /// Última propriedade com o nome dado.
    pub fn prop(&self, nome: &str) -> Option<&str> {
        self.props
            .iter()
            .rev()
            .find(|p| p.nome == nome)
            .map(|p| p.valor.as_str())
    }
}

/// Porta de componente: `gate<N> # <comp> <conn>`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Gate {
    /// Número da porta (1-based).
    pub porta: u32,
    /// Id do objeto de origem (componente ou junção `*Triconnection`).
    pub comp: u32,
    /// Id do objeto `*Connection` destino.
    pub conn: u32,
}

/// Conexão do desenho: `CON <estilo> <a> <b>` + propriedades (`COLOR`, `Style`).
///
/// Estilos por domínio: `PLine` (pneumática), `DLine` (digital), ...
#[derive(Debug, Clone)]
pub struct Conexao {
    pub estilo: String,
    pub a: u32,
    pub b: u32,
    pub props: Vec<Propriedade>,
}

/// Primitiva de desenho do `SYM`.
///
/// Tipos: `1` linha, `2` polilinha/arco, `3` círculo (`x y d cor esp`),
/// `5` curva (4 pares de pontos + flag), `7` texto (`x y tam f1..f4` + texto rotulado:
/// rótulos de portas "1"/"3"/"5" e operadores lógicos "&", "RS", ">", "-").
#[derive(Debug, Clone)]
pub struct Primitiva {
    pub tipo: u32,
    pub nums: Vec<i64>,
    pub texto: String,
}

/// Desenho por estado do componente: `SYM <n>` + primitivas.
#[derive(Debug, Clone, Default)]
pub struct Simbolo {
    pub numero: u32,
    pub primitivas: Vec<Primitiva>,
}

/// Página decodificada do `.ct`.
#[derive(Debug, Default)]
pub struct Pagina {
    /// Bitmap de pré-visualização (`PREVIEW <n>`: n bytes brutos + DWORD rodapé).
    pub preview: Vec<u8>,
    /// Tamanho declarado do preview.
    pub preview_tam: u32,
    /// Vetor do `COPREVIEW` (digital), quando presente.
    pub copreview: Vec<u8>,
    pub objetos: BTreeMap<u32, Objeto>,
    pub gates: Vec<Gate>,
    pub cons: Vec<Conexao>,
    /// Linhas do bloco DSD (Grafcet), entre `BEGINDSD` e `ENDDSD`.
    pub dsd: Vec<String>,
    pub syms: BTreeMap<u32, Simbolo>,
    /// Ocorrências do separador literal `0 0 0 # 0 0 0 0 0 0` (fim da lista de objetos).
    pub separadores: u32,
}

/// Erro estrutural do corpo decodificado.
#[derive(Debug)]
pub struct ErroParse {
    /// Frase com um `{}` por valor: quem mostra o erro pode traduzi-la.
    pub modelo: &'static str,
    pub valores: Vec<String>,
}

impl ErroParse {
    pub fn new(modelo: &'static str, valores: &[&dyn std::fmt::Display]) -> Self {
        Self {
            modelo,
            valores: valores.iter().map(|v| v.to_string()).collect(),
        }
    }
}

impl std::fmt::Display for ErroParse {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("erro de parse do corpo .ct: ")?;
        let mut valores = self.valores.iter();
        for (i, parte) in self.modelo.split("{}").enumerate() {
            if i > 0 {
                f.write_str(valores.next().map_or("{}", String::as_str))?;
            }
            f.write_str(parte)?;
        }
        Ok(())
    }
}
impl std::error::Error for ErroParse {}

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

impl Rede {
    /// Raiz (nó) que contém a Connection dada, se registrada.
    pub fn no_da_conexao(&self, conn: u32) -> Option<u32> {
        self.nos
            .iter()
            .find(|(_, membros)| membros.binary_search(&conn).is_ok())
            .map(|(raiz, _)| *raiz)
    }
}

// ---------------------------------------------------------------- lookahead bytes

fn find_bytes(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    hay.get(from..)?
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|p| p + from)
}

/// Posição do byte seguinte ao fim da linha (procura '\n' a partir de `from`).
fn fim_linha(hay: &[u8], from: usize) -> usize {
    hay.iter()
        .skip(from)
        .position(|&b| b == b'\n')
        .map_or(hay.len(), |p| from + p + 1)
}

/// Posição do byte seguinte à linha contendo o marcador.
fn fim_do_marcador(hay: &[u8], marcador: &[u8], from: usize) -> Option<usize> {
    find_bytes(hay, marcador, from).map(|p| fim_linha(hay, p))
}

// ---------------------------------------------------------------- pequenas ferras

fn e_digito(b: u8) -> bool {
    b.is_ascii_digit()
}

/// Todos os tokens são inteiros em texto (com '-' opcional à esquerda), sem sinal '+'.
fn eh_inteiros(toks: &[&str]) -> bool {
    toks.iter().all(|t| {
        !t.is_empty()
            && t.bytes()
                .enumerate()
                .all(|(i, c)| e_digito(c) || (i == 0 && c == b'-'))
    })
}

fn parse_num(s: &str) -> Option<i64> {
    if !eh_inteiros(&[s]) {
        return None;
    }
    s.trim().parse().ok()
}

/// Tipos de objeto que são "linhas" da rede (a classe Connection do cabeçalho original).
/// Classe de infraestrutura da rede: `*Connection` e `*Triconnection` (junções).
///
/// // RE: ad_sym.dll registra as classes 'Connection' e 'Triconnection' (junção T);
/// // RE: o teste antigo `contains("Connection")` (C maiúsculo) NÃO casa em
/// // RE: 'PTriconnection' = 'P' + 'Tri' + 'connection' — teste insensível à caixa.
/// `*Connection` e `*Triconnection` (junções) — infraestrutura, nunca item.
pub fn eh_conexao(tipo: &str) -> bool {
    tipo.to_ascii_lowercase().contains("connection")
}

/// Nome simbólico (tipos de objeto / part numbers como `152841` / propriedades LISP).
fn eh_nome_simb(tok: &str) -> bool {
    !tok.is_empty()
        && tok
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

// ---------------------------------------------------------------- console do parse

/// Propriedade LISP: ` S <nome> <tipo> <valor>` / ` F <ctx> <nome> <tipo> <valor>`.
///
/// Fiel ao regex do Python de referência (`^ S ([^ ]+) ([IFSBNV]) ?(.*)$`): o espaço
/// entre tipo e valor é opcional (valor pode ser vazio) e o valor pode conter espaços/TAB.
fn casou_prop(linha: &str) -> Option<Propriedade> {
    let s = linha.trim_end();
    let (ctx, base) = if let Some(r) = s.strip_prefix(" F ") {
        let esp = r.find(' ')?;
        (Some(r[..esp].to_string()), &r[esp + 1..])
    } else {
        (None, s.strip_prefix(" S ")?)
    };
    let esp = base.find(' ')?;
    if esp == 0 {
        return None;
    }
    let nome = &base[..esp];
    let resto = &base[esp + 1..];
    let tipo = resto.chars().next()?;
    if !"IFSBNV".contains(tipo) {
        return None;
    }
    let valor = resto[1..].strip_prefix(' ').unwrap_or(&resto[1..]);
    Some(Propriedade {
        nome: nome.to_string(),
        tipo,
        valor: valor.trim_end().to_string(),
        contexto: ctx,
    })
}

/// `<Tipo> O<id> <x1> <y1> <x2> <y2> <flag> <ang> <cor>` (9 tokens, 7 inteiros no fim).
fn casou_objeto(st: &str) -> Option<Objeto> {
    let campos: Vec<&str> = st.split_whitespace().collect();
    if campos.len() != 9 || !eh_inteiros(&campos[2..9]) || !eh_nome_simb(campos[0]) {
        return None;
    }
    let id_str = campos[1].strip_prefix('O')?;
    if id_str.is_empty() || !id_str.bytes().all(e_digito) {
        return None;
    }
    let id: u32 = id_str.parse().ok()?;
    Some(Objeto {
        id,
        tipo: campos[0].to_string(),
        bbox: [
            campos[2].parse().ok()?,
            campos[3].parse().ok()?,
            campos[4].parse().ok()?,
            campos[5].parse().ok()?,
        ],
        flag: campos[6].parse().unwrap_or(0),
        angulo: campos[7].parse().unwrap_or(0),
        cor: campos[8].parse().unwrap_or(0),
        props: Vec::new(),
        linhas: Vec::new(),
    })
}

/// `L x1 y1 x2 y2` — geometria local do objeto corrente.
fn casou_linha_geom(st: &str) -> Option<[i64; 4]> {
    let c: Vec<&str> = st.split_whitespace().collect();
    if c.len() != 5 || c[0] != "L" || !eh_inteiros(&c[1..5]) {
        return None;
    }
    Some([
        c[1].parse().ok()?,
        c[2].parse().ok()?,
        c[3].parse().ok()?,
        c[4].parse().ok()?,
    ])
}

/// `gate<N> # <comp> <conn>` — porta N do objeto `comp` liga na linha-objeto `conn`.
fn casou_gate(st: &str) -> Option<Gate> {
    let (num, resto) = st.strip_prefix("gate")?.split_once(" # ")?;
    if num.is_empty() || !num.bytes().all(e_digito) {
        return None;
    }
    let mut t = resto.split_whitespace();
    let (a, b) = (t.next()?, t.next()?);
    if t.next().is_some() || !eh_inteiros(&[a, b]) {
        return None;
    }
    Some(Gate {
        porta: num.parse().ok()?,
        comp: a.parse().ok()?,
        conn: b.parse().ok()?,
    })
}

/// `CON <estilo> <a> <b>` — costura as linhas-objeto a e b no mesmo nó.
fn casou_con(st: &str) -> Option<Conexao> {
    let resto = st.strip_prefix("CON ")?;
    let mut t = resto.split_whitespace();
    let (estilo, a, b) = (t.next()?, t.next()?, t.next()?);
    if t.next().is_some() || !eh_inteiros(&[a, b]) {
        return None;
    }
    Some(Conexao {
        estilo: estilo.to_string(),
        a: a.parse().ok()?,
        b: b.parse().ok()?,
        props: Vec::new(),
    })
}

/// Primitiva do `SYM` (`1` linha, `2` polilinha, `3` círculo, `5` curva, `7` texto...).
///
/// // RE: primitivos gravados por SYM no serializador; `7 x y tam f1..f4 <texto>` é
/// // RE: TEXTO rotulado (7 números fixos) — rótulo de porta ou operador lógico.
fn casou_prim(st: &str) -> Option<Primitiva> {
    let mut t = st.split_whitespace();
    let tok = t.next()?;
    if tok.len() > 2 || !tok.bytes().all(e_digito) {
        return None;
    }
    let tipo: u32 = tok.parse().ok()?;
    if !(1..=9).contains(&tipo) {
        return None;
    }
    let partes: Vec<&str> = t.collect();
    if tipo == 7 {
        // 7 números fixos (x y tamanho f1..f4) + texto (rótulo/operador). Correção sobre
        // o Python de referência, cujo filtro engolia o 8º token quando era numérico.
        let nums: Vec<i64> = partes[..partes.len().min(7)]
            .iter()
            .filter_map(|x| x.parse().ok())
            .collect();
        Some(Primitiva {
            tipo,
            nums,
            texto: partes[7.min(partes.len())..].join(" "),
        })
    } else {
        // demais primitivos: só números (o Python filtrava; identificado sem não-numéricos)
        Some(Primitiva {
            tipo,
            nums: partes.iter().filter_map(|x| x.parse().ok()).collect(),
            texto: String::new(),
        })
    }
}

// ---------------------------------------------------------------- union-find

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

// ---------------------------------------------------------------- varredura textual

/// Varre o corpo textual em fases: objetos/gates/CONs → ENDT → DSD → SYMs.
fn varrer(linhas: &[String], pag: &mut Pagina, ini: usize) {
    let n = linhas.len();

    // --- objetos, gates e CONs (até ENDT) ---
    let mut obj_atual: Option<u32> = None;
    let mut em_con = false;
    let mut i = ini;
    while i < n {
        let st = linhas[i].trim();
        if st.starts_with("ENDCT") {
            i += 1;
            break;
        }
        if let Some(o) = casou_objeto(st) {
            obj_atual = Some(o.id);
            em_con = false;
            pag.objetos.insert(o.id, o);
            i += 1;
            continue;
        }
        if let Some(g) = casou_gate(st) {
            pag.gates.push(g);
            i += 1;
            continue;
        }
        if let Some(c) = casou_con(st) {
            em_con = true;
            pag.cons.push(c);
            i += 1;
            continue;
        }
        if linhas[i].starts_with(" S ") || linhas[i].starts_with(" F ") {
            if let Some(p) = casou_prop(&linhas[i]) {
                if em_con {
                    if let Some(c) = pag.cons.last_mut() {
                        c.props.push(p);
                    }
                } else if let Some(id) = obj_atual {
                    if let Some(o) = pag.objetos.get_mut(&id) {
                        o.props.push(p);
                    }
                } // prop sem objeto corrente: descartada (idem Python)
                i += 1;
                continue;
            }
        }
        if st == "L" || st.starts_with("L ") {
            if let (Some(id), Some(geo)) = (obj_atual, casou_linha_geom(st)) {
                if let Some(o) = pag.objetos.get_mut(&id) {
                    o.linhas.push(geo);
                    i += 1;
                    continue;
                }
            }
        }
        if st == "0 0 0 # 0 0 0 0 0 0" {
            pag.separadores += 1;
        }
        i += 1;
    }

    // --- DSD (Grafcet) ---
    while i < n {
        if linhas[i].trim().starts_with("BEGINDSD") {
            i += 1;
            while i < n && !linhas[i].trim().starts_with("ENDDSD") {
                pag.dsd.push(linhas[i].clone());
                i += 1;
            }
            i += 1;
            break;
        }
        i += 1;
    }

    // --- SYM (desenhos por estado) ---
    let mut sim_atual: Option<u32> = None;
    while i < n {
        let st = linhas[i].trim();
        if st.starts_with("ENDSYM") {
            break;
        }
        let num = st
            .strip_prefix("SYM ")
            .unwrap_or(st.strip_prefix("SYM").unwrap_or(""))
            .trim()
            .parse::<i64>()
            .ok();
        if let Some(num) = num.filter(|v| (0..=u32::MAX as i64).contains(v)) {
            let num_u = num as u32;
            pag.syms.entry(num_u).or_insert_with(|| Simbolo {
                numero: num_u,
                primitivas: Vec::new(),
            });
            sim_atual = Some(num_u);
            i += 1;
            continue;
        }
        if let (Some(id), Some(pr)) = (sim_atual, casou_prim(st)) {
            if let Some(s) = pag.syms.get_mut(&id) {
                s.primitivas.push(pr);
            }
            i += 1;
            continue;
        }
        i += 1;
    }
}

impl Pagina {
    /// Faz o parse do corpo decodificado (bytes latin-1 com NULs de bitmap).
    pub fn parse(corpo: &[u8]) -> Result<Pagina, ErroParse> {
        let mut pag = Pagina::default();

        // --- PREVIEW: `PREVIEW <n>\n` + n bytes + DWORD rodapé + `ENDPREVIEW\n` ---
        let ipre = find_bytes(corpo, b"PREVIEW ", 0)
            .ok_or_else(|| ErroParse::new("seção PREVIEW ausente", &[]))?;
        let p_cab = fim_linha(corpo, ipre); // byte seguinte ao '\n' do cabeçalho
        if p_cab <= ipre + 9 {
            return Err(ErroParse::new("seção PREVIEW com cabeçalho inválido", &[]));
        }
        let tam = std::str::from_utf8(&corpo[ipre + 8..p_cab - 1])
            .ok()
            .and_then(parse_num)
            .ok_or_else(|| ErroParse::new("seção PREVIEW com tamanho inválido", &[]))?;
        let tam = usize::try_from(tam).unwrap_or(usize::MAX);
        let ini_bmp = p_cab;
        let fend = find_bytes(corpo, b"ENDPREVIEW", ini_bmp)
            .ok_or_else(|| ErroParse::new("fim da seção PREVIEW ausente", &[]))?;
        let fim_bmp = fend
            .checked_sub(4)
            .ok_or_else(|| ErroParse::new("seção PREVIEW truncada", &[]))?;
        if fim_bmp - ini_bmp != tam {
            return Err(ErroParse::new(
                "a seção PREVIEW declara {} bytes, mas tem {}",
                &[&tam, &(fim_bmp - ini_bmp)],
            ));
        }
        pag.preview_tam = tam.min(u32::MAX as usize) as u32;
        pag.preview = corpo[ini_bmp..fim_bmp].to_vec();
        let mut pos = fim_linha(corpo, fend);

        // --- COPREVIEW (digital): `COPREVIEW <n>\n` + n bytes + DWORD + `ENDCOPREVIEW\n` ---
        if let Some(i) = find_bytes(corpo, b"COPREVIEW ", pos) {
            let p_cab2 = fim_linha(corpo, i);
            let tam2 =
                std::str::from_utf8(&corpo[i + b"COPREVIEW ".len()..p_cab2.saturating_sub(1)])
                    .ok()
                    .and_then(parse_num)
                    .unwrap_or(0);
            let tam2 = usize::try_from(tam2).unwrap_or(usize::MAX);
            if let Some(fend2) = find_bytes(corpo, b"ENDCOPREVIEW", p_cab2) {
                let fim2 = fend2.checked_sub(4).unwrap_or(p_cab2);
                if fim2 > p_cab2 && (fim2 - p_cab2) == tam2 {
                    pag.copreview = corpo[p_cab2..fim2].to_vec();
                }
                pos = fim_linha(corpo, fend2);
            } else {
                // sem marcador de fim: segue textualmente (idem faro do Python)
                pos = p_cab2;
            }
        }
        // --- BEGIN_FSPREVIEW ... END_FSPREVIEW (skip) ---
        if let Some(i) = find_bytes(corpo, b"BEGIN_FSPREVIEW", pos) {
            pos = fim_do_marcador(corpo, b"END_FSPREVIEW", i).unwrap_or(pos);
        }

        // --- corpo textual (NULs→\n, como o Python de referência) ---
        let linhas: Vec<String> = corpo
            .get(pos.min(corpo.len())..)
            .unwrap_or(&[])
            .iter()
            .map(|&b| if b == 0 { b'\n' } else { b })
            .collect::<Vec<u8>>()
            .split(|&b| b == b'\n')
            .map(latin1)
            .collect();

        varrer(&linhas, &mut pag, 0);
        Ok(pag)
    }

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

// ---------------------------------------------------------------- texto

/// Decodificação latin-1 (byte = codepoint), fidelidade ao Python de referência.
fn latin1(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&b| char::from_u32(b as u32).unwrap_or('\u{fffd}'))
        .collect()
}

// ---------------------------------------------------------------- JSON (sem deps)

/// Serializa o modelo + rede no MESMO esquema JSON do `parse_ct.py` (fixtures comparáveis).
pub fn pagina_json(pag: &Pagina, nome: &str) -> String {
    let rede = pag.rede();
    let mut o = String::with_capacity(64 * 1024);
    o.push_str("{\"arquivo\": ");
    o.push_str(&json_str(nome));
    o.push_str(", \"objetos\": [");
    o.push_str(
        &pag.objetos
            .values()
            .map(objeto_json)
            .collect::<Vec<_>>()
            .join(","),
    );
    o.push_str("], \"gates\": [");
    o.push_str(
        &pag.gates
            .iter()
            .map(|g| {
                format!(
                    "{{\"porta\": {0}, \"comp\": {1}, \"conn\": {2}}}",
                    g.porta, g.comp, g.conn
                )
            })
            .collect::<Vec<_>>()
            .join(","),
    );
    o.push_str("], \"cons\": [");
    o.push_str(
        &pag.cons
            .iter()
            .map(|c| {
                format!(
                    "{{\"estilo\": {0}, \"a\": {1}, \"b\": {2}}}",
                    json_str(&c.estilo),
                    c.a,
                    c.b
                )
            })
            .collect::<Vec<_>>()
            .join(","),
    );
    o.push_str("], \"rede\": ");
    o.push_str(&rede_json(&rede));
    o.push_str(", \"syms\": {");
    o.push_str(
        &pag.syms
            .iter()
            .map(|(k, s)| {
                format!(
                    "{0}: [{1}]",
                    json_str(&k.to_string()),
                    s.primitivas
                        .iter()
                        .map(lista_prim_json)
                        .collect::<Vec<_>>()
                        .join(",")
                )
            })
            .collect::<Vec<_>>()
            .join(","),
    );
    o.push_str("}}");
    o.push('\n');
    o
}

fn lista_prim_json(p: &Primitiva) -> String {
    format!(
        "{{\"prim\": {0}, \"nums\": [{1}], \"texto\": {2}}}",
        p.tipo,
        p.nums
            .iter()
            .map(|n| n.to_string())
            .collect::<Vec<_>>()
            .join(","),
        json_str(&p.texto)
    )
}

fn objeto_json(o: &Objeto) -> String {
    format!(
        concat![
            "{{\"id\": {0}, \"tipo\": {1}, \"bbox\": [{2}], \"flag\": {3}, \"angulo\": {4},",
            " \"cor\": {5}, \"props\": [{6}], \"linhas\": [{7}]}}"
        ],
        o.id,
        json_str(&o.tipo),
        o.bbox
            .iter()
            .map(i64::to_string)
            .collect::<Vec<_>>()
            .join(","),
        o.flag,
        o.angulo,
        o.cor,
        o.props.iter().map(prop_json).collect::<Vec<_>>().join(","),
        o.linhas
            .iter()
            .map(|l| l.iter().map(i64::to_string).collect::<Vec<_>>().join(","))
            .map(|s| format!("[{s}]"))
            .collect::<Vec<_>>()
            .join(",")
    )
}

fn prop_json(p: &Propriedade) -> String {
    format!(
        "{{\"nome\": {0}, \"tipo\": {1}, \"valor\": {2}, \"ctx\": {3}}}",
        json_str(&p.nome),
        json_str(&p.tipo.to_string()),
        json_str(&p.valor),
        p.contexto
            .as_deref()
            .map(json_str)
            .unwrap_or_else(|| "null".into())
    )
}

fn rede_json(r: &Rede) -> String {
    let nos: Vec<String> = r
        .nos
        .iter()
        .map(|(k, v)| {
            format!(
                "{0}: [{1}]",
                json_str(&k.to_string()),
                v.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
            )
        })
        .collect();
    let arestas: Vec<String> = r
        .arestas
        .iter()
        .map(|a| {
            format!(
                concat![
                    "{{\"componente\": {0}, \"tipo_comp\": {1}, \"porta\": {2}, ",
                    "\"no\": {3}, \"conn\": {4}}}"
                ],
                a.componente,
                json_str(&a.tipo_comp),
                a.porta,
                a.no,
                a.conn
            )
        })
        .collect();
    format!(
        "{{\"num_nos\": {0}, \"nos\": {{{1}}}, \"arestas\": [{2}], \"gates_orfaos\": {3}}}",
        r.nos.len(),
        nos.join(","),
        arestas.join(","),
        r.gates_orfaos
    )
}

/// Escape JSON mínimo: controle < 0x20, DEL e C1 (0x7f..0x9f), aspas e barra.
fn json_str(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{00}'..='\u{1f}' | '\u{7f}'..='\u{9f}' => {
                out.push_str(&format!("\\u{:04x}", c as u32));
            }
            _ => out.push(c),
        }
    }
    out.push('"');
    out
}
