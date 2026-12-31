//! O caudal por uma passagem: o do ar pela ISO 6358, e o do óleo pela raiz da diferença de pressão.

use super::liquido;
use super::{Comando, Fluido, Ramo, Rede, Regra};

/// Pressão atmosférica (kPa).
pub const ATMOSFERA_KPA: f64 = 100.0;
/// Relação das pressões abaixo da qual o caudal já não aumenta, na falta da do fabricante.
const RELACAO_CRITICA: f64 = 0.3;
/// Relação a partir da qual o caudal cai a direito até zero: sem isto a curva chegava a zero com
/// uma inclinação infinita, e não haveria equilíbrio que se calculasse.
const RELACAO_LAMINAR: f64 = 0.999;
/// O caudal nominal mede-se com 6 bar à entrada e 5 à saída: as pressões absolutas.
const ENSAIO: (f64, f64) = (700.0, 600.0);
/// Quanto a pressão tem de se afastar do ajuste para um compressor dar tudo (kPa).
const FAIXA_DO_COMPRESSOR_KPA: f64 = 2.0;
/// O ar: a relação dos calores específicos e a constante (J/(kg·K)).
const GAMA: f64 = 1.4;
const CONSTANTE_DO_AR: f64 = 287.0;
/// A parte da pressão máxima ao longo da qual uma bomba de óleo deixa de dar.
const FAIXA_DA_BOMBA: f64 = 0.01;

/// A condutância, em l/(min·kPa), de uma passagem com este caudal nominal (6 para 5 bar).
pub fn condutancia(nominal_lpm: f64) -> f64 {
    let (entrada, saida) = ENSAIO;
    nominal_lpm.max(0.0) / (entrada * ISO.fracao(saida / entrada).0)
}

/// O caudal de `de` para `para`, em l/min. Negativo se passar ao contrário.
pub fn caudal_lpm(condutancia: f64, de: f64, para: f64) -> f64 {
    passagem(&ISO, condutancia, de, para).0
}

/// A condutância, em l/(min·kPa), de um bocal ideal com esta área (mm²) e este coeficiente de
/// descarga, com o ar a esta temperatura.
pub fn condutancia_bocal(mm2: f64, coeficiente: f64, kelvin: f64) -> f64 {
    let expoente = (GAMA + 1.0) / (2.0 * (GAMA - 1.0));
    let maximo = (GAMA * CONSTANTE_DO_AR * kelvin).sqrt() * (2.0 / (GAMA + 1.0)).powf(expoente);
    // m³/s de ar à pressão de entrada, por m²; em ar livre conta-se a dividir pela atmosfera.
    coeficiente * mm2 * 1e-6 * maximo * 60_000.0 / ATMOSFERA_KPA
}

/// Como o caudal de ar cai com a relação das pressões: a relação crítica e, acima dela, a parte do
/// caudal máximo que passa e a derivada.
struct Curva {
    critica: f64,
    parte: fn(f64) -> (f64, f64),
}

/// A elipse da ISO 6358.
const ISO: Curva = Curva {
    critica: RELACAO_CRITICA,
    parte: |r| {
        let x = (r - RELACAO_CRITICA) / (1.0 - RELACAO_CRITICA);
        let y = (1.0 - x * x).sqrt();
        (y, -x / (y * (1.0 - RELACAO_CRITICA)))
    },
};

/// O bocal isentrópico. A relação crítica é (2 / (γ + 1))^(γ / (γ − 1)).
const BOCAL: Curva = Curva {
    critica: 0.528_281_787_717_174,
    parte: |r| {
        let (a, b) = (2.0 / GAMA, (GAMA + 1.0) / GAMA);
        let quadrado = |r: f64| r.powf(a) - r.powf(b);
        let maximo = quadrado(BOCAL.critica).sqrt();
        let y = quadrado(r).sqrt() / maximo;
        let muda = a * r.powf(a - 1.0) - b * r.powf(b - 1.0);
        (y, muda / (2.0 * y * maximo * maximo))
    },
};

impl Curva {
    fn fracao(&self, r: f64) -> (f64, f64) {
        if r <= self.critica {
            (1.0, 0.0)
        } else if r < RELACAO_LAMINAR {
            (self.parte)(r)
        } else {
            let declive = -(self.parte)(RELACAO_LAMINAR).0 / (1.0 - RELACAO_LAMINAR);
            ((r - 1.0) * declive, declive)
        }
    }
}

/// O caudal e as derivadas dele em ordem às duas pressões.
fn passagem(curva: &Curva, condutancia: f64, de: f64, para: f64) -> (f64, f64, f64) {
    if de < para {
        let (q, d_para, d_de) = passagem(curva, condutancia, para, de);
        return (-q, -d_de, -d_para);
    }
    let r = para / de;
    let (f, df) = curva.fracao(r);
    (
        condutancia * de * f,
        condutancia * (f - r * df),
        condutancia * df,
    )
}

/// Quanto estes comandos querem abrir uma passagem com estas pressões, de 0 a 1, e o que manda.
pub(super) fn alvo<'c>(
    comandos: &'c [Comando<usize>],
    kpa: &dyn Fn(usize) -> f64,
) -> (f64, Option<&'c Comando<usize>>) {
    let aberta = |c: &Comando<usize>| (c.excesso_kpa(kpa) / c.faixa_kpa).clamp(0.0, 1.0);
    (comandos.iter().map(|c| (aberta(c), Some(c))))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap_or((1.0, None))
}

impl Ramo {
    /// Os comandos dela, se o que passa a abre ainda mais, como numa retenção pilotada: a pressão
    /// que a fecha cai assim que abre. Tanto fechada como aberta batem certo com as pressões, e
    /// quem decide é a que lá estava. No óleo não chega a deixá-lo para a conta, que salta de uma
    /// para a outra: essa pressão fica a do princípio do passo, e as outras continuam a mandar.
    pub(super) fn com_o_que_a_abre(
        &self,
        kpa: &dyn Fn(usize) -> f64,
    ) -> Option<Vec<Comando<usize>>> {
        let ao_contrario = self.regra == Regra::Livre && kpa(self.para) > kpa(self.de);
        let (sai, entra) = match ao_contrario {
            true => (self.para, self.de),
            false => (self.de, self.para),
        };
        let abre =
            |&(n, peso): &(usize, f64)| (n == sai && peso < 0.0) || (n == entra && peso > 0.0);
        if !(self.comandos.iter().flat_map(|c| &c.pesos)).any(abre) {
            return None;
        }
        let presa = |c: &Comando<usize>| {
            let fixas = c.pesos.iter().filter(|p| abre(p));
            Comando {
                pesos: c.pesos.iter().copied().filter(|p| !abre(p)).collect(),
                limiar_kpa: c.limiar_kpa - fixas.map(|&(n, peso)| peso * kpa(n)).sum::<f64>(),
                faixa_kpa: c.faixa_kpa,
            }
        };
        Some(self.comandos.iter().map(presa).collect())
    }

    /// Quanto está aberta com estas pressões, de 0 a 1.
    pub(crate) fn abertura(&self, kpa: &dyn Fn(usize) -> f64) -> f64 {
        (self.atraso).map_or_else(|| alvo(&self.comandos, kpa).0, |a| a.parte)
    }

    /// O caudal em l/min com estas pressões e o comando todo aberto, e as derivadas dele em ordem
    /// a `de` e a `para`.
    pub(super) fn caudal(&self, rede: &Rede, de: f64, para: f64) -> (f64, f64, f64) {
        let passagem: fn(f64, f64, f64) -> (f64, f64, f64) = match rede.fluido {
            Fluido::Ar if self.regra == Regra::Bocal => |g, de, para| passagem(&BOCAL, g, de, para),
            Fluido::Ar => |g, de, para| passagem(&ISO, g, de, para),
            Fluido::Oleo => liquido::passagem,
        };
        match self.regra {
            Regra::Livre | Regra::Bocal => passagem(self.condutancia, de, para),
            Regra::Compensada { lpm, margem_kpa } => {
                let aberta = passagem(lpm / margem_kpa.sqrt(), de, para);
                if aberta.0 < lpm {
                    aberta
                } else {
                    (lpm, 0.0, 0.0)
                }
            }
            Regra::Retencao { abre_kpa } => {
                // A mola gasta a pressão dela: é como se a entrada tivesse menos.
                if de - abre_kpa > para {
                    passagem(self.condutancia, de - abre_kpa, para)
                } else {
                    (0.0, 0.0, 0.0)
                }
            }
            Regra::Reguladora {
                ajuste_kpa,
                faixa_kpa,
            } => {
                let faixa = faixa_kpa.max(1e-3);
                let abertura = ((ajuste_kpa - para) / faixa).clamp(0.0, 1.0);
                if de <= para || abertura <= 0.0 {
                    return (0.0, 0.0, 0.0);
                }
                let (q, d_de, d_para) = passagem(self.condutancia, de, para);
                let fecha = if abertura < 1.0 { -1.0 / faixa } else { 0.0 };
                (q * abertura, d_de * abertura, d_para * abertura + q * fecha)
            }
            Regra::Folga => {
                let g = self.condutancia;
                (g * (de - para), g, -g)
            }
            Regra::Vazao { lpm } => liquido::compensada(lpm, de, para),
            Regra::Deslocamento { lpm, maxima_kpa } => {
                let faixa = maxima_kpa * FAIXA_DA_BOMBA;
                let pedido = (maxima_kpa + ATMOSFERA_KPA - para) / faixa;
                let parte = pedido.clamp(0.0, 1.0);
                let muda = if parte > 0.0 && parte < 1.0 {
                    -1.0 / faixa
                } else {
                    0.0
                };
                // Sem óleo à entrada leva o que lá houver.
                let (cheio, cresce) = rede.densidade(de);
                (
                    lpm * parte * cheio,
                    lpm * parte * cresce,
                    lpm * cheio * muda,
                )
            }
            Regra::Compressor { ajuste_kpa } => {
                let pedido = (ajuste_kpa - para) / FAIXA_DO_COMPRESSOR_KPA;
                let parte = pedido.clamp(0.0, 1.0);
                let muda = if pedido > 0.0 && pedido < 1.0 {
                    -1.0 / FAIXA_DO_COMPRESSOR_KPA
                } else {
                    0.0
                };
                let cheio = self.condutancia * de;
                (cheio * parte, self.condutancia * parte, cheio * muda)
            }
            Regra::Bomba {
                ajuste_kpa,
                maximo_lpm,
                faixa_kpa,
            } => {
                let pedido = (ajuste_kpa - para) / faixa_kpa;
                if pedido.abs() < 1.0 {
                    let declive = -maximo_lpm / faixa_kpa;
                    (maximo_lpm * pedido, 0.0, declive)
                } else {
                    (maximo_lpm * pedido.signum(), 0.0, 0.0)
                }
            }
        }
    }
}
