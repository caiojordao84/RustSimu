//! Válvulas de ar, tubos e pressostatos.

use crate::bancada::{example, press, Bench, CONTACT_NO, LAMP};
use fluidos::contrato::NoFluido;
use rustsimu_core::model::SchematicItem;
use rustsimu_core::symbols::dictionary::global_concept_dictionary;
use rustsimu_core::symbols::pneu::pressao::{pintura, texto, Pintura};
use rustsimu_core::symbols::pneu::{hidraulica as h, svg_v1_classe};

#[test]
fn vias_das_valvulas_de_ar_tem_os_nomes_da_norma() {
    let names = |class: &str| {
        let mut n: Vec<String> = svg_v1_classe(class, false)
            .unwrap()
            .1
            .into_iter()
            .map(|p| p.nome)
            .collect();
        n.sort();
        n
    };
    assert_eq!(names("PVWP4"), ["1", "12", "14", "2", "3", "4", "5"]);
    assert_eq!(
        names("PVWP3"),
        ["1", "14", "2", "3", "4", "5"],
        "piloto e mola"
    );
    assert_eq!(
        names("PVWE3"),
        ["1", "2", "3", "4", "5"],
        "solenoide não é via de ar"
    );
    assert_eq!(names("PVG2"), ["1", "12", "2", "3"]);
}

#[test]
fn bornes_desenhados_sao_os_bornes_simulados() {
    rustsimu_core::symbols::pneu::palette::ensure_svg_registrados();
    for concept in global_concept_dictionary().concepts() {
        let Some(class) = concept.fluidsim_class.as_deref() else {
            continue;
        };
        let Some((svg, ports)) = svg_v1_classe(class, false) else {
            continue;
        };
        let parsed = rustsimu_core::symbols::svg_symbol::parse_svg_content(&svg).unwrap();
        let mut drawn: Vec<(i32, i32)> = parsed
            .terminals()
            .iter()
            .map(|t| (t.0.round() as i32, t.1.round() as i32))
            .collect();
        let mut declared: Vec<(i32, i32)> = ports.iter().map(|p| (p.x, p.y)).collect();
        drawn.sort_unstable();
        declared.sort_unstable();
        assert_eq!(drawn, declared, "{class}");
    }
}

#[test]
fn valvula_pilotada_comuta_pela_pressao_e_guarda_a_posicao() {
    let mut b = Bench::new(1);
    b.part_on(0, "PPE1", "F1", (0, 300), ["", ""]);
    b.part_on(0, "PVWM1", "S1", (60, 200), ["", ""]);
    b.part_on(0, "PVWM1", "S2", (180, 206), ["", ""]);
    b.part_on(0, "PVWP4", "V1", (120, 102), ["", ""]);
    b.part_on(0, "PAL2", "A1", (126, 12), ["", ""]);
    for target in ["S1", "S2", "V1"] {
        b.tube_on(0, ("F1", "1"), (target, "1"));
    }
    b.tube_on(0, ("S1", "2"), ("V1", "14"));
    b.tube_on(0, ("S2", "2"), ("V1", "12"));
    let cyl: Vec<String> = svg_v1_classe("PAL2", false)
        .unwrap()
        .1
        .into_iter()
        .map(|p| p.nome)
        .collect();
    b.tube_on(0, ("V1", "4"), ("A1", &cyl[0]));
    b.tube_on(0, ("V1", "2"), ("A1", &cyl[1]));

    b.run(10);
    let start = b.stroke("A1");
    let (first, second) = if start == 0 {
        ("S1", "S2")
    } else {
        ("S2", "S1")
    };
    b.switch(first, true);
    b.run(3);
    b.switch(first, false);
    b.run(20);
    assert_eq!(b.stroke("A1"), 1000 - start, "o impulso basta para comutar");
    b.switch(second, true);
    b.run(3);
    b.switch(second, false);
    b.run(20);
    assert_eq!(b.stroke("A1"), start);
}

#[test]
fn valvula_de_piloto_e_mola_volta_sem_pressao() {
    let mut b = Bench::new(1);
    b.part_on(0, "PPE1", "F1", (0, 300), ["", ""]);
    b.part_on(0, "PVWM1", "S1", (60, 200), ["", ""]);
    b.part_on(0, "PVWP1", "V1", (120, 102), ["", ""]);
    b.part_on(0, "PAL1", "A1", (126, 12), ["", ""]);
    b.tube_on(0, ("F1", "1"), ("S1", "1"));
    b.tube_on(0, ("F1", "1"), ("V1", "1"));
    b.tube_on(0, ("S1", "2"), ("V1", "12"));
    let chamber = svg_v1_classe("PAL1", false).unwrap().1[0].nome.clone();
    b.tube_on(0, ("V1", "2"), ("A1", &chamber));
    b.run(5);
    assert_eq!(b.stroke("A1"), 0);
    b.switch("S1", true);
    b.run(80);
    assert_eq!(b.stroke("A1"), 1000);
    b.switch("S1", false);
    b.run(80);
    assert_eq!(b.stroke("A1"), 0);
}

#[test]
fn valvula_de_impulso_guarda_a_posicao_sem_tensao() {
    let mut b = example("../../Projetos/Ciclo Eletropneumático.json");
    // Sem -S2 no cilindro não há ordem de recuo.
    for item in &mut b.doc(0).items {
        if item.tag == "-A1" {
            item.set_fluid_links("-S1", "");
        }
    }
    b.run(2);
    b.switch("-S0", true);
    b.run(1);
    b.switch("-S0", false);
    b.run(40);
    assert!(!b.active("-Y1"));
    assert_eq!(b.stroke("-A1"), 1000);
}

#[test]
fn pressostato_de_ar_tambem_fecha_o_seu_contacto() {
    let mut b = Bench::new(1);
    b.part_on(0, "PPE1", "F1", (0, 120), ["", ""]);
    b.part_on(0, "PVWM1", "S1", (60, 60), ["", ""]);
    b.part_on(0, "PSW1", "B1", (120, 12), ["", ""]);
    let inlet = svg_v1_classe("PSW1", false).unwrap().1[0].nome.clone();
    b.tube_on(0, ("F1", "1"), ("S1", "1"));
    b.tube_on(0, ("S1", "2"), ("B1", &inlet));
    b.branch_on(0, 300, (CONTACT_NO, "B1"), (LAMP, "H1"));
    b.run(5);
    assert!(!b.active("H1"));
    b.switch("S1", true);
    b.run(5);
    assert!(b.active("H1"));
}

/// O contacto 13–14 desenhado no pressostato de ar também se liga por cabos, sem TAG.
#[test]
fn pressostato_de_ar_fecha_o_contacto_dos_seus_bornes() {
    let mut b = Bench::new(1);
    b.part_on(0, "PPE1", "F1", (0, 120), ["", ""]);
    b.part_on(0, "PVWM1", "S1", (60, 60), ["", ""]);
    b.part_on(0, "PSW1", "B1", (120, 300), ["", ""]);
    b.tube_on(0, ("F1", "1"), ("S1", "1"));
    b.tube_on(0, ("S1", "2"), ("B1", "1"));
    let (c13, c14) = (b.port_on(0, "B1", "13"), b.port_on(0, "B1", "14"));
    assert_eq!((c13, c14), ((117, 291), (123, 291)));
    let doc = b.doc(0);
    for (tipo, tag, at) in [
        (3008, "", (117, 270)),
        (LAMP, "H1", (150, 291)),
        (3009, "", (150, 320)),
    ] {
        let mut item = SchematicItem::new_wire(doc.next_id(), tipo, at.0, at.1, 0, 0);
        item.tag = tag.into();
        doc.items.push(item);
    }
    for (a, z) in [
        ((117, 270), c13),
        (c14, (150, 291)),
        ((150, 303), (150, 320)),
    ] {
        let id = doc.next_id();
        doc.items
            .push(SchematicItem::new_wire(id, 4000, a.0, a.1, z.0, z.1));
    }
    b.run(5);
    assert!(!b.active("H1"), "sem ar o contacto está aberto");
    b.switch("S1", true);
    b.run(5);
    assert!(b.active("H1"), "com ar fecha 13–14");
}

#[test]
fn pressostato_de_ar_respeita_a_pressao_de_ajuste_e_ignora_o_vacuo() {
    let mut b = Bench::new(1);
    b.part("PPE1", "F1", (60, 120));
    b.part("PVWM1", "S1", (60, 90));
    b.part("PAV1", "V1", (84, 90));
    b.part("PSW1", "B1", (60, 30));
    b.part("PSW1", "B2", (120, 30));
    b.part("PSW1", "B3", (180, 30));
    b.tube(("F1", "1"), ("S1", "1"), false);
    b.tube(("S1", "2"), ("V1", "1"), false);
    b.tube(("S1", "2"), ("B1", "1"), false);
    b.tube(("S1", "2"), ("B2", "1"), false);
    // B3 fica na linha de vácuo do gerador.
    b.tube(("V1", "2"), ("B3", "1"), false);
    let id = |b: &mut Bench, tag: &str| b.doc(0).items.iter().find(|i| i.tag == tag).unwrap().id;
    let (b1, b2, b3) = (id(&mut b, "B1"), id(&mut b, "B2"), id(&mut b, "B3"));
    for (tag, valor) in [("B1", "4 bar"), ("B2", "8 bar")] {
        b.doc(0)
            .items
            .iter_mut()
            .find(|i| i.tag == tag)
            .unwrap()
            .value = valor.into();
    }
    b.switch("S1", true);
    b.run(3);
    let sim = &b.pages[0].doc.sim;
    // A fonte dá 6 bar: chega para o ajuste de 4 bar, não para o de 8 bar.
    assert!(sim.is_active(b1));
    assert!(!sim.is_active(b2));
    assert!(!sim.is_active(b3));
    b.switch("S1", false);
    b.run(3);
    assert!(!b.pages[0].doc.sim.is_active(b1));
}

#[test]
fn tubo_mostra_a_pressao_em_bar_e_escurece_com_ela() {
    let mut b = Bench::new(1);
    b.part("PPE1", "F1", (0, 300));
    b.part("PVWM1", "S1", (60, 200));
    let tube = b.tube(("F1", "1"), ("S1", "1"), false);
    b.run(3);
    let reading = b.pages[0].doc.sim.tube_reading(tube).unwrap();
    assert_eq!(reading.estado, NoFluido::Suprimento);
    assert_eq!(texto(reading), "6,0 bar");
    assert!(matches!(pintura(reading), Pintura::Cor(..)));
}

#[test]
fn tubo_de_oleo_ligado_a_pecas_de_ar_e_engano() {
    let mut b = Bench::new(1);
    b.part("PPE1", "F1", (0, 300));
    b.part("PVWM1", "S1", (60, 200));
    let tube = b.tube(("F1", "1"), ("S1", "1"), true);
    b.run(3);
    assert!(b.pages[0].doc.sim.mixed_fluid_wires.contains(&tube));
    assert_eq!(
        pintura(b.pages[0].doc.sim.tube_reading(tube).unwrap()),
        Pintura::Erro
    );
}

#[test]
fn ar_e_oleo_no_mesmo_tubo_sao_assinalados() {
    let mut b = Bench::new(1);
    press(&mut b, h::VALVULA_42_ALAVANCA, ["", ""], ["", ""]);
    b.part_on(0, "PPE1", "F1", (-90, 100), ["", ""]);
    b.tube_on(0, ("F1", "1"), ("P1", "P"));
    b.run(10);
    assert!(!b.pages[0].doc.sim.mixed_fluid_wires.is_empty());
    assert_eq!(b.stroke("1A1"), 0);
}
