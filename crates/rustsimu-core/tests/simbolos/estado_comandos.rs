//! O desenho de botões, contactos, contactores e réguas em cada estado, contra o que a
//! simulação faz.

use crate::bancada::{connect, drawing, new_doc, put, wire};
use rustsimu_core::export::{export_to_svg, ExportOptions};
use rustsimu_core::model::{ProjectPage, SchematicDocument};
use rustsimu_core::sim::{
    is_item_momentary, press_component_on_sim, release_component_on_sim, set_manual_by_tag,
    step_simulation, step_simulation_pages,
};
use rustsimu_core::symbols::find_symbol;
use rustsimu_core::symbols::svg_symbol::{get_parsed_svg, SvgShape};

/// Bornes que o desenho liga: junta os traços que se tocam e deixa de fora o tracejado do comando.
fn drawn_pairs(key: &str) -> Vec<(usize, usize)> {
    type P = (f32, f32);
    let svg = get_parsed_svg(key).unwrap();
    let mut lines: Vec<(P, P)> = Vec::new();
    for s in &svg.shapes {
        match s {
            SvgShape::Line {
                x1,
                y1,
                x2,
                y2,
                dashed: false,
            } => lines.push(((*x1, *y1), (*x2, *y2))),
            SvgShape::Polyline { points } => lines.extend(points.windows(2).map(|w| (w[0], w[1]))),
            _ => {}
        }
    }
    let near = |p: P, (a, b): (P, P)| {
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
        (p.0 - a.0 - t * dx).hypot(p.1 - a.1 - t * dy)
    };
    let side = |p: P, (a, b): (P, P)| (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0);
    let touch = |l: (P, P), m: (P, P)| {
        (side(l.0, m) * side(l.1, m) < 0.0 && side(m.0, l) * side(m.1, l) < 0.0)
            || [near(l.0, m), near(l.1, m), near(m.0, l), near(m.1, l)]
                .iter()
                .any(|d| *d < 0.1)
    };
    // Um condutor interrompido para passar por trás de outro, ou pelo círculo de um interruptor: duas
    // retas no mesmo alinhamento.
    let behind = |l: (P, P), m: (P, P)| {
        let far = (l.0 .0 - l.1 .0).hypot(l.0 .1 - l.1 .1);
        [m.0, m.1].iter().all(|&p| side(p, l).abs() / far < 0.1)
            && [near(m.0, l), near(m.1, l)].iter().any(|d| *d < 9.1)
    };
    let mut net: Vec<usize> = (0..lines.len()).collect();
    for i in 0..lines.len() {
        for j in 0..i {
            if touch(lines[i], lines[j]) || behind(lines[i], lines[j]) {
                let (a, b) = (net[i], net[j]);
                net.iter_mut().filter(|n| **n == a).for_each(|n| *n = b);
            }
        }
    }
    // O condutor acaba na borda do borne, que tem 4 px de raio.
    let pins: Vec<usize> = svg
        .terminals()
        .iter()
        .map(|&(x, y)| {
            let i = (0..lines.len()).find(|&i| near((x * 8.0, y * 8.0), lines[i]) < 4.1);
            net[i.expect("borne sem condutor")]
        })
        .collect();
    (0..pins.len())
        .flat_map(|a| (a + 1..pins.len()).map(move |b| (a, b)))
        .filter(|&(a, b)| pins[a] == pins[b])
        .collect()
}

/// Alimentação no borne de cima `top` da peça 2 e uma lâmpada em cada borne de baixo. A lâmpada do
/// borne `n` tem o id `10 + n`.
fn command_circuit(tipo: i32, top: usize) -> SchematicDocument {
    let mut doc = new_doc();
    let sym = find_symbol(tipo).unwrap();
    put(&mut doc, 2, tipo, 60, 60, "-S1");
    put(&mut doc, 1, 3008, 60 + sym.pins[top].conn_pos.0, 40, "");
    wire(&mut doc, 100, (1, 0), (2, top));
    for (n, pin) in sym.pins.iter().enumerate() {
        if pin.conn_pos.1 > 0 {
            let (id, x) = (10 + n as i32, 60 + pin.conn_pos.0);
            put(&mut doc, id, 9008, x, 80, &format!("-H{n}"));
            put(&mut doc, id + 10, 3009, x, 110, "");
            wire(&mut doc, 100 + id, (2, n), (id, 0));
            wire(&mut doc, 200 + id, (id, 1), (id + 10, 0));
        }
    }
    doc
}

/// Os polos que o desenho da peça 2 liga e os que a simulação alimenta, com o borne `top` ligado.
fn drawn_and_simulated(doc: &SchematicDocument, top: usize) -> [Vec<(usize, usize)>; 2] {
    let lit = doc.items.iter().filter(|i| i.tipo == 9008);
    let simulated = lit.filter(|i| doc.sim.get(i.id).active);
    let drawn = drawn_pairs(&drawing(doc, 2));
    [
        drawn.into_iter().filter(|p| p.0 == top).collect(),
        simulated.map(|i| (top, i.id as usize - 10)).collect(),
    ]
}

/// Contactor disjuntor -S1 com lâmpada em cada saída e a bobina -S1 no fio 500.
fn contactor_breaker(top: usize) -> SchematicDocument {
    let mut doc = command_circuit(2008, top);
    put(&mut doc, 50, 9000, 200, 60, "-S1");
    put(&mut doc, 51, 3008, 200, 40, "");
    put(&mut doc, 52, 3009, 200, 90, "");
    wire(&mut doc, 500, (51, 0), (50, 0));
    wire(&mut doc, 501, (52, 0), (50, 1));
    doc
}

#[test]
fn botoes_e_comandos_desenham_os_pares_que_a_simulacao_liga() {
    for tipo in (8000..=8015).chain(8020..=8022).chain(8030..=8034) {
        let sym = find_symbol(tipo).unwrap();
        let tops: Vec<usize> = (0..sym.pins.len())
            .filter(|&n| sym.pins[n].conn_pos.1 == 0)
            .collect();
        let positions = match tipo {
            8020 => 3,
            8021 => 4,
            _ => 2,
        };
        let mut seen = Vec::new();
        for clicks in 0..positions {
            let mut simulated = Vec::new();
            let mut key = String::new();
            for &top in &tops {
                let mut doc = command_circuit(tipo, top);
                step_simulation(&mut doc, 40);
                for _ in 0..clicks {
                    press_component_on_sim(&mut doc, 2);
                    step_simulation(&mut doc, 40);
                }
                key = drawing(&doc, 2);
                let lit =
                    |n: &usize| sym.pins[*n].conn_pos.1 > 0 && doc.sim.get(10 + *n as i32).active;
                simulated.extend((0..sym.pins.len()).filter(lit).map(|n| (top, n)));
                // Solta-se: só o que não tem retenção volta ao repouso.
                if clicks > 0 {
                    release_component_on_sim(&mut doc, 2);
                    step_simulation(&mut doc, 40);
                    let back = is_item_momentary(&doc.items[0]);
                    assert_eq!(back, matches!(tipo, 8000..=8007 | 8012..=8015), "{tipo}");
                    assert_eq!(
                        drawing(&doc, 2) == sym.svg_paths().unwrap().0,
                        back,
                        "{tipo}"
                    );
                }
            }
            assert_eq!(drawn_pairs(&key), simulated, "{tipo} na posição {clicks}");
            assert!(!seen.contains(&key), "{tipo}: posição {clicks} repetida");
            seen.push(key);
        }
        // Mais um clique leva a seletora de volta ao princípio.
        if matches!(tipo, 8020 | 8021) {
            let mut doc = command_circuit(tipo, 0);
            for _ in 0..positions {
                press_component_on_sim(&mut doc, 2);
            }
            step_simulation(&mut doc, 40);
            assert_eq!(drawing(&doc, 2), seen[0]);
        }
    }
}

#[test]
fn contactores_fecham_com_a_bobina_e_interruptores_a_mao() {
    for tipo in 2000..=2008 {
        let manual = matches!(tipo, 2003..=2005 | 2007);
        let poles = find_symbol(tipo).unwrap().pins.len() / 2;
        for top in 0..poles {
            let mut doc = command_circuit(tipo, top);
            // A bobina com a etiqueta da peça só comanda os contactores.
            put(&mut doc, 50, 9000, 200, 60, "-S1");
            put(&mut doc, 51, 3008, 200, 40, "");
            put(&mut doc, 52, 3009, 200, 90, "");
            wire(&mut doc, 500, (51, 0), (50, 0));
            wire(&mut doc, 501, (52, 0), (50, 1));
            connect(&mut doc, 500, false);
            assert_eq!(drawn_and_simulated(&doc, top), [vec![], vec![]], "{tipo}");

            connect(&mut doc, 500, true);
            assert!(doc.sim.get(50).active);
            let closed = [vec![(top, top + poles)], vec![(top, top + poles)]];
            let open = [vec![], vec![]];
            let by_coil = drawn_and_simulated(&doc, top);
            assert_eq!(
                by_coil,
                if manual { open } else { closed.clone() },
                "{tipo}"
            );

            if manual {
                press_component_on_sim(&mut doc, 2);
                release_component_on_sim(&mut doc, 2);
                step_simulation(&mut doc, 40);
                assert_eq!(drawn_and_simulated(&doc, top), closed, "{tipo} fica ligado");
            }
        }
    }
}

#[test]
fn o_disparo_abre_o_contactor_disjuntor_com_a_bobina_alimentada() {
    for top in 0..3 {
        let mut doc = contactor_breaker(top);
        // Contacto auxiliar do contactor e contacto do disparo, com a mesma etiqueta.
        put(&mut doc, 60, 7000, 300, 60, "-S1");
        put(&mut doc, 61, 8016, 330, 60, "-s1");
        let closed = [vec![(top, top + 3)], vec![(top, top + 3)]];
        let open = [vec![], vec![]];
        let aux = |doc: &SchematicDocument| (doc.sim.get(60).active, doc.sim.get(61).active);
        connect(&mut doc, 500, true);
        assert_eq!(drawn_and_simulated(&doc, top), closed);
        assert_eq!(aux(&doc), (true, false));

        press_component_on_sim(&mut doc, 2);
        release_component_on_sim(&mut doc, 2);
        step_simulation(&mut doc, 40);
        assert!(doc.sim.get(50).active, "a bobina continua alimentada");
        assert_eq!(drawn_and_simulated(&doc, top), open);
        assert!(doc.sim.get(2).fault, "disparado fica a vermelho");
        assert_eq!(aux(&doc), (false, true));
        // Tirar e repor a tensão da bobina não o rearma.
        connect(&mut doc, 500, false);
        connect(&mut doc, 500, true);
        assert_eq!(drawn_and_simulated(&doc, top), open);

        press_component_on_sim(&mut doc, 2);
        step_simulation(&mut doc, 40);
        assert_eq!(drawn_and_simulated(&doc, top), closed, "rearmado");
        assert!(!doc.sim.get(2).fault);
        assert_eq!(aux(&doc), (true, false));
        // Armado e sem bobina, continua aberto.
        connect(&mut doc, 500, false);
        assert_eq!(drawn_and_simulated(&doc, top), open);
    }
}

#[test]
fn um_curto_circuito_dispara_o_contactor_disjuntor() {
    let mut doc = contactor_breaker(0);
    connect(&mut doc, 500, false);
    // A saída do primeiro polo vai direta ao negativo.
    wire(&mut doc, 600, (2, 3), (23, 0));
    step_simulation(&mut doc, 40);
    assert!(!doc.sim.get(2).fault, "aberto não há curto-circuito");
    connect(&mut doc, 500, true);
    let st = doc.sim.get(2);
    assert!(st.fault && st.manual_latched && !st.active);
    assert!(doc.sim.get(50).active, "o disparo tirou o curto-circuito");
    // Rearmar com o defeito por resolver volta a disparar; sem ele, fecha.
    press_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(2).fault);
    connect(&mut doc, 600, false);
    press_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 40);
    let closed = [vec![(0, 3)], vec![(0, 3)]];
    assert_eq!(drawn_and_simulated(&doc, 0), closed);
}

#[test]
fn so_o_contactor_disjuntor_tem_o_disparo_na_lamina() {
    // Quadrados cheios, círculos (corte em carga) e bornes de cada peça.
    let marks = |tipo: i32| {
        let svg = get_parsed_svg(find_symbol(tipo).unwrap().svg_paths().unwrap().0).unwrap();
        let count = |f: fn(&SvgShape) -> bool| svg.shapes.iter().filter(|s| f(s)).count();
        (
            count(|s| matches!(s, SvgShape::Polygon { .. })),
            count(|s| matches!(s, SvgShape::Circle { .. })) - svg.terminals().len(),
            svg.terminals().len(),
        )
    };
    let expected = [
        (2006, (0, 0, 2)),
        (2000, (0, 0, 4)),
        (2001, (0, 0, 6)),
        (2002, (0, 0, 8)),
        (2008, (3, 0, 6)),
        (2007, (0, 1, 2)),
        (2003, (0, 2, 4)),
        (2005, (0, 4, 8)),
        (2004, (0, 0, 6)),
        (2009, (0, 0, 0)),
    ];
    for (tipo, m) in expected {
        assert_eq!(marks(tipo), m, "{tipo}");
    }
}

#[test]
fn seletora_acionada_pela_etiqueta_fica_na_posicao_i() {
    for tipo in [8020, 8021] {
        for top in 0..2 {
            let mut doc = command_circuit(tipo, top);
            set_manual_by_tag(&mut doc, "-S1", true);
            step_simulation(&mut doc, 40);
            let below = find_symbol(tipo).unwrap().pins.len() / 2;
            assert_eq!(doc.sim.get(10 + below as i32).active, top == 0, "{tipo}");
            assert!(!doc.sim.get(11 + below as i32).active, "{tipo}");
            assert_eq!(drawn_pairs(&drawing(&doc, 2)), [(0, below)]);
        }
    }
}

#[test]
fn botao_de_painel_recua_e_aciona_os_contactos_da_mesma_etiqueta() {
    let mut doc = command_circuit(8000, 0);
    put(&mut doc, 50, 8023, 150, 60, "-S1");
    step_simulation(&mut doc, 40);
    let released = drawing(&doc, 50);
    press_component_on_sim(&mut doc, 50);
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(11).active, "lâmpada do contacto");
    assert_ne!(drawing(&doc, 50), released);
    release_component_on_sim(&mut doc, 50);
    step_simulation(&mut doc, 40);
    assert!(!doc.sim.get(11).active);
    assert_eq!(drawing(&doc, 50), released);
    // Só a tecla é um círculo que o programa enche com a cor escolhida; o aro fica vazado.
    let (idle, act) = find_symbol(8023).unwrap().svg_paths().unwrap();
    for f in [idle, act] {
        let svg = get_parsed_svg(f).unwrap();
        let filled: Vec<f32> = (svg.shapes.iter())
            .filter_map(|s| match s {
                SvgShape::Circle { r, .. } => Some(*r),
                _ => None,
            })
            .collect();
        assert_eq!(filled.len(), 1, "{f}");
    }
    // A cor da tecla (2 = vermelho) não é a do traço.
    doc.items.last_mut().unwrap().color = 2;
    let out = export_to_svg(&doc, Some(&[50]), ExportOptions::default());
    assert!(out.contains("#111827") && !out.contains("#000002"));
}

#[test]
fn cada_borne_da_regua_liga_so_a_sua_coluna() {
    for tipo in [4011, 4012, 4015, 4016, 4017] {
        let sym = find_symbol(tipo).unwrap();
        let poles = sym.pins.len() / 2;
        for top in 0..poles {
            let mut doc = command_circuit(tipo, top);
            step_simulation(&mut doc, 40);
            let lit: Vec<usize> = (0..poles)
                .filter(|n| doc.sim.get((10 + poles + n) as i32).active)
                .collect();
            assert_eq!(lit, [top], "{tipo}");
        }
        // Em cada coluna, um condutor chega a cada lado do corpo do borne.
        let svg = get_parsed_svg(sym.svg_paths().unwrap().0).unwrap();
        for pin in &sym.pins[..poles] {
            let x = pin.conn_pos.0 as f32 * 8.0;
            let body = svg.shapes.iter().find_map(|s| match s {
                SvgShape::Circle {
                    cx,
                    cy,
                    r,
                    is_terminal: false,
                    ..
                } if *cx == x => Some((cy - r, cy + r)),
                SvgShape::Rect {
                    x: left, y, w, h, ..
                } if left + w / 2.0 == x => Some((*y, y + h)),
                _ => None,
            });
            let (above, below) = body.expect("corpo do borne");
            for ends in [(0.0, above), (below, 48.0)] {
                assert!(
                    svg.shapes
                        .iter()
                        .any(|s| matches!(s, SvgShape::Line { x1, y1, x2, y2, .. }
                        if (*x1, *x2) == (x, x) && (*y1, *y2) == ends)),
                    "{tipo}: condutor em x = {x}"
                );
            }
        }
        // O contorno da régua não toca em nenhum condutor.
        assert!(drawn_pairs(sym.svg_paths().unwrap().0).is_empty(), "{tipo}");
    }
}

#[test]
fn o_disparo_liberta_o_encravamento_e_vale_em_todas_as_folhas() {
    use rustsimu_core::sim::commands::{is_protection, protection_label, sheet_commands};
    // -S1 (2008) e -K2 encravados por 2009: só depois do disparo é que -K2 pode fechar.
    let mut doc = contactor_breaker(0);
    put(&mut doc, 70, 2001, 400, 60, "-K2");
    put(&mut doc, 71, 2009, 380, 60, "-S1/-K2");
    connect(&mut doc, 500, true);
    put(&mut doc, 72, 9000, 260, 60, "-K2");
    put(&mut doc, 73, 3008, 260, 40, "");
    put(&mut doc, 74, 3009, 260, 90, "");
    wire(&mut doc, 700, (73, 0), (72, 0));
    wire(&mut doc, 701, (74, 0), (72, 1));
    step_simulation(&mut doc, 40);
    assert!(doc.sim.get(2).active && !doc.sim.get(70).active);

    let (controls, protections) = sheet_commands(&doc);
    assert!(controls.is_empty(), "é uma proteção, não um comando");
    assert_eq!(protections.len(), 1);
    assert!(is_protection(protections[0]));
    assert_eq!(protection_label(protections[0], false), "Armado");
    assert_eq!(protection_label(protections[0], true), "Disparado");

    // Outra folha com um contacto auxiliar do mesmo aparelho.
    let mut other = new_doc();
    put(&mut other, 1, 7000, 60, 60, "-S1");
    let mut pages = [
        ProjectPage::new(1, "1", doc),
        ProjectPage::new(2, "2", other),
    ];
    step_simulation_pages(&mut pages, 40);
    step_simulation_pages(&mut pages, 40);
    assert!(pages[1].doc.sim.get(1).active);
    press_component_on_sim(&mut pages[0].doc, 2);
    step_simulation_pages(&mut pages, 40);
    step_simulation_pages(&mut pages, 40);
    assert!(pages[0].doc.sim.get(70).active, "-K2 fecha");
    assert!(!pages[1].doc.sim.get(1).active);
}

#[test]
fn desenho_do_botao_acompanha_o_toque() {
    let sym_no = find_symbol(8000).expect("Botão NA 8000 deve existir no catálogo");
    let (no_idle_path, no_active_path) = sym_no
        .svg_paths()
        .expect("Botão NA 8000 deve ter caminhos SVG definidos");

    let no_idle = get_parsed_svg(no_idle_path)
        .unwrap_or_else(|| panic!("Falha ao carregar SVG NO idle: {no_idle_path}"));
    let no_active = get_parsed_svg(no_active_path)
        .unwrap_or_else(|| panic!("Falha ao carregar SVG NO active: {no_active_path}"));

    // Desenho no padrão: bornes 13/14 em 0 e 96 px (12 unidades da folha), sem esticar.
    let (top, bottom) = (no_idle.term_top_y, no_idle.term_bottom_y);
    assert!(
        top.abs() < 1e-3 && (bottom - 96.0).abs() < 1e-3,
        "{top}..{bottom}"
    );

    // Mapeamento de terminais para escala de grade do CADe (distância 12 unidades)
    let (t0_x, t0_y) = no_idle.map_point(0.0, top, 12.0);
    let (t1_x, t1_y) = no_idle.map_point(0.0, bottom, 12.0);
    assert!((t0_x - 0.0).abs() < 1e-4 && (t0_y - 0.0).abs() < 1e-4);
    assert!((t1_x - 0.0).abs() < 1e-4 && (t1_y - 12.0).abs() < 1e-4);

    // A lâmina parte do borne de baixo (0,72) e a barra fixa do borne de cima (0,34). Fechado, a
    // lâmina cruza a barra; aberto, passa-lhe ao lado.
    let closed = |svg: &rustsimu_core::symbols::svg_symbol::ParsedSvgSymbol| -> bool {
        let line_from = |x: f32, y: f32, slanted: bool| {
            svg.shapes
                .iter()
                .find_map(|s| match s {
                    SvgShape::Line { x1, y1, x2, y2, .. }
                        if (x1 - x).abs() < 0.1
                            && (y1 - y).abs() < 0.1
                            && (x2 - x1).abs() > 0.1
                            && ((y2 - y1).abs() > 0.1) == slanted =>
                    {
                        Some((*x2, *y2))
                    }
                    _ => None,
                })
                .expect("lâmina e barra fixa")
        };
        let (bar_end, bar_y) = line_from(0.0, 34.0, false);
        let (tip_x, tip_y) = line_from(0.0, 72.0, true);
        let at_bar = tip_x * (72.0 - bar_y) / (72.0 - tip_y);
        tip_y < bar_y && (0.0..=bar_end).contains(&at_bar)
    };
    assert!(
        !closed(&no_idle),
        "Lâmina do botão NA deve estar aberta em repouso"
    );
    assert!(
        closed(&no_active),
        "Lâmina do botão NA deve fechar sobre a barra fixa quando premido"
    );

    // Verifica botão NF (8001)
    let sym_nc = find_symbol(8001).expect("Botão NF 8001 deve existir no catálogo");
    let (nc_idle_path, nc_active_path) = sym_nc
        .svg_paths()
        .expect("Botão NF 8001 deve ter caminhos SVG definidos");

    let nc_idle = get_parsed_svg(nc_idle_path)
        .unwrap_or_else(|| panic!("Falha ao carregar SVG NC idle: {nc_idle_path}"));
    let nc_active = get_parsed_svg(nc_active_path)
        .unwrap_or_else(|| panic!("Falha ao carregar SVG NC active: {nc_active_path}"));

    let (top, bottom) = (nc_idle.term_top_y, nc_idle.term_bottom_y);
    assert!(
        top.abs() < 1e-3 && (bottom - 96.0).abs() < 1e-3,
        "{top}..{bottom}"
    );

    assert!(
        closed(&nc_idle),
        "Lâmina do botão NF deve cruzar a barra fixa em repouso"
    );
    assert!(
        !closed(&nc_active),
        "Lâmina do botão NF deve ser empurrada para abrir quando pressionada"
    );
}

#[test]
fn o_motor_tem_carcaca_e_texto() {
    let sym_motor = find_symbol(1000).expect("Motor 1000 deve existir");
    let (m_idle_path, m_act_path) = sym_motor.svg_paths().expect("Motor deve ter SVGs");
    let m_idle = get_parsed_svg(m_idle_path).expect("Motor idle deve carregar");
    let m_act = get_parsed_svg(m_act_path).expect("Motor active deve carregar");
    assert!(
        m_idle.shapes.iter().any(|s| matches!(
            s,
            SvgShape::Circle {
                is_terminal: false,
                ..
            }
        )),
        "Motor deve conter elipse/círculo principal de carcaça"
    );
    assert!(
        m_idle
            .shapes
            .iter()
            .any(|s| matches!(s, SvgShape::Text { .. })),
        "Motor deve conter textos informativos (ex: M, 3~)"
    );
    assert!(m_act.shapes.iter().any(|s| matches!(
        s,
        SvgShape::Circle {
            is_terminal: false,
            ..
        }
    )));
}

/// O relé térmico tem os três polos a 6 unidades uns dos outros e a caixa que junta os elementos.
#[test]
fn o_rele_termico_usa_o_desenho_dele() {
    let sym_thermal = find_symbol(6007).expect("Relé térmico 6007 deve existir");
    let (th_idle_path, th_act_path) = sym_thermal.svg_paths().expect("Relé térmico deve ter SVGs");
    assert!(th_idle_path.contains("/6007-rele-termico-de-sobrecarga-3p.svg"));
    assert!(th_act_path.contains("/6007-rele-termico-de-sobrecarga-3p-1.svg"));
    let th_idle = get_parsed_svg(th_idle_path).expect("Relé térmico QET idle deve carregar");
    let _th_act = get_parsed_svg(th_act_path).expect("Relé térmico QET active deve carregar");
    assert_eq!(th_idle.max_term_x, 96.0);
    assert!(
        th_idle
            .shapes
            .iter()
            .any(|s| matches!(s, SvgShape::Rect { .. })),
        "Relé térmico deve ter a caixa à volta dos três elementos térmicos"
    );
    let (p1x, _) = th_idle.map_point(0.0, -21.0, 12.0);
    let (p2x, _) = th_idle.map_point(48.0, -21.0, 12.0);
    let (p3x, _) = th_idle.map_point(96.0, -21.0, 12.0);
    assert!(
        (p1x - 0.0).abs() < 1e-4,
        "Pólo 1 do relé térmico deve estar em x=0"
    );
    assert!(
        (p2x - 6.0).abs() < 1e-4,
        "Pólo 2 do relé térmico deve estar em x=6"
    );
    assert!(
        (p3x - 12.0).abs() < 1e-4,
        "Pólo 3 do relé térmico deve estar em x=12"
    );

    // Os contactos auxiliares também têm desenho próprio.
    let sym_th_nc = find_symbol(8017).expect("Contato NF relé térmico deve existir");
    let (nc_path, nc_act) = sym_th_nc.svg_paths().expect("8017 deve ter SVGs");
    assert!(nc_path.contains("/8017-contato-auxiliar-rele-termico-nf-95-96.svg"));
    assert!(nc_act.contains("/8017-contato-auxiliar-rele-termico-nf-95-96-1.svg"));
}

#[test]
fn o_disjuntor_de_dois_polos_tem_os_bornes_na_grelha() {
    let sym_brk_2p = find_symbol(6008).expect("Disjuntor 2P deve existir");
    let (b2_idle_path, b2_act_path) = sym_brk_2p.svg_paths().expect("6008 deve ter SVGs");
    assert!(b2_idle_path.contains("/6008-disjuntor-termomagnetico-2p.svg"));
    assert!(b2_act_path.contains("/6008-disjuntor-termomagnetico-2p-1.svg"));
    let b2_idle = get_parsed_svg(b2_idle_path).expect("SVG 2P idle deve carregar");
    let _b2_act = get_parsed_svg(b2_act_path).expect("SVG 2P active deve carregar");
    assert_eq!(b2_idle.min_term_x, 0.0);
    assert_eq!(b2_idle.max_term_x, 48.0);
    let (p1, p1_y) = b2_idle.map_point(0.0, b2_idle.term_top_y, 21.0);
    let (p2, p2_y) = b2_idle.map_point(48.0, b2_idle.term_bottom_y, 21.0);
    assert!(
        (p1 - 0.0).abs() < 1e-4,
        "Terminal 1 do disjuntor 2P deve estar em x=0"
    );
    assert!(
        (p1_y - 0.0).abs() < 1e-4,
        "Terminal 1 do disjuntor 2P deve estar em y=0"
    );
    assert!(
        (p2 - 6.0).abs() < 1e-4,
        "Terminal 4 do disjuntor 2P deve estar em x=6"
    );
    assert!(
        (p2_y - 21.0).abs() < 1e-4,
        "Terminal 4 do disjuntor 2P deve estar em y=21"
    );
}

/// À altura dos contactos, como no CADe_SIMU (12 unidades).
#[test]
fn os_disjuntores_de_tres_e_de_quatro_polos_tem_a_altura_dos_contactos() {
    let sym_brk_3p = find_symbol(6003).expect("Disjuntor 3P deve existir");
    let (b3_idle_path, b3_act_path) = sym_brk_3p.svg_paths().expect("6003 deve ter SVGs");
    assert!(b3_idle_path.contains("/6003-disjuntor-motor-guardamotor-3p.svg"));
    assert!(b3_act_path.contains("/6003-disjuntor-motor-guardamotor-3p-1.svg"));
    let b3_idle = get_parsed_svg(b3_idle_path).expect("SVG 3P idle deve carregar");
    let _b3_act = get_parsed_svg(b3_act_path).expect("SVG 3P active deve carregar");
    assert_eq!(b3_idle.min_term_x, 0.0);
    assert_eq!(b3_idle.max_term_x, 96.0);
    let (b3_p1, _) = b3_idle.map_point(0.0, b3_idle.term_top_y, 21.0);
    let (b3_p2, _) = b3_idle.map_point(48.0, b3_idle.term_top_y, 21.0);
    let (b3_p3, b3_p3_y) = b3_idle.map_point(96.0, b3_idle.term_bottom_y, 21.0);
    assert!(
        (b3_p1 - 0.0).abs() < 1e-4,
        "Pólo 1 do disjuntor 3P deve estar em x=0"
    );
    assert!(
        (b3_p2 - 6.0).abs() < 1e-4,
        "Pólo 2 do disjuntor 3P deve estar em x=6"
    );
    assert!(
        (b3_p3 - 12.0).abs() < 1e-4,
        "Pólo 3 do disjuntor 3P deve estar em x=12"
    );
    assert!(
        (b3_p3_y - 12.0).abs() < 1e-4,
        "Bornes inferiores do disjuntor 3P devem estar em y=12 (altura dos contactos)"
    );

    let sym_brk_4p = find_symbol(6004).expect("Disjuntor 4P deve existir");
    let (b4_idle_path, b4_act_path) = sym_brk_4p.svg_paths().expect("6004 deve ter SVGs");
    assert!(b4_idle_path.contains("/6004-disjuntor-motor-guardamotor-4p.svg"));
    assert!(b4_act_path.contains("/6004-disjuntor-motor-guardamotor-4p-1.svg"));
    let b4_idle = get_parsed_svg(b4_idle_path).expect("SVG 4P idle deve carregar");
    let _b4_act = get_parsed_svg(b4_act_path).expect("SVG 4P active deve carregar");
    assert_eq!(b4_idle.min_term_x, 0.0);
    assert_eq!(b4_idle.max_term_x, 144.0);
    let (b4_pn, _) = b4_idle.map_point(0.0, b4_idle.term_top_y, 21.0);
    let (b4_p1, _) = b4_idle.map_point(48.0, b4_idle.term_top_y, 21.0);
    let (b4_p2, _) = b4_idle.map_point(96.0, b4_idle.term_top_y, 21.0);
    let (b4_p3, b4_p3_y) = b4_idle.map_point(144.0, b4_idle.term_bottom_y, 21.0);
    assert!(
        (b4_pn - 0.0).abs() < 1e-4,
        "Pólo N do disjuntor 4P deve estar em x=0"
    );
    assert!(
        (b4_p1 - 6.0).abs() < 1e-4,
        "Pólo 1 do disjuntor 4P deve estar em x=6"
    );
    assert!(
        (b4_p2 - 12.0).abs() < 1e-4,
        "Pólo 2 do disjuntor 4P deve estar em x=12"
    );
    assert!(
        (b4_p3 - 18.0).abs() < 1e-4,
        "Pólo 3 do disjuntor 4P deve estar em x=18"
    );
    assert!(
        (b4_p3_y - 12.0).abs() < 1e-4,
        "Bornes inferiores do disjuntor 4P devem estar em y=12 (altura dos contactos)"
    );
}
