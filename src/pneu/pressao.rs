//! Cor e leitura de um tubo durante a simulação, a partir da pressão do seu troço.
//!
//! A cor é uma escala contínua: quanto mais pressão, mais escura e mais grossa a linha. O ar vai
//! do azul claro ao azul-escuro até 10 bar; o óleo, do laranja ao vermelho-escuro até 250 bar
//! (ISO 1219: pressão de óleo a vermelho). O escape e o vácuo têm cor própria, e um tubo ligado a
//! peças de ar e de óleo ao mesmo tempo fica com a cor de erro.

use crate::pneu::NoFluido;

/// Pressão de ar a que a escala chega ao fim (10 bar).
pub const FUNDO_AR_KPA: u32 = 1_000;
/// Pressão de óleo a que a escala chega ao fim (250 bar).
pub const FUNDO_OLEO_KPA: u32 = 25_000;

/// O que a simulação sabe de um tubo.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LeituraTubo {
    pub oleo: bool,
    pub estado: NoFluido,
    pub kpa: u32,
    pub vacuo: bool,
    pub misturado: bool,
}

/// Como pintar o tubo.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Pintura {
    /// Ar e óleo no mesmo troço.
    Erro,
    /// Cor RGB (0 a 1) e largura em px.
    Cor([f32; 3], f32),
    /// Sem pressão: a cor normal do tubo.
    Normal,
}

const VACUO: [f32; 3] = [0.49, 0.23, 0.93];
const ESCAPE_AR: [f32; 3] = [0.13, 0.76, 0.90];
const ESCAPE_OLEO: [f32; 3] = [0.16, 0.42, 0.78];
const AR: ([f32; 3], [f32; 3]) = ([0.49, 0.77, 0.98], [0.04, 0.18, 0.54]);
const OLEO: ([f32; 3], [f32; 3]) = ([0.96, 0.62, 0.45], [0.64, 0.07, 0.04]);

/// Posição na escala, de `0` a `1`. Mesmo uma pressão baixa se distingue de "sem pressão".
pub fn fracao(oleo: bool, kpa: u32) -> f32 {
    let fundo = if oleo { FUNDO_OLEO_KPA } else { FUNDO_AR_KPA };
    (0.15 + 0.85 * kpa as f32 / fundo as f32).clamp(0.15, 1.0)
}

pub fn pintura(l: LeituraTubo) -> Pintura {
    if l.misturado {
        return Pintura::Erro;
    }
    if l.vacuo {
        return Pintura::Cor(VACUO, 2.4);
    }
    match l.estado {
        NoFluido::Suprimento => {
            let t = fracao(l.oleo, l.kpa);
            let (claro, escuro) = if l.oleo { OLEO } else { AR };
            let c = [0, 1, 2].map(|i| claro[i] + (escuro[i] - claro[i]) * t);
            Pintura::Cor(c, 1.8 + 1.4 * t)
        }
        NoFluido::Escape if l.oleo => Pintura::Cor(ESCAPE_OLEO, 2.0),
        NoFluido::Escape => Pintura::Cor(ESCAPE_AR, 2.0),
        NoFluido::SemPressao => Pintura::Normal,
    }
}

/// Cor em `#rrggbb`, para as exportações.
pub fn hex(c: [f32; 3]) -> String {
    let [r, g, b] = c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    format!("#{r:02x}{g:02x}{b:02x}")
}

/// Leitura mostrada ao passar o rato pelo tubo.
pub fn texto(l: LeituraTubo) -> String {
    if l.misturado {
        return "Ar e óleo no mesmo tubo".into();
    }
    if l.vacuo {
        return "Vácuo".into();
    }
    match l.estado {
        NoFluido::Suprimento => {
            let bar = l.kpa as f64 / 100.0;
            let casas = if bar < 10.0 { 1 } else { 0 };
            format!("{} bar", format!("{bar:.casas$}").replace('.', ","))
        }
        NoFluido::Escape => "Escape, 0 bar".into(),
        NoFluido::SemPressao => "Sem pressão".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ar(kpa: u32) -> LeituraTubo {
        LeituraTubo {
            oleo: false,
            estado: NoFluido::Suprimento,
            kpa,
            vacuo: false,
            misturado: false,
        }
    }

    #[test]
    fn mais_pressao_mais_escuro_e_mais_grosso() {
        let (Pintura::Cor(baixa, w1), Pintura::Cor(alta, w2)) =
            (pintura(ar(200)), pintura(ar(600)))
        else {
            panic!("o ar com pressão tem cor");
        };
        assert!(alta.iter().sum::<f32>() < baixa.iter().sum::<f32>());
        assert!(w2 > w1);
    }

    #[test]
    fn leitura_em_bar() {
        assert_eq!(texto(ar(600)), "6,0 bar");
        assert_eq!(texto(ar(1_500)), "15 bar");
        let vacuo = LeituraTubo {
            vacuo: true,
            ..ar(0)
        };
        assert_eq!(texto(vacuo), "Vácuo");
        assert_eq!(pintura(vacuo), Pintura::Cor(VACUO, 2.4));
        let erro = LeituraTubo {
            misturado: true,
            ..ar(600)
        };
        assert_eq!(pintura(erro), Pintura::Erro);
    }
}
