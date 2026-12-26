use super::*;
use crate::symbols::dictionary::global_concept_dictionary;

#[test]
fn amostra_qet_pneumatic_resolve() {
    let samples = [
        (
            "pneumatic/5010_compressed_air/valves/5_2_monostable_valve.elmt",
            "pneu.valve.5_2",
        ),
        (
            "pneumatic/5010_compressed_air/501010_air_generation/air_compressor_in_general",
            "pneu.source.air",
        ),
        (
            "pneumatic/5010_compressed_air/actuators/double_acting_cylinder",
            "pneu.cylinder.double",
        ),
    ];
    let dict = global_concept_dictionary();
    for (slug, expect) in samples {
        let cid = concept_id_from_qet_pneumatic(slug).expect(slug);
        assert_eq!(cid, expect, "{slug}");
        assert!(dict.get_by_id(cid).is_some(), "conceito {cid}");
    }
}

#[test]
fn catalogo_qet_pneumatic_taxa_de_match() {
    let dict = crate::symbols::canonical::global_dictionary().expect("bibliotecas do programa");
    let elements = dict.elements.iter().filter(|e| e.family == "pneumatic");
    let slugs: Vec<_> = elements
        .map(|e| format!("{}/{}", e.category, e.slug))
        .collect();
    let total = slugs.len();
    let known = |slug: &&String| concept_id_from_qet_pneumatic(slug).is_some();
    let matched = slugs.iter().filter(known).count();
    assert_eq!(total, 343, "catálogo QET pneumatic");
    assert!(
        matched >= 240,
        "esperava ≥240 matches de 343, got {matched}"
    );
}
