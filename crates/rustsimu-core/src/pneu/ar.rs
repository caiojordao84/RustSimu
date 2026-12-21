//! Peças de ar com dados técnicos ou desenho próprios: reguladora de caudal e válvulas 5/3.

use crate::canonical::CanonicalKind;
use crate::dictionary::{CanonicalConcept, SimulationDomain};
use crate::pneu::hidraulica::{tampao, Desenho};
use crate::pneu::symbols::TerminalSimbolo;
use ct_parser::motor::Centro53;

/// Estrangulamento com retenção: regula de 1 para 2 e é livre de 2 para 1.
pub const REGULADORA: &str = "PVS4";
pub const VALVULA_53_FECHADO: &str = "PVWE5";
pub const VALVULA_53_ESCAPE: &str = "PVWE5E";
pub const VALVULA_53_PRESSAO: &str = "PVWE5P";
/// As três válvulas 5/3, pela ordem da biblioteca.
pub const VALVULAS_53: &[&str] = &[VALVULA_53_FECHADO, VALVULA_53_ESCAPE, VALVULA_53_PRESSAO];

/// Abertura com que a reguladora é inserida.
pub const ABERTURA_INICIAL: &str = "50 %";

/// Posição central de uma válvula 5/3; `None` para as outras classes.
pub fn centro_53(classe: &str) -> Option<Centro53> {
    match classe {
        VALVULA_53_FECHADO => Some(Centro53::Fechado),
        VALVULA_53_ESCAPE => Some(Centro53::Escape),
        VALVULA_53_PRESSAO => Some(Centro53::Pressao),
        _ => None,
    }
}

/// Classes criadas pelo RustSimu, que o FluidSIM não conhece.
pub fn classe_propria(classe: &str) -> bool {
    matches!(classe, VALVULA_53_ESCAPE | VALVULA_53_PRESSAO)
}

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    [
        (
            VALVULA_53_ESCAPE,
            "pneu.valve.5_3.solenoid.exhaust",
            "Válvula 5/3 solenoide, centro em escape",
            "5/3 solenoid valve, exhaust centre",
        ),
        (
            VALVULA_53_PRESSAO,
            "pneu.valve.5_3.solenoid.pressure",
            "Válvula 5/3 solenoide, centro sob pressão",
            "5/3 solenoid valve, pressure centre",
        ),
    ]
    .into_iter()
    .map(|(classe, id, pt, en)| CanonicalConcept {
        concept_id: id.into(),
        domain: SimulationDomain::Electropneumatic,
        kind: CanonicalKind::DirectionalValve,
        contact_form: None,
        coil_behavior: None,
        poles: 5,
        default_symbol_id: None,
        variant_symbol_ids: Vec::new(),
        default_tag_prefix: "-V".into(),
        canonical_pins: ["1", "2", "3", "4", "5"].map(String::from).to_vec(),
        name_pt: pt.into(),
        name_en: en.into(),
        cade_tipo: None,
        qet_primary_path: None,
        qet_aliases: Vec::new(),
        fluidsim_class: Some(classe.into()),
        simular: true,
    })
}

/// Percentagem escrita no campo "Valor" da reguladora. Vazio ou ilegível vale a inicial.
pub fn abertura(valor: &str) -> u8 {
    let numero = |v: &str| -> Option<f64> {
        let v = v.trim().trim_end_matches('%').trim().replace(',', ".");
        v.parse().ok()
    };
    let pct = numero(valor)
        .or_else(|| numero(ABERTURA_INICIAL))
        .unwrap_or(100.0);
    pct.round().clamp(1.0, 100.0) as u8
}

/// Símbolo da 5/3. `pos` de `0` a `0,5` leva do centro ao lado `a`, e de `0,5` a `1` ao lado `b`.
pub fn svg_ar(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let centro = centro_53(classe)?;
    let dx = if pos <= 0.5 {
        288.0 * pos
    } else {
        -288.0 * (pos - 0.5)
    };
    let x = -72.0 + dx;
    let (topo, base) = (48.0, 144.0);
    // Colunas 4/5, 1 e 2/3 dentro de cada caixa.
    let coluna = |caixa: f64, k: f64| caixa + 24.0 + 48.0 * k;
    let mut d = Desenho::default();
    for k in [-1.0, 0.0, 1.0] {
        d.caixa(x + 144.0 * k, topo, 144.0, 96.0);
    }

    let a = x - 144.0;
    d.seta((coluna(a, 1.0), base), (coluna(a, 0.0), topo))
        .seta((coluna(a, 2.0), topo), (coluna(a, 2.0), base));
    tampao(&mut d, coluna(a, 0.0), base, -14.0);

    let b = x + 144.0;
    d.seta((coluna(b, 1.0), base), (coluna(b, 2.0), topo))
        .seta((coluna(b, 0.0), topo), (coluna(b, 0.0), base));
    tampao(&mut d, coluna(b, 2.0), base, -14.0);

    match centro {
        Centro53::Fechado => {
            tampao(&mut d, coluna(x, 0.0), topo, 14.0);
            tampao(&mut d, coluna(x, 2.0), topo, 14.0);
            for k in [0.0, 1.0, 2.0] {
                tampao(&mut d, coluna(x, k), base, -14.0);
            }
        }
        Centro53::Escape => {
            d.seta((coluna(x, 0.0), topo), (coluna(x, 0.0), base))
                .seta((coluna(x, 2.0), topo), (coluna(x, 2.0), base));
            tampao(&mut d, coluna(x, 1.0), base, -14.0);
        }
        Centro53::Pressao => {
            d.seta((coluna(x, 1.0), base), (coluna(x, 0.0), topo))
                .seta((coluna(x, 1.0), base), (coluna(x, 2.0), topo));
            tampao(&mut d, coluna(x, 0.0), base, -14.0);
            tampao(&mut d, coluna(x, 2.0), base, -14.0);
        }
    }

    d.solenoide(a - 36.0, 54.0)
        .mola(a - 36.0, 124.0, 36.0)
        .solenoide(b + 144.0, 54.0)
        .mola(b + 144.0, 124.0, 36.0)
        .texto(a - 22.0, 48.0, "a")
        .texto(b + 158.0, 48.0, "b");
    for (nome, mx) in [("4", -1), ("2", 1)] {
        let vx = f64::from(mx) * 48.0;
        d.linha(&[(vx, 0.0), (vx, topo)])
            .texto(vx - 14.0, 12.0, nome)
            .borne(nome, mx, 0);
    }
    for (nome, mx) in [("5", -1), ("1", 0), ("3", 1)] {
        let vx = f64::from(mx) * 48.0;
        d.linha(&[(vx, base), (vx, 192.0)])
            .texto(vx - 14.0, 190.0, nome)
            .borne(nome, mx, 4);
        if nome != "1" {
            d.linha(&[
                (vx - 9.0, 192.0),
                (vx, 206.0),
                (vx + 9.0, 192.0),
                (vx - 9.0, 192.0),
            ]);
        }
    }
    Some(d.fecha())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn abertura_da_reguladora() {
        assert_eq!(abertura("30 %"), 30);
        assert_eq!(abertura("12,6%"), 13);
        assert_eq!(abertura("0"), 1);
        assert_eq!(abertura("250"), 100);
        assert_eq!(abertura(""), 50);
        assert_eq!(abertura("abc"), 50);
    }
}
