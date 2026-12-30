//! O cálculo do ar comprimido e do óleo: que tubos têm pressão, quanto caudal passa e para onde
//! andam os cilindros. Não conhece o projeto, a folha nem os ficheiros.
//!
//! O [`contrato`] tem os tipos (nó, válvula, pistão), o [`motor`] propaga a pressão do ar e o
//! acoplamento elétrico, e o [`oleo`] calcula caudais e pressões nos circuitos hidráulicos que
//! partilham os mesmos tubos. A [`rede`] é a conta dos dois: volumes
//! que enchem e esvaziam por passagens.

pub mod contrato;
pub mod motor;
pub mod oleo;
pub mod rede;
