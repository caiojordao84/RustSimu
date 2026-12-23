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
            // Os atuadores com eletroválvula geram o desenho em código, pela posição.
            let svg = std::fs::read_to_string(f)
                .ok()
                .or_else(|| cade_simu_rs::pneu::atuadores::svg_da_chave(f))
                .unwrap_or_default();
            let t = terminals(&svg);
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

/// Textos de um SVG, com os de `<tspan>`.
fn textos_svg(svg: &str) -> Vec<String> {
    svg.split("<text")
        .skip(1)
        .filter_map(|t| t.split("</text>").next())
        .map(|t| {
            // Tira as etiquetas internas (`<tspan ...>`) e fica com o conteúdo.
            let mut fora = String::new();
            let mut dentro = false;
            for c in t.chars().skip_while(|&c| c != '>').skip(1) {
                match c {
                    '<' => dentro = true,
                    '>' => dentro = false,
                    _ if !dentro => fora.push(c),
                    _ => {}
                }
            }
            fora.trim().to_string()
        })
        .filter(|t| !t.is_empty())
        .collect()
}

/// Regra de comando e potência: o nome de cada borne vem das propriedades da peça (o utilizador
/// pode mudá-lo) e a folha escreve-o em `label_pos`. Um desenho que o escreve à mão fica com o
/// nome antigo quando se edita a peça, e o nome aparece duas vezes.
#[test]
fn nenhum_desenho_escreve_o_nome_de_um_borne() {
    // Textos do símbolo que coincidem com o nome de um borne por acaso.
    const SIMBOLO: &[(i32, &str)] = &[(1004, "M")];
    let norm = |s: &str| s.replace('−', "-").trim().to_string();
    let mut fixos = Vec::new();
    for s in symbol_catalog().iter() {
        let pinos: Vec<String> = s
            .pins
            .iter()
            .map(|p| norm(p.default_label))
            .filter(|l| !l.is_empty())
            .collect();
        let mut textos: Vec<String> = s
            .idle_cmds
            .iter()
            .chain(s.active_cmds.iter())
            .filter_map(|c| c.strip_prefix("TEXT,"))
            .filter_map(|t| t.splitn(3, ',').nth(2))
            .map(str::to_string)
            .collect();
        if let Some((repouso, ativo)) = s.svg_paths() {
            for f in [repouso, ativo] {
                let svg = std::fs::read_to_string(f)
                    .ok()
                    .or_else(|| cade_simu_rs::pneu::atuadores::svg_da_chave(f))
                    .unwrap_or_default();
                textos.extend(textos_svg(&svg));
            }
        }
        for t in textos {
            let palavras: Vec<String> = t.split_whitespace().map(norm).collect();
            let so_bornes = !palavras.is_empty() && palavras.iter().all(|w| pinos.contains(w));
            if so_bornes && !SIMBOLO.contains(&(s.tipo, t.trim())) {
                fixos.push(format!("{} \"{t}\"", s.tipo));
            }
        }
    }
    fixos.dedup();
    assert!(
        fixos.is_empty(),
        "desenhos com o nome de um borne escrito à mão (deve vir das propriedades): {fixos:?}"
    );
}

/// Regra de ar e óleo, sem exceções num programa de ensino: uma peça que trabalha com ar ou óleo
/// mostra todas as vias, no estilo das válvulas. Os atuadores com eletroválvula embutida têm a
/// alimentação 1 e os escapes como bornes, por baixo do corpo, além dos bornes dos solenoides; as
/// peças da paleta de fluidos têm cada via como borne ou, nos escapes livres, com o número.
#[test]
fn todas_as_pecas_de_ar_e_oleo_mostram_as_vias() {
    use cade_simu_rs::pneu::{atuadores, palette, svg_v1_classe};
    use cade_simu_rs::symbols::SymbolCategory;

    let mut sem_vias = Vec::new();
    for s in symbol_catalog().iter() {
        if s.category != SymbolCategory::PneumaticActuators || s.tipo == 10550 {
            continue;
        }
        let (Some(eletricos), vias) =
            (atuadores::bornes_eletricos(s.tipo), atuadores::vias(s.tipo))
        else {
            sem_vias.push(format!("{}: sem bornes declarados", s.tipo));
            continue;
        };
        let nomes: Vec<&str> = s.pins[eletricos..]
            .iter()
            .map(|p| p.default_label)
            .collect();
        let esperados: Vec<&str> = vias.iter().map(|v| v.0).collect();
        if vias.first().map(|v| v.0) != Some("1") || nomes != esperados {
            sem_vias.push(format!("{}: vias {nomes:?}", s.tipo));
        }
        // Nos dois estados, cada via é um borne do desenho, por baixo dos solenoides.
        let Some((repouso, ativo)) = s.svg_paths() else {
            sem_vias.push(format!("{}: sem desenho", s.tipo));
            continue;
        };
        for f in [repouso, ativo] {
            let lido = get_parsed_svg(f).map(|p| p.terminals()).unwrap_or_default();
            for p in &s.pins[eletricos..] {
                let (x, y) = (p.conn_pos.0 as f32, p.conn_pos.1 as f32);
                if !lido
                    .iter()
                    .any(|q| (q.0 - x).abs() < 0.1 && (q.1 - y).abs() < 0.1)
                {
                    sem_vias.push(format!("{} {f}: via {} sem borne", s.tipo, p.default_label));
                }
            }
            let topo_eletrico = s.pins[..eletricos].iter().map(|p| p.conn_pos.1).max();
            let fundo_vias = s.pins[eletricos..].iter().map(|p| p.conn_pos.1).min();
            if topo_eletrico >= fundo_vias {
                sem_vias.push(format!("{}: vias por cima dos solenoides", s.tipo));
            }
        }
    }

    // Paleta de fluidos: as vias de uma só letra ou algarismo (1..5, A, B, P, T, S) do conceito.
    palette::ensure_svg_registrados();
    for e in palette::entradas_v1() {
        let Some((svg, bornes)) = svg_v1_classe(e.classe, false) else {
            sem_vias.push(format!("{}: sem desenho", e.classe));
            continue;
        };
        let textos = textos_svg(&svg);
        for via in e.pins.iter().filter(|p| p.chars().count() == 1) {
            let borne = bornes.iter().any(|b| &b.nome == via);
            // Um escape livre não tem borne, mas tem o número junto ao triângulo.
            let escape = textos.iter().any(|t| t == via);
            if !borne && !escape {
                sem_vias.push(format!("{}: via {via} não desenhada", e.classe));
            }
        }
    }
    assert!(
        sem_vias.is_empty(),
        "peças de ar ou óleo sem as vias desenhadas (regra do AGENTS.md): {sem_vias:?}"
    );
}
