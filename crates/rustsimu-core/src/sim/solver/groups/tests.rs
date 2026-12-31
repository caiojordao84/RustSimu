//! Que folhas ficam juntas.

use super::of;
use crate::model::{ProjectPage, SchematicDocument, SchematicItem};

fn sheet(n: usize, tags: &[&str]) -> ProjectPage {
    let items = (tags.iter().enumerate())
        .map(|(k, tag)| SchematicItem::new_symbol(k as i32 + 1, 9000, 0, 0, *tag))
        .collect();
    let doc = SchematicDocument {
        items,
        ..SchematicDocument::default()
    };
    ProjectPage::new(n, format!("Folha {n}"), doc)
}

#[test]
fn folhas_sem_nomes_em_comum_vao_cada_uma_por_si() {
    let pages = [sheet(1, &["-K1"]), sheet(2, &["-K2"]), sheet(3, &["-K3"])];
    assert_eq!(of(&pages), [[0], [1], [2]]);
}

/// A TAG com o âmbito é a mesma, e quem se liga a duas junta-as.
#[test]
fn a_mesma_tag_junta_as_folhas() {
    let pages = [
        sheet(1, &["-K1"]),
        sheet(2, &["-K2"]),
        sheet(3, &["=A+B-k1", "-K3"]),
        sheet(4, &["-K3", "-K2"]),
        sheet(5, &["-K5"]),
    ];
    assert_eq!(of(&pages), [vec![0, 1, 2, 3], vec![4]]);
}

/// Uma válvula obedece a um solenoide de outra folha sem ter a TAG dele.
#[test]
fn um_vinculo_junta_as_folhas() {
    let mut pages = [sheet(1, &["1V1"]), sheet(2, &["1Y1"]), sheet(3, &["2Y1"])];
    pages[0].doc.items[0].set_fluid_links("1Y1", "");
    assert_eq!(of(&pages), [vec![0, 1], vec![2]]);
}
