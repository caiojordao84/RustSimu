//! O que o programa guarda a mais num `.qet`: os dados da página, dos fios, dos cabos e das peças
//! que o formato não prevê. Outros programas ignoram-no.

use std::collections::{BTreeMap, HashMap};

use super::to_diagram::make_qet_uuid;
use super::QetConductor;
use crate::model::{SchematicItem, TitleBlock};

pub(super) const PAGES_PROPERTY: &str = "rustsimu_folhas";
/// O local e a função da folha: no QElectroTech, "Localização" (`+`) e "Instalação" (`=`).
pub(super) const LOCATION: &str = "locmach";
pub(super) const FUNCTION: &str = "plant";
/// A legenda da folha e o índice de revisão.
pub(super) const TEMPLATE: &str = "titleblocktemplate";
pub(super) const REVISION: &str = "indexrev";

pub(super) fn write_group(attributes: &mut HashMap<String, String>, block: &TitleBlock) {
    attributes.insert(LOCATION.into(), block.location.clone());
    attributes.insert(FUNCTION.into(), block.function.clone());
    attributes.insert(REVISION.into(), block.signature.clone());
    if let Some(design) = &block.design {
        attributes.insert(TEMPLATE.into(), design.name().to_string());
    } else {
        attributes.remove(TEMPLATE);
    }
}

pub(super) const INFO_DATA: &str = "rustsimu";

/// O nome de um fio em [`PageData::wires`]: sai dos bornes que ele liga.
pub(super) fn wire_key(cond: &QetConductor) -> String {
    let ends = [
        &cond.element1,
        &cond.terminal1,
        &cond.element2,
        &cond.terminal2,
    ];
    let key = make_qet_uuid(&ends.map(|s| s.as_str()).join("|"));
    key.trim_matches(['{', '}']).to_string()
}

pub(super) fn own_attributes(all: &HashMap<String, String>) -> BTreeMap<String, String> {
    let ours = all.iter().filter(|(k, _)| k.starts_with("cade_"));
    ours.map(|(k, v)| (k.clone(), v.clone())).collect()
}

/// Pontos de letra por unidade da folha com que os textos foram gravados; sem ele, 2,2.
pub(super) const TEXT_POINTS: &str = "cade_text_points";

/// Início do nome de um ajuste ou de uma falha ([`crate::symbols::params`]).
const PARAM: &str = "cade_param_";

/// O que qualquer peça, figura ou fio pode ter, além do que cada um escreve à sua maneira.
pub(super) fn common_attributes(item: &SchematicItem) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut put = |name: &str, value: Option<String>| {
        if let Some(value) = value {
            out.insert(name.to_string(), value);
        }
    };
    put("cade_group", item.group_id.map(|g| g.to_string()));
    put("cade_function", item.function.clone());
    if !item.is_wire() {
        put("cade_concept", item.concept_id.clone());
        put("cade_article", item.article.clone());
        put(
            "cade_library",
            item.library.as_ref().map(|l| l.key().to_string()),
        );
        let trailing = Some(item.trailing_str.clone()).filter(|t| !t.is_empty());
        put("cade_trailing", trailing);
        out.extend(params(item));
    }
    out
}

pub(super) fn params(item: &SchematicItem) -> impl Iterator<Item = (String, String)> + '_ {
    let params = item.params.iter();
    params.map(|(key, value)| (format!("{PARAM}{key}"), value.clone()))
}

pub(super) fn read_common(item: &mut SchematicItem, attributes: &HashMap<String, String>) {
    item.group_id = attributes.get("cade_group").and_then(|g| g.parse().ok());
    item.function = attributes.get("cade_function").cloned();
    if !item.is_wire() {
        item.concept_id = attributes.get("cade_concept").cloned();
        item.article = attributes.get("cade_article").cloned();
        let library = attributes.get("cade_library");
        item.library = library.map(|key| crate::model::symbol::LibraryLink::unresolved(key));
        if let Some(text) = attributes.get("cade_trailing") {
            item.trailing_str.clone_from(text);
        }
        read_params(item, attributes);
    }
}

pub(super) fn read_params(item: &mut SchematicItem, attributes: &HashMap<String, String>) {
    let params = attributes.iter();
    item.params = params
        .filter_map(|(name, value)| Some((name.strip_prefix(PARAM)?.into(), value.clone())))
        .collect();
}

/// A cor e os traços que o utilizador deu a um fio.
pub(super) const STROKES: [&str; 4] = [
    "cade_color",
    "cade_subvariant",
    "cade_extra1",
    "cade_extra2",
];

pub(super) fn strokes(item: &mut SchematicItem) -> [&mut i32; 4] {
    [
        &mut item.color,
        &mut item.subvariant,
        &mut item.extra_int1,
        &mut item.extra_int2,
    ]
}

pub(super) fn read_strokes(wire: &mut SchematicItem, attributes: &HashMap<String, String>) {
    for (name, value) in STROKES.iter().zip(strokes(wire)) {
        if let Some(read) = attributes.get(*name).and_then(|v| v.parse().ok()) {
            *value = read;
        }
    }
}

/// A orientação de uma peça desenhada com `drawn` e rodada depois `turns` quartos de volta.
pub(super) fn turned(drawn: i32, turns: i32) -> i32 {
    let turns = turns.rem_euclid(4);
    if turns == 0 || drawn < 4 {
        return if drawn < 4 {
            (drawn + turns) % 4
        } else {
            drawn
        };
    }
    let after = |x, y| {
        let (x, y) = crate::model::transform_offset(x, y, drawn);
        crate::model::transform_offset(x, y, turns)
    };
    (4..8)
        .find(|o| {
            let same = |x, y| crate::model::transform_offset(x, y, *o) == after(x, y);
            same(3, 1) && same(1, 3)
        })
        .unwrap_or(drawn)
}

/// Atributos de um condutor: a secção, que o formato já tem, e os nossos.
pub(super) const SECTION: &str = "conductor_section";
const LENGTH: &str = "cade_length";
const SHOW_SECTION: &str = "cade_show_section";
pub(super) const SHOW_NUM: &str = "displaytext";

/// O número, a secção e o comprimento de um condutor passam para os seus troços.
pub(super) fn describe_wire(wires: &mut [SchematicItem], cond: &QetConductor) {
    let get = |name: &str| cond.raw_attributes.get(name).map(|v| v.trim());
    let section = get(SECTION).filter(|v| !v.is_empty()).map(str::to_string);
    let number = cond.num.as_deref().unwrap_or_default().trim();
    for wire in wires.iter_mut() {
        wire.section.clone_from(&section);
        if number.is_empty() || number == "_" {
            // Sem número; guarda-se para o devolver igual.
            wire.trailing_str = number.to_string();
        } else {
            wire.tag = number.to_string();
        }
    }
    let ids: Vec<i32> = wires.iter().map(|w| w.id).collect();
    let mut set = |change| crate::project::numbering::change(wires, &ids, &change);
    use crate::project::numbering::WireChange as W;
    // Sem número não há o que mostrar; ao numerar, escolhe-se o troço que o mostra.
    let shown = !number.is_empty() && get(SHOW_NUM) != Some("0");
    set(W::ShowNumber(shown));
    set(W::ShowSection(get(SHOW_SECTION) == Some("1")));
    set(W::Length(get(LENGTH).and_then(|v| v.parse().ok())));
}

pub(super) fn wire_num(wire: &SchematicItem) -> Option<String> {
    let text = match wire.tag.trim() {
        "" => wire.trailing_str.trim(),
        tag => tag,
    };
    (!text.is_empty()).then(|| text.to_string())
}

pub(super) fn wire_attributes(wire: &SchematicItem) -> HashMap<String, String> {
    let mut out = HashMap::new();
    let mut put = |name: &str, value: String| out.insert(name.to_string(), value);
    if let Some(section) = crate::project::numbering::section(wire) {
        put(SECTION, section.to_string());
        put(SHOW_SECTION, i32::from(wire.show_value == 1).to_string());
    }
    if let Some(cm) = wire.length_cm {
        put(LENGTH, cm.to_string());
    }
    if !wire.tag.trim().is_empty() {
        put(SHOW_NUM, i32::from(wire.show_tag == 1).to_string());
    }
    out
}

/// Um condutor que veio do ficheiro fica com o que os seus troços têm agora.
pub(super) fn update_conductor(cond: &mut QetConductor, wires: &[&SchematicItem]) {
    let Some(first) = wires.first() else {
        return;
    };
    let mut whole = (*first).clone();
    whole.length_cm = (wires.iter().filter_map(|w| w.length_cm)).reduce(|a, b| a + b);
    whole.show_tag = i32::from(wires.iter().any(|w| w.show_tag == 1));
    whole.show_value = i32::from(wires.iter().any(|w| w.show_value == 1));
    let num = wire_num(&whole);
    if cond.num != num {
        cond.formula.clone_from(&num);
        cond.num = num;
    }
    for name in [SECTION, LENGTH, SHOW_SECTION] {
        cond.raw_attributes.remove(name);
    }
    cond.raw_attributes.extend(wire_attributes(&whole));
}

/// Salva um `QetProject` no caminho especificado de forma atômica utilizando o helper centralizado.
pub(super) const PARTS_PROPERTY: &str = "rustsimu_lista_pecas";
/// Os símbolos das bibliotecas do utilizador que as folhas usam.
pub(super) const SYMBOLS_PROPERTY: &str = "rustsimu_simbolos";
pub(super) const TITLE_BLOCKS_PROPERTY: &str = "rustsimu_legendas";
/// O que é próprio de um cabo ([`crate::project::cables`]).
pub(super) const CABLE_NAME: &str = "cade_cable_name";
pub(super) const CABLE_KIND: &str = "cade_cable_type";
pub(super) const CABLE_LENGTH: &str = "cade_length";
/// Atributo que leva o desenho da tabela de peças ou do cabo até à definição do elemento; como
/// não começa por `cade_`, não vai para o ficheiro.
pub(super) const DRAWING: &str = "drawing";
/// O mesmo para o sítio da etiqueta e do valor; vazio, o texto não se mostra.
pub(super) const TAG_AT: &str = "tag_at";
pub(super) const VALUE_AT: &str = "value_at";

pub(super) fn caption_place((x, y): (f32, f32), points: f32) -> String {
    let (dx, dy) = crate::files::qet_drawing::text_margin(points, 0.0);
    [x - dx, y - dy, points]
        .map(crate::files::qet_drawing::number)
        .join(" ")
}
