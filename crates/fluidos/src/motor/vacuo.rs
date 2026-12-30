//! O vácuo: a curva de um ejetor, a ventosa e a válvula que a isola quando fica livre.

use super::passagens::Abre;
use crate::rede::{caudal_lpm, Comando, Regra, ATMOSFERA_KPA};

/// A pressão a que se mede o consumo de um ejetor.
const ENSAIO_DO_CONSUMO_KPA: f64 = 600.0;
/// Abaixo desta parte da pressão de trabalho não há jato que aspire.
const JATO_MINIMO: f64 = 0.05;
/// O que se perde num ejetor parado quando lá passa o caudal que ele aspira a trabalhar.
const PERDA_PARADO_KPA: f64 = 5.0;
/// O que entra por uma ventosa sem nada à frente (caudal nominal, l/min).
const VENTOSA_LIVRE_LPM: f64 = 200.0;
/// A economizadora mede-se com a atmosfera de um lado e 50 kPa a menos do outro.
const ENSAIO_DA_ECONOMIZADORA_KPA: (f64, f64) = (ATMOSFERA_KPA, ATMOSFERA_KPA - 50.0);
/// Um cm² com 1 kPa são 0,1 N.
const N_POR_KPA_CM2: f64 = 0.1;

/// Os números de um gerador de vácuo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ejecao {
    /// A depressão a que chega com a via de sucção fechada (kPa, positiva).
    pub vacuo_kpa: f64,
    /// A pressão de alimentação com que lá chega.
    pub trabalho_kpa: f64,
    /// O ar que gasta com 600 kPa à entrada.
    pub consumo_lpm: f64,
    /// O que aspira com a via de sucção aberta. Baixa a direito até zero no vácuo máximo.
    pub succao_lpm: f64,
}

impl Default for Ejecao {
    fn default() -> Self {
        Self {
            vacuo_kpa: 85.0,
            trabalho_kpa: 500.0,
            consumo_lpm: 11.6,
            succao_lpm: 6.0,
        }
    }
}

/// O que segura uma peça numa ventosa.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ventosa {
    /// Se está encostada à peça. Livre, deixa entrar ar.
    pub encostada: bool,
    pub diametro_mm: f64,
    /// A força que o vácuo tem de fazer para a peça não cair (N).
    pub peso_n: f64,
    /// O ar que entra por baixo da saia com vácuo total (l/min).
    pub fuga_lpm: f64,
}

impl Ventosa {
    /// A força com esta pressão manométrica.
    pub fn forca_n(&self, kpa: f64) -> f64 {
        let raio_cm = self.diametro_mm / 20.0;
        (-kpa).max(0.0) * std::f64::consts::PI * raio_cm * raio_cm * N_POR_KPA_CM2
    }

    pub fn segura(&self, kpa: f64) -> bool {
        let forca = self.forca_n(kpa);
        self.encostada && forca > 0.0 && forca >= self.peso_n
    }
}

/// A economizadora: aberta deixa passar um caudal e fechada outro, menor, e é a diferença de
/// pressão que o ar faz ao passar que a fecha.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Economia {
    /// Com esta diferença a mola começa a ceder, e com a outra cedeu toda (kPa).
    pub mola_kpa: [f64; 2],
    /// O caudal com ela fechada e com ela aberta, com 50 kPa de diferença (l/min).
    pub vazoes_lpm: [f64; 2],
}

impl Abre<'_> {
    pub(super) fn ejetor(&mut self, vias: [u32; 3], e: &Ejecao, pressao: &dyn Fn(u32) -> f64) {
        let [alimentacao, succao, escape] = vias;
        // O bocal é sónico: gasta em proporção da pressão absoluta à entrada.
        let bocal = e.consumo_lpm / (ENSAIO_DO_CONSUMO_KPA + ATMOSFERA_KPA);
        self.com_condutancia(alimentacao, Some(escape), bocal);
        let jato = (pressao(alimentacao) - pressao(escape)) / e.trabalho_kpa.max(1.0);
        if jato < JATO_MINIMO {
            // Sem jato, a sucção comunica com a atmosfera pelo escape.
            let larga =
                e.succao_lpm / caudal_lpm(1.0, ATMOSFERA_KPA, ATMOSFERA_KPA - PERDA_PARADO_KPA);
            self.com_condutancia(succao, Some(escape), larga);
            return;
        }
        let jato = jato.min(1.0);
        let depressao = (e.vacuo_kpa * jato).max(0.1);
        let regra = Regra::Bomba {
            ajuste_kpa: pressao(escape) - depressao,
            maximo_lpm: e.succao_lpm * jato,
            faixa_kpa: depressao,
        };
        self.regra(None, Some(succao), 0.0, regra);
    }

    pub(super) fn ventosa(&mut self, no: u32, ventosa: &Ventosa) {
        if !ventosa.encostada {
            self.regra(Some(no), None, VENTOSA_LIVRE_LPM, Regra::Livre);
        } else if ventosa.fuga_lpm > 0.0 {
            self.com_condutancia(no, None, ventosa.fuga_lpm / ATMOSFERA_KPA);
        }
    }

    pub(super) fn economizadora(&mut self, gerador: u32, ventosa: u32, e: &Economia) {
        let (de, para) = ENSAIO_DA_ECONOMIZADORA_KPA;
        let condutancia = |lpm: f64| lpm / caudal_lpm(1.0, de, para);
        let [fechada, aberta] = e.vazoes_lpm;
        self.com_condutancia(ventosa, Some(gerador), condutancia(fechada));
        let [cede, cedeu] = e.mola_kpa;
        self.com_condutancia(
            ventosa,
            Some(gerador),
            condutancia((aberta - fechada).max(0.0)),
        );
        self.comanda(Comando {
            pesos: vec![(gerador, 1.0), (ventosa, -1.0)],
            limiar_kpa: -cedeu.max(cede),
            faixa_kpa: (cedeu - cede).max(0.1),
        });
    }
}
