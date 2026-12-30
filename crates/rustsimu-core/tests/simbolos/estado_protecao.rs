//! O desenho de fusíveis, disjuntores e tomadas em cada estado, contra o que a simulação faz.

use crate::bancada::{lamp, new_doc, put, wire};
use rustsimu_core::export::{export_to_svg, ExportOptions};
use rustsimu_core::sheet::tag::value_label;
use rustsimu_core::sim::{press_component_on_sim, step_simulation};
use rustsimu_core::symbols::config::blown_poles;
use rustsimu_core::symbols::find_symbol;
use rustsimu_core::symbols::svg_symbol::{get_parsed_svg, SvgShape};

#[test]
fn fusivel_clicado_abre_so_a_primeira_fase_e_nunca_o_neutro() {
    let mut doc = new_doc();
    put(&mut doc, 1, 3006, 30, 20, "-X1"); // L1 L2 L3 N
    put(&mut doc, 2, 5004, 30, 40, "-F1"); // três fusíveis e neutro contínuo
    for p in 0..4 {
        wire(&mut doc, 100 + p as i32, (1, p), (2, p));
    }
    lamp(&mut doc, 11, 10, 2, (4, 7)); // L1–N
    lamp(&mut doc, 12, 60, 2, (5, 7)); // L2–N

    step_simulation(&mut doc, 50);
    assert!(doc.sim_active(11) && doc.sim_active(12));

    press_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 50);
    assert!(!doc.sim_active(11), "a primeira fase fundiu");
    assert!(doc.sim_active(12), "a segunda fase e o neutro continuam");

    // Trocar o fusível repõe a fase.
    press_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 50);
    assert!(doc.sim_active(11) && doc.sim_active(12));
}

#[test]
fn curto_funde_as_fases_por_onde_passa_e_o_desenho_mostra_as() {
    let mut doc = new_doc();
    put(&mut doc, 1, 3004, 30, 20, "-X1");
    put(&mut doc, 2, 5003, 30, 40, "-F1");
    for p in 0..3 {
        wire(&mut doc, 100 + p as i32, (1, p), (2, p));
    }
    wire(&mut doc, 110, (2, 4), (2, 5)); // curto entre a segunda e a terceira fase
    step_simulation(&mut doc, 50);

    let st = doc.sim.get(2);
    assert!(st.manual_latched && st.fault);
    assert_eq!(blown_poles(5003, &st), 0b110);

    let sym = find_symbol(5003).unwrap();
    let key = sym.svg_in_state(true, &st, st.active).unwrap();
    let svg = get_parsed_svg(&key).unwrap();
    let alerts: Vec<f32> = svg
        .shapes_with_pens()
        .filter(|(_, pen)| pen.alert)
        .filter_map(|(s, _)| match s {
            SvgShape::Rect { x, w, .. } => Some(x + w / 2.0),
            _ => None,
        })
        .collect();
    assert_eq!(alerts, [48.0, 96.0], "cartuchos fundidos");
    let cartuchos = |s: &[SvgShape]| {
        s.iter()
            .filter(|s| matches!(s, SvgShape::Rect { .. }))
            .count()
    };
    assert_eq!(cartuchos(&svg.shapes), 3);

    // Fora da simulação o fusível aparece inteiro.
    assert_eq!(
        sym.svg_in_state(false, &st, false).unwrap(),
        sym.svg_paths().unwrap().0
    );
}

#[test]
fn curto_numa_fase_boa_ainda_queima_um_fusivel_ja_fundido() {
    let mut doc = new_doc();
    put(&mut doc, 1, 3004, 30, 20, "-X1");
    put(&mut doc, 2, 5003, 30, 40, "-F1");
    for p in 0..3 {
        wire(&mut doc, 100 + p as i32, (1, p), (2, p));
    }
    step_simulation(&mut doc, 50);
    press_component_on_sim(&mut doc, 2);
    wire(&mut doc, 110, (2, 4), (2, 5));
    doc.sim.network_cache = None;
    step_simulation(&mut doc, 50);
    assert_eq!(blown_poles(5003, &doc.sim.get(2)), 0b111);
}

#[test]
fn tomada_leva_cada_entrada_a_sua_saida() {
    let mut doc = new_doc();
    put(&mut doc, 1, 3003, 30, 20, "-X1"); // L N
    put(&mut doc, 2, 3020, 30, 40, "-X2");
    wire(&mut doc, 100, (1, 0), (2, 0));
    wire(&mut doc, 101, (1, 1), (2, 2));
    lamp(&mut doc, 11, 10, 2, (3, 5));
    lamp(&mut doc, 12, 60, 2, (3, 4)); // fase para o PE, que não está ligado
    step_simulation(&mut doc, 50);
    assert!(doc.sim_active(2), "a tomada tem tensão");
    assert!(doc.sim_active(11), "L e N chegam às saídas");
    assert!(!doc.sim_active(12), "o PE fica à parte");
}

#[test]
fn tomada_de_um_projeto_antigo_ganha_os_bornes_de_saida() {
    // Até à versão 0.0.2 a tomada só guardava três nomes de borne.
    let sym = find_symbol(3020).unwrap();
    let mut old = sym.instantiate(1, 30, 40, 0);
    for (pin, nome) in old.pins.iter_mut().zip(["F", "T", "N", "", "", ""]) {
        *pin = nome.to_string();
    }
    let nomes: Vec<String> = sym.world_pins(&old).into_iter().map(|p| p.1).collect();
    assert_eq!(nomes, ["F", "T", "N", "L", "PE", "N"]);
}

#[test]
fn exportacao_da_simulacao_mostra_o_aviso_so_no_polo_fundido() {
    let mut doc = new_doc();
    put(&mut doc, 1, 5003, 30, 40, "-F1");
    press_component_on_sim(&mut doc, 1);
    let opts = ExportOptions {
        simulation: true,
        ..ExportOptions::default()
    };
    let rects = |svg: &str| {
        svg.lines()
            .filter(|l| l.contains("<polygon") && l.contains("#d32f2f"))
            .count()
    };
    assert_eq!(rects(&export_to_svg(&doc, Some(&[1]), opts)), 1);
    let mono = ExportOptions {
        monochrome: true,
        ..opts
    };
    assert_eq!(rects(&export_to_svg(&doc, Some(&[1]), mono)), 0);
}

#[test]
fn valor_com_unidade_nao_ganha_segundos_e_fica_ao_lado_do_corpo() {
    let mut fonte = find_symbol(3014).unwrap().instantiate(1, 0, 0, 0);
    assert_eq!(value_label(&fonte).2, "12 VCC");
    // Um projeto anterior à FS265 conserva a tensão e a grafia de origem.
    fonte.value = "24VCC".into();
    let (x, _, texto) = value_label(&fonte);
    assert_eq!(texto, "24VCC");
    assert!(x > 13.5, "a caixa acaba em 13,5 u: {x}");
    fonte.value = "2,5".into();
    assert_eq!(value_label(&fonte).2, "2,5s");
    // Nos inversores o número é a frequência e nos variadores de corrente contínua é a tensão.
    for (tipo, esperado) in [(1055, "50.0 Hz"), (1058, "120.0 V")] {
        let peca = find_symbol(tipo).unwrap().instantiate(1, 0, 0, 0);
        assert_eq!(value_label(&peca).2, esperado, "{tipo}");
    }
}

#[test]
fn sinal_dos_polos_cc_fica_no_centro_do_circulo() {
    let polos = find_symbol(3010).unwrap();
    assert_eq!(polos.sign_center(0, "+"), Some((0, -3)));
    assert_eq!(polos.sign_center(1, "-"), Some((6, -3)));
    assert_eq!(
        polos.sign_center(0, "24V"),
        None,
        "outro nome fica por cima"
    );
    assert_eq!(find_symbol(3000).unwrap().sign_center(0, "+"), None);
}

/// Em cada seccionador e com cada combinação de polos: só o cartucho e a lâmina dos polos fundidos
/// ficam a vermelho, com o elo aberto; os bornes, os outros polos e o vínculo não mudam.
#[test]
fn seccionador_fundido_fica_fechado_com_o_elo_aberto_so_no_polo_certo() {
    for (tipo, fuses) in [(5005, 1), (5006, 1), (5007, 2), (5008, 3), (5009, 3)] {
        let sym = find_symbol(tipo).unwrap();
        let (idle, closed) = sym.svg_paths().unwrap();
        let intact = get_parsed_svg(closed).unwrap();
        for mask in 1..1u8 << fuses {
            let what = format!("{tipo} com {mask:03b}");
            let state = rustsimu_core::model::ItemSimState {
                active: true,
                manual_latched: true,
                blown_poles: mask,
                ..Default::default()
            };
            let svg = get_parsed_svg(&sym.svg_in_state(true, &state, true).unwrap()).unwrap();
            let (mut boxes, mut blades, mut others) = (Vec::new(), Vec::new(), 0);
            for (shape, pen) in svg.shapes_with_pens() {
                match shape {
                    _ if !pen.alert => others += 1,
                    SvgShape::Rect { x, w, .. } => boxes.push(x + w / 2.0),
                    SvgShape::Line { x1, y1, x2, y2, .. } => blades.push([*x1, *y1, *x2, *y2]),
                    other => panic!("{what}: {other:?} a vermelho"),
                }
            }
            let poles: Vec<f32> = (0..fuses)
                .filter(|p| mask & (1 << p) != 0)
                .map(|p| p as f32 * 48.0)
                .collect();
            let halves: Vec<[f32; 4]> = poles
                .iter()
                .flat_map(|&x| [[x, 24.0, x, 40.0], [x, 52.0, x, 72.0]])
                .collect();
            assert_eq!(boxes, poles, "{what}: cartuchos");
            assert_eq!(blades, halves, "{what}: a lâmina fechada, com o elo aberto");
            // De cada polo fundido saem a lâmina e o cartucho.
            assert_eq!(others, intact.shapes.len() - 2 * poles.len(), "{what}");
            assert_eq!(
                format!("{:?}", svg.terminals()),
                format!("{:?}", intact.terminals()),
                "{what}: bornes"
            );
            // Aberto, para trocar o cartucho, volta o desenho em repouso.
            assert_eq!(sym.svg_in_state(true, &state, false).unwrap(), idle);
        }
    }
}

#[test]
fn curto_entre_fases_mostra_os_dois_cartuchos_do_seccionador() {
    let mut doc = new_doc();
    put(&mut doc, 1, 3004, 30, 20, "-X1");
    put(&mut doc, 2, 5008, 30, 40, "-F1");
    for p in 0..3 {
        wire(&mut doc, 100 + p as i32, (1, p), (2, p));
    }
    wire(&mut doc, 110, (2, 4), (2, 5)); // curto entre a segunda e a terceira fase
    step_simulation(&mut doc, 50);
    press_component_on_sim(&mut doc, 2);
    for _ in 0..20 {
        step_simulation(&mut doc, 50);
    }
    assert!(doc.sim_active(2), "continua fechado");
    assert_eq!(blown_poles(5008, &doc.sim.get(2)), 0b110);
    let opts = ExportOptions {
        simulation: true,
        ..ExportOptions::default()
    };
    let red = export_to_svg(&doc, Some(&[2]), opts)
        .lines()
        .filter(|l| l.contains("<polygon") && l.contains("#d32f2f"))
        .count();
    assert_eq!(red, 2, "os dois cartuchos também na exportação");
}
