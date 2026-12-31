//! Uma [`Pagina`] do FluidSIM passa a [`Esquema`]: peças com as suas portas, tubos e textos.
//!
//! Todo o conceito do dicionário com classe conhecida é um item (os que se simulam e os que só se
//! veem). `*Connection` / `*Triconnection` nunca são item.
//!
//! As posições são as do ficheiro, sem arredondar (ver [`grelha`]). Cada tubo acaba na porta que
//! liga; quem escolhe a nossa peça é que a encaixa nas portas e leva os tubos aos bornes dela.

use crate::dicionario::{por_classe, Conceito};
use crate::esquema::{Condutor, Esquema, ItemEsquema, Porta, GRADE_PX};
use crate::{eh_conexao, Objeto, Pagina, Rede};
use std::collections::BTreeMap;

mod caminho;
mod grelha;

pub use grelha::PASSO_PX;

use caminho::{
    fechar_falhas, ligar_path_aos_alvos, manhattan_entre, segmentos_de_linhas, Segmento,
};
use grelha::Grelha;

/// Orientação `0..=7` de um objeto, como em `SchematicItem.orientation`.
///
/// O ficheiro diz quantos graus a peça rodou, no sentido contrário ao dos ponteiros do relógio, e
/// se foi antes espelhada (`FLIPPED=1`).
fn orientacao(obj: &Objeto) -> i32 {
    let quartos = (-obj.flag).rem_euclid(360) / 90;
    if obj.prop("FLIPPED").is_some_and(|v| v.trim() == "1") {
        [4, 6, 5, 7][quartos as usize]
    } else {
        quartos as i32
    }
}

/// Identifica a classe de um objeto .ct, inspecionando propriedades como MoName e description.
pub fn classe_de_objeto(obj: &Objeto) -> Option<&'static str> {
    match obj.tipo.as_str() {
        "WV_5" => {
            let eh_magnet = obj.props.iter().any(|p| {
                p.nome == "description"
                    && (p.valor.contains("Magnet") || p.valor.to_lowercase().contains("solenoid"))
            });
            if eh_magnet {
                Some("PVWE4")
            } else {
                Some("PVWM8")
            }
        }
        "WV_3" | "PVWM_DXF" => Some("PVWM1"),
        "CylDGPPAB" => {
            let eh_simples = obj.props.iter().any(|p| {
                (p.nome == "description"
                    && (p.valor.contains("einfachwirkend")
                        || p.valor.to_lowercase().contains("single")))
                    || (p.nome == "MoName" && p.valor.contains("CylinderSA"))
            });
            if eh_simples {
                Some("PAL1")
            } else {
                Some("PAL2")
            }
        }
        "CylSGPPAB" | "CylSGPP" => Some("PAL1"),
        "CylDPZPA" | "CylDGPPPVAB" => Some("PAL2"),
        t => por_classe(t).map(|c| c.classe),
    }
}

/// Qualquer entrada do dicionário (simulável ou só visual / potência).
fn conceito_importavel(obj: &Objeto) -> Option<&'static Conceito> {
    let classe = classe_de_objeto(obj)?;
    por_classe(classe)
}

/// Anotação de texto do `.ct` (`tipo == "text"`).
#[derive(Debug, Clone, PartialEq)]
pub struct TextoEsquema {
    pub id: u32,
    pub x: i32,
    pub y: i32,
    pub conteudo: String,
    /// Altura tipográfica aproximada em px da grade (48 ≈ 1 módulo).
    pub altura_px: i32,
}

/// Uma lista de peças (`PART_LIST`) posta na página.
#[derive(Debug, Clone, PartialEq)]
pub struct ListaEsquema {
    pub id: u32,
    /// O canto de cima, à esquerda.
    pub x: i32,
    pub y: i32,
    /// As peças iguais numa só linha (`sum_list`).
    pub junta: bool,
}

/// Resultado da tradução de uma página.
#[derive(Debug, Clone, PartialEq)]
pub struct Adaptacao {
    pub esquema: Esquema,
    pub textos: Vec<TextoEsquema>,
    pub listas: Vec<ListaEsquema>,
    /// `(id, tipo_ct)` fora do v1 ou sem conceito simulável.
    pub ignorados: Vec<(u32, String)>,
}

/// Traduz `pagina` + sua `rede()` para o esquema do RustSimu.
pub fn adaptar(pagina: &Pagina) -> Adaptacao {
    let rede = pagina.rede();
    let grelha = Grelha::de(pagina);
    let mut esquema = Esquema::default();
    let mut ignorados = Vec::new();
    let mut textos = Vec::new();
    let mut listas = Vec::new();

    for (id, obj) in &pagina.objetos {
        if eh_conexao(&obj.tipo) {
            continue;
        }
        if obj.tipo == "text" {
            match texto_de_objeto(*id, obj, &grelha) {
                Some(t) => textos.push(t),
                None => ignorados.push((*id, obj.tipo.clone())),
            }
            continue;
        }
        if obj.tipo == "PART_LIST" {
            listas.push(lista_de_objeto(*id, obj, &grelha));
            continue;
        }
        let Some(conceito) = conceito_importavel(obj) else {
            ignorados.push((*id, obj.tipo.clone()));
            continue;
        };
        let mut portas = Vec::new();
        for a in rede.arestas.iter().filter(|a| a.componente == *id) {
            if let Some(conn) = pagina.objetos.get(&a.conn) {
                let (x, y) = grelha.centro(conn);
                portas.push(Porta {
                    numero: a.porta,
                    conn: a.conn,
                    no: a.no,
                    x,
                    y,
                    ligada: rede.nos.get(&a.no).is_some_and(|no| no.len() > 1),
                });
            }
        }
        let tag = obj
            .props
            .iter()
            .find(|p| p.nome == "label" || p.nome == "ID" || p.nome == "identification")
            .map(|p| p.valor.clone())
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| format!("{}{}", conceito.tag_prefix, id));
        let inicial_acionado = obj.props.iter().any(|p| {
            (p.nome == "S" || p.nome == "S_RESET")
                && p.valor.parse::<f64>().map(|v| v > 0.0).unwrap_or(false)
        });
        let (x, y) = grelha.centro(obj);
        esquema.itens.push(ItemEsquema {
            id: *id,
            classe: conceito.classe,
            concept_id: conceito.concept_id,
            tag,
            x,
            y,
            orientacao: orientacao(obj),
            portas,
            inicial_acionado,
        });
    }
    esquema.condutores = condutores(pagina, &rede, &grelha);

    Adaptacao {
        esquema,
        textos,
        listas,
        ignorados,
    }
}

/// Os tubos e os fios, troço a troço.
fn condutores(pagina: &Pagina, rede: &Rede, grelha: &Grelha) -> Vec<Condutor> {
    let no_de: BTreeMap<u32, u32> = (rede.nos.iter())
        .flat_map(|(no, conns)| conns.iter().map(move |c| (*c, *no)))
        .collect();
    let mut feitos = Vec::new();
    for c in &pagina.cons {
        let (Some(a), Some(b)) = (pagina.objetos.get(&c.a), pagina.objetos.get(&c.b)) else {
            continue;
        };
        if !eh_conexao(&a.tipo) || !eh_conexao(&b.tipo) {
            continue;
        }
        let eletrico = a.tipo.starts_with('E') || b.tipo.starts_with('E') || c.estilo == "ELine";
        for ((x1, y1), (x2, y2)) in caminho_entre(a, b, grelha) {
            if (x1, y1) != (x2, y2) {
                feitos.push(Condutor {
                    no: no_de[&c.a],
                    x1,
                    y1,
                    x2,
                    y2,
                    eletrico,
                });
            }
        }
    }
    feitos
}

/// O caminho desenhado entre duas ligações. Está guardado numa delas; a outra costuma vir vazia.
fn caminho_entre(a: &Objeto, b: &Objeto, grelha: &Grelha) -> Vec<Segmento> {
    let (dono, outro) = if !a.linhas.is_empty() {
        (a, b)
    } else if !b.linhas.is_empty() {
        (b, a)
    } else {
        return manhattan_entre(grelha.centro(a), grelha.centro(b));
    };
    let (de, ate) = (grelha.centro(dono), grelha.centro(outro));

    // Um tubo muito curto pode ficar sem troços, mas continua a ligar as pontas.
    let mut segs = segmentos_de_linhas(dono, Some(outro), grelha);
    let tem_h = segs.iter().any(|(p, q)| p.0 != q.0);
    let tem_v = segs.iter().any(|(p, q)| p.1 != q.1);
    if de.0 == ate.0 && !tem_h || de.1 == ate.1 && !tem_v {
        return vec![(de.min(ate), de.max(ate))];
    }
    ligar_path_aos_alvos(&mut segs, de, ate);
    fechar_falhas(&mut segs);
    segs
}

fn lista_de_objeto(id: u32, obj: &Objeto, grelha: &Grelha) -> ListaEsquema {
    let [x0, y0, x1, y1] = obj.bbox;
    let (x, y) = grelha.px(x0.min(x1) as f64, y0.min(y1) as f64);
    ListaEsquema {
        id,
        x,
        y,
        junta: obj.prop("sum_list") != Some("F"),
    }
}

fn texto_de_objeto(id: u32, obj: &Objeto, grelha: &Grelha) -> Option<TextoEsquema> {
    let conteudo = obj.prop("text")?.trim();
    if conteudo.is_empty() {
        return None;
    }
    let (x, y) = grelha.centro(obj);
    let altura_un = obj
        .prop("height")
        .and_then(|h| h.parse::<f64>().ok())
        .unwrap_or(13.0);
    // height FluidSIM ≈ pontos: 11 pt ≈ 10240 unidades do ficheiro ≈ 5/6 do nosso módulo.
    let altura = altura_un / 11.0 * f64::from(GRADE_PX) * 5.0 / 6.0;
    let altura_px = (altura.round() as i32).max(GRADE_PX / 2);
    Some(TextoEsquema {
        id,
        x,
        y: y - altura_px / 2,
        conteudo: conteudo.to_string(),
        altura_px,
    })
}

#[cfg(test)]
mod tests;
