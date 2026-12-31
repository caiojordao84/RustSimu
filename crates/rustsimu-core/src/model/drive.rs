//! O que um amplificador pede à válvula proporcional que tem a TAG dele.

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Drive {
    /// Uma posição do carretel: o pedido (V), e a parte do curso a que a corrente chega.
    Position { volts: f64, reach: f64 },
    /// A parte da corrente máxima no solenoide, de 0 a 1.
    Current(f64),
    /// O mesmo nos dois solenoides de uma válvula, de um amplificador de dois canais.
    Pair([f64; 2]),
}
