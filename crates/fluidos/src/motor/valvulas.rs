//! As válvulas direcionais de ar mais usadas, prontas a pôr num circuito.

use crate::contrato::{Acionamento, EstadoCarretel, ParVias, Valvula};

/// Tabela ISO usual de 5/2: repouso 1–2 e 4–5; acionado 1–4 e 2–3.
pub fn valvula_5_2(estado: EstadoCarretel, acionamentos: Vec<Acionamento>) -> Valvula {
    Valvula::nova(
        estado,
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
        acionamentos,
    )
}

/// Tabela ISO usual de 3/2 (via 1→2 em acionado; 2→3 em repouso — normalmente fechada).
pub fn valvula_3_2_nc(estado: EstadoCarretel, acionamentos: Vec<Acionamento>) -> Valvula {
    Valvula::nova(
        estado,
        vec![
            (EstadoCarretel::Repouso, vec![ParVias::novo("2", "3")]),
            (EstadoCarretel::Acionado, vec![ParVias::novo("1", "2")]),
        ],
        acionamentos,
    )
}

/// A mesma, normalmente aberta: 1→2 em repouso e 2→3 atuada.
pub fn valvula_3_2_na(estado: EstadoCarretel, acionamentos: Vec<Acionamento>) -> Valvula {
    Valvula::nova(
        estado,
        vec![
            (EstadoCarretel::Repouso, vec![ParVias::novo("1", "2")]),
            (EstadoCarretel::Acionado, vec![ParVias::novo("2", "3")]),
        ],
        acionamentos,
    )
}

/// Ligações da posição central de uma 5/3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Centro53 {
    /// Vias fechadas: o ar fica preso nas câmaras e o cilindro para onde está.
    Fechado,
    /// Câmaras à atmosfera: o cilindro fica solto.
    Escape,
    /// Câmaras sob pressão: o cilindro avança devagar, pela diferença de áreas.
    Pressao,
}

/// Direcional 5/3 centrada por molas: `Acionado` é o lado do solenoide `a` (1–4, 2–3) e
/// `Repouso` o do `b` (1–2, 4–5); sem nenhum, `Centro`.
pub fn valvula_5_3(estado: EstadoCarretel, centro: Centro53) -> Valvula {
    let meio = match centro {
        Centro53::Fechado => Vec::new(),
        Centro53::Escape => vec![ParVias::novo("4", "5"), ParVias::novo("2", "3")],
        Centro53::Pressao => vec![ParVias::novo("1", "4"), ParVias::novo("1", "2")],
    };
    Valvula::nova(
        estado,
        vec![
            (EstadoCarretel::Centro, meio),
            (
                EstadoCarretel::Repouso,
                vec![ParVias::novo("1", "2"), ParVias::novo("4", "5")],
            ),
            (
                EstadoCarretel::Acionado,
                vec![ParVias::novo("1", "4"), ParVias::novo("2", "3")],
            ),
        ],
        Vec::new(),
    )
}
