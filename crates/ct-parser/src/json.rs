//! Uma página lida, em JSON, para comparar com o leitor de referência.

use super::redes::Rede;
use super::{Objeto, Pagina, Primitiva, Propriedade};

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
