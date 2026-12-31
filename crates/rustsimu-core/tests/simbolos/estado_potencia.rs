//! O desenho da eletrónica de potência e dos detetores em cada estado, contra o que a simulação
//! faz.

use crate::bancada::{new_doc, put, wire};
use rustsimu_core::export::{export_to_svg, ExportOptions};
use rustsimu_core::model::SchematicDocument;
use rustsimu_core::sim::{press_component_on_sim, release_component_on_sim, step_simulation};
use rustsimu_core::symbols::find_symbol;
use rustsimu_core::symbols::svg_symbol::{get_parsed_svg, SvgFill, SvgShape};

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

/// Fonte de 24 V, detetor de três fios e uma lâmpada entre a saída e cada polo: `10` acende com a
/// saída positiva (PNP) e `11` com a saída negativa (NPN).
fn detector_circuit(tipo: i32, output: &str) -> SchematicDocument {
    let mut doc = new_doc();
    put(&mut doc, 1, 3010, 30, 0, "-X1");
    put(&mut doc, 2, tipo, 30, 40, "-B1");
    doc.items[1].value = output.into();
    wire(&mut doc, 200, (1, 0), (2, 0));
    wire(&mut doc, 201, (1, 1), (2, 1));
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

#[test]
fn detetor_desenha_a_saida_que_a_simulacao_liga() {
    for tipo in [
        7500, 7506, 7512, 7520, 7526, 7532, 7550, 7559, 7570, 7577, 7582,
    ] {
        for (output, lamp, pin) in [("PNP", 10, 0), ("NPN", 11, 1)] {
            for detected in [false, true] {
                let mut doc = detector_circuit(tipo, output);
                doc.sim.get_mut(2).manual_latched = detected;
                step_simulation(&mut doc, 40);
                if !doc.sim_active(2) {
                    // Com a saída aberta, as duas cargas ficam em série e acendem as duas.
                    let other = 21 - lamp;
                    let gone = [other, other * 10, other * 10 + 1];
                    doc.items.retain(|i| !gone.contains(&i.id));
                    doc.sim.get_mut(other).active = false;
                    step_simulation(&mut doc, 40);
                }
                let case = format!("{tipo} {output}, detetou: {detected}");
                // O triângulo do pressostato diz que é de ar, e fica sempre vazio.
                let filled = detected && tipo != 7577;
                assert_eq!(conducting(&doc, 2).len(), usize::from(filled), "{case}");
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
    doc.items.retain(|i| i.id != 201);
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
        has((34.0, 48.0), (48.0, 48.0)),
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
