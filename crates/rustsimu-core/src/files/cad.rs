//! O `.cad` do CADe_SIMU: uma folha, só para importar e exportar.

mod read;
mod write;

pub use read::parse_cad_str;
pub use write::{serialize_cad_bytes, serialize_cad_str};

/// As letras que ocupa cada campo da legenda. O CADe_SIMU conta-as: com um nome de ficheiro mais
/// comprido, lê mal os números a seguir, que dizem o que a legenda dele mostra.
const TITLE_BLOCK_WIDTHS: [usize; 10] = [11, 11, 11, 11, 25, 25, 11, 11, 11, 21];
