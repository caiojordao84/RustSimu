//! Padrão dos desenhos SVG das peças elétricas (skill `simbolos-rustsimu`).
//!
//! No padrão, a origem do SVG é a âncora da peça e cada borne está em `conn_pos × 8` px.
//! Um desenho fora disto é esticado pelo programa até aos bornes, e fica deformado.

use crate::comum::sem_moldura;
use rustsimu_core::model::{SchematicDocument, SchematicItem, SUB_GRID_UNITS};
use rustsimu_core::symbols::svg_symbol::get_parsed_svg;
use rustsimu_core::symbols::{fine_line, generate_svg_from_cmds, symbol_catalog};

/// O texto do desenho `f`: o ficheiro em `simbolos/` ou em `desenhos/` ou, nos atuadores com
/// eletroválvula, o que o código gera para a posição.
fn desenho(f: &str) -> String {
    let nucleo = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    [nucleo.join("../..").join(f), nucleo.join(f)]
        .iter()
        .find_map(|p| std::fs::read_to_string(p).ok())
        .or_else(|| rustsimu_core::symbols::pneu::atuadores::svg_da_chave(f))
        .unwrap_or_else(|| panic!("{f}: sem desenho"))
}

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
            let svg = desenho(f);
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

/// A folha põe os textos de um desenho a partir do `x`: um que conte com o meio da palavra
/// (`text-anchor`) fica bem no navegador e descentrado no programa.
#[test]
fn os_textos_dos_desenhos_comecam_no_x() {
    for s in symbol_catalog().iter() {
        let Some((idle, active)) = s.svg_paths() else {
            continue;
        };
        for file in [idle, active] {
            assert!(!desenho(file).contains("text-anchor"), "{} {file}", s.tipo);
        }
    }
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
                let svg = desenho(f);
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
    use rustsimu_core::model::symbol::SymbolCategory;
    use rustsimu_core::symbols::pneu::{atuadores, palette, svg_v1_classe};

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

#[test]
fn desenhos_gerados_seguem_o_padrao_de_48_px() {
    let catalog = symbol_catalog();
    let sub = SUB_GRID_UNITS as i32;

    for sym in catalog {
        for (idx, pin) in sym.pins.iter().enumerate() {
            assert_eq!(
                pin.conn_pos.0 % sub,
                0,
                "Pino {} de tipo {} ({}) fora da sub-grade X: {:?}",
                idx,
                sym.tipo,
                sym.name,
                pin.conn_pos
            );
            assert_eq!(
                pin.conn_pos.1 % sub,
                0,
                "Pino {} de tipo {} ({}) fora da sub-grade Y: {:?}",
                idx,
                sym.tipo,
                sym.name,
                pin.conn_pos
            );
        }

        let idle_svg = generate_svg_from_cmds(
            sym.name,
            sym.idle_cmds,
            &sym.pins,
            sym.bounds,
            "#111827",
            false,
        );
        assert!(
            idle_svg.contains("data-standard=\"48px\""),
            "Símbolo tipo {} sem data-standard=\"48px\"",
            sym.tipo
        );
        assert!(idle_svg.contains("data-generator=\"cade2svg\""));
        if !sym.pins.is_empty() {
            assert!(
                idle_svg.contains("class=\"qet-terminal\""),
                "Símbolo {} com pinos sem qet-terminal",
                sym.tipo
            );
            assert!(idle_svg.contains("r=\"4.0\""));
        }
    }
}

#[test]
fn as_247_pecas_tem_desenho_com_o_traco_da_proposta() {
    let pecas: Vec<_> = symbol_catalog()
        .iter()
        .filter(|s| fine_line(s.tipo))
        .collect();
    assert_eq!(pecas.len(), 247);
    for s in pecas {
        let (idle, act) = s
            .svg_paths()
            .unwrap_or_else(|| panic!("{} sem SVG", s.tipo));
        for f in [idle, act] {
            let svg = get_parsed_svg(f).unwrap_or_else(|| panic!("{f}"));
            assert_eq!(svg.pens.len(), svg.shapes.len(), "{f}: traço por forma");
            // Os bornes estão pela ordem dos pinos da peça.
            let pins: Vec<(f32, f32)> = s
                .pins
                .iter()
                .map(|p| (p.conn_pos.0 as f32, p.conn_pos.1 as f32))
                .collect();
            assert_eq!(svg.terminals(), pins, "{f}");
        }
        // Só as alimentações, os transístores (mudam de cor), as resistências, os aparelhos só com visor, o autotransformador, o encravamento e os
        // bornes têm o mesmo desenho nos dois estados.
        if !matches!(s.tipo, 1050..=1052 | 1080..=1085 | 1091..=1097 | 1099..=1101 | 1103..=1108 | 1110..=1112 | 1114..=1117 | 1018 | 1119 | 1120 | 2009 | 3000..=3015 | 3017..=3022 | 3024..=3029 | 3031..=3037 | 4011..=4017)
        {
            assert_ne!(idle, act, "{}", s.tipo);
        }
    }
}

#[test]
fn todas_as_pecas_da_biblioteca_se_desenham() {
    let mut doc = SchematicDocument::default();
    let mut names = Vec::new();
    for s in rustsimu_core::symbols::symbol_catalog().iter() {
        let id = doc.next_id();
        doc.items.push(s.instantiate(id, 300, 300, 0));
        names.push((id, format!("{} {}", s.tipo, s.name)));
    }
    rustsimu_core::symbols::pneu::palette::ensure_svg_registrados();
    let dict = rustsimu_core::symbols::dictionary::global_concept_dictionary();
    for e in rustsimu_core::symbols::pneu::palette::entradas_v1() {
        // As válvulas configuráveis não têm conceito: os bornes vêm da entrada.
        let c = dict.get_by_fluidsim_class(e.classe);
        let cade_tipo = c.and_then(|c| c.cade_tipo);
        let id = doc.next_id();
        let mut it = SchematicItem::new_wire(id, cade_tipo.unwrap_or(20000), 300, 300, 300, 300);
        let pins = c.map_or(&e.pins, |c| &c.canonical_pins);
        for (i, p) in pins.iter().take(7).enumerate() {
            it.pins[i] = p.clone();
        }
        if cade_tipo.is_none() {
            it.symbol_id = Some(e.classe.to_string());
            it.qet_type = Some(e.classe.to_string());
        }
        it.symbol_state = Some('0');
        doc.items.push(it);
        names.push((id, e.classe.to_string()));
    }
    let mut missing = Vec::new();
    for (id, name) in &names {
        let svg = rustsimu_core::export::export_to_svg(&doc, Some(&[*id]), sem_moldura());
        // O fundo é sempre um <rect>; uma peça desenhada tem mais traços. O "?" é a
        // marca de peça sem desenho.
        let strokes = [
            "<line",
            "<path",
            "<polyline",
            "<polygon",
            "<circle",
            "<ellipse",
        ]
        .iter()
        .map(|t| svg.matches(t).count())
        .sum::<usize>()
            + svg.matches("<rect").count().saturating_sub(1);
        if strokes == 0 || svg.contains(">?<") {
            missing.push(name.clone());
        }
    }
    assert!(missing.is_empty(), "sem desenho: {missing:?}");
}

#[test]
fn os_encaixes_do_veio_estao_onde_o_desenho_os_mostra() {
    use rustsimu_core::symbols::shaft_ports;
    let mut machines = 0;
    for s in symbol_catalog() {
        let ports = shaft_ports(&s.instantiate(1, 0, 0, 0));
        let Some((idle, act)) = s.svg_paths() else {
            assert!(ports.is_empty(), "{}", s.tipo);
            continue;
        };
        machines += usize::from(!ports.is_empty());
        for file in [idle, act] {
            let text = desenho(file);
            let drawn: Vec<(i32, i32)> = (text.split("<circle").skip(1))
                .filter(|c| c.contains("class=\"eixo\""))
                .map(|c| {
                    let at = |name: &str| {
                        let value = c.split(name).nth(1).unwrap().split('"').next().unwrap();
                        value.parse::<i32>().unwrap() / 8
                    };
                    (at("cx=\""), at("cy=\""))
                })
                .collect();
            assert_eq!(drawn, ports, "{file}");
        }
    }
    assert_eq!(machines, 8);
}
