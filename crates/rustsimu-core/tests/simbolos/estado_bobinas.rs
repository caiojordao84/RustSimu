//! O desenho de bobinas, temporizadores e sinaleiros em cada estado, contra o que a simulação
//! faz.

use crate::bancada::{connect, drawing, new_doc, put, wire};
use rustsimu_core::export::{export_to_svg, ExportOptions};
use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::sheet::tag::value_label;
use rustsimu_core::sim::step_simulation;
use rustsimu_core::symbols::find_symbol;
use rustsimu_core::symbols::svg_symbol::{get_parsed_svg, SvgShape};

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
        rustsimu_core::files::io::migrate_legacy_rustsimu_items(&mut items);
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
