//! Padrão dos desenhos SVG das peças elétricas (skill `simbolos-rustsimu`).
//!
//! No padrão, a origem do SVG é a âncora da peça e cada borne está em `conn_pos × 8` px.
//! Um desenho fora disto é esticado pelo programa até aos bornes, e fica deformado.

use cade_simu_rs::svg_symbol::get_parsed_svg;
use cade_simu_rs::symbols::symbol_catalog;

fn terminals(svg: &str) -> Vec<(f32, f32)> {
    svg.split("<circle")
        .skip(1)
        .filter(|c| c.contains("qet-terminal"))
        .map(|c| {
            let attr = |k: &str| -> f32 {
                c.split(&format!("{k}=\""))
                    .nth(1)
                    .and_then(|v| v.split('"').next())
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(f32::NAN)
            };
            (attr("cx"), attr("cy"))
        })
        .collect()
}

#[test]
fn bornes_do_desenho_onde_a_peca_os_tem() {
    let mut fora = Vec::new();
    for s in symbol_catalog().iter() {
        let Some((idle, active)) = s.svg_paths() else {
            continue;
        };
        let pins: Vec<(f32, f32)> = s
            .pins
            .iter()
            .map(|p| (p.conn_pos.0 as f32 * 8.0, p.conn_pos.1 as f32 * 8.0))
            .collect();
        // No ficheiro e também depois de lido pelo programa (que é o que a folha desenha).
        let ok = [idle, active].iter().all(|f| {
            let t = terminals(&std::fs::read_to_string(f).unwrap_or_default());
            let lido = get_parsed_svg(f).map(|s| s.terminals()).unwrap_or_default();
            pins.iter().all(|p| {
                t.iter()
                    .any(|q| (q.0 - p.0).abs() < 0.6 && (q.1 - p.1).abs() < 0.6)
                    && lido
                        .iter()
                        .any(|q| (q.0 * 8.0 - p.0).abs() < 0.6 && (q.1 * 8.0 - p.1).abs() < 0.6)
            })
        });
        if !ok {
            fora.push(s.tipo);
        }
    }
    assert!(
        fora.is_empty(),
        "desenhos com os bornes fora de conn_pos × 8 (corrige com a skill simbolos-rustsimu): {fora:?}"
    );
}

#[test]
fn cada_peca_tem_o_seu_desenho() {
    // Dois tipos com o mesmo ficheiro desenham-se iguais: foi assim que o disjuntor 3P
    // apareceu como guardamotor.
    let mut vistos = std::collections::HashMap::new();
    let mut repetidos = Vec::new();
    for s in symbol_catalog().iter() {
        if let Some((idle, _)) = s.svg_paths() {
            if let Some(outro) = vistos.insert(idle, s.tipo) {
                repetidos.push((outro, s.tipo, idle));
            }
        }
    }
    assert!(repetidos.is_empty(), "ficheiro partilhado: {repetidos:?}");
}

#[test]
fn bornes_na_grelha() {
    for s in symbol_catalog().iter() {
        for p in &s.pins {
            assert!(
                p.conn_pos.0 % 3 == 0 && p.conn_pos.1 % 3 == 0,
                "{} {}: borne {} fora da grelha {:?}",
                s.tipo,
                s.name,
                p.default_label,
                p.conn_pos
            );
        }
    }
}
