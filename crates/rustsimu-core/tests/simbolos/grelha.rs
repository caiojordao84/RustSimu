//! Todos os bornes na grelha, no catálogo inteiro.

use std::collections::BTreeSet;

use crate::comum::{catalog_symbols, library_item};
use rustsimu_core::model::SUB_GRID_UNITS;
use rustsimu_core::sim::graph::item_pin_points;
use rustsimu_core::symbols::canonical::global_dictionary;
use rustsimu_core::symbols::grid_norm::{GRID_STEP, SUB_GRID_STEP};
use rustsimu_core::symbols::svg_symbol::{get_parsed_svg, ParsedSvgSymbol};
use rustsimu_core::symbols::{find_symbol, symbol_catalog};

/// Peças nativas com algum borne no meio módulo (3 u). A geometria vem do CADe_SIMU original e
/// não pode mudar, senão os `.cad` deixam de abrir ligados. Uma peça nova não entra aqui sem motivo.
const NATIVE_HALF_MODULE: &[i32] = &[
    // Transístores e tirístores: a base ou a porta fica a 9 u, para a etiqueta e o nome do borne
    // caberem. As entradas de um operacional ficam a 6 u uma da outra.
    1085, 1089, 1091, 1092, 1093, 1094, 1095, 1096, 1097, 1098, 1100, 1103, 1104,
    // Lâmpada de dois filamentos: o borne comum fica ao meio dos outros dois.
    1123,
    // Sensores de medida: as saídas a 3 u umas das outras, à direita, e a entrada do conversor.
    1127, 1130, 1131, 1132, 1133, 1134,
    // Peças de controlo: as entradas a 3 u umas das outras e a saída a meia altura.
    1135, 1136, 1137, 1138, 1139, 1140, 1141, 1142, 1143, 1144, 1145, 1146, 1147, 1148, 1149, 1150,
    1151, 1152, 1153, 1154, 1155, 1156, 1158, 1159, 1160, 6008, 6009, 6010, 6011, 6012, 6013, 6014,
    7002, 7003, 7006, 7007, 7010, 7011, 7014, 7015,
    // Vacuostatos: `+`, `-` e `Q` a 3 u uns dos outros, por cima da tomada de vácuo.
    7576, 7588, 8002, 8003, 8006, 8007, 8010, 8011, 8014, 8015, 8018, 8019, 8032,
    // Atuadores com eletroválvula: as vias de ar ficam a 3 u umas das outras, como nas válvulas.
    10500, 10501, 10502, 10503, 10504, 10505, 10506, 10507, 10508, 10509,
];

fn off_grid(v: f32) -> bool {
    let step = SUB_GRID_STEP as f32;
    (v - (v / step).round() * step).abs() > 0.02
}

#[test]
fn todos_os_bornes_da_biblioteca_estao_na_grelha() {
    let mut failures = Vec::new();
    for (slug, symbol) in catalog_symbols() {
        let pins = symbol.terminals();
        if pins.iter().any(|p| off_grid(p.0) || off_grid(p.1)) {
            failures.push(format!("{slug}: {pins:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn ajustar_a_grelha_nunca_junta_dois_bornes() {
    for (slug, symbol) in catalog_symbols() {
        let same =
            |a: &(f32, f32), b: &(f32, f32)| (a.0 - b.0).abs() < 0.02 && (a.1 - b.1).abs() < 0.02;
        let (old, new) = (&symbol.pre_grid_terminals, symbol.terminals());
        for i in 0..old.len() {
            for j in 0..i {
                assert!(
                    same(&old[i], &old[j]) || !same(&new[i], &new[j]),
                    "{slug}: bornes {j} e {i} no mesmo ponto"
                );
            }
        }
    }
}

#[test]
fn os_estados_de_uma_peca_tem_os_mesmos_bornes() {
    let dict = global_dictionary().expect("catálogo");
    let rounded = |s: &ParsedSvgSymbol| -> BTreeSet<(i32, i32)> {
        let round = |p: (f32, f32)| (p.0.round() as i32, p.1.round() as i32);
        s.terminals().into_iter().map(round).collect()
    };
    for e in dict.elements.iter().filter(|e| e.files.len() > 1) {
        let drawn = |state| {
            let path = dict.resolve_svg_path(&e.slug, Some(state)).expect(&e.slug);
            get_parsed_svg(&path.to_string_lossy()).expect(&e.slug)
        };
        let (idle, active) = (drawn('0'), drawn('1'));
        assert_eq!(rounded(&idle), rounded(&active), "{}", e.slug);
    }
}

#[test]
fn bornes_nativos_seguem_o_modulo_salvo_excecoes() {
    let mut half = Vec::new();
    for sym in symbol_catalog() {
        let on = |step: i32| {
            sym.pins
                .iter()
                .all(|p| p.conn_pos.0 % step == 0 && p.conn_pos.1 % step == 0)
        };
        assert!(on(SUB_GRID_STEP), "tipo {} fora da grade", sym.tipo);
        if !on(GRID_STEP) {
            half.push(sym.tipo);
        }
    }
    half.sort_unstable();
    assert_eq!(half, NATIVE_HALF_MODULE);
}

#[test]
fn desenhos_nativos_tem_os_bornes_onde_a_simulacao_os_espera() {
    let dict = global_dictionary().expect("catálogo");
    let mut checked = 0;
    for e in &dict.elements {
        let Some(sym) = e.tipo.and_then(find_symbol) else {
            continue;
        };
        let native: BTreeSet<(i32, i32)> = sym.pins.iter().map(|p| p.conn_pos).collect();
        let drawn: BTreeSet<(i32, i32)> = get_parsed_svg(&e.slug)
            .expect("desenho")
            .terminals()
            .into_iter()
            .map(|p| (p.0.round() as i32, p.1.round() as i32))
            .collect();
        assert_eq!(native, drawn, "{}", e.slug);
        checked += 1;
    }
    assert!(checked > 50, "só {checked} comparados");
}

#[test]
fn pecas_da_biblioteca_simulam_nos_bornes_desenhados() {
    let dict = global_dictionary().expect("catálogo");
    for e in dict.elements.iter().filter(|e| e.is_wireable()) {
        let item = library_item(1, &e.slug, 0, 0);
        let drawn: Vec<(i32, i32)> = get_parsed_svg(&e.slug)
            .expect("desenho")
            .terminals()
            .into_iter()
            .map(|p| (p.0.round() as i32, p.1.round() as i32))
            .collect();
        assert_eq!(item_pin_points(&item), drawn, "{}", e.slug);
    }
}

#[test]
fn bornes_nativos_na_meia_grelha() {
    let sub = SUB_GRID_UNITS as i32;
    for sym in symbol_catalog() {
        for pin in &sym.pins {
            assert_eq!(
                pin.conn_pos.0 % sub,
                0,
                "Simbolo {} pino {} ({}) X={} nao alinha a sub-grade {sub}",
                sym.tipo,
                pin.index,
                pin.default_label,
                pin.conn_pos.0
            );
            assert_eq!(
                pin.conn_pos.1 % sub,
                0,
                "Simbolo {} pino {} ({}) Y={} nao alinha a sub-grade {sub}",
                sym.tipo,
                pin.index,
                pin.default_label,
                pin.conn_pos.1
            );
        }
    }
}

#[test]
fn medidas_do_modulo_e_escala_dos_desenhos() {
    use rustsimu_core::export::{export_to_svg, ExportOptions};
    use rustsimu_core::model::*;
    use rustsimu_core::symbols::svg_symbol::{calculate_normalized_scale, parse_svg_content};

    // 1. Constantes padronizadas do Grid rígido e dimensões métricas / 300 DPI
    assert_eq!(GRID_MODULE_PX_300DPI, 48.0);
    assert_eq!(GRID_MODULE_UNITS, 6.0);

    assert_eq!(SUB_GRID_UNITS, 3.0);

    assert_eq!(TERMINAL_RADIUS_PX_300DPI, 4.0);
    assert_eq!(TERMINAL_RADIUS_UNITS, 0.5);

    // GridDensity reflete os passos padronizados
    assert_eq!(GridDensity::Fine.step(), 3);
    assert_eq!(GridDensity::Medium.step(), 6);
    assert_eq!(GridDensity::Coarse.step(), 12);

    // 2. Normalização de escala isotrópica para bornes (Regra Rígida de 4 mm / 6 unidades)
    // Símbolo nativo CADe_SIMU (30 px entre bornes) -> escala 1:5 = 0.20
    let native_terms = vec![(0.0, 0.0), (30.0, 0.0), (60.0, 0.0)];
    let scale_native = calculate_normalized_scale(&native_terms, true);
    assert_eq!(scale_native, 0.20);
    assert_eq!(30.0 * scale_native, 6.0); // 6.0 unidades = 4 mm

    // Símbolo padrão QET (20 px entre bornes) -> escala 6.0 / 20.0 = 0.30
    let qet_20px_terms = vec![(-20.0, 0.0), (0.0, 0.0), (20.0, 0.0)];
    let scale_20px = calculate_normalized_scale(&qet_20px_terms, false);
    assert_eq!(scale_20px, 0.30);
    assert_eq!(20.0 * scale_20px, 6.0); // 6.0 unidades = 4 mm

    // Símbolo externo largo (40 px entre bornes) -> escala 6.0 / 40.0 = 0.15
    let ext_40px_terms = vec![(0.0, 0.0), (40.0, 0.0), (80.0, 0.0)];
    let scale_40px = calculate_normalized_scale(&ext_40px_terms, false);
    assert_eq!(scale_40px, 0.15);
    assert_eq!(40.0 * scale_40px, 6.0); // 6.0 unidades = 4 mm

    // Símbolo externo de grande porte (80 px entre bornes) -> escala 6.0 / 80.0 = 0.075
    let ext_80px_terms = vec![(0.0, 0.0), (80.0, 0.0)];
    let scale_80px = calculate_normalized_scale(&ext_80px_terms, false);
    assert_eq!(scale_80px, 0.075);
    assert_eq!(80.0 * scale_80px, 6.0); // 6.0 unidades = 4 mm

    // Símbolo vertical (bobina com 40 px entre bornes) -> escala 12.0 / 40.0 = 0.30
    let coil_terms = vec![(0.0, -20.0), (0.0, 20.0)];
    let scale_coil = calculate_normalized_scale(&coil_terms, false);
    assert_eq!(scale_coil, 0.30);
    assert_eq!(40.0 * scale_coil, 12.0); // 12.0 unidades = 2 módulos

    // Bloco sem terminais (visual / PLC / montagem) -> escala padrão 0.30
    let block_no_terms = vec![];
    let scale_block = calculate_normalized_scale(&block_no_terms, false);
    assert_eq!(scale_block, 0.30);

    // 3. Teste em SVG dinâmico: parse_svg_content computa e aplica a escala
    let svg_xml = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100">
        <circle class="qet-terminal" cx="10" cy="50" r="1.8" />
        <circle class="qet-terminal" cx="50" cy="50" r="1.8" />
        <circle class="qet-terminal" cx="90" cy="50" r="1.8" />
    </svg>"#;
    let parsed = parse_svg_content(svg_xml).expect("SVG com 40px pitch deve compilar");
    assert_eq!(parsed.normalized_scale, 0.15);
    let (p1, _) = parsed.map_point(10.0, 50.0, 1.0);
    let (p2, _) = parsed.map_point(50.0, 50.0, 1.0);
    assert!(
        ((p2 - p1) - 6.0).abs() < 1e-4,
        "Pitch deve ser exatamente 6.0 unidades (4 mm)"
    );

    // 4. Exportação com show_terminals inclui bornes de raio padronizado (0.5 unidades * 8.0 = 4.0 px)
    let mut doc = SchematicDocument::default();
    doc.items
        .push(SchematicItem::new_symbol(1, 1000, 50, 50, "-M1"));
    let opts = ExportOptions {
        language: Default::default(),
        include_cajetin: false,
        show_terminals: true,
        monochrome: false,
        simulation: false,
        wires: Default::default(),
    };
    let svg_out = export_to_svg(&doc, None, opts);
    assert!(
        svg_out.contains("r=\"4.0\""),
        "Exportação SVG deve desenhar bornes com raio 4.0 px (diâmetro 8.0 px a 300 DPI)"
    );
}
