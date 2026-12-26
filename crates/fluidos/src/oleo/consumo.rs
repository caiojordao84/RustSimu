//! O que um cilindro ou um motor precisa para se mover, e o movimento que faz.

use super::grupos::Alimentacao;
use super::{fracao_ppm_s, PecaOleo, ATRITO_KPA, EPS, LIVRE};

#[derive(Clone, Copy)]
enum Movimento {
    Avanco,
    Recuo,
    RotacaoAB,
    RotacaoBA,
}

/// Atuador com condições para se mover neste passo.
pub(super) struct Consumo {
    pub(super) peca: usize,
    movimento: Movimento,
    pub(super) entrada: u32,
    /// Nó por onde o óleo sai e relação entre o caudal que entra e o que sai.
    pub(super) retorno: Option<(u32, f64)>,
    pub(super) limite_retorno: f64,
    pub(super) carga_kpa: f64,
    /// Área efetiva (cm²) vezes o curso (cm), ou a cilindrada do motor (cm³).
    pub(super) volume_cm3: f64,
}

pub(super) fn consumo(
    indice: usize,
    peca: &PecaOleo,
    alim: &Alimentacao<'_>,
    limite_kpa: &dyn Fn(u32) -> f64,
) -> Option<Consumo> {
    // `(entrada, saída, área de entrada, área de saída)` de um movimento com retorno.
    let com_retorno =
        |movimento, entrada: u32, saida: u32, a_in: f64, a_out: f64, carga, volume| {
            let escoa = alim.escoa(saida);
            (alim.entrega(entrada) > EPS && escoa > EPS && limite_kpa(entrada) >= carga).then(
                || Consumo {
                    peca: indice,
                    movimento,
                    entrada,
                    retorno: Some((saida, a_in / a_out)),
                    limite_retorno: escoa * a_in / a_out,
                    carga_kpa: carga,
                    volume_cm3: volume,
                },
            )
        };
    let sem_retorno = |entrada: u32, carga, volume| Consumo {
        peca: indice,
        movimento: Movimento::Avanco,
        entrada,
        retorno: None,
        limite_retorno: LIVRE,
        carga_kpa: carga,
        volume_cm3: volume,
    };

    match peca {
        PecaOleo::CilindroDuplo {
            a,
            b,
            dados,
            pistao,
            ..
        } => {
            let curso = f64::from(dados.curso_mm.max(1)) / 10.0;
            let (embolo, anular) = (dados.area_embolo(), dados.area_anular());
            let pode_avancar = pistao.pos_ppm < 1_000_000;
            if alim.entrega(*a) > EPS && alim.entrega(*b) > EPS {
                // Ligação diferencial: as duas câmaras alimentadas, avança pela área da haste.
                let haste = dados.area_haste();
                let carga = f64::from(dados.carga_kpa) * embolo / haste;
                return (pode_avancar && limite_kpa(*a) >= carga)
                    .then(|| sem_retorno(*a, carga, haste * curso));
            }
            let carga = f64::from(dados.carga_kpa);
            if pode_avancar {
                let avanco = com_retorno(
                    Movimento::Avanco,
                    *a,
                    *b,
                    embolo,
                    anular,
                    carga,
                    embolo * curso,
                );
                if avanco.is_some() {
                    return avanco;
                }
            }
            if pistao.pos_ppm == 0 {
                return None;
            }
            com_retorno(
                Movimento::Recuo,
                *b,
                *a,
                anular,
                embolo,
                f64::from(ATRITO_KPA),
                anular * curso,
            )
        }
        PecaOleo::CilindroSimples {
            a, dados, pistao, ..
        } => {
            let carga = f64::from(dados.carga_kpa);
            let curso = f64::from(dados.curso_mm.max(1)) / 10.0;
            (pistao.pos_ppm < 1_000_000 && alim.entrega(*a) > EPS && limite_kpa(*a) >= carga)
                .then(|| sem_retorno(*a, carga, dados.area_embolo() * curso))
        }
        PecaOleo::Motor {
            a,
            b,
            cilindrada_cm3,
            carga_kpa,
            ..
        } => {
            let carga = f64::from(*carga_kpa);
            let volume = f64::from((*cilindrada_cm3).max(1));
            com_retorno(Movimento::RotacaoAB, *a, *b, 1.0, 1.0, carga, volume)
                .or_else(|| com_retorno(Movimento::RotacaoBA, *b, *a, 1.0, 1.0, carga, volume))
        }
        _ => None,
    }
}

pub(super) fn aplica(peca: &mut PecaOleo, c: &Consumo, caudal: f64, dt: f64) {
    match peca {
        PecaOleo::CilindroDuplo { pistao, .. } | PecaOleo::CilindroSimples { pistao, .. } => {
            let vel = fracao_ppm_s(caudal, c.volume_cm3);
            let recua = matches!(c.movimento, Movimento::Recuo);
            pistao.move_se(if recua { -vel } else { vel }, dt);
        }
        PecaOleo::Motor { sentido, rpm, .. } => {
            *sentido = if matches!(c.movimento, Movimento::RotacaoBA) {
                -1
            } else {
                1
            };
            *rpm = (caudal * 10.0 / c.volume_cm3).round() as u32;
        }
        _ => {}
    }
}
