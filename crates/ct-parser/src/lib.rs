//! Ler o corpo de um `.ct` do FluidSIM, já decifrado, e passá-lo a um esquema nosso.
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
//! O [`dicionario`] mapeia cada classe do `ep.kb` para um `concept_id`. O [`escala`] converte
//! unidades do FluidSIM para a grade de 48 px e posiciona bornes a partir dos opcodes 10–15.
//! O [`adaptador`] traduz a página `.ct` para o [`esquema::Esquema`], que o RustSimu recebe.
//!
//! // RE: 0x4c9ec0 serializador do .ct (LAB_004cb04d grava gates por objeto)
//! // RE: 0x4cd180 parser principal; 0x4c80a0 leitor de linha
//! // RE: 0x5cbb00-0x5cbe90 strings de formato (" S %s %c %ld", "gate%ld", "CON %s"...)
//! // RE: ad_sym.dll nomeia as propriedades: "all_gates", "gate1..3", "gate_pos1", "con_descr%ld"

pub mod adaptador;
pub mod dicionario;
pub mod escala;
pub mod esquema;
mod json;
mod linhas;
pub mod pic;
mod redes;
pub mod sym;
mod varrer;

use std::collections::BTreeMap;

use linhas::{fim_do_marcador, fim_linha, find_bytes, latin1, parse_num};
use varrer::varrer;

pub use json::pagina_json;
pub use linhas::eh_conexao;
pub use redes::{Aresta, Rede};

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
    /// A ordem no ficheiro, que é como as ligações o tratam (não o `<id>` escrito).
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
}
