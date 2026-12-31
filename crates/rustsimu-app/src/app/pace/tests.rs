//! O ritmo da simulação com um relógio que se atrasa.

use super::*;

const TICK: Duration = Duration::from_millis(40);

/// Os passos dados em `seconds`, com o relógio a tocar de `every` em `every` ms.
fn steps(every: f64, seconds: f64) -> u32 {
    let (rhythm, start) = (Rhythm::default(), Instant::now());
    let rings = (seconds * 1000.0 / every) as u32;
    (0..rings)
        .map(|k| start + Duration::from_secs_f64(f64::from(k) * every / 1000.0))
        .map(|now| rhythm.steps_at(now, TICK, 2))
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
    assert_eq!(rhythm.steps_at(start, TICK, 2), 1);
    let later = start + Duration::from_secs(30);
    let done: u32 = (0..100)
        .map(|k| rhythm.steps_at(later + TICK * k, TICK, 2))
        .sum();
    assert_eq!(done, 100);
}

/// Um passo que ainda não acabou quando o relógio toca não atrasa a simulação: o seguinte é pedido
/// mal ele chega.
#[test]
fn um_passo_comprido_nao_perde_tempo() {
    let (rhythm, start) = (Rhythm::default(), Instant::now());
    assert!(!rhythm.is_late(), "antes do primeiro passo");
    rhythm.steps_at(start, TICK, 2);
    assert!(!rhythm.is_late_at(start + TICK / 2));
    assert!(rhythm.is_late_at(start + TICK));
    // Cada passo demora 30 ms, e cada resultado pede logo o que falta.
    let (rhythm, mut now, mut done) = (Rhythm::default(), start, 0);
    while now < start + Duration::from_secs(60) {
        let steps = rhythm.steps_at(now, TICK, 2);
        done += steps;
        now += Duration::from_millis(30) * steps;
        while !rhythm.is_late_at(now) {
            now += Duration::from_millis(1);
        }
    }
    assert!((1498..=1502).contains(&done), "{done}");
}

/// Um passo demorado na vez da interface dá-se de cada vez, com uma imagem a seguir; o que falta
/// pede-se logo depois dela.
#[test]
fn um_passo_de_cada_vez_tambem_acompanha_o_tempo() {
    let (rhythm, start) = (Rhythm::default(), Instant::now());
    let (mut now, mut done) = (start, 0);
    while now < start + Duration::from_secs(60) {
        let steps = rhythm.steps_at(now, TICK, 1);
        assert_eq!(steps, 1);
        done += steps;
        now += Duration::from_millis(34);
        while !rhythm.is_late_at(now) {
            now += Duration::from_millis(1);
        }
    }
    assert!((1498..=1502).contains(&done), "{done}");
}
