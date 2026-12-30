//! Provas das fontes ligadas entre si. Os circuitos inteiros estão em `tests/simulacao/rede.rs`.

use super::{Pair, Points, Rail, Reference, Swing, Trees};
use crate::model::network::Level;

/// Quatro nós sem fios entre eles.
fn points() -> Points {
    Points::new(&vec![Vec::new(); 4], &[])
}

fn pair(plus: usize, minus: usize, volts: f64, item: i32) -> Pair {
    Pair {
        plus,
        minus,
        level: Level::dc(volts),
        swing: Swing::None,
        item,
    }
}

fn rail(node: usize, volts: f64, item: i32) -> Rail {
    Rail {
        node,
        level: Level::dc(volts),
        hz: None,
        item,
    }
}

#[test]
fn fontes_em_serie_somam() {
    let t = Trees::new(
        &points(),
        &[rail(0, 0.0, 1)],
        &[pair(1, 0, 12.0, 2), pair(2, 1, 5.0, 3)],
    );
    let volts: Vec<_> = t.known.iter().map(|k| k.map(|k| k.level.dc)).collect();
    assert_eq!(volts, [Some(0.0), Some(12.0), Some(17.0), None]);
    assert!(t.conflicts.is_empty());
}

#[test]
fn uma_bateria_solta_tem_o_zero_no_ponto_mais_baixo() {
    let t = Trees::new(&points(), &[], &[pair(0, 1, -9.0, 1), pair(2, 3, 5.0, 2)]);
    let at = |i: usize| t.known[i].unwrap();
    assert_eq!((at(0).level.dc, at(1).level.dc), (0.0, 9.0));
    assert_eq!(at(0).reference, Reference::Floating(0));
    assert_eq!(at(2).reference, Reference::Floating(1));
}

#[test]
fn duas_tensoes_no_mesmo_ponto_dizem_que_fontes_sao() {
    let t = Trees::new(&points(), &[], &[pair(0, 1, 5.0, 7), pair(0, 1, 12.0, 4)]);
    assert_eq!(t.conflicts, [(4, 7)]);
    assert!(t.short[0] && t.short[1] && !t.short[2]);
    let same = Trees::new(&points(), &[], &[pair(0, 1, 5.0, 7), pair(0, 1, 5.0, 4)]);
    assert!(same.conflicts.is_empty());
    let raised = Trees::new(&points(), &[rail(0, 24.0, 1), rail(0, 23.0, 2)], &[]);
    assert_eq!(raised.conflicts, [(1, 2)]);
}
