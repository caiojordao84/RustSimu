//! Os encaixes do veio: onde uma máquina se liga a outra. Não são bornes: um fio não lhes toca.

use crate::model::SchematicItem;

/// A bancada de ensaio, que trava ou move o veio a que se encosta.
pub const TEST_BENCH: i32 = 1017;
/// A ligação mecânica entre dois veios.
pub const SHAFT_LINK: i32 = 1018;

/// Onde estão os encaixes de uma peça, em unidades da folha a partir da âncora dela. Nos desenhos
/// são os círculos com a classe `eixo`. Vazio numa peça sem veio, ou desenhada por uma biblioteca
/// do utilizador.
pub fn shaft_ports(item: &SchematicItem) -> &'static [(i32, i32)] {
    if item.library.is_some() {
        return &[];
    }
    match item.tipo {
        1006 | 1007 | 1014 => &[(-6, 9)],
        1013 | 1015 | 1016 => &[(-6, 12)],
        TEST_BENCH => &[(0, 0)],
        SHAFT_LINK => &[(0, 0), (12, 0)],
        _ => &[],
    }
}
