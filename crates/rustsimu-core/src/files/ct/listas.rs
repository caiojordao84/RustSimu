//! As listas de peças de um `.ct` (`PART_LIST`), que passam às nossas tabelas de peças.
//!
//! A nossa tabela tem outras colunas e outra largura: fica no canto da do ficheiro e, se aí tapar
//! o circuito, por baixo dele. As linhas saem sempre do esquema.

use ct_parser::adaptador::ListaEsquema;

use crate::model::{ProjectPage, SchematicDocument, SchematicItem};
use crate::sheet::parts_table;
use crate::sheet::sheet_view::drawn_extent;
use crate::symbols::pneu::px_adaptador_para_world;
use crate::text::i18n::AppLanguage;

/// Entre a tabela e o que está à volta, em unidades da folha: dois passos da grelha.
const FOLGA: i32 = 6;

pub(super) fn junta(doc: &mut SchematicDocument, listas: &[ListaEsquema]) {
    let mut novas = Vec::new();
    for lista in listas {
        let id = doc.next_id();
        let canto = [lista.x, lista.y].map(px_adaptador_para_world);
        let mut item = parts_table::new_item(id, (canto[0], canto[1]));
        parts_table::set_one_per_device(&mut item, !lista.junta);
        doc.items.push(item);
        novas.push(id);
    }
    let mut folhas = [ProjectPage::new(1, String::new(), std::mem::take(doc))];
    parts_table::refresh(AppLanguage::default(), &mut folhas, &Default::default());
    let [folha] = folhas;
    *doc = folha.doc;
    for id in novas {
        afasta(doc, id);
    }
}

/// Leva a tabela `id` para baixo de tudo, se ela tapar alguma coisa.
fn afasta(doc: &mut SchematicDocument, id: i32) {
    let Some(k) = doc.items.iter().position(|i| i.id == id) else {
        return;
    };
    let ocupado: Vec<[f32; 4]> = (doc.items.iter())
        .filter(|i| i.id != id)
        .filter_map(|i| drawn_extent(doc, &[i], false))
        .collect();
    let caixa = |i: &SchematicItem| [i.x1, i.y1, i.x2, i.y2].map(|v| v as f32);
    let [x0, y0, x1, y1] = caixa(&doc.items[k]);
    let tapa = |b: &[f32; 4]| b[0] < x1 && b[2] > x0 && b[1] < y1 && b[3] > y0;
    if !ocupado.iter().any(tapa) {
        return;
    }
    let fundo = ocupado.iter().map(|b| b[3]).fold(f32::MIN, f32::max);
    let item = &mut doc.items[k];
    let desce = (fundo.ceil() as i32 + FOLGA) / 3 * 3 - item.y1;
    item.y1 += desce;
    item.y2 += desce;
}

#[cfg(test)]
mod tests;
