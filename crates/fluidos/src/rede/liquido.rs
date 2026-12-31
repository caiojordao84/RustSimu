//! O óleo na rede: quanto cede com a pressão, a queda numa passagem e o gás de um acumulador.

use super::ATMOSFERA_KPA;

/// O módulo de compressibilidade do óleo mineral (kPa): perde 0,7 % do volume a 100 bar.
pub const OLEO_MINERAL_KPA: f64 = 1.4e6;
/// Abaixo desta pressão absoluta o óleo separa-se em bolhas, e o volume já não o prende (kPa).
const CAVITACAO_KPA: f64 = 30.0;
/// Abaixo desta diferença a queda cresce a direito com o caudal (kPa). A raiz sozinha chegava a
/// zero com uma inclinação infinita.
const LAMINAR_KPA: f64 = 0.5;
/// A diferença a que uma reguladora compensada já deixa passar quase tudo (kPa).
const COMPENSADA_KPA: f64 = 30.0;

/// A condutância, em l/min por raiz de kPa, de uma passagem com esta resistência hidráulica em
/// bar·min²/l²: a queda de pressão é a resistência vezes o quadrado do caudal.
pub fn condutancia_oleo(resistencia: f64) -> f64 {
    1.0 / (resistencia.max(1e-6) * 100.0).sqrt()
}

/// A condutância, em l/min por raiz de kPa, de um orifício com esta área (mm²), este coeficiente de
/// descarga e um óleo com esta massa (kg/m³).
pub fn condutancia_orificio(mm2: f64, coeficiente: f64, kg_m3: f64) -> f64 {
    coeficiente * mm2 * 1e-6 * (2000.0 / kg_m3).sqrt() * 60_000.0
}

/// O óleo que cabe num litro a esta pressão, em litros à pressão atmosférica, e quanto muda. O
/// `modulo` é o de compressibilidade (kPa).
pub(super) fn densidade(kpa: f64, modulo: f64) -> (f64, f64) {
    let cheio = |p: f64| 1.0 + (p - ATMOSFERA_KPA) / modulo;
    if kpa >= CAVITACAO_KPA {
        (cheio(kpa), 1.0 / modulo)
    } else {
        let declive = cheio(CAVITACAO_KPA) / CAVITACAO_KPA;
        (kpa * declive, declive)
    }
}

/// O caudal de `de` para `para` e as derivadas dele em ordem às duas pressões.
pub(super) fn passagem(condutancia: f64, de: f64, para: f64) -> (f64, f64, f64) {
    let queda = de - para;
    let soma = queda.abs() + LAMINAR_KPA;
    let raiz = soma.sqrt();
    let declive = condutancia * (queda.abs() / 2.0 + LAMINAR_KPA) / (soma * raiz);
    (condutancia * queda / raiz, declive, -declive)
}

/// O caudal de uma reguladora compensada: o do ajuste, seja qual for a diferença de pressão.
pub(super) fn compensada(ajuste_lpm: f64, de: f64, para: f64) -> (f64, f64, f64) {
    let queda = de - para;
    let raiz = queda.hypot(COMPENSADA_KPA);
    let declive = ajuste_lpm * COMPENSADA_KPA * COMPENSADA_KPA / raiz.powi(3);
    (ajuste_lpm * queda / raiz, declive, -declive)
}

/// O gás de um acumulador, que cede lugar ao óleo quando a pressão passa a da pré-carga.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gas {
    /// O volume com o acumulador vazio (l).
    pub litros: f64,
    /// Pressão absoluta sem óleo nenhum (kPa).
    pub pre_carga_kpa: f64,
    /// 1 se o gás tem tempo de arrefecer, 1,4 se não tem.
    pub expoente: f64,
}

impl Gas {
    /// O óleo guardado (l) a esta pressão, e quanto cresce com ela.
    pub fn oleo(&self, kpa: f64) -> (f64, f64) {
        if kpa <= self.pre_carga_kpa {
            return (0.0, 0.0);
        }
        let resta = (self.pre_carga_kpa / kpa).powf(1.0 / self.expoente);
        (
            self.litros * (1.0 - resta),
            self.litros * resta / (self.expoente * kpa),
        )
    }

    /// A pressão absoluta com este óleo guardado (l).
    pub fn kpa(&self, oleo: f64) -> f64 {
        let resta = (1.0 - oleo / self.litros).max(1e-6);
        self.pre_carga_kpa / resta.powf(self.expoente)
    }
}
