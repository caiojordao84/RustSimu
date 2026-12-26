//! As válvulas direcionais de óleo mais usadas, prontas a pôr num circuito.

use crate::contrato::{EstadoCarretel, ParVias, Valvula};

fn paralelo() -> Vec<ParVias> {
    vec![ParVias::novo("P", "A"), ParVias::novo("B", "T")]
}

fn cruzado() -> Vec<ParVias> {
    vec![ParVias::novo("P", "B"), ParVias::novo("A", "T")]
}

/// Direcional 4/2: em repouso P–B e A–T; acionada P–A e B–T.
pub fn valvula_4_2(estado: EstadoCarretel) -> Valvula {
    Valvula::nova(
        estado,
        vec![
            (EstadoCarretel::Repouso, cruzado()),
            (EstadoCarretel::Acionado, paralelo()),
        ],
        Vec::new(),
    )
}

/// Ligações da posição central de uma 4/3.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Centro43 {
    /// As quatro vias fechadas: o cilindro fica preso e a bomba descarrega pela limitadora.
    Fechado,
    /// P–T aberto: o cilindro fica preso e a bomba circula sem pressão.
    Circulacao,
}

/// Direcional 4/3 centrada por molas: `Acionado` é o lado do solenoide `a` (P–A, B–T) e
/// `Repouso` o do `b` (P–B, A–T); sem nenhum, `Centro`.
pub fn valvula_4_3(estado: EstadoCarretel, centro: Centro43) -> Valvula {
    let meio = match centro {
        Centro43::Fechado => Vec::new(),
        Centro43::Circulacao => vec![ParVias::novo("P", "T")],
    };
    Valvula::nova(
        estado,
        vec![
            (EstadoCarretel::Centro, meio),
            (EstadoCarretel::Repouso, cruzado()),
            (EstadoCarretel::Acionado, paralelo()),
        ],
        Vec::new(),
    )
}
