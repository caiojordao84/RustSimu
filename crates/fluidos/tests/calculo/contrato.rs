//! O contrato: uma válvula é a tabela das vias que liga em cada posição.

use fluidos::contrato::{Acionamento, CursoCilindro, EstadoCarretel, ParVias, Valvula};

#[test]
fn valvula_5_2_liga_pares_por_estado() {
    // Repouso: 1–2 e 4–5. Acionado: 1–4 e 2–3.
    let mut v = Valvula::nova(
        EstadoCarretel::Repouso,
        vec![
            (
                EstadoCarretel::Repouso,
                vec![ParVias::novo("1", "2"), ParVias::novo("4", "5")],
            ),
            (
                EstadoCarretel::Acionado,
                vec![ParVias::novo("1", "4"), ParVias::novo("2", "3")],
            ),
        ],
        vec![Acionamento::Manual],
    );

    assert!(liga(&v, "1", "2"));
    assert!(liga(&v, "4", "5"));
    assert!(!liga(&v, "1", "4"));
    assert_eq!(v.pares_ligados().len(), 2);

    v.estado = EstadoCarretel::Acionado;
    assert!(liga(&v, "1", "4"));
    assert!(liga(&v, "2", "3"));
    assert!(!liga(&v, "1", "2"));
}

/// Se as duas vias comunicam na posição em que a válvula está.
fn liga(v: &Valvula, a: &str, b: &str) -> bool {
    v.pares_ligados()
        .iter()
        .any(|par| (par.a == a && par.b == b) || (par.a == b && par.b == a))
}

#[test]
fn cilindro_e_binario() {
    assert_eq!(CursoCilindro::default(), CursoCilindro::Recolhido);
    assert_ne!(CursoCilindro::Recolhido, CursoCilindro::Avancado);
}
