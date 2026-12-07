//! P5 — página `.ct` → esquema RustSimu; topologia de TP101_17.

use ct_parser::adaptador::{adaptar, classe_de_tipo_ct, topologia_bate};
use ct_parser::contrato::GRADE_PX;
use ct_parser::dicionario::por_classe;
use ct_parser::eh_conexao;
use ct_parser::Pagina;

fn tp101() -> Pagina {
    let bytes = include_bytes!("fixtures/TP101_17.ct.corpo.txt");
    Pagina::parse(bytes).expect("TP101_17")
}

#[test]
fn mapeamento_tipos_ct() {
    assert_eq!(classe_de_tipo_ct("WV_5"), Some("PVWM8"));
    assert_eq!(classe_de_tipo_ct("WV_3"), Some("PVWM1"));
    assert_eq!(classe_de_tipo_ct("CylDGPPAB"), Some("PAL2"));
    assert_eq!(classe_de_tipo_ct("PPE1"), Some("PPE1"));
    assert_eq!(classe_de_tipo_ct("PVS2"), Some("PVS2"));
    assert!(por_classe("PVS4").is_some());
    assert!(por_classe("PVS4").unwrap().simular);
    assert_eq!(classe_de_tipo_ct("PVS4"), Some("PVS4"));
}

#[test]
fn tp101_itens_v1_e_ignorados() {
    let pag = tp101();
    let ad = adaptar(&pag);

    let conceitos: Vec<_> = ad
        .esquema
        .itens
        .iter()
        .map(|i| i.concept_id.as_str())
        .collect();
    assert!(conceitos.contains(&"pneu.valve.5_2"));
    assert!(conceitos.contains(&"pneu.cylinder.double"));
    assert!(conceitos.contains(&"pneu.source.air"));
    assert!(conceitos.contains(&"pneu.logic.and"));
    assert!(conceitos.contains(&"pneu.valve.quick_exhaust"));
    assert!(conceitos.contains(&"pneu.valve.3_2"));

    // Junções e conexões nunca são itens.
    assert!(ad.esquema.itens.iter().all(|i| !eh_conexao(&i.concept_id)));

    assert!(conceitos.contains(&"pneu.valve.check")); // PVS4 P7.2

    let ign: Vec<_> = ad.ignorados.iter().map(|(_, t)| t.as_str()).collect();
    // R_SCHALT / PVS4 agora importam como item visual (dicionário).
    assert!(!ign.contains(&"PVS4"));
    assert!(!ign.contains(&"R_SCHALT"));
    assert!(ad
        .esquema
        .itens
        .iter()
        .any(|i| i.concept_id.contains("position") || i.concept_id.contains("sensor")));
    assert!(ign.contains(&"TimerClosedP"));
    assert!(!ign.contains(&"text"));
    assert!(!ad.textos.is_empty());
    assert!(!ign.iter().any(|t| eh_conexao(t)));
}

#[test]
fn tp101_topologia_preservada() {
    let pag = tp101();
    let rede = pag.rede();
    let ad = adaptar(&pag);

    // Válvula 5/2 (O0) e PVS2 (O58) — mesmo cruzamento validado no corpus.
    assert!(topologia_bate(&ad.ligacoes, &rede, 0));
    assert!(topologia_bate(&ad.ligacoes, &rede, 58));
    assert!(topologia_bate(&ad.ligacoes, &rede, 12));
    assert!(topologia_bate(&ad.ligacoes, &rede, 43));

    // Porta 1 da WV_5 e porta 1 da PVS2 no mesmo nó (corpus).
    let no_v = ad
        .ligacoes
        .iter()
        .find(|l| l.item_id == 0 && l.porta == 1)
        .map(|l| l.no);
    let no_p = ad
        .ligacoes
        .iter()
        .find(|l| l.item_id == 58 && l.porta == 1)
        .map(|l| l.no);
    assert_eq!(no_v, no_p);
    assert!(no_v.is_some());
}

#[test]
fn bornes_na_grade() {
    let ad = adaptar(&tp101());
    for item in &ad.esquema.itens {
        assert_eq!(item.x % GRADE_PX, 0, "item {}", item.id);
        assert_eq!(item.y % GRADE_PX, 0, "item {}", item.id);
        assert!((0..=7).contains(&item.orientacao));
        for b in &item.bornes {
            assert_eq!(b.x % GRADE_PX, 0, "borne {} de {}", b.nome, item.id);
            assert_eq!(b.y % GRADE_PX, 0, "borne {} de {}", b.nome, item.id);
        }
    }
    for c in &ad.esquema.condutores {
        assert_eq!(c.x1 % GRADE_PX, 0);
        assert_eq!(c.y1 % GRADE_PX, 0);
        assert_eq!(c.x2 % GRADE_PX, 0);
        assert_eq!(c.y2 % GRADE_PX, 0);
    }
}

#[test]
fn tubos_sao_manhattan_com_vertices() {
    let pag = tp101();
    let ad = adaptar(&pag);
    assert!(
        ad.esquema.condutores.len() > pag.cons.len(),
        "deve expandir L em vários trechos H/V (got {} cons, {} segs)",
        pag.cons.len(),
        ad.esquema.condutores.len()
    );
    for c in &ad.esquema.condutores {
        assert!(
            c.x1 == c.x2 || c.y1 == c.y2,
            "segmento diagonal ({},{})→({},{})",
            c.x1,
            c.y1,
            c.x2,
            c.y2
        );
        assert_eq!(c.x1 % GRADE_PX, 0);
        assert_eq!(c.y1 % GRADE_PX, 0);
        assert_eq!(c.x2 % GRADE_PX, 0);
        assert_eq!(c.y2 % GRADE_PX, 0);
    }
}

#[test]
fn textos_do_ct_sao_importados() {
    let ad = adaptar(&tp101());
    assert!(
        ad.textos.len() >= 5,
        "TP101_17 tem vários `text`; got {}",
        ad.textos.len()
    );
    assert!(ad
        .textos
        .iter()
        .any(|t| t.conteudo.contains('V') || t.conteudo.contains('A')));
}

#[test]
fn ancora_ppe1_coincide_com_connection() {
    use ct_parser::escala::{snap_px, unidades_para_px};
    let pag = tp101();
    let ad = adaptar(&pag);
    let ppe = ad
        .esquema
        .itens
        .iter()
        .find(|i| i.concept_id == "pneu.source.air")
        .expect("PPE1");
    let lig = ad
        .ligacoes
        .iter()
        .find(|l| l.item_id == ppe.id && l.porta == 1)
        .expect("porta 1");
    let conn = pag.objetos.get(&lig.conn).expect("conn");
    let cx = snap_px(unidades_para_px((conn.bbox[0] + conn.bbox[2]) as f64 / 2.0));
    let cy = snap_px(unidades_para_px((conn.bbox[1] + conn.bbox[3]) as f64 / 2.0));
    // Âncora PIC do triângulo = tip = Connection da porta 1.
    assert_eq!(
        (ppe.x, ppe.y),
        (cx, cy),
        "âncora PPE1 deve cair na Connection"
    );
}
