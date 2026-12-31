use super::*;
use crate::editing::drag::DragAttachments;
use crate::editing::place_by_id;
use crate::editing::selection::{self, Paste};
use crate::editing::splice::remove_items;
use crate::editing::transform::{transform_selection, Op};
use crate::model::SchematicDocument;

const CYLINDER: &str = "PAL2";

fn sheet() -> Vec<ProjectPage> {
    vec![ProjectPage::new(1, "", SchematicDocument::default())]
}

fn put(pages: &mut [ProjectPage], class: &str, tag: &str, at: (i32, i32)) -> i32 {
    let doc = &mut pages[0].doc;
    let (id, _) = place_by_id(doc, class, at, 0).unwrap();
    item_mut(doc, id).tag = tag.into();
    id
}

fn item_mut(doc: &mut SchematicDocument, id: i32) -> &mut SchematicItem {
    doc.items.iter_mut().find(|i| i.id == id).unwrap()
}

fn item(pages: &[ProjectPage], id: i32) -> SchematicItem {
    let items = &pages[0].doc.items;
    items.iter().find(|i| i.id == id).unwrap().clone()
}

/// Um cilindro com a régua encaixada.
fn seated(links: [&str; 2]) -> (Vec<ProjectPage>, i32, i32) {
    let mut pages = sheet();
    let c = put(&mut pages, CYLINDER, "1A1", (90, 90));
    item_mut(&mut pages[0].doc, c).set_fluid_links(links[0], links[1]);
    params::set(item_mut(&mut pages[0].doc, c), air::STROKE, "400");
    let r = put(&mut pages, regua::REGUA, "", (93, 78));
    assert!(refresh(&mut pages));
    assert!(!refresh(&mut pages), "já está no sítio");
    (pages, c, r)
}

fn names(ruler: &SchematicItem) -> Vec<(String, f64)> {
    let marks = regua::marcas(ruler).into_iter();
    marks.map(|m| (m.nome, m.de_mm)).collect()
}

#[test]
fn uma_regua_largada_perto_encaixa_e_recebe_o_que_e_do_cilindro() {
    let (pages, c, r) = seated(["1S3", "1S7"]);
    let ruler = item(&pages, r);
    assert_eq!((ruler.tag.as_str(), ruler.show_tag), ("1A1", 0));
    assert_eq!(
        Some((ruler.x1, ruler.y1)),
        regua::ancora(&item(&pages, c), ruler::BODY)
    );
    assert_eq!(regua::curso_mm(&ruler), 400.0);
    assert_eq!(names(&ruler), [("1S3".into(), 0.0), ("1S7".into(), 400.0)]);
    // Os sensores passaram para a régua.
    assert_eq!(item(&pages, c).fluid_links(), ["", ""]);
}

#[test]
fn sem_sensores_ligados_a_regua_traz_dois_livres() {
    let (pages, _, r) = seated(["", ""]);
    assert_eq!(
        names(&item(&pages, r)),
        [("1S1".into(), 0.0), ("1S2".into(), 400.0)]
    );
}

#[test]
fn os_sensores_que_o_nome_ligava_passam_para_a_regua() {
    let mut pages = sheet();
    put(&mut pages, CYLINDER, "1A1", (90, 90));
    let doc = &mut pages[0].doc;
    for (k, tag) in ["1S5", "1S8"].into_iter().enumerate() {
        let id = doc.next_id();
        let x = 200 + 20 * k as i32;
        doc.items
            .push(SchematicItem::new_symbol(id, 8012, x, 60, tag));
    }
    let r = put(&mut pages, regua::REGUA, "", (90, 74));
    refresh(&mut pages);
    assert_eq!(
        names(&item(&pages, r)),
        [("1S5".into(), 0.0), ("1S8".into(), 200.0)]
    );
}

#[test]
fn a_regua_segue_o_cilindro() {
    let (mut pages, c, r) = seated(["", ""]);
    let at = |pages: &[ProjectPage]| {
        let (c, r) = (item(pages, c), item(pages, r));
        assert_eq!(Some((r.x1, r.y1)), regua::ancora(&c, ruler::BODY));
        assert_eq!((r.orientation, &r.tag), (c.orientation, &c.tag));
        assert_eq!(
            regua::curso_mm(&r),
            params::number(&c, air::STROKE).unwrap()
        );
    };
    // Arrastado, vai logo com ele, e continua a contar como uma peça só.
    let drag = DragAttachments::capture(&pages[0].doc.items, HashSet::from([c]));
    assert_eq!(drag.loose_part(), Some(c));
    drag.translate(&mut pages[0].doc.items, 60, 33);
    at(&pages);
    assert!(!refresh(&mut pages));
    for op in [Op::RotateCw, Op::MirrorH] {
        transform_selection(&mut pages[0].doc, &HashSet::from([c]), op, 3);
        refresh(&mut pages);
        at(&pages);
    }
    item_mut(&mut pages[0].doc, c).tag = "2A1".into();
    params::set(item_mut(&mut pages[0].doc, c), air::STROKE, "150");
    refresh(&mut pages);
    at(&pages);
}

#[test]
fn a_segunda_regua_vai_para_a_frente_e_a_terceira_fica_solta() {
    let (mut pages, c, first) = seated(["", ""]);
    let second = put(&mut pages, regua::REGUA, "", (93, 75));
    let third = put(&mut pages, regua::REGUA, "", (96, 75));
    refresh(&mut pages);
    let cylinder = item(&pages, c);
    let front = item(&pages, second);
    assert_eq!(
        Some((front.x1, front.y1)),
        regua::ancora(&cylinder, ruler::FRONT)
    );
    assert_eq!(params::choice(&front, ruler::PLACE), Some(ruler::FRONT));
    assert_eq!(item(&pages, third).tag, "");
    // Pela propriedade, as duas não cabem no mesmo sítio.
    params::set(
        item_mut(&mut pages[0].doc, first),
        ruler::PLACE,
        ruler::FRONT,
    );
    refresh(&mut pages);
    assert_eq!(
        params::choice(&item(&pages, first), ruler::PLACE),
        Some(ruler::FRONT)
    );
    assert_eq!(
        params::choice(&item(&pages, second), ruler::PLACE),
        Some(ruler::BODY)
    );
}

#[test]
fn levada_para_longe_deixa_de_ser_do_cilindro_e_fica_com_as_marcas() {
    let (mut pages, _, r) = seated(["", ""]);
    let ruler = item_mut(&mut pages[0].doc, r);
    (ruler.x1, ruler.y1) = (240, 180);
    let marks = regua::marcas(ruler);
    refresh(&mut pages);
    assert_eq!(item(&pages, r).tag, "");
    let other = put(&mut pages, CYLINDER, "2A1", (240, 198));
    refresh(&mut pages);
    let now = item(&pages, r);
    assert_eq!((now.tag.as_str(), regua::marcas(&now)), ("2A1", marks));
    assert_eq!(
        now.y1,
        regua::ancora(&item(&pages, other), ruler::BODY).unwrap().1
    );
}

#[test]
fn apagar_a_regua_devolve_os_sensores_ao_cilindro() {
    let (mut pages, c, r) = seated(["1S3", "1S7"]);
    remove_items(&mut pages[0].doc, &HashSet::from([r]), false);
    assert_eq!(item(&pages, c).fluid_links(), ["1S3", "1S7"]);
}

/// Copiar o cilindro com a régua dá outro cilindro com outros sensores; copiar só a régua não
/// inventa um cilindro.
#[test]
fn as_copias_ficam_com_tags_novas() {
    let (mut pages, c, r) = seated(["1S1", "1S2"]);
    let both = selection::copy(&pages[0].doc.items, &HashSet::from([c, r]));
    let new = selection::paste(&mut pages, 0, both, Paste::Shifted(60));
    refresh(&mut pages);
    let copies: Vec<SchematicItem> = new.iter().map(|id| item(&pages, *id)).collect();
    let ruler = copies.iter().find(|i| regua::e_regua(i)).unwrap();
    assert!(copies.iter().all(|i| i.tag == "2A1"), "{copies:?}");
    assert_eq!(names(ruler), [("2S1".into(), 0.0), ("2S2".into(), 400.0)]);

    let alone = selection::copy(&pages[0].doc.items, &HashSet::from([r]));
    let new = selection::paste(&mut pages, 0, alone, Paste::Shifted(3));
    refresh(&mut pages);
    let copy = item(&pages, new[0]);
    assert_eq!(params::choice(&copy, ruler::PLACE), Some(ruler::FRONT));
    assert_eq!(copy.tag, "1A1");
}
