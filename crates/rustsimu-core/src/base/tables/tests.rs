use super::*;
use std::hash::Hash;

fn number(key: impl Hash) -> u64 {
    let mut quick = Quick::default();
    key.hash(&mut quick);
    quick.finish()
}

/// Chaves seguidas, como os `id` das peças, espalham-se pelos lugares da tabela.
#[test]
fn chaves_seguidas_nao_caem_no_mesmo_lugar() {
    for bits in [0, 57] {
        let places: HashSet<u64> = (0..128_usize).map(|k| number(k) >> bits & 127).collect();
        assert!(
            places.len() > 64,
            "{} lugares para 128 chaves",
            places.len()
        );
    }
}

#[test]
fn tags_parecidas_sao_chaves_diferentes() {
    let tags = [
        "K1",
        "K10",
        "K01",
        "1K",
        "-K1",
        "K1 ",
        "ESTAÇÃO 1",
        "ESTAÇÃO 2",
    ];
    let numbers: HashSet<u64> = tags.iter().map(number).collect();
    assert_eq!(numbers.len(), tags.len());
    let table: HashMap<String, usize> = (0..).zip(tags).map(|(k, t)| (t.into(), k)).collect();
    assert!(tags.iter().enumerate().all(|(k, t)| table[*t] == k));
}
