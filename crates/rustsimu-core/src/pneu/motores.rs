//! Motores de ar e de óleo. O giro aparece à esquerda da carcaça e deixa o eixo livre.

use super::{hidraulica, TerminalSimbolo};

const AR_PARADO: &str =
    include_str!("../../../../Docs/Estilo-Valvulas-SVG/cilindros-motores/air_motor_rest.svg");
const AR_GIRANDO: &str =
    include_str!("../../../../Docs/Estilo-Valvulas-SVG/cilindros-motores/air_motor_act.svg");
const OLEO_PARADO: &str =
    include_str!("../../../../Docs/Estilo-Valvulas-SVG/cilindros-motores/hydraulic_motor_rest.svg");
const OLEO_GIRANDO: &str =
    include_str!("../../../../Docs/Estilo-Valvulas-SVG/cilindros-motores/hydraulic_motor_act.svg");

/// O PAR2 indica apenas se há giro. No HMOTO o desenho ativo padrão é A → B.
pub fn svg_motor(classe: &str, a_rodar: bool) -> Option<(String, Vec<TerminalSimbolo>)> {
    let (modelo, vias) = match classe {
        "PAR2" => (if a_rodar { AR_GIRANDO } else { AR_PARADO }, ["1", "2"]),
        hidraulica::MOTOR => (if a_rodar { OLEO_GIRANDO } else { OLEO_PARADO }, ["A", "B"]),
        _ => return None,
    };
    let bornes = vias
        .into_iter()
        .zip([0, 9])
        .map(|(nome, y)| TerminalSimbolo {
            nome: nome.into(),
            x: 0,
            y,
        })
        .collect();
    Some((modelo.to_owned(), bornes))
}

pub(super) fn hidraulico_inverso() -> Option<String> {
    movimento(OLEO_GIRANDO, true, None)
}

/// O 10509 também mostra a posição da marca, mesmo parado.
pub(super) fn motor_reversivel(pos: f64, sentido: i32) -> Option<String> {
    let modelo = if sentido == 0 {
        include_str!("../../../../Docs/Estilo-Valvulas-SVG/atuadores-eletrovalvula/reversible_air_motor_rest.svg")
    } else {
        include_str!("../../../../Docs/Estilo-Valvulas-SVG/atuadores-eletrovalvula/reversible_air_motor_act.svg")
    };
    let (sen, cos) = (pos * std::f64::consts::TAU).sin_cos();
    movimento(
        modelo,
        sentido < 0,
        Some((72.0 + 9.0 * cos, 16.0 + 9.0 * sen)),
    )
}

/// O leitor da folha precisa das coordenadas finais, sem transformações de grupo.
/// O arco e a ponta têm as coordenadas do giro oposto em `data-reverse`.
fn movimento(modelo: &str, inverso: bool, marca: Option<(f64, f64)>) -> Option<String> {
    let doc = roxmltree::Document::parse(modelo).ok()?;
    let mut svg = modelo.to_owned();
    // De trás para a frente para preservar as posições dos atributos no XML.
    for node in doc.descendants().rev() {
        if node.attribute("id") == Some("Mark_Dot_1") {
            let (x, y) = marca?;
            for attr in node.attributes().rev() {
                let v = match attr.name() {
                    "cx" => x,
                    "cy" => y,
                    _ => continue,
                };
                svg.replace_range(attr.range_value(), &format!("{v:.2}"));
            }
        } else if inverso {
            if let Some(coordenadas) = node.attribute("data-reverse") {
                let attr = node
                    .attribute_node("d")
                    .or_else(|| node.attribute_node("points"))?;
                svg.replace_range(attr.range_value(), coordenadas);
            }
        }
    }
    Some(svg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pneu::{palette, symbols::chave_ativa};
    use crate::svg_symbol::{get_parsed_svg, SvgFill, SvgShape};

    #[test]
    fn giro_fica_fora_da_carcaca_e_preserva_os_bornes() {
        palette::ensure_svg_registrados();
        for (classe, vias, tinta) in [
            ("PAR2", ["1", "2"], SvgFill::None),
            (hidraulica::MOTOR, ["A", "B"], SvgFill::Solid),
        ] {
            let repouso = get_parsed_svg(classe).unwrap();
            for sentido in [0, 1, -1] {
                let chave = if sentido == 0 {
                    classe.to_owned()
                } else {
                    chave_ativa(classe, sentido)
                };
                let svg = get_parsed_svg(&chave).unwrap();
                assert_eq!(svg.view_box, repouso.view_box);
                assert_eq!(svg.terminals(), [(0.0, 0.0), (0.0, 9.0)]);
                let mut nomes = Vec::new();
                let mut arcos = 0;
                let mut triangulos = 0;
                let mut ponta = None;
                for forma in &svg.shapes {
                    match forma {
                        SvgShape::Text { text, .. } => nomes.push(text.as_str()),
                        SvgShape::Polyline { points } => {
                            assert!(points
                                .iter()
                                .all(|&(x, y)| x < 0.0 && x.hypot(y - 36.0) > 24.0));
                            arcos += 1;
                        }
                        SvgShape::Polygon { points, fill } if points[0].0 < -10.0 => {
                            assert_eq!(*fill, SvgFill::Solid);
                            ponta = Some(if points[0].1 < 36.0 { 1 } else { -1 });
                        }
                        SvgShape::Polygon { fill, .. } => {
                            assert_eq!(*fill, tinta);
                            triangulos += 1;
                        }
                        _ => {}
                    }
                }
                assert_eq!(nomes, vias);
                assert_eq!(triangulos, 2);
                let oleo = classe == hidraulica::MOTOR;
                assert_eq!(
                    arcos,
                    if sentido == 0 {
                        0
                    } else if oleo {
                        1
                    } else {
                        2
                    }
                );
                assert_eq!(ponta, (oleo && sentido != 0).then_some(sentido));
            }
        }
    }
}
