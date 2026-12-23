//! As válvulas direcionais que já vêm feitas na biblioteca (`PVW...`, `PSG1`, `HV4...`): cada
//! uma é uma configuração de [`ConfigValvula`] com os bornes onde sempre estiveram.

use crate::pneu::hidraulica as h;
use crate::pneu::symbols::TerminalSimbolo;
use crate::pneu::valvula::{ConfigValvula, Eletro, Lado, Manual, Mecanico, Montagem};

fn manual(m: Manual) -> Lado {
    Lado {
        manual: Some(m),
        ..Lado::default()
    }
}

fn mecanico(m: Mecanico) -> Lado {
    Lado {
        mecanico: Some(m),
        ..Lado::default()
    }
}

fn eletro(e: Eletro) -> Lado {
    Lado {
        eletro: Some(e),
        ..Lado::default()
    }
}

fn mola() -> Lado {
    Lado {
        mola: true,
        ..Lado::default()
    }
}

/// Bornes das vias em unidades de folha, pela ordem em que os projetos os guardam. Os bornes
/// de pilotagem e de contacto vêm a seguir, calculados pela válvula.
type Bornes = &'static [(&'static str, i32, i32)];

const TRES: Bornes = &[("2", 0, 0), ("1", 0, 9), ("3", 3, 9)];
/// O escape não tem borne.
const DUAS: Bornes = &[("2", 0, 0), ("1", 0, 9)];
const CINCO: Bornes = &[
    ("4", -3, 0),
    ("2", 3, 0),
    ("5", -3, 9),
    ("1", 0, 9),
    ("3", 3, 9),
];
/// 5/2 com os escapes sem borne.
const CINCO_SEM_ESCAPES: Bornes = &[("4", 0, 0), ("2", 6, 0), ("1", 3, 9)];
const OLEO: Bornes = &[("A", 0, 0), ("B", 3, 0), ("P", 0, 9), ("T", 3, 9)];

fn configuracao(classe: &str) -> Option<(ConfigValvula, Bornes)> {
    use ConfigValvula as C;
    let com = |base: C, esquerdo: Lado, direito: Lado| C {
        esquerdo,
        direito,
        ..base
    };
    // 3/2 aberta em repouso.
    let aberta = || C {
        casas: vec![vec![(2, 3)], vec![(1, 2)]],
        ..C::predefinida_3_2()
    };
    let centro = |base: C, ligacoes: &[(u8, u8)]| {
        let mut c = base;
        c.casas[1] = ligacoes.to_vec();
        c
    };
    let sol = || eletro(Eletro::Solenoide);
    let pil = || eletro(Eletro::Piloto);
    let (c32, c52, c42) = (C::predefinida_3_2, C::predefinida_5_2, C::predefinida_4_2);
    Some(match classe {
        "PVWM1" | "02390" | "3_2m_nc__man_-_spring" => {
            (com(c32(), manual(Manual::Botao), mola()), TRES)
        }
        "PVWM2" => (com(aberta(), manual(Manual::Botao), mola()), DUAS),
        "PVWM3" => (com(c32(), mecanico(Mecanico::Rolete), mola()), DUAS),
        "PVWM4" => (com(aberta(), mecanico(Mecanico::Rolete), mola()), DUAS),
        "PVWM7" => (com(c32(), mecanico(Mecanico::Apalpador), mola()), DUAS),
        "PSG1" => (com(c32(), mecanico(Mecanico::Rolete), mola()), DUAS),
        "PVWM8" => (
            com(c52(), manual(Manual::AlavancaRetencao), Lado::default()),
            CINCO,
        ),
        "PVWP1" => (com(c32(), pil(), mola()), DUAS),
        "PVWP2" => (com(aberta(), pil(), mola()), DUAS),
        "PVWP3" => (com(c52(), pil(), mola()), CINCO_SEM_ESCAPES),
        "PVWP4" => (com(c52(), pil(), pil()), CINCO_SEM_ESCAPES),
        "PVWE1" => (c32(), DUAS),
        "PVWE2" => (com(aberta(), sol(), mola()), DUAS),
        "PVWE3" => (com(c52(), sol(), sol()), CINCO_SEM_ESCAPES),
        "PVWE4" => (c52(), CINCO),
        // Temporizadores: o piloto enche um depósito por uma reguladora com retenção.
        "PVG2" => (com(c32(), pil(), mola()), DUAS),
        "PVG3" => (com(aberta(), pil(), mola()), DUAS),
        crate::pneu::ar::VALVULA_53_FECHADO => (C::predefinida_5_3(), CINCO),
        crate::pneu::ar::VALVULA_53_ESCAPE => {
            (centro(C::predefinida_5_3(), &[(2, 3), (4, 5)]), CINCO)
        }
        crate::pneu::ar::VALVULA_53_PRESSAO => {
            (centro(C::predefinida_5_3(), &[(1, 2), (1, 4)]), CINCO)
        }
        h::VALVULA_42_SOLENOIDE => (c42(), OLEO),
        h::VALVULA_42_ALAVANCA => (
            com(c42(), manual(Manual::AlavancaRetencao), Lado::default()),
            OLEO,
        ),
        h::VALVULA_43_FECHADO => (C::predefinida_4_3(), OLEO),
        h::VALVULA_43_CIRCULACAO => (centro(C::predefinida_4_3(), &[(1, 3)]), OLEO),
        _ => return None,
    })
}

/// Nomes que os bornes de comando sempre tiveram (o FluidSIM chama `12` ao contacto do rolete
/// mesmo nas válvulas abertas em repouso).
fn comandos(classe: &str) -> [Option<&'static str>; 2] {
    let mut v = [None, None];
    for b in crate::pneu::bornes_v3::valvula_fixa(classe).unwrap_or_default() {
        if b.0.len() == 2 {
            v[usize::from(b.1 > 0)] = Some(b.0);
        }
    }
    v
}

/// Coluna da via mais à esquerda de uma válvula da biblioteca, em unidades de folha.
pub fn primeira_via(classe: &str) -> Option<i32> {
    let (_, vias) = configuracao(classe)?;
    vias.iter().map(|v| v.1).min()
}

/// SVG e bornes de uma válvula da biblioteca.
///
/// Nas de duas posições, `pos` vai de `0` (repouso) a `1` (acionada). Nas de três, `0` a `0,5`
/// leva do centro ao lado `a`, e `0,5` a `1` do centro ao lado `b`.
pub fn svg_valvula_fixa(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let (c, bornes) = configuracao(classe)?;
    let pos = pos.clamp(0.0, 1.0);
    let casa = match (c.casas.len(), pos <= 0.5) {
        (3, true) => 1.0 - 2.0 * pos,
        (3, false) => 1.0 + 2.0 * (pos - 0.5),
        _ => 1.0 - pos,
    };
    let montagem = Montagem {
        dx: f64::from(bornes[0].1) * 8.0,
        // As válvulas de rolete do FluidSIM têm um borne no ponto de contacto.
        contacto: c.esquerdo.mecanico.is_some(),
        comandos: comandos(classe),
        atraso: matches!(classe, "PVG2" | "PVG3"),
        // Os campos de ligação elétrica destas chamam-se "a" e "b".
        letras: c.solenoides().len() == 2,
        bornes: Some(bornes),
    };
    Some(c.desenha(casa, &montagem))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_bornes_tem_os_nomes_de_sempre_e_nao_andam() {
        let mut vistas = 0;
        for c in ct_parser::dicionario::catalogo() {
            let Some((_, vias)) = configuracao(c.classe) else {
                continue;
            };
            vistas += 1;
            let antigos = crate::pneu::bornes_v3::valvula_fixa(c.classe).unwrap();
            let (_, base) = svg_valvula_fixa(c.classe, 0.0).unwrap();
            let nomes: Vec<&str> = base.iter().map(|b| b.nome.as_str()).collect();
            let nomes_antigos: Vec<&str> = antigos.iter().map(|b| b.0).collect();
            assert_eq!(nomes, nomes_antigos, "{}", c.classe);
            for (b, v) in base.iter().zip(vias.iter()) {
                assert_eq!((b.x, b.y), (v.1, v.2), "{} via {}", c.classe, v.0);
            }
            for b in &base {
                assert_eq!((b.x % 3, b.y % 3), (0, 0), "{} borne {}", c.classe, b.nome);
            }
            for pos in [0.25, 0.5, 0.75, 1.0] {
                let (svg, bornes) = svg_valvula_fixa(c.classe, pos).unwrap();
                assert_eq!(bornes, base, "{} em {pos}", c.classe);
                crate::svg_symbol::parse_svg_content(&svg).expect(c.classe);
            }
        }
        assert!(vistas >= 15, "só {vistas} válvulas do catálogo");
    }
}
