//! O que uma folha faz nas outras: bobinas, contactos e referências de potencial.

use crate::comum::{pin, sheet};
use rustsimu_core::model::{ProjectPage, SchematicDocument, SchematicItem};
use rustsimu_core::sim::step_simulation_pages;

#[test]
fn bobina_e_referencias_4013_4014_passam_de_folha() {
    // Folha 1: fonte L1 -> botao fechado -> bobina -KM1 e referencia de saida 4013 "BUS_A"
    let mut doc1 = SchematicDocument::default();
    let l1 = SchematicItem::new_symbol(1, 3000, 30, 12, "");
    let n1 = SchematicItem::new_symbol(2, 3001, 30, 90, "");
    let sw = SchematicItem::new_symbol(3, 8008, 30, 24, "-S1");
    let coil = SchematicItem::new_symbol(4, 9000, 30, 54, "-KM1");
    let mut out_ref = SchematicItem::new_junction(5, 48, 42);
    out_ref.tipo = 4013;
    out_ref.tag = "BUS_A".to_string();

    let s_in = pin(8008, 30, 24, 0);
    let s_out = pin(8008, 30, 24, 1);
    let k_a1 = pin(9000, 30, 54, 0);
    let k_a2 = pin(9000, 30, 54, 1);

    doc1.items.extend([
        l1,
        n1,
        sw,
        coil,
        out_ref,
        SchematicItem::new_wire(6, 4000, 30, 12, s_in.0, s_in.1),
        SchematicItem::new_wire(7, 4000, s_out.0, s_out.1, k_a1.0, k_a1.1),
        SchematicItem::new_wire(8, 4000, k_a1.0, 42, 48, 42),
        SchematicItem::new_wire(9, 4009, k_a2.0, k_a2.1, 30, 90),
    ]);
    doc1.sim.get_mut(3).manual_latched = true;

    // Folha 2: contato -KM1 alimentando -H1, e referencia de entrada 4014 "BUS_A" alimentando -H2
    let mut doc2 = SchematicDocument::default();
    let p2_l1 = SchematicItem::new_symbol(101, 3000, 30, 12, "");
    let p2_n1 = SchematicItem::new_symbol(102, 3001, 90, 108, "");
    let km_no = SchematicItem::new_symbol(103, 7000, 30, 24, "-KM1");
    let h1 = SchematicItem::new_symbol(104, 9008, 30, 60, "-H1");
    let mut in_ref = SchematicItem::new_junction(105, 90, 12);
    in_ref.tipo = 4014;
    in_ref.tag = "BUS_A".to_string();
    let h2 = SchematicItem::new_symbol(106, 9008, 90, 60, "-H2");

    doc2.items.extend([
        p2_l1,
        p2_n1,
        km_no,
        h1,
        in_ref,
        h2,
        SchematicItem::new_wire(
            107,
            4000,
            30,
            12,
            pin(7000, 30, 24, 0).0,
            pin(7000, 30, 24, 0).1,
        ),
        SchematicItem::new_wire(
            108,
            4000,
            pin(7000, 30, 24, 1).0,
            pin(7000, 30, 24, 1).1,
            pin(9008, 30, 60, 0).0,
            pin(9008, 30, 60, 0).1,
        ),
        SchematicItem::new_wire(
            109,
            4000,
            90,
            12,
            pin(9008, 90, 60, 0).0,
            pin(9008, 90, 60, 0).1,
        ),
        SchematicItem::new_wire(
            110,
            4009,
            pin(9008, 30, 60, 1).0,
            pin(9008, 30, 60, 1).1,
            30,
            108,
        ),
        SchematicItem::new_wire(111, 4009, 30, 108, 90, 108),
        SchematicItem::new_wire(
            112,
            4009,
            pin(9008, 90, 60, 1).0,
            pin(9008, 90, 60, 1).1,
            90,
            108,
        ),
    ]);

    let mut pages = vec![
        ProjectPage::new(1, "Comando", doc1),
        ProjectPage::new(2, "Potencia/Sinal", doc2),
    ];

    step_simulation_pages(&mut pages, 40);
    assert!(pages[0].doc.sim.get(4).active, "-KM1 na Folha 1 ativo");
    assert!(
        pages[1].doc.sim.get(104).active,
        "-H1 na Folha 2 deve acender via contato -KM1"
    );
    assert!(
        pages[1].doc.sim.get(106).active,
        "-H2 na Folha 2 deve acender via referencia cruzada 4013/4014 BUS_A"
    );

    // Ao abrir a chave na Folha 1, bobina e potenciais cruzados devem desligar sem latch indevido
    pages[0].doc.sim.get_mut(3).manual_latched = false;
    step_simulation_pages(&mut pages, 40);
    assert!(!pages[0].doc.sim.get(4).active);
    assert!(!pages[1].doc.sim.get(104).active);
    assert!(
        !pages[1].doc.sim.get(106).active,
        "Referencia cruzada 4013/4014 deve desligar ao abrir fonte na Folha 1"
    );
}

/// Duas folhas com o mesmo id de peça: os comandos de uma não mexem na outra.
#[test]
fn os_comandos_de_cada_folha() {
    use rustsimu_core::sim::commands::sheet_commands;
    use rustsimu_core::sim::{press_component_on_sim, release_component_on_sim, simulated_pages};
    let mut pages = [
        ProjectPage::new(1, "A", sheet("", &[(1, 8000, "-S1"), (2, 8010, "-S2")])),
        ProjectPage::new(2, "B", sheet("", &[(1, 8000, "-S9")])),
    ];
    let tags = |active, all| -> Vec<(usize, String)> {
        simulated_pages(pages.len(), active, all)
            .flat_map(|p| {
                let (controls, _) = sheet_commands(&pages[p].doc);
                controls.into_iter().map(move |i| (p, i.tag.clone()))
            })
            .collect()
    };
    let every = [(0, "-S1"), (0, "-S2"), (1, "-S9")].map(|(p, t)| (p, t.to_string()));
    assert_eq!(tags(0, true), every);
    assert_eq!(tags(1, true), every, "os mesmos em qualquer folha");
    assert_eq!(tags(1, false), every[2..], "uma folha só mostra os dela");

    let held = |pages: &[ProjectPage], p: usize, id| pages[p].doc.sim.get(id).manual_latched;
    press_component_on_sim(&mut pages[0].doc, 1);
    assert!(held(&pages, 0, 1) && !held(&pages, 1, 1));
    release_component_on_sim(&mut pages[0].doc, 1);
    assert!(!held(&pages, 0, 1), "o botão volta");
    press_component_on_sim(&mut pages[0].doc, 2);
    release_component_on_sim(&mut pages[0].doc, 2);
    assert!(held(&pages, 0, 2), "o interruptor fica");
}

/// Um temporizador numa folha segura o contacto dele noutra, passo após passo, enquanto está ligado.
#[test]
fn o_contacto_de_um_temporizador_de_outra_folha_nao_larga() {
    let wire =
        |id, a: (i32, i32), b: (i32, i32)| SchematicItem::new_wire(id, 4000, a.0, a.1, b.0, b.1);
    let built = |items: Vec<SchematicItem>| {
        let mut doc = SchematicDocument::default();
        doc.items.extend(items);
        doc
    };
    // Folha 1: L1 -> -KT1 (1 s) -> N. Folha 2: L1 -> contacto -KT1 -> -H1 -> N.
    let mut timer = SchematicItem::new_symbol(3, 9004, 30, 60, "-KT1");
    timer.value = "1".to_string();
    let first = built(vec![
        SchematicItem::new_symbol(1, 3000, 30, 12, ""),
        SchematicItem::new_symbol(2, 3001, 30, 120, ""),
        timer,
        wire(4, (30, 12), pin(9004, 30, 60, 0)),
        wire(5, pin(9004, 30, 60, 1), (30, 120)),
    ]);
    let second = built(vec![
        SchematicItem::new_symbol(1, 3000, 30, 12, ""),
        SchematicItem::new_symbol(2, 3001, 30, 120, ""),
        SchematicItem::new_symbol(3, 7004, 30, 24, "-KT1"),
        SchematicItem::new_symbol(4, 9008, 30, 60, "-H1"),
        wire(5, (30, 12), pin(7004, 30, 24, 0)),
        wire(6, pin(7004, 30, 24, 1), pin(9008, 30, 60, 0)),
        wire(7, pin(9008, 30, 60, 1), (30, 120)),
    ]);
    let mut pages = vec![
        ProjectPage::new(1, "Comando", first),
        ProjectPage::new(2, "Sinal", second),
    ];
    for step in 1..=30 {
        step_simulation_pages(&mut pages, 100);
        let (timer, sim) = (pages[0].doc.sim.get(3), &pages[1].doc.sim);
        let on = timer.active && timer.timer_elapsed_ms >= 1000;
        assert_eq!(on, step >= 10, "o temporizador no passo {step}");
        assert_eq!(sim.get(3).active, on, "o contacto no passo {step}");
        assert_eq!(sim.get(4).active, on, "a lâmpada no passo {step}");
    }
}
