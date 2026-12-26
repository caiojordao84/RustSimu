//! Reconhecer cada linha do corpo de um `.ct`: propriedade, objeto, porta, ligação ou desenho.

use super::{Conexao, Gate, Objeto, Primitiva, Propriedade};

pub(super) fn find_bytes(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    hay.get(from..)?
        .windows(needle.len())
        .position(|w| w == needle)
        .map(|p| p + from)
}

/// Posição do byte seguinte ao fim da linha (procura '\n' a partir de `from`).
pub(super) fn fim_linha(hay: &[u8], from: usize) -> usize {
    hay.iter()
        .skip(from)
        .position(|&b| b == b'\n')
        .map_or(hay.len(), |p| from + p + 1)
}

/// Posição do byte seguinte à linha contendo o marcador.
pub(super) fn fim_do_marcador(hay: &[u8], marcador: &[u8], from: usize) -> Option<usize> {
    find_bytes(hay, marcador, from).map(|p| fim_linha(hay, p))
}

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

pub(super) fn parse_num(s: &str) -> Option<i64> {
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

/// Propriedade LISP: ` S <nome> <tipo> <valor>` / ` F <ctx> <nome> <tipo> <valor>`.
///
/// Fiel ao regex do Python de referência (`^ S ([^ ]+) ([IFSBNV]) ?(.*)$`): o espaço
/// entre tipo e valor é opcional (valor pode ser vazio) e o valor pode conter espaços/TAB.
pub(super) fn casou_prop(linha: &str) -> Option<Propriedade> {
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
pub(super) fn casou_objeto(st: &str) -> Option<Objeto> {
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
pub(super) fn casou_linha_geom(st: &str) -> Option<[i64; 4]> {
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
pub(super) fn casou_gate(st: &str) -> Option<Gate> {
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
pub(super) fn casou_con(st: &str) -> Option<Conexao> {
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
pub(super) fn casou_prim(st: &str) -> Option<Primitiva> {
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

/// Decodificação latin-1 (byte = codepoint), fidelidade ao Python de referência.
pub(super) fn latin1(bytes: &[u8]) -> String {
    bytes
        .iter()
        .map(|&b| char::from_u32(b as u32).unwrap_or('\u{fffd}'))
        .collect()
}
