//! De um `.ct` para uma folha nossa ([`SchematicDocument`]).
//!
//! O adaptador do `ct-parser` diz o que há na página e onde. [`super::pecas`] escolhe a nossa peça
//! e encaixa-a nas portas do ficheiro; aqui juntam-se os tubos, os fios e os textos, e levam-se os
//! tubos das portas até aos nossos bornes.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use ct_parser::adaptador::{adaptar, TextoEsquema};
use ct_parser::esquema::Condutor;
use ct_parser::Pagina;

use super::cursos::Cursos;
use super::desvios::{desvia, Rede};
use super::pecas::{coloca, FIO_DE_COMANDO, TUBO_DE_AR};
use super::{folha, listas};
use crate::files::ct::decifra_ct_bytes;
use crate::files::grid_migration::{reconnect, Bend};
use crate::model::{SchematicDocument, SchematicItem, GRID_MODULE_UNITS};
use crate::sim::graph::item_pin_points;
use crate::symbols::pneu::px_adaptador_para_world;
use crate::text::failure::Failure;

/// Importa bytes de um `.ct` FluidSIM para o modelo do RustSimu.
pub fn schematic_from_ct_bytes(bruto: &[u8]) -> Result<SchematicDocument, Failure> {
    let dec = decifra_ct_bytes(bruto)?;
    let pagina = Pagina::parse(&dec.corpo)
        .map_err(|e| crate::failure!("conteúdo inválido no arquivo .ct: {}"; e))?;
    let ad = adaptar(&pagina);
    crate::symbols::pneu::palette::ensure_svg_registrados();

    let mut doc = SchematicDocument {
        title_block: folha::legenda(dec.cabecalho.first().map_or("", String::as_str)),
        ..Default::default()
    };
    let mut redes = redes(&ad.esquema.condutores);

    // Peças, com o caminho de cada porta do ficheiro até ao nosso borne.
    let cursos = Cursos::de(&pagina);
    let mut mudancas = Vec::new();
    let mut fio_no_borne = HashMap::new();
    let mut soltos = BTreeSet::new();
    for peca in &ad.esquema.itens {
        let colocada = coloca(peca, &pagina, &ad.textos);
        for b in &colocada.bornes {
            let conn = pagina.objetos.get(&b.conn);
            let eletrica = conn.is_some_and(|c| c.tipo.starts_with('E'));
            let tipo = tipo_do_fio(eletrica);
            fio_no_borne.insert(b.borne, tipo);
            let rede = redes.entry((tipo, b.no)).or_default();
            rede.bornes.extend([b.porta, b.borne]);
        }
        soltos.extend(item_pin_points(&colocada.item));
        let bornes = colocada.bornes.iter().map(|b| (b.porta, b.borne));
        mudancas.push((colocada.item.id, bornes.collect()));
        doc.items.push(colocada.item);
    }
    cursos.encaixa(&mut doc.items);
    // O que sobra são bornes sem tubo: passar-lhes por cima também era ligá-los.
    soltos.retain(|p| !redes.values().any(|r| r.bornes.contains(p)));
    desvia(redes.values_mut(), soltos.into_iter());
    for ((tipo, _), rede) in redes {
        for ((x1, y1), (x2, y2)) in rede.trocos {
            let id = doc.next_id();
            doc.items
                .push(SchematicItem::new_wire(id, tipo, x1, y1, x2, y2));
        }
    }
    for t in &ad.textos {
        let id = doc.next_id();
        doc.items.push(texto(id, t));
    }

    // Ordem no desenho: aparelhos, depois fontes e textos, e por fim os tubos e os fios.
    doc.items.sort_by_key(|item| {
        let apoio = matches!(item.tipo, 8 | 3033 | 3034);
        if item.is_wire() {
            3
        } else if apoio || item.symbol_id.as_deref() == Some("PPE1") {
            2
        } else {
            1
        }
    });

    let fio_em = |borne| (fio_no_borne.get(&borne).copied().unwrap_or(TUBO_DE_AR), 0);
    reconnect(&mut doc, mudancas, fio_em, Bend::AtOldPin);
    // Dois tubos que chegavam à mesma porta podem ficar com o último bocado igual.
    let mut vistos = HashSet::new();
    doc.items.retain(|w| {
        let (a, b) = ((w.x1, w.y1), (w.x2, w.y2));
        !w.is_wire() || (a != b && vistos.insert((a.min(b), a.max(b))))
    });
    folha::ajusta(&mut doc);
    if !ad.listas.is_empty() {
        listas::junta(&mut doc, &ad.listas);
        folha::ajusta(&mut doc);
    }
    Ok(doc)
}

fn tipo_do_fio(eletrico: bool) -> i32 {
    if eletrico {
        FIO_DE_COMANDO
    } else {
        TUBO_DE_AR
    }
}

/// O desenho de cada rede do ficheiro, pelo tipo do fio e pelo número dela.
fn redes(condutores: &[Condutor]) -> BTreeMap<(i32, u32), Rede> {
    let mut feitas: BTreeMap<(i32, u32), Rede> = BTreeMap::new();
    for c in condutores {
        let ponto = |x, y| (px_adaptador_para_world(x), px_adaptador_para_world(y));
        let rede = feitas.entry((tipo_do_fio(c.eletrico), c.no)).or_default();
        rede.trocos.push((ponto(c.x1, c.y1), ponto(c.x2, c.y2)));
    }
    for rede in feitas.values_mut() {
        rede.trocos = simplify_wire_segments(std::mem::take(&mut rede.trocos));
    }
    feitas
}

/// Um texto do ficheiro, na ferramenta de texto (tipo 8).
fn texto(id: i32, t: &TextoEsquema) -> SchematicItem {
    let (x, y) = (px_adaptador_para_world(t.x), px_adaptador_para_world(t.y));
    let mut item = SchematicItem::new_graphic(id, 8, x, y, x, y);
    item.trailing_str = t.conteudo.clone();
    // 48 px → 6 u.
    let altura = t.altura_px as f32 * GRID_MODULE_UNITS / 48.0;
    item.set_text_world_height(altura.clamp(2.0, 16.0));
    item.sync_text_bounds();
    item
}

pub(super) type Troco = ((i32, i32), (i32, i32));

/// Simplifica condutores Manhattan:
/// 1. Separa linhas horizontais e verticais.
/// 2. Mescla segmentos colineares adjacentes ou sobrepostos em um único traço contínuo.
/// 3. Remove duplicatas exatas e segmentos degenerados de comprimento zero.
/// 4. Parte o horizontal onde quatro pontas se juntavam em cruz: fundidos os dois traços, a união
///    passava a um simples cruzamento, que não liga.
pub fn simplify_wire_segments(raw: Vec<Troco>) -> Vec<Troco> {
    use std::collections::{BTreeMap, BTreeSet};

    let ends = |vertical: bool| -> BTreeSet<(i32, i32)> {
        raw.iter()
            .filter(|(a, b)| a != b && if vertical { a.0 == b.0 } else { a.1 == b.1 })
            .flat_map(|&(a, b)| [a, b])
            .collect()
    };
    let nodes: Vec<(i32, i32)> = ends(true).intersection(&ends(false)).copied().collect();

    let mut h_lines: BTreeMap<i32, Vec<(i32, i32)>> = BTreeMap::new();
    let mut v_lines: BTreeMap<i32, Vec<(i32, i32)>> = BTreeMap::new();
    let mut others = Vec::new();

    for ((x1, y1), (x2, y2)) in raw {
        if (x1, y1) == (x2, y2) {
            continue;
        }
        if y1 == y2 {
            let min_x = x1.min(x2);
            let max_x = x1.max(x2);
            h_lines.entry(y1).or_default().push((min_x, max_x));
        } else if x1 == x2 {
            let min_y = y1.min(y2);
            let max_y = y1.max(y2);
            v_lines.entry(x1).or_default().push((min_y, max_y));
        } else {
            let p1 = (x1, y1);
            let p2 = (x2, y2);
            if p1 <= p2 {
                others.push((p1, p2));
            } else {
                others.push((p2, p1));
            }
        }
    }

    let mut out = Vec::new();

    for (y, mut intervals) in h_lines {
        intervals.sort_unstable();
        let mut cur: Option<(i32, i32)> = None;
        for (x0, x1) in intervals {
            match cur {
                None => cur = Some((x0, x1)),
                Some((cx0, cx1)) => {
                    if x0 <= cx1 {
                        cur = Some((cx0, cx1.max(x1)));
                    } else {
                        out.push(((cx0, y), (cx1, y)));
                        cur = Some((x0, x1));
                    }
                }
            }
        }
        if let Some((cx0, cx1)) = cur {
            out.push(((cx0, y), (cx1, y)));
        }
    }

    for (x, mut intervals) in v_lines {
        intervals.sort_unstable();
        let mut cur: Option<(i32, i32)> = None;
        for (y0, y1) in intervals {
            match cur {
                None => cur = Some((y0, y1)),
                Some((cy0, cy1)) => {
                    if y0 <= cy1 {
                        cur = Some((cy0, cy1.max(y1)));
                    } else {
                        out.push(((x, cy0), (x, cy1)));
                        cur = Some((y0, y1));
                    }
                }
            }
        }
        if let Some((cy0, cy1)) = cur {
            out.push(((x, cy0), (x, cy1)));
        }
    }

    for (x, y) in nodes {
        let crosses = out
            .iter()
            .any(|&(a, b)| a.0 == x && b.0 == x && a.1 < y && y < b.1);
        let through = out
            .iter()
            .position(|&(a, b)| a.1 == y && b.1 == y && a.0 < x && x < b.0);
        if let (true, Some(i)) = (crosses, through) {
            let end = std::mem::replace(&mut out[i].1, (x, y));
            out.push(((x, y), end));
        }
    }

    out.extend(others);
    out.sort_unstable();
    out.dedup();
    out
}

const PERFIL_DE_FORA: &str = "Pontos do perfil de tensão do gerador de funções";

/// Objetos do `.ct` que a importação não traz, agrupados por tipo FluidSIM. Um `group` só diz que
/// várias peças se escolhem juntas: não é nada que falte.
pub fn dropped_objects(lang: crate::text::i18n::AppLanguage, bruto: &[u8]) -> Vec<String> {
    let Ok(dec) = decifra_ct_bytes(bruto) else {
        return Vec::new();
    };
    let Ok(pagina) = Pagina::parse(&dec.corpo) else {
        return Vec::new();
    };
    let ad = adaptar(&pagina);
    let fora = (ad.ignorados.into_iter())
        .filter(|(_, tipo)| tipo != "group")
        .map(|(_, tipo)| lang.format("Objeto do FluidSIM '{}'", &[&tipo]));
    // O gerador entra com o perfil de ensaio do programa, e não com o que se desenhou no ficheiro.
    let perfis = (ad.esquema.itens.iter())
        .filter(|i| i.classe == "Generator" && pagina.objetos[&i.id].prop("PROFILE").is_some())
        .map(|_| lang.tr(PERFIL_DE_FORA).to_string());
    crate::files::conversion::grouped(fora.chain(perfis))
}

#[cfg(test)]
mod tests;
