use std::collections::BTreeSet;

use super::*;
use crate::editing::circuits::{gallery, Filling};
use crate::project::checks;
use crate::sim::solver::step_simulation_pages;
use crate::text::i18n::AppLanguage;

fn doc() -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    for (id, x) in [(1, 0), (2, 30), (3, 60)] {
        doc.items
            .push(SchematicItem::new_graphic(id, 1, x, 0, x + 10, 10));
    }
    doc
}

#[test]
fn um_grupo_seleciona_se_inteiro() {
    let mut d = doc();
    let gid = group(&mut d, &HashSet::from([1, 2])).unwrap();
    assert_eq!(with_groups(&d.items, [1]), HashSet::from([1, 2]));
    let mut chosen = HashSet::from([3]);
    toggle(&d.items, &mut chosen, 2);
    assert_eq!(chosen, HashSet::from([1, 2, 3]));
    toggle(&d.items, &mut chosen, 1);
    assert_eq!(chosen, HashSet::from([3]));
    assert_eq!(ungroup(&mut d, &HashSet::from([1])), 2);
    assert!(d.items.iter().all(|i| i.group_id.is_none()), "{gid}");
    assert_eq!(group(&mut d, &HashSet::from([1])), None);
}

#[test]
fn colar_da_numeros_e_grupos_novos() {
    let mut d = doc();
    group(&mut d, &HashSet::from([1, 2]));
    let pieces = copy(&d.items, &HashSet::from([1, 2]));
    let mut pages = [ProjectPage::new(1, "", d.clone())];
    let ids = paste(&mut pages, 0, pieces.clone(), Paste::Shifted(10));
    assert_eq!(ids, vec![4, 5]);
    let new: Vec<_> = pages[0]
        .doc
        .items
        .iter()
        .filter(|i| ids.contains(&i.id))
        .collect();
    assert_eq!((new[0].x1, new[0].y1), (10, 10));
    assert_eq!(new[0].group_id, new[1].group_id);
    assert_ne!(new[0].group_id, d.items[0].group_id);
    let ids = paste(&mut pages, 0, pieces, Paste::InPlace);
    assert_eq!(
        pages[0]
            .doc
            .items
            .iter()
            .find(|i| i.id == ids[0])
            .unwrap()
            .x1,
        0
    );
}

#[test]
fn retangulo_apanha_o_que_toca() {
    let d = doc();
    assert_eq!(touching_rect(&d.items, (35, 5), (5, 0)), vec![1, 2]);
    assert!(touching_rect(&d.items, (100, 100), (120, 120)).is_empty());
}

#[test]
fn alinhar_pela_primeira_peca() {
    let mut d = doc();
    d.items[1].x1 = 31;
    assert_eq!(
        grid_offset(&d.items, &HashSet::from([2, 3]), 3),
        Some((-1, 0))
    );
    assert_eq!(grid_offset(&d.items, &HashSet::new(), 3), None);
}

// --- As TAGs do que se cola ------------------------------------------------------------------------

fn part(id: i32, tipo: i32, tag: &str, at: (i32, i32)) -> SchematicItem {
    let def = crate::symbols::find_symbol(tipo).unwrap();
    let mut item = def.instantiate(id, at.0, at.1, 0);
    item.tag = tag.into();
    item
}

/// Uma folha com `parts`, as peças em fila, e outra vazia.
fn sheets(parts: &[(i32, &str)]) -> Vec<ProjectPage> {
    let mut doc = SchematicDocument::default();
    for (id, (tipo, tag)) in (1..).zip(parts) {
        doc.items.push(part(id, *tipo, tag, (id * 30, 60)));
    }
    let second = ProjectPage::new(2, "", SchematicDocument::default());
    vec![ProjectPage::new(1, "", doc), second]
}

/// Uma folha com um bloco do programa, e outra vazia.
fn with_block(name: &str) -> Vec<ProjectPage> {
    let mut pages = sheets(&[]);
    let circuit = gallery().iter().find(|c| c.card.name == name).expect(name);
    circuit.place(&mut pages, 0, &Filling::default(), (24, 24), true);
    pages
}

fn all_of(page: &ProjectPage) -> Vec<SchematicItem> {
    page.doc.items.clone()
}

/// As TAGs das peças `ids`, pela ordem em que ficaram na folha.
fn tags_of<'a>(page: &'a ProjectPage, ids: &[i32]) -> Vec<&'a str> {
    let items = page.doc.items.iter().filter(|i| ids.contains(&i.id));
    items.map(|i| i.tag.as_str()).collect()
}

/// Cola na primeira folha as peças `ids` dela, e diz com que TAGs ficaram.
fn copied(pages: &mut [ProjectPage], ids: &[i32], how: Paste) -> Vec<String> {
    let pieces = copy(&pages[0].doc.items, &ids.iter().copied().collect());
    let new = paste(pages, 0, pieces, how);
    let tags = tags_of(&pages[0], &new).into_iter();
    tags.map(str::to_string).collect()
}

fn run(pages: &mut [ProjectPage], ticks: usize) {
    for _ in 0..ticks {
        step_simulation_pages(pages, 50);
    }
}

fn switch(page: &mut ProjectPage, tag: &str, on: bool) {
    let manual = |i: &&SchematicItem| i.tag == tag && crate::sim::rules::is_item_manual(i);
    let ids: Vec<i32> = (page.doc.items.iter().filter(manual))
        .map(|i| i.id)
        .collect();
    assert!(!ids.is_empty(), "{tag}");
    for id in ids {
        page.doc.sim.get_mut(id).manual_latched = on;
    }
}

fn press(pages: &mut [ProjectPage], page: usize, tag: &str) {
    switch(&mut pages[page], tag, true);
    run(pages, 4);
    switch(&mut pages[page], tag, false);
    run(pages, 4);
}

fn is_on(page: &ProjectPage, tag: &str, tipo: i32) -> bool {
    let items = &page.doc.items;
    let item = items.iter().find(|i| i.tag == tag && i.tipo == tipo);
    page.doc.sim.is_active(item.expect(tag).id)
}

fn stroke(page: &ProjectPage, tag: &str) -> u64 {
    let item = page.doc.items.iter().find(|i| i.tag == tag).expect(tag);
    page.doc.sim.get(item.id).timer_elapsed_ms
}

/// Um motor colado com o comando dele liga-se sozinho, na mesma folha ou noutra.
#[test]
fn a_copia_de_uma_partida_e_outra_partida() {
    for (how, page) in [
        (Paste::Shifted(270), 0),
        (Paste::Duplicate(270), 0),
        (Paste::InPlace, 1),
    ] {
        let mut pages = with_block("Partida direta");
        let pieces = all_of(&pages[0]);
        let ids = paste(&mut pages, page, pieces.clone(), how);
        assert_eq!(ids.len(), pieces.len());

        let devices: BTreeSet<&str> = (tags_of(&pages[page], &ids).into_iter())
            .filter(|t| !t.starts_with("-X") && !t.is_empty())
            .collect();
        let expected = ["-F3", "-F4", "-H2", "-KM2", "-M2", "-Q2", "-S2", "-S3"];
        assert_eq!(devices.into_iter().collect::<Vec<_>>(), expected, "{how:?}");
        // Os contactos que vieram com a bobina ficam com os bornes que tinham.
        let copies = pages[page].doc.items.iter().filter(|i| ids.contains(&i.id));
        for (old, new) in pieces.iter().zip(copies) {
            assert_eq!(old.pins, new.pins, "{how:?} {}", new.tag);
        }

        switch(&mut pages[0], "-Q1", true);
        switch(&mut pages[page], "-Q2", true);
        run(&mut pages, 4);
        press(&mut pages, 0, "-S1");
        assert!(is_on(&pages[0], "-M1", 1000), "{how:?}");
        assert!(!is_on(&pages[page], "-M2", 1000), "{how:?}");
        press(&mut pages, page, "-S3");
        assert!(is_on(&pages[page], "-M2", 1000), "{how:?}");
        press(&mut pages, 0, "-S0");
        assert!(!is_on(&pages[0], "-M1", 1000), "{how:?}");
        assert!(is_on(&pages[page], "-M2", 1000), "{how:?}");
    }
}

#[test]
fn so_muda_quem_vem_com_a_bobina() {
    let coil_and_contacts = [(9000, "-KM1"), (2001, "-KM1"), (7000, "-KM1")];
    let mut pages = sheets(&coil_and_contacts);
    assert_eq!(
        copied(&mut pages, &[1, 2, 3], Paste::Shifted(60)),
        ["-KM2"; 3]
    );
    // Um contacto sem a bobina continua na dela; duplicado, com os bornes seguintes.
    let pins = |pages: &[ProjectPage]| pages[0].doc.items.last().unwrap().pins[..2].to_vec();
    let old = pins(&pages);
    assert_eq!(copied(&mut pages, &[3], Paste::Shifted(90)), ["-KM1"]);
    assert_eq!(pins(&pages), old);
    assert_eq!(copied(&mut pages, &[3], Paste::Duplicate(120)), ["-KM1"]);
    assert_ne!(pins(&pages), old);
    // Com a bobina de outro aparelho, também.
    let mut pages = sheets(&[(9000, "-KM1"), (9000, "-KM2"), (7000, "-KM1")]);
    let tags = copied(&mut pages, &[2, 3], Paste::Shifted(60));
    assert_eq!(tags, ["-KM3", "-KM1"]);
}

#[test]
fn contam_as_tags_de_todas_as_folhas() {
    let mut pages = sheets(&[(9000, "-KM1"), (7000, "-KM1")]);
    // `-KM2` só tem um contacto, noutra folha: uma bobina com esse nome ficava com ele.
    pages[1].doc.items.push(part(1, 7000, "-KM2", (30, 60)));
    assert_eq!(copied(&mut pages, &[1, 2], Paste::Shifted(60)), ["-KM3"; 2]);
}

#[test]
fn o_que_se_cortou_volta_com_as_mesmas_tags() {
    let mut pages = sheets(&[
        (9000, "-KM7"),
        (2001, "-KM7"),
        (7000, "-KM7"),
        (8000, "-S4"),
    ]);
    let pieces = copy(&pages[0].doc.items, &HashSet::from([1, 2, 4]));
    pages[0].doc.items.retain(|i| i.id == 3);
    let ids = paste(&mut pages, 1, pieces.clone(), Paste::InPlace);
    assert_eq!(tags_of(&pages[1], &ids), ["-KM7", "-KM7", "-S4"]);
    // Colado outra vez, já é outro.
    let ids = paste(&mut pages, 1, pieces, Paste::Shifted(60));
    assert_eq!(tags_of(&pages[1], &ids), ["-KM8", "-KM8", "-S5"]);
}

#[test]
fn as_partes_de_um_aparelho_continuam_juntas() {
    // Um botão com dois contactos, e outro ao lado.
    let mut pages = sheets(&[(8000, "-S1"), (8001, "-S1"), (8000, "-S2")]);
    let tags = copied(&mut pages, &[1, 2, 3], Paste::Shifted(60));
    assert_eq!(tags, ["-S3", "-S3", "-S4"]);
    // Os bornes seguem a contagem da régua, e uma peça sem TAG fica sem ela.
    let mut pages = sheets(&[(4015, "-X1:1"), (4015, "-X1:2"), (9000, "")]);
    let expected = {
        let role = ApparatusRole::Terminal;
        next_sequential_tag_for_role(&pages[0].doc.items, role, "-X1:")
    };
    let tags = copied(&mut pages, &[1, 3], Paste::Shifted(60));
    assert_eq!(tags, [expected.as_str(), ""]);
}

#[test]
fn a_copia_de_um_cilindro_anda_sozinha() {
    let mut pages = with_block("Ciclo automático de um cilindro");
    let pieces = all_of(&pages[0]);
    let ids = paste(&mut pages, 1, pieces, Paste::InPlace);
    let tags: BTreeSet<&str> = tags_of(&pages[1], &ids).into_iter().collect();
    for tag in ["2A1", "2V1", "2S1", "2S2", "2Y1", "2Y2"] {
        assert!(tags.contains(tag), "{tag}: {tags:?}");
    }
    assert!(checks::inspect(AppLanguage::Pt, &pages).is_empty());
    run(&mut pages, 4);
    press(&mut pages, 1, "-S3");
    let mut top = 0;
    for _ in 0..400 {
        run(&mut pages, 1);
        top = top.max(stroke(&pages[1], "2A1"));
        assert_eq!(stroke(&pages[0], "1A1"), 0);
    }
    assert!(top > 940, "{top}");
}

#[test]
fn um_fim_de_curso_copiado_e_do_mesmo_cilindro() {
    let mut pages = with_block("Ciclo automático de um cilindro");
    let id = |pages: &[ProjectPage], tag: &str| {
        let found = pages[0].doc.items.iter().find(|i| i.tag == tag);
        found.expect(tag).id
    };
    let chosen = [id(&pages, "1S2")];
    assert_eq!(copied(&mut pages, &chosen, Paste::Shifted(60)), ["1S3"]);
}
