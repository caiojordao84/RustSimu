//! O que cada sensor de medida leu e o que a parte elétrica dele tem na saída.

/// Porque é que a parte elétrica de um sensor não tem leitura.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Trouble {
    /// Nenhuma peça que meça tem esta TAG, dita com o âmbito.
    Missing(String),
    /// Quantas têm todas a mesma: não se escolhe uma.
    Ambiguous(usize),
    /// A que tem a TAG mede outra coisa.
    Unlike(String),
}

/// Um sensor durante a simulação. A parte que mede tem a leitura; a parte elétrica fica com ela pela
/// TAG e só a põe nas saídas se tiver alimentação.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Sensor {
    /// O que o visor escreve: bar ou l/min.
    pub reads: [f64; 2],
    /// Onde vai a medida na escala, de 0 a 1.
    pub level: f64,
    /// As saídas contínuas. Vazias se a peça não as tem ou se não há leitura.
    pub volts: Option<f64>,
    pub amps: Option<f64>,
    /// Se a medida cumpre a condição de cada saída de comutação, e se a saída está ligada.
    pub met: [bool; 2],
    pub on: [bool; 2],
    /// A tensão com que a parte elétrica começa a trabalhar (V), e a resistência que ela faz à
    /// alimentação com as saídas em vazio (Ω).
    pub least_supply: f64,
    pub supply_ohms: f64,
    pub powered: bool,
    pub trouble: Option<Trouble>,
    /// Num comparador, desde quando a entrada pede a mudança de cada saída, e quando ela mudou (s).
    pub asked: [Option<f64>; 2],
    pub changed: [f64; 2],
}

/// Uma peça que mede, vista pelas folhas do projeto.
#[derive(Debug, Clone, PartialEq)]
pub struct Measured {
    /// O número da peça na folha dela.
    pub item: i32,
    /// A função e a localização da folha: `=A2+C1`.
    pub scope: String,
    pub tag: String,
    /// A classe do sensor, ou vazio num cilindro.
    pub class: String,
    pub sensor: Sensor,
}
