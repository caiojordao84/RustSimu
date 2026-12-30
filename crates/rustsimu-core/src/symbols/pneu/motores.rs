//! O motor de óleo e o do atuador `10509`; os de ar estão em `giratorios`.
//!
//! O giro aparece à esquerda da carcaça e deixa o eixo livre.

use super::TerminalSimbolo;

const OLEO_PARADO: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/desenhos/cilindros-motores/hydraulic_motor_rest.svg"
));
const OLEO_GIRANDO: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/desenhos/cilindros-motores/hydraulic_motor_act.svg"
));

/// O motor de óleo. O desenho a rodar é o de A para B.
pub(super) fn svg_motor(a_rodar: bool) -> (String, Vec<TerminalSimbolo>) {
    let modelo = if a_rodar { OLEO_GIRANDO } else { OLEO_PARADO };
    let bornes = [("A", 0), ("B", 9)].map(|(nome, y)| TerminalSimbolo {
        nome: nome.into(),
        x: 0,
        y,
    });
    (modelo.to_owned(), bornes.to_vec())
}

pub(super) fn hidraulico_inverso() -> Option<String> {
    movimento(OLEO_GIRANDO, true, None)
}

/// O 10509 também mostra a posição da marca, mesmo parado.
pub(super) fn motor_reversivel(pos: f64, sentido: i32) -> Option<String> {
    let modelo = if sentido == 0 {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/desenhos/atuadores-eletrovalvula/reversible_air_motor_rest.svg"
        ))
    } else {
        include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/desenhos/atuadores-eletrovalvula/reversible_air_motor_act.svg"
        ))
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
mod tests;
