//! Adaptador `Pagina` + `Rede` → [`Esquema`] do contrato (P5).
//!
//! Todo conceito do dicionário com classe mapeável vira item (v1 simulável e
//! demais só-visuais). `*Connection` / `*Triconnection` nunca são item.
//!
//! Posição = âncora **encaixada nas Connections** dos gates (porta ↔ borne PIC),
//! para os tubos `L` terminarem nos `qet-terminal` do SVG. Tubos = centerlines
//! H/V das `L` AABB, com stubs Manhattan até os bornes.

use crate::contrato::{snap_orientacao, Borne, Condutor, Esquema, ItemEsquema, GRADE_PX};
use crate::dicionario::{por_classe, Conceito};
use crate::escala::{nome_pic, por_nome, snap_px, terminais, unidades_para_px};
use crate::pic::{parse_pic_bin, Registro};
use crate::{eh_conexao, Objeto, Pagina, Rede};
use std::collections::BTreeMap;
use std::sync::OnceLock;

/// Ângulo FluidSIM (1/1024 de grau) → orientação `0..=3` do RustSimu.
///
/// Só aceita múltiplos ortogonais de 90° (0°, 90°, 180°, 270°).
/// Valores arbitrários de configuração de válvulas (ex.: −48°, −30°, −18°, 6°)
/// caem estritamente em 0.
fn orientacao_de_angulo(angulo: i64) -> i32 {
    let graus = angulo as f64 / 1024.0;
    let passo = (graus / 90.0).round() as i32;
    let err = (graus - f64::from(passo) * 90.0).abs();
    if err > 1.0 {
        return 0;
    }
    snap_orientacao(passo.rem_euclid(4))
}

/// Mesma tabela de `transform_offset` do RustSimu (`model.rs`).
fn rotaciona_offset(dx: i32, dy: i32, orientacao: i32) -> (i32, i32) {
    match orientacao.rem_euclid(8) {
        0 => (dx, dy),
        1 => (-dy, dx),
        2 => (-dx, -dy),
        3 => (dy, -dx),
        4 => (-dx, dy),
        5 => (dx, -dy),
        6 => (-dy, -dx),
        7 => (dy, dx),
        _ => (dx, dy),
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
        "WV_3" => Some("PVWM1"),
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
        t => por_classe(t).map(|c| c.classe),
    }
}

/// Tipos do corpo `.ct` → classe do `ep.kb` / dicionário.
pub fn classe_de_tipo_ct(tipo: &str) -> Option<&'static str> {
    match tipo {
        "WV_5" => Some("PVWM8"),
        "WV_3" => Some("PVWM1"),
        "CylDGPPAB" => Some("PAL2"),
        "CylSGPPAB" | "CylSGPP" => Some("PAL1"),
        t => por_classe(t).map(|c| c.classe),
    }
}

/// Qualquer entrada do dicionário (simulável ou só visual / potência).
fn conceito_importavel(obj: &Objeto) -> Option<&'static Conceito> {
    let classe = classe_de_objeto(obj)?;
    por_classe(classe)
}

/// Porta do componente → nó da rede (raiz do union-find).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ligacao {
    pub item_id: u32,
    pub porta: u32,
    pub no: u32,
    pub conn: u32,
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

/// Resultado da tradução de uma página.
#[derive(Debug, Clone, PartialEq)]
pub struct Adaptacao {
    pub esquema: Esquema,
    pub ligacoes: Vec<Ligacao>,
    pub textos: Vec<TextoEsquema>,
    /// `(id, tipo_ct)` fora do v1 ou sem conceito simulável.
    pub ignorados: Vec<(u32, String)>,
}

/// Traduz `pagina` + sua `rede()` para o esquema do RustSimu.
pub fn adaptar(pagina: &Pagina) -> Adaptacao {
    let rede = pagina.rede();
    let mut esquema = Esquema::default();
    let mut ligacoes = Vec::new();
    let mut ignorados = Vec::new();
    let mut textos = Vec::new();
    let mut ponto_conn: BTreeMap<u32, (i32, i32)> = BTreeMap::new();
    for (id, obj) in &pagina.objetos {
        if eh_conexao(&obj.tipo) {
            ponto_conn.insert(*id, centro_snapped(obj));
        }
    }

    // item_id → bornes (px), para snap dos tubos.
    let mut bornes_por_item: BTreeMap<u32, Vec<Borne>> = BTreeMap::new();

    for (id, obj) in &pagina.objetos {
        if eh_conexao(&obj.tipo) {
            continue;
        }
        if obj.tipo == "text" {
            if let Some(t) = texto_de_objeto(*id, obj) {
                textos.push(t);
            } else {
                ignorados.push((*id, obj.tipo.clone()));
            }
            continue;
        }
        let Some(conceito) = conceito_importavel(obj) else {
            ignorados.push((*id, obj.tipo.clone()));
            continue;
        };
        let orientacao = orientacao_de_angulo(obj.angulo);
        // Gates deste componente → centros das Connections (verdade FluidSIM).
        let portas_conn: Vec<(u32, (i32, i32))> = rede
            .arestas
            .iter()
            .filter(|a| a.componente == *id)
            .filter_map(|a| ponto_conn.get(&a.conn).map(|p| (a.porta, *p)))
            .collect();
        let (x, y) = ancora_encaixada(obj, conceito, orientacao, &portas_conn);
        let bornes = bornes_do_conceito(conceito, x, y, orientacao);
        let tag = obj
            .props
            .iter()
            .find(|p| p.nome == "label" || p.nome == "ID" || p.nome == "identification")
            .map(|p| p.valor.clone())
            .filter(|v| !v.trim().is_empty())
            .unwrap_or_else(|| format!("{}{}", conceito.tag_prefix, id));
        let eh_inicial_acionado = obj.props.iter().any(|p| {
            (p.nome == "S" || p.nome == "S_RESET")
                && p.valor.parse::<f64>().map(|v| v > 0.0).unwrap_or(false)
        });
        let mut item = ItemEsquema::novo(
            *id,
            conceito.concept_id,
            tag,
            x,
            y,
            orientacao,
            bornes.clone(),
        )
        .expect("orientação já normalizada");
        item.inicial_acionado = eh_inicial_acionado;
        for a in rede.arestas.iter().filter(|a| a.componente == *id) {
            ligacoes.push(Ligacao {
                item_id: *id,
                porta: a.porta,
                no: a.no,
                conn: a.conn,
            });
        }
        bornes_por_item.insert(*id, bornes);
        esquema.itens.push(item);
    }

    // Connection → borne do gate (quando a Connection é porta de um item).
    let mut conn_para_borne: BTreeMap<u32, (i32, i32)> = BTreeMap::new();
    for lig in &ligacoes {
        if let Some(bornes) = bornes_por_item.get(&lig.item_id) {
            let idx = (lig.porta as usize).saturating_sub(1);
            if let Some(b) = bornes.get(idx) {
                conn_para_borne.insert(lig.conn, (b.x, b.y));
            }
        }
    }

    let mut prox_condutor = 1u32;
    let emit = |segs: Vec<((i32, i32), (i32, i32))>,
                eletrico: bool,
                esquema: &mut Esquema,
                id: &mut u32| {
        for ((x1, y1), (x2, y2)) in segs {
            if (x1, y1) == (x2, y2) {
                continue;
            }
            esquema.condutores.push(Condutor {
                id: *id,
                x1,
                y1,
                x2,
                y2,
                eletrico,
            });
            *id += 1;
        }
    };

    for c in &pagina.cons {
        let Some(oa) = pagina.objetos.get(&c.a) else {
            continue;
        };
        let Some(ob) = pagina.objetos.get(&c.b) else {
            continue;
        };
        if !eh_conexao(&oa.tipo) || !eh_conexao(&ob.tipo) {
            continue;
        }
        let eletrico = oa.tipo.starts_with('E') || ob.tipo.starts_with('E') || c.estilo == "ELine";
        // Geometria mora num dos lados (o outro costuma ter `linhas` vazias).
        let (dono, outro) = if !oa.linhas.is_empty() {
            (oa, ob)
        } else if !ob.linhas.is_empty() {
            (ob, oa)
        } else {
            // Sem `L`: segmento reto entre centros (ou bornes).
            let mut pa = *ponto_conn.get(&c.a).unwrap_or(&(0, 0));
            let mut pb = *ponto_conn.get(&c.b).unwrap_or(&(0, 0));
            if let Some(&b) = conn_para_borne.get(&c.a) {
                pa = b;
            }
            if let Some(&b) = conn_para_borne.get(&c.b) {
                pb = b;
            }
            emit(
                manhattan_entre(pa, pb),
                eletrico,
                &mut esquema,
                &mut prox_condutor,
            );
            continue;
        };
        let outro_id = outro.id;

        let mut segs = segmentos_de_linhas(dono, Some(outro));
        if segs.is_empty() {
            continue;
        }

        let ca = *ponto_conn.get(&dono.id).unwrap_or(&(0, 0));
        let cb = *ponto_conn.get(&outro_id).unwrap_or(&(0, 0));
        let ponta_a = conn_para_borne.get(&dono.id).copied().unwrap_or(ca);
        let ponta_b = conn_para_borne.get(&outro_id).copied().unwrap_or(cb);

        let tem_h = segs.iter().any(|(p0, p1)| p0.0 != p1.0);
        let tem_v = segs.iter().any(|(p0, p1)| p0.1 != p1.1);

        if ponta_a.0 == ponta_b.0 && !tem_h {
            segs = vec![(
                (ponta_a.0, ponta_a.1.min(ponta_b.1)),
                (ponta_a.0, ponta_a.1.max(ponta_b.1)),
            )];
        } else if ponta_a.1 == ponta_b.1 && !tem_v {
            segs = vec![(
                (ponta_a.0.min(ponta_b.0), ponta_a.1),
                (ponta_a.0.max(ponta_b.0), ponta_a.1),
            )];
        } else {
            // Liga as pontas do path Manhattan aos bornes (ou centros) sem
            // distorcer os trechos das `L` — stubs H/V extras.
            ligar_path_aos_alvos(&mut segs, ponta_a, ponta_b);
        }

        emit(segs, eletrico, &mut esquema, &mut prox_condutor);
    }

    // Stubs gate→conn para Connections sem CON próprio (só porta no componente).
    let conns_em_cons: std::collections::BTreeSet<u32> =
        pagina.cons.iter().flat_map(|c| [c.a, c.b]).collect();
    for lig in &ligacoes {
        if conns_em_cons.contains(&lig.conn) {
            continue;
        }
        let Some(bornes) = bornes_por_item.get(&lig.item_id) else {
            continue;
        };
        let idx = (lig.porta as usize).saturating_sub(1);
        let Some(b) = bornes.get(idx) else {
            continue;
        };
        let Some(&pc) = ponto_conn.get(&lig.conn) else {
            continue;
        };
        let eletrico = pagina
            .objetos
            .get(&lig.item_id)
            .map(|o| o.tipo.starts_with('E'))
            .unwrap_or(false);
        emit(
            manhattan_entre((b.x, b.y), pc),
            eletrico,
            &mut esquema,
            &mut prox_condutor,
        );
    }

    Adaptacao {
        esquema,
        ligacoes,
        textos,
        ignorados,
    }
}

fn texto_de_objeto(id: u32, obj: &Objeto) -> Option<TextoEsquema> {
    let conteudo = obj.prop("text")?.trim();
    if conteudo.is_empty() {
        return None;
    }
    let (x, y) = centro_snapped(obj);
    let altura_un = obj
        .prop("height")
        .and_then(|h| h.parse::<f64>().ok())
        .unwrap_or(13.0);
    // height FluidSIM ≈ pontos; 1 módulo RustSimu ≈ 4 mm ≈ ~11 pt → ~48 px.
    let altura_px = snap_px(altura_un / 11.0 * f64::from(GRADE_PX)).max(GRADE_PX / 2);
    Some(TextoEsquema {
        id,
        x,
        y: y - altura_px / 2,
        conteudo: conteudo.to_string(),
        altura_px,
    })
}

/// `L x1 y1 x2 y2` = cantos opostos de um AABB **relativo ao centro** do
/// bbox da Connection. Extrai a centerline H ou V e costura cantos 90°.
fn segmentos_de_linhas(obj: &Objeto, outro: Option<&Objeto>) -> Vec<((i32, i32), (i32, i32))> {
    const ESPESSURA_GRADE: f64 = 10240.0;
    const EPS: f64 = 50.0;

    let cx = (obj.bbox[0] + obj.bbox[2]) as f64 / 2.0;
    let cy = (obj.bbox[1] + obj.bbox[3]) as f64 / 2.0;
    let mut conns_centros = vec![(cx, cy)];
    if let Some(o) = outro {
        let ocx = (o.bbox[0] + o.bbox[2]) as f64 / 2.0;
        let ocy = (o.bbox[1] + o.bbox[3]) as f64 / 2.0;
        conns_centros.push((ocx, ocy));
    }

    #[derive(Clone, Copy)]
    struct Seg {
        h: bool,
        x0: f64,
        y0: f64,
        x1: f64,
        y1: f64,
        // AABB absoluto para teste de toque
        ax0: f64,
        ay0: f64,
        ax1: f64,
        ay1: f64,
    }

    let tem_segmento_real = obj.linhas.iter().any(|l| {
        let lw = ((l[2] - l[0]) as f64).abs();
        let lh = ((l[3] - l[1]) as f64).abs();
        (lw - lh).abs() > 50.0
    });

    let mut segs: Vec<Seg> = Vec::new();
    for lin in &obj.linhas {
        let px1 = cx + lin[0] as f64;
        let py1 = cy + lin[1] as f64;
        let px2 = cx + lin[2] as f64;
        let py2 = cy + lin[3] as f64;
        let ax0 = px1.min(px2);
        let ay0 = py1.min(py2);
        let ax1 = px1.max(px2);
        let ay1 = py1.max(py2);
        let w = ax1 - ax0;
        let h = ay1 - ay0;
        if w < 1.0 && h < 1.0 {
            continue;
        }

        // Se for um bloco quadrado de junção/terminal (ex.: 10240x10240) e o objeto tiver outros
        // segmentos reais (não-quadrados), ignora a caixa de junção para não gerar tocos espúrios.
        if tem_segmento_real && (w - h).abs() < EPS && w <= ESPESSURA_GRADE + EPS {
            continue;
        }

        let is_h = if w > ESPESSURA_GRADE + EPS
            || ((h - ESPESSURA_GRADE).abs() < EPS && w < ESPESSURA_GRADE - EPS)
        {
            true
        } else if h > ESPESSURA_GRADE + EPS
            || ((w - ESPESSURA_GRADE).abs() < EPS && h < ESPESSURA_GRADE - EPS)
        {
            false
        } else {
            h <= w
        };

        if is_h {
            let my = (ay0 + ay1) / 2.0;
            segs.push(Seg {
                h: true,
                x0: ax0,
                y0: my,
                x1: ax1,
                y1: my,
                ax0,
                ay0,
                ax1,
                ay1,
            });
        } else {
            let mx = (ax0 + ax1) / 2.0;
            segs.push(Seg {
                h: false,
                x0: mx,
                y0: ay0,
                x1: mx,
                y1: ay1,
                ax0,
                ay0,
                ax1,
                ay1,
            });
        }
    }

    // Costura H↔V: se os AABBs se tocam, forçam o canto comum (mx_v, my_h).
    let n = segs.len();
    for i in 0..n {
        for j in 0..n {
            if i == j {
                continue;
            }
            let (a, b) = (segs[i], segs[j]);
            if a.h == b.h {
                continue;
            }
            let (hseg, vseg) = if a.h { (a, b) } else { (b, a) };
            // Toque/overlap com folga de 1 unidade FluidSIM.
            let touch_x = hseg.ax0 <= vseg.ax1 + 1.0 && hseg.ax1 >= vseg.ax0 - 1.0;
            let touch_y = hseg.ay0 <= vseg.ay1 + 1.0 && hseg.ay1 >= vseg.ay0 - 1.0;
            if !(touch_x && touch_y) {
                continue;
            }
            let corner_x = vseg.x0; // mx
            let corner_y = hseg.y0; // my
                                    // Estende H até corner_x
            let hi = if a.h { i } else { j };
            let vi = if a.h { j } else { i };
            let hs = &mut segs[hi];
            if hs.x0 < corner_x && corner_x - hs.x0 <= ESPESSURA_GRADE + EPS {
                hs.x0 = corner_x;
            } else {
                hs.x0 = hs.x0.min(corner_x);
            }
            if hs.x1 > corner_x && hs.x1 - corner_x <= ESPESSURA_GRADE + EPS {
                hs.x1 = corner_x;
            } else {
                hs.x1 = hs.x1.max(corner_x);
            }

            let vs = &mut segs[vi];
            if vs.y0 < corner_y && corner_y - vs.y0 <= ESPESSURA_GRADE + EPS {
                vs.y0 = corner_y;
            } else {
                vs.y0 = vs.y0.min(corner_y);
            }
            if vs.y1 > corner_y && vs.y1 - corner_y <= ESPESSURA_GRADE + EPS {
                vs.y1 = corner_y;
            } else {
                vs.y1 = vs.y1.max(corner_y);
            }
        }
    }

    // Remove a meia-espessura (5120 u) nas extremidades que envolvem os centros
    // das Connections `dono` e `outro`, evitando que arredondamentos (ex.: 10.7 - 0.5 = 10.2)
    // gerem tocos de 1 módulo além da Connection ou Triconnection.
    for &(ccx, ccy) in &conns_centros {
        for s in &mut segs {
            let inside_x = s.ax0 - EPS <= ccx && ccx <= s.ax1 + EPS;
            let inside_y = s.ay0 - EPS <= ccy && ccy <= s.ay1 + EPS;
            if !(inside_x && inside_y) {
                continue;
            }
            if s.h {
                let d0 = (ccx - s.x0).abs();
                let d1 = (s.x1 - ccx).abs();
                if d0 <= d1 && d0 <= ESPESSURA_GRADE * 0.75 + EPS {
                    s.x0 = ccx;
                } else if d1 < d0 && d1 <= ESPESSURA_GRADE * 0.75 + EPS {
                    s.x1 = ccx;
                }
            } else {
                let d0 = (ccy - s.y0).abs();
                let d1 = (s.y1 - ccy).abs();
                if d0 <= d1 && d0 <= ESPESSURA_GRADE * 0.75 + EPS {
                    s.y0 = ccy;
                } else if d1 < d0 && d1 <= ESPESSURA_GRADE * 0.75 + EPS {
                    s.y1 = ccy;
                }
            }
        }
    }

    segs.into_iter()
        .map(|s| {
            let p0 = (
                snap_px(unidades_para_px(s.x0)),
                snap_px(unidades_para_px(s.y0)),
            );
            let p1 = (
                snap_px(unidades_para_px(s.x1)),
                snap_px(unidades_para_px(s.y1)),
            );
            // Normaliza direção (menor→maior em eixo dominante).
            if s.h {
                if p0.0 <= p1.0 {
                    (p0, p1)
                } else {
                    (p1, p0)
                }
            } else if p0.1 <= p1.1 {
                (p0, p1)
            } else {
                (p1, p0)
            }
        })
        .filter(|(a, b)| a != b)
        .collect()
}

type Segmento = ((i32, i32), (i32, i32));

/// Acrescenta stubs Manhattan das pontas do path até `alvo_a`/`alvo_b`.
/// Escolhe qual ponta liga a qual alvo pela distância de Manhattan.
fn ligar_path_aos_alvos(segs: &mut Vec<Segmento>, alvo_a: (i32, i32), alvo_b: (i32, i32)) {
    if segs.is_empty() {
        segs.extend(manhattan_entre(alvo_a, alvo_b));
        return;
    }
    let mut extremos: Vec<(i32, i32)> = Vec::new();
    for (p0, p1) in segs.iter() {
        extremos.push(*p0);
        extremos.push(*p1);
    }
    // Dedup preservando ordem.
    extremos.dedup();

    let dist = |p: (i32, i32), q: (i32, i32)| (p.0 - q.0).abs() + (p.1 - q.1).abs();
    let mut best_a = (0usize, i32::MAX);
    let mut best_b = (0usize, i32::MAX);
    for (i, p) in extremos.iter().enumerate() {
        let da = dist(*p, alvo_a);
        let db = dist(*p, alvo_b);
        if da < best_a.1 {
            best_a = (i, da);
        }
        if db < best_b.1 {
            best_b = (i, db);
        }
    }
    // Se o mesmo extremo ganhou os dois, desempatar pelo segundo melhor do outro.
    if best_a.0 == best_b.0 && extremos.len() > 1 {
        let mut second_b = (0usize, i32::MAX);
        for (i, p) in extremos.iter().enumerate() {
            if i == best_a.0 {
                continue;
            }
            let db = dist(*p, alvo_b);
            if db < second_b.1 {
                second_b = (i, db);
            }
        }
        best_b = second_b;
    }
    let pa = extremos[best_a.0];
    let pb = extremos[best_b.0];
    ajustar_ou_ligar_extremo(segs, pa, alvo_a, true);
    ajustar_ou_ligar_extremo(segs, pb, alvo_b, false);
}

fn ajustar_ou_ligar_extremo(
    segs: &mut Vec<Segmento>,
    p: (i32, i32),
    alvo: (i32, i32),
    no_inicio: bool,
) {
    if p == alvo {
        return;
    }
    // Se `p` pertence a um único segmento colinear ao deslocamento `p -> alvo`,
    // ajusta diretamente a ponta desse segmento para `alvo` (evita criar sobreposição
    // quando `alvo` fica aquém de `p`).
    let mut toques = Vec::new();
    for (idx, (p0, p1)) in segs.iter().enumerate() {
        if *p0 == p || *p1 == p {
            toques.push(idx);
        }
    }
    if toques.len() == 1 {
        let idx = toques[0];
        let (p0, p1) = segs[idx];
        let seg_v = p0.0 == p1.0;
        let seg_h = p0.1 == p1.1;
        if (seg_v && alvo.0 == p.0) || (seg_h && alvo.1 == p.1) {
            let novo = if p0 == p { (alvo, p1) } else { (p0, alvo) };
            if novo.0 == novo.1 {
                segs.remove(idx);
            } else {
                segs[idx] = novo;
            }
            return;
        }
    }
    if no_inicio {
        segs.splice(0..0, manhattan_entre(alvo, p));
    } else {
        segs.extend(manhattan_entre(p, alvo));
    }
}

fn manhattan_entre(a: (i32, i32), b: (i32, i32)) -> Vec<((i32, i32), (i32, i32))> {
    if a == b {
        return Vec::new();
    }
    if a.0 == b.0 || a.1 == b.1 {
        return vec![(a, b)];
    }
    let mid = (b.0, a.1);
    vec![(a, mid), (mid, b)]
}

fn centro_snapped(obj: &Objeto) -> (i32, i32) {
    let cx = (obj.bbox[0] + obj.bbox[2]) as f64 / 2.0;
    let cy = (obj.bbox[1] + obj.bbox[3]) as f64 / 2.0;
    (snap_px(unidades_para_px(cx)), snap_px(unidades_para_px(cy)))
}

/// Âncora fallback: TL do bbox + `(X0, Y0)` do PIC (ou centro).
fn ancora_pic_tl(obj: &Objeto, conceito: &Conceito) -> (i32, i32) {
    if conceito.classe == "PAL1" {
        return centro_snapped(obj);
    }
    if let Some(rec) = por_nome(catalogo_pic(), &nome_pic(conceito.classe)) {
        let ax = obj.bbox[0] as f64 + f64::from(rec.x0);
        let ay = obj.bbox[1] as f64 + f64::from(rec.y0);
        return (snap_px(unidades_para_px(ax)), snap_px(unidades_para_px(ay)));
    }
    centro_snapped(obj)
}

/// Offsets PIC dos bornes (px snapped), na mesma ordem/numeração do opcode.
fn offsets_pic_px(conceito: &Conceito) -> Vec<(u32, i32, i32)> {
    if conceito.classe == "PAL1" {
        return vec![(1, 0, 0)];
    }
    if conceito.classe.starts_with("PVW")
        && (conceito.classe.contains('4')
            || conceito.classe.contains('8')
            || conceito.classe.contains('5'))
    {
        let g = GRADE_PX;
        return vec![
            (1, -g, 0),
            (2, g, 0),
            (3, -g, 4 * g),
            (4, 0, 4 * g),
            (5, g, 4 * g),
        ];
    }
    let Some(rec) = por_nome(catalogo_pic(), &nome_pic(conceito.classe)) else {
        return Vec::new();
    };
    terminais(rec)
        .into_iter()
        .map(|t| (t.numero, snap_px(t.x_px()), snap_px(t.y_px())))
        .collect()
}

/// Âncora que alinha bornes PIC às Connections dos gates.
///
/// `âncora ≈ média(conn_porta − R(offset_pic))` — assim o SVG (terminais na
/// âncora) cai sobre os pontos onde o FluidSIM amarrou os tubos.
fn ancora_encaixada(
    obj: &Objeto,
    conceito: &Conceito,
    orientacao: i32,
    portas_conn: &[(u32, (i32, i32))],
) -> (i32, i32) {
    let offsets = offsets_pic_px(conceito);
    if offsets.is_empty() || portas_conn.is_empty() {
        return ancora_pic_tl(obj, conceito);
    }
    let mut sx = 0i64;
    let mut sy = 0i64;
    let mut n = 0i64;
    for &(porta, (cx, cy)) in portas_conn {
        let Some(&(_, dx0, dy0)) = offsets.iter().find(|(num, ..)| *num == porta) else {
            continue;
        };
        let (dx, dy) = rotaciona_offset(dx0, dy0, orientacao);
        sx += i64::from(cx - dx);
        sy += i64::from(cy - dy);
        n += 1;
    }
    if n == 0 {
        return ancora_pic_tl(obj, conceito);
    }
    (snap_px(sx as f64 / n as f64), snap_px(sy as f64 / n as f64))
}

fn catalogo_pic() -> &'static [Registro] {
    static PIC: OnceLock<Vec<Registro>> = OnceLock::new();
    PIC.get_or_init(|| {
        let bytes = include_bytes!("../../rustsimu-core/src/pneu/PIC.BIN");
        parse_pic_bin(bytes).expect("PIC.BIN embutido deve decodificar")
    })
}

fn bornes_do_conceito(conceito: &Conceito, x: i32, y: i32, orientacao: i32) -> Vec<Borne> {
    if conceito.classe == "PAL1" {
        return vec![Borne::novo("1", x, y)];
    }
    if conceito.classe.starts_with("PVW")
        && (conceito.classe.contains('4')
            || conceito.classe.contains('8')
            || conceito.classe.contains('5'))
    {
        let g = GRADE_PX;
        let mut out = Vec::new();
        for (nome, dx0, dy0) in [
            ("4", -g, 0),
            ("2", g, 0),
            ("5", -g, 4 * g),
            ("1", 0, 4 * g),
            ("3", g, 4 * g),
        ] {
            let (dx, dy) = rotaciona_offset(dx0, dy0, orientacao);
            out.push(Borne::novo(nome, x + dx, y + dy));
        }
        return out;
    }
    if let Some(rec) = por_nome(catalogo_pic(), &nome_pic(conceito.classe)) {
        let mut terms = terminais(rec);
        terms.sort_by_key(|t| t.numero);
        if !terms.is_empty() {
            let mut out = Vec::new();
            for t in &terms {
                let nome = conceito
                    .bornes
                    .get((t.numero as usize).saturating_sub(1))
                    .copied()
                    .unwrap_or("?");
                // Só pula A1/A2 se for válvula direcional eletropneumática (PVW*), onde os pilotos elétricos
                // não constam na PIC e precisam de offset fora do corpo pneumático. Em bobinas e relés elétricos
                // (E_K001, E_Y001), A1 e A2 vêm diretamente dos terminais do opcode PIC na vertical!
                if (nome == "A1" || nome == "A2") && conceito.classe.starts_with("PVW") {
                    continue;
                }
                let (dx, dy) = rotaciona_offset(snap_px(t.x_px()), snap_px(t.y_px()), orientacao);
                out.push(Borne::novo(nome, x + dx, y + dy));
            }
            if conceito.classe.starts_with("PVW") {
                for &nome in conceito.bornes {
                    if (nome == "A1" || nome == "A2") && !out.iter().any(|b| b.nome == nome) {
                        let dx0 = if nome == "A1" { -GRADE_PX } else { GRADE_PX };
                        let (dx, dy) = rotaciona_offset(dx0, -2 * GRADE_PX, orientacao);
                        out.push(Borne::novo(nome, x + dx, y + dy));
                    }
                }
            }
            if !out.is_empty() {
                return out;
            }
        }
    }
    let n = conceito.bornes.len() as i32;
    conceito
        .bornes
        .iter()
        .enumerate()
        .map(|(i, nome)| {
            let dx0 = (i as i32 - (n - 1) / 2) * GRADE_PX;
            let (dx, dy) = rotaciona_offset(dx0, 0, orientacao);
            Borne::novo(*nome, x + dx, y + dy)
        })
        .collect()
}

/// Confere se as ligações de um item batem com a rede do parser.
pub fn topologia_bate(ligacoes: &[Ligacao], rede: &Rede, item_id: u32) -> bool {
    let mut a: Vec<(u32, u32)> = ligacoes
        .iter()
        .filter(|l| l.item_id == item_id)
        .map(|l| (l.porta, l.no))
        .collect();
    let mut b: Vec<(u32, u32)> = rede
        .arestas
        .iter()
        .filter(|ar| ar.componente == item_id)
        .map(|ar| (ar.porta, ar.no))
        .collect();
    a.sort_unstable();
    b.sort_unstable();
    a == b
}

#[cfg(test)]
mod tubos_tests {
    use super::*;
    use crate::Pagina;

    #[test]
    fn o1_gera_segmentos_hv_nao_diagonal() {
        let bytes = include_bytes!("../tests/fixtures/TP101_17.ct.corpo.txt");
        let pag = Pagina::parse(bytes).expect("TP101");
        let o1 = pag.objetos.get(&1).expect("O1");
        let segs = segmentos_de_linhas(o1, None);
        assert!(segs.len() >= 3, "esperava ≥3 trechos, got {}", segs.len());
        for (a, b) in &segs {
            assert!(
                a.0 == b.0 || a.1 == b.1,
                "segmento diagonal {:?}→{:?}",
                a,
                b
            );
        }
    }
}
