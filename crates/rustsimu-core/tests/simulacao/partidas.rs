//! A partida direta: comando, retenção e disparo do relé térmico.

use rustsimu_core::files::starter::build_dol_starter_preset;
use rustsimu_core::sim::*;

#[test]
fn partida_direta_com_retencao_e_disparo_termico() {
    let mut doc = build_dol_starter_preset();
    step_simulation(&mut doc, 50);

    // Inicialmente o motor -M1 está parado
    let m1 = doc.items.iter().find(|i| i.tipo == 1000).unwrap();
    assert!(!doc.sim_active(m1.id));
    assert_eq!(doc.sim.get(m1.id).motor_dir, 0);

    // 1) Fecha o disjuntor tripolar -Q1 (bi-estável)
    let q1_id = doc.items.iter().find(|i| i.tag == "-Q1").unwrap().id;
    press_component_on_sim(&mut doc, q1_id);
    release_component_on_sim(&mut doc, q1_id);
    step_simulation(&mut doc, 50);

    // Motor ainda parado porque -KM1 está aberto
    let m1 = doc.items.iter().find(|i| i.tipo == 1000).unwrap();
    assert!(!doc.sim_active(m1.id));

    // 2) Pressiona o botão de partida -S1 (NA, 8000)
    let s1_id = doc.items.iter().find(|i| i.tag == "-S1").unwrap().id;
    press_component_on_sim(&mut doc, s1_id);
    step_simulation(&mut doc, 50);

    // Bobina -KM1 energiza, fecha contato de selo -KM1 (13-14), fecha contator -KM1 e gira -M1 no sentido horário!
    let km1_coil = doc
        .items
        .iter()
        .find(|i| i.tipo == 9000 && i.tag == "-KM1")
        .unwrap();
    assert!(
        doc.sim_active(km1_coil.id),
        "Bobina -KM1 deveria estar energizada"
    );

    let m1 = doc.items.iter().find(|i| i.tipo == 1000).unwrap();
    assert!(doc.sim_active(m1.id), "Motor -M1 deveria estar girando");
    assert_eq!(doc.sim.get(m1.id).motor_dir, 1);

    // 3) Solta o botão pulsador -S1 -> -S1 retorna automaticamente ao estado original (aberto),
    //    e o motor DEVE permanecer ligado pelo contato de selo 13-14 de -KM1!
    release_component_on_sim(&mut doc, s1_id);
    step_simulation(&mut doc, 50);
    let s1 = doc.items.iter().find(|i| i.id == s1_id).unwrap();
    assert!(
        !doc.sim.is_latched(s1.id) && !doc.sim_active(s1.id),
        "Botão -S1 deve retornar ao estado original quando solto"
    );

    let m1 = doc.items.iter().find(|i| i.tipo == 1000).unwrap();
    assert!(
        doc.sim_active(m1.id),
        "Motor -M1 deve permanecer ligado via contato de selo -KM1 (13-14)"
    );

    // 4) Atua o relé térmico -F1 -> Abre o contato 95-96 e desliga a bobina -KM1 e o motor -M1!
    let f1_id = doc
        .items
        .iter()
        .find(|i| i.tipo == 6007 && i.tag == "-F1")
        .unwrap()
        .id;
    press_component_on_sim(&mut doc, f1_id);
    release_component_on_sim(&mut doc, f1_id);
    step_simulation(&mut doc, 50);

    let m1 = doc.items.iter().find(|i| i.tipo == 1000).unwrap();
    assert!(
        !doc.sim_active(m1.id),
        "Motor -M1 deve desligar imediatamente após atuação do relé térmico -F1"
    );
}
