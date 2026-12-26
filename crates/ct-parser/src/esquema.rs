//! A página traduzida: peças, portas e troços, nas coordenadas da folha do RustSimu.
//!
//! `GRADE_PX` é o nosso módulo (48 px a 300 dpi); as posições vêm em múltiplos de meio módulo.
//! A orientação de uma peça é `0..=7`, igual a `SchematicItem.orientation`.

/// Módulo da grade do RustSimu, em px a 300 DPI (`GRID_MODULE_PX_300DPI`).
pub const GRADE_PX: i32 = 48;

/// Uma porta de uma peça do ficheiro: onde o FluidSIM lhe amarra os tubos.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Porta {
    /// Número da porta no ficheiro, a contar de 1.
    pub numero: u32,
    /// A `Connection` que a representa.
    pub conn: u32,
    /// A rede a que está ligada.
    pub no: u32,
    pub x: i32,
    pub y: i32,
    /// Há algum tubo ou fio que lhe chega.
    pub ligada: bool,
}

/// Peça do ficheiro, com a classe do dicionário e as portas onde o ficheiro as tem.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ItemEsquema {
    pub id: u32,
    pub classe: &'static str,
    pub concept_id: &'static str,
    pub tag: String,
    /// Centro do desenho no FluidSIM.
    pub x: i32,
    pub y: i32,
    /// `0..=7`, como `SchematicItem.orientation`.
    pub orientacao: i32,
    pub portas: Vec<Porta>,
    pub inicial_acionado: bool,
}

/// Troço de tubo ou de fio entre duas coordenadas, no mesmo papel do cabo do RustSimu.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Condutor {
    /// A rede a que pertence: dois troços que se cruzam só estão ligados se for a mesma.
    pub no: u32,
    pub x1: i32,
    pub y1: i32,
    pub x2: i32,
    pub y2: i32,
    pub eletrico: bool,
}

/// Página traduzida: peças com conceito e condutores por coordenada.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Esquema {
    pub itens: Vec<ItemEsquema>,
    pub condutores: Vec<Condutor>,
}
