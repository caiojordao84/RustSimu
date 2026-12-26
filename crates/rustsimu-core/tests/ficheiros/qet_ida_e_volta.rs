//! O `.qet` leva o desenho da folha e tudo o que é preciso para o reabrir igual, mesmo depois
//! de gravado no QElectroTech, que só guarda os atributos que conhece.

use std::collections::{BTreeMap, HashMap, HashSet};

use crate::comum::Pasta;
use rustsimu_core::editing::place_part_wired;
use rustsimu_core::files::qet;
use rustsimu_core::library::{fluid_entries, LibraryPart};
use rustsimu_core::model::{ProjectPage, SchematicDocument, SchematicItem};
use rustsimu_core::sheet::parts_table;
use rustsimu_core::sim;
use rustsimu_core::symbols::symbol_catalog;
use rustsimu_core::text::i18n::AppLanguage;
use serde_json::Value;

fn every_part() -> Vec<LibraryPart> {
    let native = symbol_catalog();
    let native = native.iter().map(|s| LibraryPart::Native(s.tipo));
    let fluids = (0..=4).flat_map(fluid_entries);
    let fluids = fluids.map(|e| LibraryPart::Fluid(e.classe.to_string()));
    let mut seen = HashSet::new();
    native
        .chain(fluids)
        .filter(|p| seen.insert(format!("{p:?}")))
        .collect()
}

/// Uma folha com todas as peças da biblioteca, em várias posições.
fn library_sheet() -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    for (i, part) in every_part().iter().enumerate() {
        let at = (60 + 90 * (i as i32 % 20), 60 + 90 * (i as i32 / 20));
        place_part_wired(&mut doc, part, at, i as i32 % 8, true).expect("peça");
    }
    doc
}

/// O que se perde quando o QElectroTech grava: os atributos `cade_*`.
fn saved_elsewhere(xml: &str) -> String {
    let mut out = String::new();
    let mut rest = xml;
    while let Some(at) = rest.find(" cade_") {
        out.push_str(&rest[..at]);
        let tail = &rest[at..];
        let name = tail[1..].find(|c: char| !(c.is_alphanumeric() || c == '_'));
        let name = 1 + name.expect("fim do nome");
        match tail[name..].strip_prefix("=\"") {
            Some(value) => rest = &value[value.find('"').expect("fim do valor") + 1..],
            None => {
                out.push_str(&tail[..name]);
                rest = &tail[name..];
            }
        }
    }
    out + rest
}

/// Os elementos da folha, por ordem, sem os identificadores que cada programa dá.
fn contents(doc: &SchematicDocument) -> BTreeMap<String, Value> {
    let mut out = BTreeMap::new();
    for item in &doc.items {
        let mut value = serde_json::to_value(item).expect("json");
        let fields = value.as_object_mut().expect("objeto");
        // A caixa (`aux_coords`) calcula-se do desenho.
        for name in ["id", "qet_uuid", "aux_coords"] {
            fields.remove(name);
        }
        // O segundo ponto só conta nos fios e nos desenhos.
        let mut ends = [(item.x1, item.y1), (item.x2, item.y2)];
        if !item.is_wire() && !item.is_graphic() {
            ends[1] = ends[0];
            fields.remove("x2");
            fields.remove("y2");
        }
        ends.sort_unstable();
        let key = format!("{} {ends:?}", item.is_wire());
        assert!(out.insert(key.clone(), value).is_none(), "repetido: {key}");
    }
    out
}

fn reopen(xml: &str) -> SchematicDocument {
    let project = qet::load_qet_from_str(xml).expect("abrir");
    qet::diagram_to_document(&project, 0)
}

fn xml_of(doc: &SchematicDocument) -> String {
    let dir = Pasta::nova();
    let path = dir.join("p.qet");
    // Como a aplicação, que tem sempre feito o conteúdo das tabelas e dos cabos.
    let mut pages = [ProjectPage::new(1, "Folha", doc.clone())];
    parts_table::refresh(AppLanguage::Pt, &mut pages, &Default::default());
    qet::export_doc_to_qet(&pages[0].doc, &path).expect("gravar");
    std::fs::read_to_string(&path).expect("ler")
}

fn assert_same(before: &SchematicDocument, after: &SchematicDocument, when: &str) {
    let (a, b) = (contents(before), contents(after));
    for (key, value) in &a {
        let Some(other) = b.get(key) else {
            let left: Vec<_> = b.keys().filter(|k| !a.contains_key(*k)).collect();
            panic!("{when}: falta {key} {}; a mais {left:?}", value["tag"]);
        };
        for (name, v) in value.as_object().expect("objeto") {
            assert_eq!(v, &other[name], "{when}: {name} de {key} {}", value["tag"]);
        }
    }
    assert_eq!(a.len(), b.len(), "{when}");
    let json = |v: &SchematicDocument| {
        let settings = serde_json::to_value(&v.settings).expect("json");
        let block = serde_json::to_value(&v.title_block).expect("json");
        (settings, block)
    };
    assert_eq!(json(before), json(after), "{when}");
}

/// Uma folha com um pouco de tudo, com os campos fora do que têm por omissão.
fn mixed_sheet() -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    doc.settings.auto_number = 0;
    doc.settings.custom_width_mm = 500;
    doc.settings.sheet_bg_color = Some(0x00ff_ffee);
    doc.title_block.entity = "Oficina & Filhos".into();
    doc.title_block.checked_date = "02/01/2026".into();
    doc.title_block.signature = "Rev. <B>".into();

    let mut contact = SchematicItem::new_symbol(1, 7000, 60, 60, "-K1");
    contact.pins[0] = "33".into();
    contact.pins[1] = "34".into();
    contact.group_id = Some(7);
    contact.function = Some("Bomba \"1\"".into());
    let mut hidden = SchematicItem::new_symbol(2, 7000, 120, 60, "-K2");
    hidden.show_tag = 0;
    hidden.orientation = 5;
    let mut text = SchematicItem::new_graphic(3, 8, 30, 150, 30, 150);
    text.trailing_str = "Dois  espaços\n<e> & mais".into();
    text.color = 0x0033_66cc;
    text.extra_int1 = -13;
    text.show_value = 700;
    text.orientation = 1;
    text.sync_text_bounds();
    let mut line = SchematicItem::new_graphic(4, 1, 30, 180, 120, 183);
    line.color = 0x0000_80ff;
    let square = SchematicItem::new_graphic(5, 2, 150, 150, 210, 192);
    let mut cable = SchematicItem::new_graphic(6, rustsimu_core::model::CABO, 51, 120, 141, 120);
    cable.tag = "-W1".into();
    cable.value = "H07RV-F 4G1,5".into();
    let pins = |item: &SchematicItem| sim::graph::item_pin_points(item);
    let mut wires = Vec::new();
    for (id, at) in [(10, pins(&contact)[1]), (11, pins(&hidden)[1])] {
        let mut wire = SchematicItem::new_wire(id, 4000, at.0, at.1, at.0, 141);
        wire.tag = format!("{id}");
        wire.section = Some("2,5".into());
        wire.length_cm = Some(120);
        wires.push(wire);
    }
    // Um fio que sai de lado de um borne virado para cima.
    let top = pins(&contact)[0];
    wires.push(SchematicItem::new_wire(
        12,
        4002,
        top.0,
        top.1,
        top.0 - 30,
        top.1,
    ));
    let mut timer = SchematicItem::new_symbol(7, 9010, 180, 60, "-KT1");
    timer.value = "3".into();
    timer.show_value = 1;
    doc.items = vec![contact, hidden, text, line, square, cable, timer];
    doc.items.extend(wires);
    doc
}

#[test]
fn nada_se_perde_ao_gravar_nem_ao_passar_por_outro_programa() {
    for doc in [mixed_sheet(), library_sheet()] {
        let xml = xml_of(&doc);
        assert_same(&doc, &reopen(&xml), "gravado");
        let elsewhere = saved_elsewhere(&xml);
        assert_ne!(elsewhere, xml);
        assert_same(&doc, &reopen(&elsewhere), "gravado noutro programa");
    }
}

/// O que se muda no outro programa vale mais do que os dados que vão no ficheiro.
#[test]
fn o_que_se_muda_no_outro_programa_fica() {
    let xml = saved_elsewhere(&xml_of(&mixed_sheet()));
    let changed = xml
        .replace(">-K1<", ">-K9<")
        .replace(">-W1<", ">-W7<")
        .replace("num=\"10\"", "num=\"99\"")
        .replace("show=\"1\">3<", "show=\"1\">8<");
    assert_ne!(changed, xml);
    let doc = reopen(&changed);
    let tags: Vec<&str> = doc.items.iter().map(|i| i.tag.as_str()).collect();
    let timer = doc.items.iter().find(|i| i.tag == "-KT1").expect("-KT1");
    assert_eq!(timer.value, "8");
    for tag in ["-K9", "-W7", "99", "-K2"] {
        assert!(tags.contains(&tag), "{tag}: {tags:?}");
    }
    for tag in ["-K1", "-W1", "10"] {
        assert!(!tags.contains(&tag), "{tag}: {tags:?}");
    }
}

/// Todas as peças têm desenho, e os bornes onde a folha os mostra.
#[test]
fn cada_peca_leva_o_seu_desenho_e_os_seus_bornes() {
    let doc = library_sheet();
    let xml = xml_of(&doc);
    let tree = roxmltree::Document::parse(&xml).expect("xml");
    let mut definitions = HashMap::new();
    for def in tree.descendants().filter(|n| n.has_tag_name("definition")) {
        let file = def.parent().and_then(|e| e.attribute("name"));
        let description = def.children().find(|n| n.has_tag_name("description"));
        definitions.insert(file.expect("nome"), description.expect("desenho"));
    }
    let number = |n: roxmltree::Node, name: &str| -> f32 {
        n.attribute(name).and_then(|v| v.parse().ok()).expect(name)
    };
    let elements: HashMap<(i32, i32), roxmltree::Node> = (tree.descendants())
        .filter(|n| n.has_tag_name("element") && n.attribute("type").is_some())
        .map(|n| ((number(n, "x") as i32, number(n, "y") as i32), n))
        .collect();
    for item in &doc.items {
        let what = format!("{} {:?} {}", item.tipo, item.symbol_id, item.orientation);
        let element = elements[&(item.x1 * 5, item.y1 * 5)];
        let file = element.attribute("type").expect("tipo").rsplit('/').next();
        let description = definitions[file.expect("ficheiro")];
        let drawn = |n: &roxmltree::Node| n.is_element() && !n.has_tag_name("terminal");
        assert!(
            description.children().any(|n| drawn(&n)),
            "{what}: sem desenho"
        );
        let mut ends: Vec<(i32, i32)> = (description.children())
            .filter(|n| n.has_tag_name("terminal"))
            .map(|n| {
                (
                    number(n, "x") as i32 / 5 + item.x1,
                    number(n, "y") as i32 / 5 + item.y1,
                )
            })
            .collect();
        let mut pins = sim::graph::item_pin_points(item);
        ends.sort_unstable();
        pins.sort_unstable();
        assert_eq!(ends, pins, "{what}");
    }
}

#[test]
fn o_nome_do_cabo_e_os_fios_de_lado_saem_uma_vez_e_direitos() {
    let xml = xml_of(&mixed_sheet());
    let texts = |attribute: &str| xml.matches(attribute).count();
    let drawn = xml
        .lines()
        .filter(|l| l.contains("<text ") && l.contains("-W1"));
    assert_eq!(drawn.count(), 0, "o nome não está também no desenho");
    assert_eq!(texts("<text>-W1</text>"), 1);
    // O valor leva a unidade que a folha lhe junta, sem a guardar com ele.
    assert_eq!(texts("<text>3s</text>"), 1);
    assert_eq!(texts("<composite_text>%{comment}s</composite_text>"), 1);
    assert_eq!(
        texts(" cable=\"-W1\""),
        2,
        "os dois fios que o cabo atravessa"
    );
    // Os fios que saem de lado de um borne levam o caminho: o de cima de -K1 e o de -K2, que
    // está rodado. O outro vai a direito sozinho.
    assert_eq!(texts("<segment "), 2);
    assert_eq!(
        texts("<segment orientation=\"horizontal\" length=\"-150.0000\"/>"),
        1
    );
}

/// O local e a função são a "Localização" e a "Instalação" da folha no outro programa, que as
/// pode mudar.
#[test]
fn o_local_e_a_funcao_da_folha_vao_e_voltam() {
    let mut doc = mixed_sheet();
    doc.title_block.location = "Quadro \"A\"".into();
    doc.title_block.function = "Comando".into();
    let xml = xml_of(&doc);
    assert!(xml.contains(" locmach=\"Quadro &quot;A&quot;\" plant=\"Comando\""));
    for xml in [xml.clone(), saved_elsewhere(&xml)] {
        assert_eq!(reopen(&xml).title_block, doc.title_block);
        let changed = xml.replace(" plant=\"Comando\"", " plant=\"Potência\"");
        assert_eq!(reopen(&changed).title_block.function, "Potência");
    }
    // Sem grupo, a folha fica como era.
    doc.title_block.location.clear();
    doc.title_block.function.clear();
    let xml = xml_of(&doc);
    assert!(!xml.contains("locmach=") && !xml.contains("plant="));
    let json = serde_json::to_string(&doc.title_block).expect("json");
    assert!(!json.contains("\"location\"") && !json.contains("\"function\""));
}
