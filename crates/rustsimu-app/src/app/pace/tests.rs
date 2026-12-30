//! O ritmo da simulação com um relógio que se atrasa.

use super::*;

const TICK: Duration = Duration::from_millis(40);

/// Os passos dados em `seconds`, com o relógio a tocar de `every` em `every` ms.
fn steps(every: f64, seconds: f64) -> u32 {
    let (rhythm, start) = (Rhythm::default(), Instant::now());
    let rings = (seconds * 1000.0 / every) as u32;
    (0..rings)
        .map(|k| start + Duration::from_secs_f64(f64::from(k) * every / 1000.0))
        .map(|now| rhythm.steps_at(now, TICK))
        .sum()
}

#[test]
fn um_segundo_dura_um_segundo() {
    for every in [40.0, 42.7, 50.0, 66.7, 79.0] {
        let done = steps(every, 60.0);
        assert!(
            (1498..=1502).contains(&done),
            "de {every} em {every} ms: {done}"
        );
    }
}

#[test]
fn depois_de_uma_pausa_nao_corre_atras_do_tempo() {
    let (rhythm, start) = (Rhythm::default(), Instant::now());
    assert_eq!(rhythm.steps_at(start, TICK), 1);
    let later = start + Duration::from_secs(30);
    let done: u32 = (0..100)
        .map(|k| rhythm.steps_at(later + TICK * k, TICK))
        .sum();
    assert_eq!(done, 100);
}
