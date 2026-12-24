//! Peças da proposta A (motores, alimentações, fusíveis, disjuntores, contactores, interruptores, contactos
//! auxiliares, potência, relés eletrónicos, detetores, bobinas, temporizadores, lâmpadas, botões,
//! comandos, bornes e réguas): o desenho de cada estado e o que a simulação faz com ele.

use cade_simu_rs::export::{export_to_svg, ExportOptions};
use cade_simu_rs::model::{
    transform_offset_f32, ItemSimState, Potential, ProjectPage, SchematicDocument, SchematicItem,
};
use cade_simu_rs::sim::{
    blown_poles, is_item_momentary, press_component_on_sim, release_component_on_sim,
    set_manual_by_tag, step_simulation, step_simulation_pages,
};
use cade_simu_rs::svg_symbol::{get_parsed_svg, SvgFill, SvgShape};
use cade_simu_rs::symbols::{find_symbol, fine_line, symbol_catalog, value_label};

fn put(doc: &mut SchematicDocument, id: i32, tipo: i32, x: i32, y: i32, tag: &str) {
    let mut item = find_symbol(tipo).unwrap().instantiate(id, x, y, 0);
    item.tag = tag.to_string();
    doc.items.push(item);
}

/// Liga o borne `a.1` da peça `a.0` ao borne `b.1` da peça `b.0`.
fn wire(doc: &mut SchematicDocument, id: i32, a: (i32, usize), b: (i32, usize)) {
    let at = |(item, pin): (i32, usize)| {
        let i = doc.items.iter().find(|i| i.id == item).unwrap();
        find_symbol(i.tipo).unwrap().world_pins(i)[pin].2
    };
    let ((x1, y1), (x2, y2)) = (at(a), at(b));
    doc.items
        .push(SchematicItem::new_wire(id, 4000, x1, y1, x2, y2));
}

fn new_doc() -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    doc.items.clear();
    doc
}

/// Lâmpada (9008) entre dois bornes de uma peça.
fn lamp(doc: &mut SchematicDocument, id: i32, x: i32, item: i32, pins: (usize, usize)) {
    put(doc, id, 9008, x, 80, &format!("-H{id}"));
    wire(doc, id * 10, (item, pins.0), (id, 0));
    wire(doc, id * 10 + 1, (item, pins.1), (id, 1));
}

#[test]
fn as_180_pecas_tem_desenho_com_o_traco_da_proposta() {
    let pecas: Vec<_> = symbol_catalog()
        .iter()
        .filter(|s| fine_line(s.tipo))
        .collect();
    assert_eq!(pecas.len(), 180);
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
        // Só as alimentações, as resistências, o autotransformador, o encravamento e os bornes têm o
        // mesmo desenho nos dois estados.
        if !matches!(s.tipo, 1050..=1052 | 2009 | 3000..=3020 | 4011..=4017) {
            assert_ne!(idle, act, "{}", s.tipo);
        }
    }
}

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

/// Triângulos cheios (semicondutores a conduzir) da peça `id` no estado em que a simulação está,
/// numerados pela ordem do desenho de repouso.
fn conducting(doc: &SchematicDocument, id: i32) -> Vec<usize> {
    let triangles = |key: &str| -> Vec<(Vec<(f32, f32)>, SvgFill)> {
        get_parsed_svg(key)
            .unwrap_or_else(|| panic!("{key}"))
            .shapes
            .into_iter()
            .filter_map(|s| match s {
                SvgShape::Polygon { points, fill } => Some((points, fill)),
                _ => None,
            })
            .collect()
    };
    let item = doc.items.iter().find(|i| i.id == id).unwrap();
    let sym = find_symbol(item.tipo).unwrap();
    let st = doc.sim.get(id);
    let now = triangles(&sym.svg_for_item(item, true, &st, st.active).unwrap());
    let idle = triangles(sym.svg_paths().unwrap().0);
    assert_eq!(now.len(), idle.len());
    (0..idle.len())
        .filter(|&i| {
            let (_, fill) = now.iter().find(|(p, _)| *p == idle[i].0).unwrap();
            *fill == SvgFill::Solid
        })
        .collect()
}

#[test]
fn conversor_de_quatro_quadrantes_mostra_a_ponte_do_sentido() {
    // (peça, alimentação, fases)
    for (tipo, fonte, fases) in [(1058, 3003, 2), (1060, 3004, 3)] {
        let mut doc = new_doc();
        put(&mut doc, 1, fonte, 30, 20, "-X1");
        put(&mut doc, 2, tipo, 30, 60, "-U1");
        assert!(conducting(&doc, 2).is_empty(), "{tipo} sem tensão");
        for p in 0..fases {
            wire(&mut doc, 100 + p as i32, (1, p), (2, p));
        }
        step_simulation(&mut doc, 200);
        assert_eq!(conducting(&doc, 2), [0, 2], "{tipo} em avanço");

        doc.sim.get_mut(2).switch_pos = 2;
        step_simulation(&mut doc, 2000);
        assert!(doc.sim.get(2).drive_level_tenths < 0);
        assert_eq!(conducting(&doc, 2), [1, 2], "{tipo} em recuo");

        // Parado, o campo continua com tensão.
        doc.sim.get_mut(2).switch_pos = 3;
        step_simulation(&mut doc, 2000);
        step_simulation(&mut doc, 2000);
        assert_eq!(doc.sim.get(2).drive_level_tenths, 0);
        assert_eq!(conducting(&doc, 2), [2], "{tipo} parado");
    }
}

#[test]
fn motor_de_passo_mostra_a_saida_com_tensao_em_cada_passo() {
    // Saída positiva (índice do borne) de cada triângulo, pela ordem do desenho.
    for (tipo, saidas) in [
        (1065, [4, 5, 6, 7]),
        (1066, [4, 5, 6, 7]),
        (1067, [4, 5, 6, 7]),
    ] {
        let mut doc = new_doc();
        put(&mut doc, 1, 3010, 30, 0, "-X1");
        put(&mut doc, 2, 8000, 60, 30, "-S1");
        put(&mut doc, 3, tipo, 30, 60, "-U1");
        wire(&mut doc, 100, (1, 0), (3, 0));
        wire(&mut doc, 101, (1, 1), (3, 1));
        wire(&mut doc, 102, (1, 0), (2, 0));
        wire(&mut doc, 103, (2, 1), (3, 2));
        // Uma lâmpada entre cada saída e o 0 V diz quem está mesmo a alimentar.
        for (i, pin) in saidas.into_iter().enumerate() {
            let id = 10 + i as i32;
            put(
                &mut doc,
                id,
                9008,
                30 + 30 * i as i32,
                110,
                &format!("-H{id}"),
            );
            wire(&mut doc, id * 10, (3, pin), (id, 0));
            wire(&mut doc, id * 10 + 1, (1, 1), (id, 1));
        }
        assert!(conducting(&doc, 3).is_empty());
        let mut vistos = Vec::new();
        for passo in 0..4 {
            step_simulation(&mut doc, 40);
            let acesas: Vec<usize> = (0..4).filter(|i| doc.sim_active(10 + *i as i32)).collect();
            assert_eq!(conducting(&doc, 3), acesas, "{tipo}, passo {passo}");
            vistos.extend(acesas);
            press_component_on_sim(&mut doc, 2);
            step_simulation(&mut doc, 40);
            release_component_on_sim(&mut doc, 2);
        }
        vistos.sort_unstable();
        assert_eq!(
            vistos,
            [0, 1, 2, 3],
            "{tipo}: as quatro saídas, uma de cada vez"
        );
    }
}

#[test]
fn contator_inversor_mostra_o_led_do_sentido_e_bloqueia_com_as_duas_ordens() {
    let mut doc = new_doc();
    put(&mut doc, 1, 3010, 30, 0, "-X1");
    put(&mut doc, 2, 8000, 60, 30, "-S1");
    put(&mut doc, 3, 8000, 90, 30, "-S2");
    put(&mut doc, 4, 1073, 30, 60, "-K1");
    wire(&mut doc, 100, (1, 0), (2, 0));
    wire(&mut doc, 101, (1, 0), (3, 0));
    wire(&mut doc, 102, (2, 1), (4, 0));
    wire(&mut doc, 103, (3, 1), (4, 1));
    wire(&mut doc, 104, (1, 1), (4, 2));
    step_simulation(&mut doc, 40);
    assert!(conducting(&doc, 4).is_empty());

    press_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 40);
    assert_eq!(conducting(&doc, 4), [0, 2, 3, 4, 5, 6, 7], "avanço");

    press_component_on_sim(&mut doc, 3);
    step_simulation(&mut doc, 40);
    assert_eq!(conducting(&doc, 4), [0, 1], "as duas ordens: só os LED");

    release_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 40);
    assert_eq!(conducting(&doc, 4), [1, 2, 3, 4, 5, 6, 7], "recuo");
}

#[test]
fn exportacao_mostra_o_semicondutor_que_conduz() {
    let mut doc = new_doc();
    put(&mut doc, 1, 1058, 30, 20, "-U1");
    let st = doc.sim.get_mut(1);
    (st.active, st.drive_level_tenths) = (true, -1200);
    let opts = |simulation| ExportOptions {
        simulation,
        ..ExportOptions::default()
    };
    let avanco = {
        let mut d = doc.clone();
        d.sim.get_mut(1).drive_level_tenths = 1200;
        export_to_svg(&d, Some(&[1]), opts(true))
    };
    let recuo = export_to_svg(&doc, Some(&[1]), opts(true));
    assert_ne!(recuo, avanco);
    assert_ne!(recuo, export_to_svg(&doc, Some(&[1]), opts(false)));
    // O estado vê-se na forma: a peça não muda de cor.
    assert!(!recuo.contains("#16a34a"));
}

/// Fonte de 24 V, detetor de três fios e uma lâmpada entre a saída e cada polo: `10` acende com a
/// saída positiva (PNP) e `11` com a saída negativa (NPN).
fn detector_circuit(tipo: i32, output: &str) -> SchematicDocument {
    let mut doc = new_doc();
    put(&mut doc, 1, 3010, 30, 0, "-X1");
    put(&mut doc, 2, tipo, 30, 40, "-B1");
    doc.items[1].value = output.into();
    wire(&mut doc, 100, (1, 0), (2, 0));
    wire(&mut doc, 101, (1, 1), (2, 1));
    for (id, polo) in [(10, 1), (11, 0)] {
        put(&mut doc, id, 9008, 30 + 30 * (id - 10), 80, "-H");
        wire(&mut doc, id * 10, (2, 2), (id, 0));
        wire(&mut doc, id * 10 + 1, (1, polo), (id, 1));
    }
    doc
}

/// O contacto desenhado de um detetor: borne a que está ligado (`+` = 0, `−` = 1) e se está fechado.
fn drawn_contact(doc: &SchematicDocument, id: i32) -> (usize, bool) {
    let item = doc.items.iter().find(|i| i.id == id).unwrap();
    let st = doc.sim.get(id);
    let key = find_symbol(item.tipo)
        .unwrap()
        .svg_for_item(item, true, &st, st.active)
        .unwrap()
        .into_owned();
    let svg = get_parsed_svg(&key).unwrap();
    assert_eq!(svg.pens.len(), svg.shapes.len());
    // Barra do contacto fixo: `borne, canto, ponta`.
    let bar = svg
        .shapes
        .iter()
        .find_map(|s| match s {
            SvgShape::Polyline { points } if points.len() == 3 && points[0].0 == 0.0 => {
                Some(points.clone())
            }
            _ => None,
        })
        .unwrap();
    // A lâmina é a única linha inclinada que sai do eixo x = 0.
    let (tx, ty) = svg
        .shapes
        .iter()
        .find_map(|s| match s {
            SvgShape::Line { x1, y1, x2, y2, .. } if *x1 == 0.0 && *x2 != 0.0 && y1 != y2 => {
                Some((*x2, *y2))
            }
            _ => None,
        })
        .unwrap();
    let pin = usize::from(bar[0].1 > 48.0);
    let crosses = if pin == 0 {
        ty < bar[2].1
    } else {
        ty > bar[2].1
    };
    (pin, crosses && (0.0..=bar[2].0).contains(&tx))
}

#[test]
fn detetor_desenha_a_saida_que_a_simulacao_liga() {
    for tipo in [7500, 7506, 7512, 7520, 7526, 7532, 7550, 7559, 7570, 7582] {
        for (output, lamp, pin) in [("PNP", 10, 0), ("NPN", 11, 1)] {
            let mut doc = detector_circuit(tipo, output);
            for detected in [false, true] {
                doc.sim.get_mut(2).manual_latched = detected;
                step_simulation(&mut doc, 40);
                let case = format!("{tipo} {output}, detetou: {detected}");
                assert_eq!(conducting(&doc, 2).len(), usize::from(detected), "{case}");
                assert_eq!(
                    drawn_contact(&doc, 2),
                    (pin, doc.sim_active(lamp)),
                    "{case}"
                );
                assert!(
                    !doc.sim_active(21 - lamp),
                    "{case}: só a lâmpada da saída certa"
                );
            }
        }
    }
}

#[test]
fn detetor_sem_alimentacao_fica_em_repouso() {
    let mut doc = detector_circuit(7500, "PNP");
    doc.items.retain(|i| i.id != 101);
    doc.sim.get_mut(2).manual_latched = true;
    step_simulation(&mut doc, 40);
    assert!(conducting(&doc, 2).is_empty());
    assert_eq!(drawn_contact(&doc, 2), (0, false));
}

#[test]
fn detetor_em_dois_fios_fecha_entre_a_alimentacao_e_deixa_a_saida_solta() {
    let mut doc = new_doc();
    put(&mut doc, 1, 3010, 30, 0, "-X1");
    put(&mut doc, 2, 7500, 30, 30, "-B1");
    doc.items[1].value = "2F".into();
    put(&mut doc, 3, 9008, 30, 60, "-H1");
    wire(&mut doc, 100, (1, 0), (2, 0));
    wire(&mut doc, 101, (2, 1), (3, 0));
    wire(&mut doc, 102, (1, 1), (3, 1));
    for detected in [false, true] {
        doc.sim.get_mut(2).manual_latched = detected;
        step_simulation(&mut doc, 40);
        assert_eq!(doc.sim_active(3), detected);
        assert_eq!(drawn_contact(&doc, 2), (0, detected));
        assert_eq!(conducting(&doc, 2).len(), usize::from(detected));
    }
    let sym = find_symbol(7500).unwrap();
    let key = sym.svg_for_item(&doc.items[1], false, &Default::default(), false);
    let svg = get_parsed_svg(&key.unwrap()).unwrap();
    let has = |a: (f32, f32), b: (f32, f32)| {
        svg.shapes
            .iter()
            .any(|s| matches!(s, SvgShape::Polyline { points } if *points == [a, b]))
    };
    assert!(has((0.0, 60.0), (0.0, 76.0)), "o contacto segue para o −");
    assert!(
        has((34.0, 48.0), (44.0, 48.0)),
        "a saída acaba na borda da caixa"
    );
}

#[test]
fn barreira_mostra_o_emissor_a_emitir_e_o_recetor_a_receber() {
    let mut doc = new_doc();
    put(&mut doc, 1, 3010, 30, 0, "-X1");
    put(&mut doc, 2, 7551, 30, 30, "-B1E");
    put(&mut doc, 3, 3010, 90, 0, "-X2");
    put(&mut doc, 4, 7553, 90, 30, "-B1R");
    for (id, a, b) in [(100, 1, 2), (110, 3, 4)] {
        wire(&mut doc, id, (a, 0), (b, 0));
        wire(&mut doc, id + 1, (a, 1), (b, 1));
    }
    step_simulation(&mut doc, 40);
    assert_eq!(
        (conducting(&doc, 2).len(), conducting(&doc, 4).len()),
        (1, 1)
    );
    // Um clique no emissor tapa o feixe.
    press_component_on_sim(&mut doc, 2);
    step_simulation(&mut doc, 40);
    assert_eq!(
        (conducting(&doc, 2).len(), conducting(&doc, 4).len()),
        (0, 0)
    );
}

/// Fonte de 24 V com uma peça ligada: bornes 0 e 1 da peça ao `+` (fio 100) e ao `−` (fio 101).
/// A peça fica ao lado da fonte, para nenhum fio passar por cima de outro borne.
fn powered(tipo: i32) -> SchematicDocument {
    let mut doc = new_doc();
    put(&mut doc, 1, 3010, 30, 0, "-X1");
    put(&mut doc, 2, tipo, 45, 40, "-K1");
    wire(&mut doc, 100, (1, 0), (2, 0));
    wire(&mut doc, 101, (1, 1), (2, 1));
    doc
}

/// O desenho que a peça `id` tem agora na folha.
fn drawing(doc: &SchematicDocument, id: i32) -> String {
    let item = doc.items.iter().find(|i| i.id == id).unwrap();
    let st = doc.sim.get(id);
    find_symbol(item.tipo)
        .unwrap()
        .svg_for_item(item, true, &st, st.active)
        .unwrap()
        .into_owned()
}

/// O desenho mostra a peça atuada: tem mais do que o repouso, na cor do traço ou em raios.
fn drawn_on(doc: &SchematicDocument, id: i32) -> bool {
    let item = doc.items.iter().find(|i| i.id == id).unwrap();
    let idle = find_symbol(item.tipo)
        .unwrap()
        .svg_for_item(item, false, &Default::default(), false)
        .unwrap();
    get_parsed_svg(&drawing(doc, id)).unwrap().shapes.len()
        > get_parsed_svg(&idle).unwrap().shapes.len()
}

/// Liga ou corta um fio da folha, sem o apagar: cortado, fica longe de todos os bornes.
fn connect(doc: &mut SchematicDocument, id: i32, on: bool) {
    let w = doc.items.iter_mut().find(|i| i.id == id).unwrap();
    if on != (w.x1 < 1000) {
        let d = if on { -1000 } else { 1000 };
        w.x1 += d;
        w.x2 += d;
    }
    step_simulation(doc, 40);
}

#[test]
fn bobinas_lampadas_e_sinais_mostram_se_tem_tensao() {
    for tipo in [
        9000, 9003, 9004, 9005, 9006, 9007, 9008, 9009, 9010, 9011, 9012, 9013, 9015,
    ] {
        let mut doc = powered(tipo);
        for on in [true, false, true] {
            connect(&mut doc, 100, on);
            assert_eq!(drawn_on(&doc, 2), on, "{tipo}, com tensão: {on}");
        }
    }
}

#[test]
fn biestavel_guarda_o_estado_sem_tensao_ate_ao_reset() {
    let mut doc = powered(9001);
    wire(&mut doc, 102, (1, 0), (2, 2));
    wire(&mut doc, 103, (1, 1), (2, 3));
    connect(&mut doc, 102, false);
    assert!(drawn_on(&doc, 2), "set");
    connect(&mut doc, 100, false);
    assert!(drawn_on(&doc, 2), "sem tensão fica como estava");
    connect(&mut doc, 102, true);
    assert!(!drawn_on(&doc, 2), "reset");
}

#[test]
fn telerruptor_troca_a_cada_pulso_e_o_contador_enche_no_valor_programado() {
    let pulse = |doc: &mut SchematicDocument| {
        connect(doc, 100, true);
        connect(doc, 100, false);
        drawn_on(doc, 2)
    };
    let mut doc = powered(9002);
    connect(&mut doc, 100, false);
    assert_eq!([(); 3].map(|_| pulse(&mut doc)), [true, false, true]);

    let mut doc = powered(9016);
    doc.items[1].value = "3".into();
    connect(&mut doc, 100, false);
    assert_eq!([(); 4].map(|_| pulse(&mut doc)), [false, false, true, true]);
    assert_eq!(
        value_label(&doc.items[1]).2,
        "3",
        "conta pulsos, não segundos"
    );
    doc.items[1].tipo = 9004;
    assert_eq!(value_label(&doc.items[1]).2, "3s");
}

#[test]
fn interruptor_horario_enche_dentro_do_horario() {
    let mut doc = powered(9014);
    for (minutes, on) in [(7 * 60, false), (12 * 60, true), (19 * 60, false)] {
        doc.sim.sim_clock_minutes = minutes;
        step_simulation(&mut doc, 40);
        assert_eq!(drawn_on(&doc, 2), on, "{minutes} min");
    }
}

#[test]
fn sinaleiro_intermitente_apaga_se_a_cada_meio_periodo() {
    let mut doc = powered(9009);
    let mut lit = Vec::new();
    for _ in 0..40 {
        step_simulation(&mut doc, 50);
        lit.push(drawn_on(&doc, 2));
    }
    lit.dedup();
    assert!(lit.len() >= 4, "acende e apaga em 2 s: {lit:?}");
}

#[test]
fn projetos_antigos_perdem_a_marca_de_intermitente() {
    // (tipo, marca, valor) antes de abrir e o que fica.
    let cases = [
        (9008, 1, "0.5", (0, "")),
        (9009, 1, "1,25", (0, "")),
        (9008, 1, "24 V", (0, "24 V")),
        (9008, 0, "0.5", (0, "0.5")),
        (9008, 126, "", (126, "")),
        // Só nos sinalizadores: num detetor a marca é a saída NPN.
        (7551, 1, "NPN", (1, "NPN")),
    ];
    for (tipo, mark, value, (mark_after, value_after)) in cases {
        let mut item = SchematicItem::new_symbol(1, tipo, 60, 60, "-H1");
        (item.extra_int1, item.value) = (mark, value.to_string());
        let mut items = [item];
        cade_simu_rs::io::migrate_legacy_rustsimu_items(&mut items);
        let after = (items[0].extra_int1, items[0].value.as_str());
        assert_eq!(after, (mark_after, value_after), "{tipo} {value}");
    }
}

#[test]
fn bobina_com_retencao_e_temporizador_ciclico_mostram_a_sua_faixa() {
    let mut doc = powered(9000);
    step_simulation(&mut doc, 40);
    let plain = get_parsed_svg(&drawing(&doc, 2)).unwrap();
    doc.items[1].subvariant = 1;
    let latching = get_parsed_svg(&drawing(&doc, 2)).unwrap();
    assert_eq!(latching.shapes.len(), plain.shapes.len() + 2);
    assert_eq!(latching.pens.len(), latching.shapes.len());
    assert!(latching.shapes.iter().any(|s| matches!(
        s,
        SvgShape::Line { x1, y1, x2, y2, .. } if (*x1, *y1, *x2, *y2) == (-40.0, 64.0, -24.0, 32.0)
    )));

    (doc.items[1].tipo, doc.items[1].subvariant) = (9004, 2);
    assert_eq!(
        drawing(&doc, 2),
        find_symbol(9007).unwrap().svg_paths().unwrap().1
    );
}

#[test]
fn exportacao_da_a_cor_escolhida_a_lampada_acesa() {
    let mut doc = powered(9008);
    let export = |doc: &SchematicDocument, simulation, monochrome| {
        let opts = ExportOptions {
            simulation,
            monochrome,
            ..ExportOptions::default()
        };
        export_to_svg(doc, Some(&[2]), opts)
    };
    let blue = r##"fill="#2563eb""##;
    doc.items[1].color = 4;
    step_simulation(&mut doc, 40);
    let lit = export(&doc, true, false);
    let after_lens = &lit[lit.find(blue).expect("lente azul")..];
    assert!(
        after_lens.matches("<line").count() >= 2,
        "o X fica por cima da luz"
    );
    assert!(!export(&doc, false, false).contains(blue), "sem simulação");
    assert!(!export(&doc, true, true).contains(blue), "a preto");
    connect(&mut doc, 100, false);
    assert!(!export(&doc, true, false).contains(blue), "apagada");
    // Um sinal sonoro a tocar não acende.
    let mut doc = powered(9012);
    doc.items[1].color = 4;
    step_simulation(&mut doc, 40);
    assert!(drawn_on(&doc, 2) && !export(&doc, true, false).contains(blue));
}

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
fn o_disparo_liberta_o_encravamento_e_vale_em_todas_as_folhas() {
    use cade_simu_rs::sim::commands::{is_protection, protection_label, sheet_commands};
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
            for ends in [(4.0, above), (below, 44.0)] {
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

/// Folha com as 157 peças em repouso e acionadas, para ver à vista:
/// `RUSTSIMU_PROVA=<pasta> cargo test --test proposta_a_tests prova -- --ignored`.
#[test]
#[ignore = "gera SVG para rever à vista"]
fn prova() {
    let dir = std::path::PathBuf::from(std::env::var("RUSTSIMU_PROVA").expect("RUSTSIMU_PROVA"));
    for (nome, faixa) in [
        ("potencia", 1050..=1067),
        ("reles", 1070..=1076),
        ("supervisores", 9040..=9045),
        ("detetores", 7500..=7600),
        ("bobinas", 9000..=9016),
        ("alimentacoes", 3000..=3020),
        ("fusiveis", 5000..=5009),
        ("disjuntores", 6000..=6014),
        ("contactos", 7000..=7015),
        ("botoes", 8000..=8034),
        ("bornes", 4011..=4017),
    ] {
        for ativo in [false, true] {
            let mut doc = new_doc();
            let pecas = symbol_catalog()
                .iter()
                .filter(|s| fine_line(s.tipo) && faixa.contains(&s.tipo));
            for (i, s) in pecas.enumerate() {
                let (x, y) = (20 + (i as i32 % 7) * 54, 20 + (i as i32 / 7) * 33);
                let id = i as i32 + 1;
                doc.items.push(s.instantiate(id, x, y, 0));
                let st = doc.sim.get_mut(id);
                st.active = ativo && !(5000..=5004).contains(&s.tipo);
                st.manual_latched = ativo;
                st.sensor_triggered = ativo;
                st.potential = Potential::DcPos;
            }
            let ids: Vec<i32> = doc.items.iter().map(|i| i.id).collect();
            let opts = ExportOptions {
                simulation: ativo,
                show_terminals: true,
                ..ExportOptions::default()
            };
            let svg = export_to_svg(&doc, Some(&ids), opts);
            std::fs::write(dir.join(format!("{nome}-{}.svg", ativo as u8)), svg).unwrap();
        }
    }
}

/// Os motores com veio, sem o freio (1009).
const MOTORES: [i32; 12] = [
    1000, 1001, 1002, 1003, 1004, 1005, 1006, 1007, 1008, 1010, 1011, 1012,
];

/// Ângulos da cauda e da ponta da seta de giro, como se veem na folha (graus, sentido horário).
/// `None` se o desenho não tem seta.
fn arrow(item: &SchematicItem, st: &ItemSimState) -> Option<(f32, f32)> {
    let sym = find_symbol(item.tipo).unwrap();
    let svg = get_parsed_svg(&sym.svg_for_item(item, true, st, st.active).unwrap()).unwrap();
    let (cx, cy) = (svg.shapes.iter())
        .filter_map(|s| match s {
            SvgShape::Circle {
                cx,
                cy,
                r,
                is_terminal: false,
                ..
            } => Some((*r, (*cx, *cy))),
            _ => None,
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .unwrap()
        .1;
    let seen = |(x, y): (f32, f32)| {
        let (dx, dy) = transform_offset_f32(x - cx, y - cy, item.orientation);
        dy.atan2(dx).to_degrees()
    };
    let arcs: Vec<_> = (svg.shapes.iter())
        .filter_map(|s| match s {
            SvgShape::Polyline { points } => Some(seen(points[0])),
            _ => None,
        })
        .collect();
    let heads: Vec<_> = (svg.shapes.iter())
        .filter_map(|s| match s {
            SvgShape::Polygon { points, .. } => Some(seen(points[0])),
            _ => None,
        })
        .collect();
    assert_eq!(arcs.len(), heads.len(), "{}", item.tipo);
    assert!(arcs.len() < 2, "{}: uma só seta", item.tipo);
    Some((*arcs.first()?, heads[0]))
}

/// Diferença entre dois ângulos, de -180 a 180.
fn turned(from: f32, to: f32) -> f32 {
    (to - from + 540.0).rem_euclid(360.0) - 180.0
}

#[test]
fn a_seta_do_motor_aponta_para_onde_ele_gira_em_qualquer_posicao() {
    for tipo in MOTORES {
        for orientation in 0..8 {
            let item = find_symbol(tipo)
                .unwrap()
                .instantiate(1, 60, 60, orientation);
            for dir in [1i8, -1] {
                let at = |angle: i32| {
                    let st = ItemSimState {
                        active: true,
                        motor_dir: dir,
                        stepper_angle_tenths: angle.rem_euclid(3600),
                        ..Default::default()
                    };
                    arrow(&item, &st).expect("motor a girar")
                };
                let name = format!("{tipo}, posição {orientation}, sentido {dir}");
                let sign = f32::from(dir);
                for angle in [0, 450, 1870, 3500] {
                    let (tail, head) = at(angle);
                    // A ponta está à frente da cauda, 110° no sentido do giro.
                    assert!((turned(tail, head) * sign - 110.0).abs() < 1.0, "{name}");
                    // E a seta inteira avança para esse lado.
                    let next = at(angle + i32::from(dir) * 72);
                    assert!((turned(head, next.1) * sign - 7.2).abs() < 0.1, "{name}");
                }
            }
        }
    }
}

#[test]
fn motor_sem_giro_nao_tem_seta() {
    use cade_simu_rs::model::MotorMode;
    for tipo in MOTORES {
        let sym = find_symbol(tipo).unwrap();
        let item = sym.instantiate(1, 60, 60, 0);
        let stopped = ItemSimState::default();
        let braked = ItemSimState {
            motor_mode: MotorMode::Braked,
            ..stopped
        };
        let fault = ItemSimState {
            fault: true,
            ..stopped
        };
        for st in [stopped, braked, fault] {
            assert_eq!(arrow(&item, &st), None, "{tipo}");
        }
        // Fora da simulação também não, seja qual for o estado que ficou guardado.
        let turning = ItemSimState {
            active: true,
            motor_dir: 1,
            ..stopped
        };
        let key = sym.svg_for_item(&item, false, &turning, true).unwrap();
        assert_eq!(key, sym.svg_paths().unwrap().0, "{tipo}");
    }
}

/// Rede trifásica (3004, peça 1) ligada a três bornes de um motor (peça 2), pela ordem dada.
fn three_phase_motor(tipo: i32, first: usize, order: [usize; 3]) -> SchematicDocument {
    let mut doc = new_doc();
    put(&mut doc, 1, 3004, 60, 20, "-X1");
    // Ao lado da rede: um fio a direito até aos bornes de baixo passaria pelos de cima.
    put(&mut doc, 2, tipo, 107, 60, "-M1");
    for (k, phase) in order.into_iter().enumerate() {
        wire(&mut doc, 10 + k as i32, (1, phase), (2, first + k));
    }
    // No Dahlander, a alta velocidade pede os bornes da baixa ligados em estrela.
    if tipo == 1003 && first == 4 {
        wire(&mut doc, 20, (2, 0), (2, 1));
        wire(&mut doc, 21, (2, 1), (2, 2));
    }
    doc
}

/// Graus que a seta andou em `steps` passos de 40 ms, com sinal.
fn degrees_in(doc: &mut SchematicDocument, steps: usize) -> f32 {
    step_simulation(doc, 40);
    let head = |doc: &SchematicDocument| arrow(&doc.items[1], &doc.sim.get(2)).unwrap().1;
    let (mut before, mut total) = (head(doc), 0.0);
    for _ in 0..steps {
        step_simulation(doc, 40);
        let now = head(doc);
        total += turned(before, now);
        before = now;
    }
    total
}

#[test]
fn trocar_duas_fases_inverte_a_seta_e_a_alta_velocidade_anda_ao_dobro() {
    let near = |a: f32, b: f32| assert!((a - b).abs() < 1.0, "{a} em vez de {b}");
    // 25 passos de 40 ms: um segundo, meia volta.
    near(
        degrees_in(&mut three_phase_motor(1000, 0, [0, 1, 2]), 25),
        180.0,
    );
    near(
        degrees_in(&mut three_phase_motor(1000, 0, [1, 0, 2]), 25),
        -180.0,
    );
    for tipo in [1003, 1005] {
        near(
            degrees_in(&mut three_phase_motor(tipo, 0, [0, 1, 2]), 25),
            120.0,
        );
        near(
            degrees_in(&mut three_phase_motor(tipo, 4, [0, 1, 2]), 25),
            240.0,
        );
        near(
            degrees_in(&mut three_phase_motor(tipo, 4, [1, 0, 2]), 25),
            -240.0,
        );
    }
    // A exportação mostra o sentido.
    let picture = |order| {
        let mut doc = three_phase_motor(1000, 0, order);
        step_simulation(&mut doc, 40);
        let opts = ExportOptions {
            simulation: true,
            ..Default::default()
        };
        export_to_svg(&doc, Some(&[2]), opts)
    };
    assert_ne!(picture([0, 1, 2]), picture([1, 0, 2]));
}

#[test]
fn motor_alimentado_por_outra_folha_tambem_gira() {
    // Folha 1: rede e três saídas de referência. Folha 2: três entradas e o motor.
    let mut supply = new_doc();
    put(&mut supply, 1, 3004, 60, 20, "-X1");
    let mut load = new_doc();
    put(&mut load, 2, 1000, 60, 60, "-M1");
    for n in 0..3 {
        let id = 20 + n as i32;
        let tag = format!("L{}", n + 1);
        for (doc, tipo, pin) in [(&mut supply, 4013, (1, n)), (&mut load, 4014, (2, n))] {
            let i = doc.items.iter().find(|i| i.id == pin.0).unwrap();
            let (x, y) = find_symbol(i.tipo).unwrap().world_pins(i)[pin.1].2;
            // Um fio curto leva o borne ao ponto da referência.
            let far = if tipo == 4013 { y + 6 } else { y - 6 };
            doc.items
                .push(SchematicItem::new_wire(id + 10, 4000, x, y, x, far));
            let mut reference = SchematicItem::new_junction(id, x, far);
            reference.tipo = tipo;
            reference.tag = tag.clone();
            doc.items.push(reference);
        }
    }
    let mut pages = vec![
        ProjectPage::new(1, "Potência", supply),
        ProjectPage::new(2, "Motor", load),
    ];
    for _ in 0..26 {
        step_simulation_pages(&mut pages, 40);
    }
    let st = pages[1].doc.sim.get(2);
    assert_eq!(st.motor_dir, 1);
    assert!(
        (1700..=1900).contains(&st.stepper_angle_tenths),
        "{}",
        st.stepper_angle_tenths
    );
}
