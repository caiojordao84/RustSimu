//! Os tipos do cálculo: o estado de um nó, o pistão e a válvula com a tabela das suas vias.

/// Estado de um nó de tubo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NoFluido {
    Suprimento,
    Escape,
    SemPressao,
}

/// Curso binário derivado (fins de curso / API legada).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum CursoCilindro {
    #[default]
    Recolhido,
    Avancado,
}

/// Limiar (milésimos) para considerar o pistão no fim de curso.
pub const CURSO_LIMIAR_PM: u16 = 50;

/// Estado contínuo do pistão (didático; espelha slots `cylinder.xa`… do FluidSIM).
///
/// `pos_pm`: 0 = recolhido, 1000 = avançado. `vel_pm_s`: milésimos de curso por segundo.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct EstadoPistao {
    pub pos_pm: u16,
    pub vel_pm_s: i32,
    /// Parte da posição abaixo de um milésimo, para não se perderem os movimentos lentos.
    pub resto_ppm: i32,
}

impl EstadoPistao {
    pub const fn recolhido() -> Self {
        Self {
            pos_pm: 0,
            vel_pm_s: 0,
            resto_ppm: 0,
        }
    }

    pub const fn avancado() -> Self {
        Self {
            pos_pm: 1000,
            vel_pm_s: 0,
            resto_ppm: 0,
        }
    }

    /// Posição normalizada `0.0..=1.0`.
    pub fn pos(self) -> f32 {
        f32::from(self.pos_pm) / 1000.0
    }

    pub fn no_avancado(self) -> bool {
        self.pos_pm >= 1000 - CURSO_LIMIAR_PM
    }

    pub fn no_recolhido(self) -> bool {
        self.pos_pm <= CURSO_LIMIAR_PM
    }
}

/// Entrada que muda o carretel. A válvula guarda a lista; cada entrada não é a válvula.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Acionamento {
    Manual,
    Mecanico,
    Piloto,
    Eletrico,
}

/// Posição do carretel. Cada posição escolhe uma linha da tabela de vias.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum EstadoCarretel {
    #[default]
    Repouso,
    Acionado,
    /// Posição central das válvulas de três posições.
    Centro,
    /// Quarta posição das válvulas configuráveis de quatro posições.
    Quarta,
}

impl EstadoCarretel {
    /// O estado que representa a posição `i` de `n`, da esquerda para a direita: a primeira é
    /// `Acionado`, a última `Repouso` e a do meio `Centro`.
    pub fn na_posicao(i: usize, n: usize) -> Self {
        match i {
            0 => Self::Acionado,
            i if i + 1 >= n => Self::Repouso,
            1 => Self::Centro,
            _ => Self::Quarta,
        }
    }

    /// A posição, de `n`; o inverso de [`Self::na_posicao`].
    pub fn posicao(self, n: usize) -> usize {
        (0..n)
            .find(|&i| Self::na_posicao(i, n) == self)
            .unwrap_or(n - 1)
    }
}

/// Par de vias ligadas entre si. A ordem dos nomes não importa.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ParVias {
    pub a: String,
    pub b: String,
}

impl ParVias {
    pub fn novo(a: impl Into<String>, b: impl Into<String>) -> Self {
        Self {
            a: a.into(),
            b: b.into(),
        }
    }
}

/// Válvula direcional: estado do carretel e, por estado, os pares de vias abertos.
///
/// Não há um booleano único de condução. Uma 5/2 em repouso liga dois pares ao
/// mesmo tempo e deixa outros fechados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Valvula {
    pub estado: EstadoCarretel,
    tabela: Vec<(EstadoCarretel, Vec<ParVias>)>,
    pub acionamentos: Vec<Acionamento>,
}

impl Valvula {
    pub fn nova(
        estado: EstadoCarretel,
        tabela: Vec<(EstadoCarretel, Vec<ParVias>)>,
        acionamentos: Vec<Acionamento>,
    ) -> Self {
        Self {
            estado,
            tabela,
            acionamentos,
        }
    }

    /// Pares abertos no estado atual. Vazio se o estado não tem linha.
    pub fn pares_ligados(&self) -> &[ParVias] {
        self.tabela
            .iter()
            .find(|(estado, _)| *estado == self.estado)
            .map(|(_, pares)| pares.as_slice())
            .unwrap_or(&[])
    }

    /// Pares abertos em alguma das posições.
    pub fn todos_os_pares(&self) -> impl Iterator<Item = &ParVias> {
        self.tabela.iter().flat_map(|(_, pares)| pares)
    }

    /// Válvula de três posições.
    pub fn tem_centro(&self) -> bool {
        self.tabela
            .iter()
            .any(|(estado, _)| *estado == EstadoCarretel::Centro)
    }
}
