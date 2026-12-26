use super::*;
use crate::editing::{draw_wire, place_native};
use crate::model::symbol::SymbolCategory;
use crate::project::wires::pass_through_pairs;
use crate::symbols::symbol_catalog;

const CONTACT_NO: i32 = 7000;
const CONTACTOR_3P: i32 = 2001;

fn put(doc: &mut SchematicDocument, tipo: i32, at: Point) -> (i32, Vec<Link>) {
    let id = place_native(doc, tipo, at, 0, true).unwrap();
    (id, settle_placed(doc, id))
}

fn part(doc: &SchematicDocument, id: i32) -> &SchematicItem {
    doc.items.iter().find(|i| i.id == id).unwrap()
}

fn wires(doc: &SchematicDocument) -> usize {
    doc.items.iter().filter(|i| i.is_wire()).count()
}

#[test]
fn os_bornes_de_uma_passagem_saem_para_lados_opostos() {
    for sym in symbol_catalog() {
        if sym.category == SymbolCategory::PneumaticActuators {
            continue;
        }
        let mut doc = SchematicDocument::default();
        let Some(id) = place_native(&mut doc, sym.tipo, (90, 90), 0, false) else {
            continue;
        };
        let item = part(&doc, id);
        let points = item_pin_points(item);
        let labels: Vec<String> = sym.world_pins(item).into_iter().map(|p| p.1).collect();
        let sides = crate::sheet::labels::pin_directions(item);
        assert_eq!(sides.len(), points.len(), "{}", sym.tipo);
        for (i, j) in pass_through_pairs(&labels) {
            let (a, b) = (points[i], points[j]);
            if a.0 != b.0 || a.1 == b.1 {
                continue;
            }
            let up = (b.1 - a.1).signum();
            assert_eq!(sides[i].1, (0, -up), "{} {}", sym.tipo, labels[i]);
            assert_eq!(sides[j].1, (0, up), "{} {}", sym.tipo, labels[j]);
        }
    }
}

/// Uma partida direta largada peça a peça, de cima para baixo.
fn starter() -> (SchematicDocument, Vec<i32>) {
    let mut doc = SchematicDocument::default();
    let mut ids = Vec::new();
    for (k, tipo) in [3005, 6003, CONTACTOR_3P, 6007, 1000]
        .into_iter()
        .enumerate()
    {
        let (id, links) = put(&mut doc, tipo, (60, 30 + 30 * k as i32));
        let expected = [0, 3, 3, 3, 4][k];
        assert_eq!(links.len(), expected, "{tipo}");
        ids.push(id);
    }
    (doc, ids)
}

#[test]
fn uma_partida_direta_liga_se_ao_largar_as_pecas() {
    let (doc, ids) = starter();
    assert_eq!(wires(&doc), 13);
    // A terra vai direta da alimentação ao motor, com o tipo de fio dela.
    let earth: Vec<_> = (doc.items.iter()).filter(|i| i.tipo == 4010).collect();
    assert_eq!(earth.len(), 1);
    assert_eq!((earth[0].x1, earth[0].y1), (78, 30));
    let roles = crate::project::wires::compute_roles(&doc.items);
    let motor = item_pin_points(part(&doc, ids[4]));
    let arriving = |p: Point| {
        let wire = doc.items.iter().find(|i| i.is_wire() && (i.x2, i.y2) == p);
        roles.get(&wire.unwrap().id).copied()
    };
    use Conductor::{L1, L2, L3, PE};
    let lines: Vec<_> = motor.into_iter().map(arriving).collect();
    assert_eq!(lines, [Some(L1), Some(L2), Some(L3), Some(PE)]);
    assert!(doc.items.iter().all(|i| !i.is_junction()));
    // Já está tudo ligado: repetir não junta nada.
    for id in ids {
        assert_eq!(links(&doc.items, id), []);
    }
}

#[test]
fn um_passo_ao_lado_chega_se_e_um_polo_ao_lado_nao_liga() {
    for (dx, found, x) in [
        (3, 3, 60),
        (-3, 3, 60),
        (6, 0, 66),
        (-6, 0, 54),
        (12, 0, 72),
    ] {
        let mut doc = SchematicDocument::default();
        put(&mut doc, 6003, (60, 30));
        let (id, links) = put(&mut doc, CONTACTOR_3P, (60 + dx, 60));
        assert_eq!((links.len(), part(&doc, id).x1), (found, x), "{dx}");
    }
    // O motor um polo à esquerda: a terra ficava numa fase.
    let mut doc = SchematicDocument::default();
    put(&mut doc, CONTACTOR_3P, (60, 30));
    assert_eq!(put(&mut doc, 1000, (54, 60)).1, []);
}

#[test]
fn um_contacto_liga_se_a_um_polo_e_a_bobina_dos_dois_lados() {
    let mut doc = SchematicDocument::default();
    put(&mut doc, 3003, (60, 30));
    let contact = put(&mut doc, CONTACT_NO, (60, 51));
    assert_eq!(
        contact.1,
        [Link {
            tipo: 4000,
            from: (60, 30),
            to: (60, 51)
        }]
    );
    assert_eq!(put(&mut doc, CONTACT_NO, (60, 129)).1, []);
    // Pousada entre dois contactos, liga-se aos dois.
    assert_eq!(put(&mut doc, 9000, (60, 90)).1.len(), 2);
    assert_eq!(wires(&doc), 3);
}

#[test]
fn com_alguma_coisa_pelo_meio_ou_longe_nao_liga() {
    let facing_contact = |setup: &dyn Fn(&mut SchematicDocument), y: i32| {
        let mut doc = SchematicDocument::default();
        put(&mut doc, CONTACT_NO, (60, 30));
        setup(&mut doc);
        let before = wires(&doc);
        let id = place_native(&mut doc, CONTACT_NO, (60, y), 0, true).unwrap();
        let links = link_part(&mut doc, id);
        assert_eq!(wires(&doc), before + links.len());
        links.len()
    };
    assert_eq!(facing_contact(&|_| (), 72), 1);
    assert_eq!(facing_contact(&|_| (), 102), 1);
    assert_eq!(facing_contact(&|_| (), 105), 0, "longe");
    // Um fio que atravessa, um que acaba ali, um nó solto e o corpo de outra peça.
    let across = |doc: &mut SchematicDocument| draw_wire(doc, 4000, (30, 54), (90, 54), true);
    assert_eq!(facing_contact(&across, 72), 0);
    let ends = |doc: &mut SchematicDocument| draw_wire(doc, 4000, (30, 54), (60, 54), true);
    assert_eq!(facing_contact(&ends, 72), 0);
    let node = |doc: &mut SchematicDocument| {
        crate::editing::place_junction(doc, (60, 54));
    };
    assert_eq!(facing_contact(&node, 72), 0);
    let body = |doc: &mut SchematicDocument| {
        place_native(doc, 9000, (63, 48), 0, false);
    };
    assert_eq!(facing_contact(&body, 72), 0);
    // O borne de cima já tem um fio.
    let taken = |doc: &mut SchematicDocument| draw_wire(doc, 4000, (60, 42), (90, 42), true);
    assert_eq!(facing_contact(&taken, 72), 0);
}

#[test]
fn duas_alimentacoes_e_as_vias_de_ar_nao_se_ligam() {
    let mut doc = SchematicDocument::default();
    put(&mut doc, 3000, (60, 30));
    let id = place_native(&mut doc, 3001, (60, 60), 2, true).unwrap();
    assert_eq!(links(&doc.items, id), []);
    // De cabeça para baixo, o neutro fica por baixo da bobina e liga-se.
    let mut doc = SchematicDocument::default();
    put(&mut doc, 9000, (60, 30));
    let id = place_native(&mut doc, 3001, (60, 60), 2, true).unwrap();
    let found = links(&doc.items, id);
    assert_eq!(
        found,
        [Link {
            tipo: 4009,
            from: (60, 42),
            to: (60, 60)
        }]
    );

    for sym in symbol_catalog() {
        let Some(first) = crate::symbols::first_fluid_port(sym.tipo) else {
            continue;
        };
        let mut doc = SchematicDocument::default();
        let id = place_native(&mut doc, sym.tipo, (90, 90), 0, false).unwrap();
        assert_eq!(
            electric_pins(part(&doc, id)).len(),
            first.min(sym.pins.len())
        );
    }
}

#[test]
fn deitadas_ligam_se_na_horizontal() {
    let mut doc = SchematicDocument::default();
    place_native(&mut doc, CONTACT_NO, (60, 60), 1, true).unwrap();
    let id = place_native(&mut doc, CONTACT_NO, (102, 60), 1, true).unwrap();
    let found = link_part(&mut doc, id);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].from.1, found[0].to.1), (60, 60));
    assert!(found[0].from.0 < found[0].to.0);
}
