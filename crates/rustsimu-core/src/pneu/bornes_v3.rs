//! Onde as válvulas de ar e de óleo tinham os bornes até à versão 3 da grelha: as direcionais
//! com casas de 96 px de altura e vias a 48 px umas das outras, as outras com o desenho do
//! FluidSIM. Serve só para religar os tubos dos projetos gravados nessa altura (`grid_migration`).

use crate::pneu::hidraulica as h;
use crate::pneu::valvula::{ConfigValvula, LadoId};

/// Bornes em unidades de folha.
type Bornes = &'static [(&'static str, i32, i32)];

const TRES: Bornes = &[("2", 0, 0), ("1", 0, 24), ("3", 6, 24)];
const DUAS: Bornes = &[("2", 0, 0), ("1", 0, 24)];
const DUAS_ROLETE: Bornes = &[("2", 0, 0), ("1", 0, 24), ("12", -24, 12)];
const DUAS_PILOTO: Bornes = &[("2", 0, 0), ("1", 0, 24), ("12", -30, 12)];
const CINCO: Bornes = &[
    ("4", -6, 0),
    ("2", 6, 0),
    ("5", -6, 24),
    ("1", 0, 24),
    ("3", 6, 24),
];
const ESTREITA: Bornes = &[("4", 0, 0), ("2", 6, 0), ("1", 6, 24)];
const ESTREITA_PILOTO: Bornes = &[("4", 0, 0), ("2", 6, 0), ("1", 6, 24), ("14", -30, 12)];
const ESTREITA_PILOTOS: Bornes = &[
    ("4", 0, 0),
    ("2", 6, 0),
    ("1", 6, 24),
    ("14", -30, 12),
    ("12", 24, 12),
];
const OLEO: Bornes = &[("A", 0, 0), ("B", 6, 0), ("P", 0, 24), ("T", 6, 24)];
const TEMPORIZADOR: Bornes = &[("2", 0, 0), ("1", 0, 42), ("12", -78, 24)];

/// Bornes antigos de uma válvula da biblioteca.
pub fn valvula_fixa(classe: &str) -> Option<Bornes> {
    use crate::pneu::ar;
    Some(match classe {
        "PVWM1" | "02390" | "3_2m_nc__man_-_spring" => TRES,
        "PVWM2" | "PVWE1" | "PVWE2" => DUAS,
        "PVWM3" | "PVWM4" | "PVWM7" => DUAS_ROLETE,
        "PSG1" | "PVWP1" | "PVWP2" => DUAS_PILOTO,
        "PVWM8" | "PVWE4" => CINCO,
        ar::VALVULA_53_FECHADO | ar::VALVULA_53_ESCAPE | ar::VALVULA_53_PRESSAO => CINCO,
        "PVWP3" => ESTREITA_PILOTO,
        "PVWP4" => ESTREITA_PILOTOS,
        "PVWE3" => ESTREITA,
        "PVG2" | "PVG3" => TEMPORIZADOR,
        ar::REGULADORA => &[("1", 0, 0), ("2", 36, 0)],
        "PVS1" => &[("1", 0, 0), ("2", 36, 0), ("3", 18, -12)],
        "PVS3" => &[("1", 0, 0), ("2", 42, 0), ("3", 24, -12)],
        "PVS2" => &[("1", 0, 0), ("2", 18, -12)],
        "PVP1" => &[("1", 0, 0), ("2", -6, 36)],
        "PRV" => &[("1", 0, 0), ("2", 78, -6)],
        "PAV1" => &[("1", 0, 0), ("2", 12, 12)],
        "PAR2" => &[("1", 0, 0), ("2", 0, 24)],
        "HMOTO" => &[("A", 0, 0), ("B", 0, 24)],
        "HCILD" => &[("A", 0, 0), ("B", 18, 0)],
        h::VALVULA_42_SOLENOIDE
        | h::VALVULA_42_ALAVANCA
        | h::VALVULA_43_FECHADO
        | h::VALVULA_43_CIRCULACAO => OLEO,
        _ => return None,
    })
}

/// Primeira posição da grelha de 24 px para fora (`s` = -1 à esquerda, 1 à direita).
fn grelha_fora(x: f64, s: f64) -> f64 {
    if s < 0.0 {
        (x / 24.0).floor() * 24.0
    } else {
        (x / 24.0).ceil() * 24.0
    }
}

/// Bornes antigos de uma válvula configurável (`VALV:`), em unidades de folha.
pub fn valvula_configuravel(c: &ConfigValvula) -> Vec<(String, i32, i32)> {
    let u = |px: f64| (px / 8.0).round() as i32;
    let (cols, disp) = c.disposicao();
    let mut v: Vec<(String, i32, i32)> = disp
        .iter()
        .map(|&(num, topo, col)| (c.nome_via(num), 6 * col as i32, if topo { 0 } else { 24 }))
        .collect();
    let largura = 48.0 * cols as f64;
    let ultima = (c.casas.len() - 1) as f64;
    for (l, lado, s, x_extremo) in [
        (
            LadoId::Esquerdo,
            &c.esquerdo,
            -1.0,
            -24.0 - largura * ultima,
        ),
        (
            LadoId::Direito,
            &c.direito,
            1.0,
            -24.0 + largura * ultima + largura,
        ),
    ] {
        if lado.mola_pneumatica && lado.mola_pneumatica_externa {
            let reserva = if lado.mola { 72.0 } else { 36.0 };
            let px = grelha_fora(x_extremo + s * (reserva + 24.0), s);
            v.push((c.via_mola_pneumatica(l).to_string(), u(px), 21));
        }
        if lado.pilotada && lado.pilotada_externa {
            let px = grelha_fora(x_extremo + s * 12.0, s);
            v.push((c.via_alimentacao(l).to_string(), u(px), 3));
        }
        if lado.piloto() {
            let mut reserva = 36.0;
            if lado.pilotada {
                reserva += 24.0;
            }
            for tem in [
                lado.solenoide(),
                lado.manual.is_some(),
                lado.mecanico.is_some(),
            ] {
                if tem {
                    reserva += 36.0;
                }
            }
            let px = grelha_fora(x_extremo + s * (reserva + 24.0), s);
            v.push((c.via_piloto(l), u(px), 9));
        }
    }
    v
}

/// Posição antiga de cada borne de uma peça, pelo nome, se a peça é uma válvula direcional.
pub fn bornes(classe: &str) -> Option<Vec<(String, i32, i32)>> {
    if let Some(t) = valvula_fixa(classe) {
        return Some(t.iter().map(|&(n, x, y)| (n.to_string(), x, y)).collect());
    }
    let codigo = classe.strip_prefix(crate::pneu::valvula::PREFIXO)?;
    let c = ConfigValvula::de_codigo(&format!("{}{codigo}", crate::pneu::valvula::PREFIXO))?;
    Some(valvula_configuravel(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todas_as_valvulas_da_biblioteca_tem_os_bornes_antigos() {
        for c in ct_parser::dicionario::catalogo() {
            if crate::pneu::valvulas_fixas::svg_valvula_fixa(c.classe, 0.0).is_some() {
                assert!(valvula_fixa(c.classe).is_some(), "{}", c.classe);
            }
        }
        let c = ConfigValvula::predefinida_5_2();
        let v = bornes(&c.codigo()).unwrap();
        assert_eq!(v[0], ("4".to_string(), 0, 0));
        assert_eq!(v[1], ("2".to_string(), 12, 0));
        assert_eq!(v[3], ("1".to_string(), 6, 24));
    }
}
