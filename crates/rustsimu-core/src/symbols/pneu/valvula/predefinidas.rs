//! As válvulas com que se começa, e as que a biblioteca oferece.

use super::{casas_disponiveis, ConfigValvula, Lado, Meio};
use crate::symbols::pneu::valvula::Eletro;

/// `n` casas fechadas, menos a primeira e a última.
fn ends_only<T>(n: usize, first: Vec<T>, last: Vec<T>) -> Vec<Vec<T>> {
    let mut casas: Vec<Vec<T>> = (0..n).map(|_| Vec::new()).collect();
    if let Some(casa) = casas.last_mut() {
        *casa = last;
    }
    if let Some(casa) = casas.first_mut() {
        *casa = first;
    }
    casas
}

impl ConfigValvula {
    /// Muda o número de vias: as casas passam às mais comuns desse corpo.
    pub fn with_ways(&self, vias: u8) -> ConfigValvula {
        if self.vias == vias {
            return self.clone();
        }
        let options = casas_disponiveis(vias);
        let option = |i: usize| options.get(i).map(|o| o.1.clone()).unwrap_or_default();
        ConfigValvula {
            vias,
            casas: ends_only(self.casas.len(), option(1), option(2)),
            ..self.clone()
        }
    }

    /// Muda o número de posições: ficam as casas das pontas, e as do meio fechadas.
    pub fn with_positions(&self, n: usize) -> ConfigValvula {
        if self.casas.len() == n {
            return self.clone();
        }
        let first = self.casas.first().cloned().unwrap_or_default();
        let last = self.casas.last().cloned().unwrap_or_default();
        ConfigValvula {
            casas: ends_only(n, first, last),
            inicial: if n == 3 { 1 } else { n - 1 },
            ..self.clone()
        }
    }

    /// 5/2 com solenoide e retorno por mola.
    pub fn predefinida_5_2() -> Self {
        Self {
            meio: Meio::Ar,
            vias: 5,
            casas: vec![vec![(1, 4), (2, 3)], vec![(1, 2), (4, 5)]],
            inicial: 1,
            reversivel: false,
            esquerdo: Lado {
                eletro: Some(Eletro::Solenoide),
                ..Lado::default()
            },
            direito: Lado {
                mola: true,
                ..Lado::default()
            },
            dominante: None,
            caudal_lpm: 360,
            descricao: None,
        }
    }

    /// 2/2 fechada em repouso, com solenoide e mola.
    pub fn predefinida_2_2() -> Self {
        Self {
            vias: 2,
            casas: vec![vec![(1, 2)], Vec::new()],
            ..Self::predefinida_5_2()
        }
    }

    /// 4/2 de ar: as duas saídas descarregam pela mesma via.
    pub fn predefinida_4_2_de_ar() -> Self {
        Self {
            meio: Meio::Ar,
            caudal_lpm: 360,
            ..Self::predefinida_4_2()
        }
    }

    /// 3/2 normalmente fechada com solenoide e mola.
    pub fn predefinida_3_2() -> Self {
        Self {
            vias: 3,
            casas: vec![vec![(1, 2)], vec![(2, 3)]],
            ..Self::predefinida_5_2()
        }
    }

    /// 5/3 de centro fechado, dois solenoides e centrada por molas.
    pub fn predefinida_5_3() -> Self {
        let sol_mola = Lado {
            mola: true,
            eletro: Some(Eletro::Solenoide),
            ..Lado::default()
        };
        Self {
            casas: vec![vec![(1, 4), (2, 3)], Vec::new(), vec![(1, 2), (4, 5)]],
            esquerdo: sol_mola.clone(),
            direito: sol_mola,
            ..Self::predefinida_5_2()
        }
    }

    /// 4/2 de óleo com solenoide e mola.
    pub fn predefinida_4_2() -> Self {
        Self {
            meio: Meio::Oleo,
            vias: 4,
            casas: vec![vec![(1, 4), (2, 3)], vec![(1, 2), (4, 3)]],
            caudal_lpm: 20,
            ..Self::predefinida_5_2()
        }
    }

    /// 4/3 de óleo, centro fechado, dois solenoides e centrada por molas.
    pub fn predefinida_4_3() -> Self {
        let sol_mola = Lado {
            mola: true,
            eletro: Some(Eletro::Solenoide),
            ..Lado::default()
        };
        Self {
            casas: vec![vec![(1, 4), (2, 3)], Vec::new(), vec![(1, 2), (4, 3)]],
            esquerdo: sol_mola.clone(),
            direito: sol_mola,
            ..Self::predefinida_4_2()
        }
    }

    /// Predefinições da biblioteca: nome e configuração.
    pub fn predefinicoes() -> Vec<(&'static str, ConfigValvula)> {
        vec![
            ("Válvula configurável 2/2", Self::predefinida_2_2()),
            ("Válvula configurável 3/2", Self::predefinida_3_2()),
            ("Válvula configurável 4/2", Self::predefinida_4_2_de_ar()),
            ("Válvula configurável 5/2", Self::predefinida_5_2()),
            ("Válvula configurável 5/3", Self::predefinida_5_3()),
            (
                "Válvula configurável 6/2",
                Self::predefinida_5_2().with_ways(6),
            ),
            (
                "Válvula configurável 8/2",
                Self::predefinida_5_2().with_ways(8),
            ),
            (
                "Válvula configurável 2/2 (óleo)",
                Self::predefinida_4_2().with_ways(2),
            ),
            (
                "Válvula configurável 3/2 (óleo)",
                Self::predefinida_4_2().with_ways(3),
            ),
            ("Válvula configurável 4/2 (óleo)", Self::predefinida_4_2()),
            ("Válvula configurável 4/3 (óleo)", Self::predefinida_4_3()),
            (
                "Válvula configurável 5/2 (óleo)",
                Self::predefinida_4_2().with_ways(5),
            ),
            (
                "Válvula configurável 6/2 (óleo)",
                Self::predefinida_4_2().with_ways(6),
            ),
            (
                "Válvula configurável 8/2 (óleo)",
                Self::predefinida_4_2().with_ways(8),
            ),
        ]
    }
}
