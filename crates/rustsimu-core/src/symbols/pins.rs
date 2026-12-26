//! Os bornes das peças do catálogo, nas medidas do ficheiro.

use crate::model::symbol::SymbolPin;

/// Constrói um `SymbolPin` usando a fórmula exata de `NUME,+nx,+ny` em `0x0084c0e9` de `CADe_SIMU.exe`
/// convertida pela constante `ds:0xb4d278 = 5.0` para a escala `.cad`:
/// `conn_x = (nx - 5) / 5`, `conn_y = if ny <= 0 { ny / 5 } else { (ny + 15) / 5 }`.
pub(crate) fn nume_pin(index: usize, default_label: &'static str, nx: i32, ny: i32) -> SymbolPin {
    let conn_x = (nx - 5) / 5;
    let conn_y = if ny <= 0 { ny / 5 } else { (ny + 15) / 5 };
    SymbolPin {
        index,
        default_label,
        conn_pos: (conn_x, conn_y),
        label_pos: (nx / 5, ny / 5),
    }
}

/// Constrói um pino de alimentação (`tipo 3000..3011` tratado em `0x0084d52a`) na escala `.cad` (`1/5`).
pub(crate) fn supply_pin(
    index: usize,
    default_label: &'static str,
    conn_x: i32,
    conn_y: i32,
) -> SymbolPin {
    SymbolPin {
        index,
        default_label,
        conn_pos: (conn_x / 5, conn_y / 5),
        // Centrado por cima do círculo, à mesma distância em todas as fases.
        label_pos: (conn_x / 5 - 1, conn_y / 5 - 6),
    }
}
