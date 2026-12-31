//! As partes de um passo.

use super::of;
use crate::model::SimState;

#[test]
fn as_partes_somam_o_passo() {
    let sim = SimState {
        sim_tick_count: 3,
        ..SimState::default()
    };
    for ms in [1, 5, 6, 10, 40, 99, 100] {
        let parts = of(true, &sim, ms);
        assert_eq!(parts.iter().sum::<u64>(), ms);
        assert!(parts.iter().all(|part| (1..=5).contains(part)), "{parts:?}");
    }
}

/// Só no arranque há uma parte sem tempo, para os sensores lerem primeiro.
#[test]
fn a_primeira_leitura_nao_tem_duracao() {
    assert_eq!(of(true, &SimState::default(), 10), [0, 5, 5]);
}

#[test]
fn sem_malha_o_passo_e_um_so() {
    assert_eq!(of(false, &SimState::default(), 40), [40]);
    assert_eq!(of(true, &SimState::default(), 0), [0]);
}
