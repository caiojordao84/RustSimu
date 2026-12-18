//! Fase 9: a nossa peça é a soberana, biblioteca e símbolos.

use std::collections::VecDeque;

use cade_simu_rs::model::{SchematicDocument, SchematicItem};
use cade_simu_rs::sim::graph::{build_network_graph, item_pin_points};

/// Projeto do QElectroTech com um botão NA (bornes 13/14) e uma bobina (bornes sem nome),
/// com o 14 do botão ligado ao primeiro borne da bobina.
const QET_EXTERNO: &str = r#"<project title="Externo" version="0.100">
<collection>
 <category name="import">
  <category name="electric">
   <category name="10_allpole">
    <category name="380_signaling_operating">
     <category name="20_push_buttons">
      <element name="push-button.elmt">
       <definition type="element" width="20" height="40" hotspot_x="10" hotspot_y="20" link_type="simple">
        <description>
         <line x1="0" y1="-20" x2="0" y2="20" style="line-style:normal"/>
         <terminal x="0" y="-20" orientation="n" uuid="{b1}" name="13"/>
         <terminal x="0" y="20" orientation="s" uuid="{b2}" name="14"/>
        </description>
       </definition>
      </element>
     </category>
    </category>
    <category name="coils">
     <element name="coil.elmt">
      <definition type="element" width="20" height="40" hotspot_x="10" hotspot_y="20" link_type="master">
       <description>
        <rect x="-10" y="-10" width="20" height="20" style="line-style:normal"/>
        <terminal x="0" y="-20" orientation="n" uuid="{c1}"/>
        <terminal x="0" y="20" orientation="s" uuid="{c2}"/>
       </description>
      </definition>
     </element>
    </category>
   </category>
  </category>
 </category>
</collection>
<diagram order="1" title="Folha" rows="4" cols="8" rowsize="80" colsize="60">
 <elements>
  <element uuid="{e1}" type="embed://import/electric/10_allpole/380_signaling_operating/20_push_buttons/push-button.elmt" x="100" y="100" orientation="0" z="10">
   <elementInformations><elementInformation name="label" show="1">S1</elementInformation></elementInformations>
  </element>
  <element uuid="{e2}" type="embed://import/electric/10_allpole/coils/coil.elmt" x="100" y="200" orientation="0" z="10">
   <elementInformations><elementInformation name="label" show="1">K1</elementInformation></elementInformations>
  </element>
 </elements>
 <conductors>
  <conductor element1="{e1}" terminal1="{b2}" element2="{e2}" terminal2="{c1}"/>
 </conductors>
</diagram>
</project>"#;

fn connected(doc: &SchematicDocument, a: (i32, i32), b: (i32, i32)) -> bool {
    let g = build_network_graph(&doc.items, 1);
    let (Some(&na), Some(&nb)) = (g.pt_map.get(&a), g.pt_map.get(&b)) else {
        return false;
    };
    let mut seen = vec![false; g.all_points.len()];
    let mut queue = VecDeque::from([na]);
    while let Some(n) = queue.pop_front() {
        if n == nb {
            return true;
        }
        if std::mem::replace(&mut seen[n], true) {
            continue;
        }
        queue.extend(g.base_adj[n].iter().copied());
    }
    false
}

fn by_tag<'a>(doc: &'a SchematicDocument, tag: &str) -> &'a SchematicItem {
    doc.items.iter().find(|i| i.tag == tag).unwrap()
}

#[test]
fn pecas_do_qelectrotech_passam_a_ser_as_nossas() {
    let proj = cade_simu_rs::qet::load_qet_from_str(QET_EXTERNO).unwrap();
    let doc = cade_simu_rs::qet::diagram_to_document(&proj, 0);

    let button = by_tag(&doc, "S1");
    let coil = by_tag(&doc, "K1");
    assert_eq!(button.tipo, 8000, "botão NA do QElectroTech -> o nosso");
    assert_eq!(coil.tipo, 9000, "bobina do QElectroTech -> a nossa");

    // O 14 do botão continua ligado ao A1 da bobina, e os fios estão a 90°.
    let b = item_pin_points(button);
    let c = item_pin_points(coil);
    assert!(connected(&doc, b[1], c[0]), "14 -> A1 perdeu-se");
    assert!(!connected(&doc, b[0], c[0]), "o 13 não estava ligado");
    assert!(doc
        .items
        .iter()
        .filter(|i| i.is_wire())
        .all(|w| w.x1 == w.x2 || w.y1 == w.y2));
}

#[test]
fn gravar_no_mesmo_qet_devolve_o_elemento_deles_no_sitio() {
    let proj = cade_simu_rs::qet::load_qet_from_str(QET_EXTERNO).unwrap();
    let doc = cade_simu_rs::qet::diagram_to_document(&proj, 0);
    let mut diag = proj.diagrams[0].clone();
    cade_simu_rs::qet::update_diagram_from_document(&mut diag, &doc);
    for el in &diag.elements {
        if el.uuid == "{e1}" {
            assert!(el.element_type.ends_with("push-button.elmt"));
            assert_eq!((el.x, el.y), (100.0, 100.0));
        }
        if el.uuid == "{e2}" {
            assert!(el.element_type.ends_with("coil.elmt"));
            assert_eq!((el.x, el.y), (100.0, 200.0));
        }
    }
    // Um só condutor, como no original: os cantos novos não se gravam como condutores soltos.
    assert_eq!(diag.conductors.len(), 1);
}

#[test]
fn pecas_eletricas_do_fluidsim_viram_as_nossas_ao_abrir() {
    // Projeto antigo com uma bobina do FluidSIM guardada como peça externa.
    let dict = cade_simu_rs::dictionary::global_concept_dictionary();
    let concept = dict.get_by_fluidsim_class("E_S011").unwrap();
    let mut doc = SchematicDocument::default();
    let mut item = SchematicItem::new_wire(1, 20000, 90, 90, 90, 90);
    item.symbol_id = Some("E_S011".into());
    item.qet_type = Some("E_S011".into());
    for (i, p) in concept.canonical_pins.iter().enumerate() {
        item.pins[i] = p.clone();
    }
    item.tag = "S1".into();
    doc.items.push(item);
    assert_eq!(cade_simu_rs::sovereign::normalize(&mut doc), 1);
    assert_eq!(doc.items[0].tipo, 8000);
    assert_eq!(doc.items[0].tag, "S1");
}

#[test]
fn todas_as_pecas_da_biblioteca_se_desenham() {
    let mut doc = SchematicDocument::default();
    let mut names = Vec::new();
    for s in cade_simu_rs::symbols::symbol_catalog().iter() {
        let id = doc.next_id();
        doc.items.push(s.instantiate(id, 300, 300, 0));
        names.push((id, format!("{} {}", s.tipo, s.name)));
    }
    cade_simu_rs::pneu::palette::ensure_svg_registrados();
    let dict = cade_simu_rs::dictionary::global_concept_dictionary();
    for e in cade_simu_rs::pneu::palette::entradas_v1() {
        // As válvulas configuráveis não têm conceito: os bornes vêm da entrada.
        let c = dict.get_by_fluidsim_class(e.classe);
        let cade_tipo = c.and_then(|c| c.cade_tipo);
        let id = doc.next_id();
        let mut it = SchematicItem::new_wire(id, cade_tipo.unwrap_or(20000), 300, 300, 300, 300);
        let pins = c.map_or(&e.pins, |c| &c.canonical_pins);
        for (i, p) in pins.iter().take(7).enumerate() {
            it.pins[i] = p.clone();
        }
        if cade_tipo.is_none() {
            it.symbol_id = Some(e.classe.to_string());
            it.qet_type = Some(e.classe.to_string());
        }
        it.symbol_state = Some('0');
        doc.items.push(it);
        names.push((id, e.classe.to_string()));
    }
    let mut missing = Vec::new();
    for (id, name) in &names {
        let svg = cade_simu_rs::export::export_to_svg(&doc, Some(&[*id]), false);
        // O fundo é sempre um <rect>; uma peça desenhada tem mais traços. O "?" é a
        // marca de peça sem desenho.
        let strokes = [
            "<line",
            "<path",
            "<polyline",
            "<polygon",
            "<circle",
            "<ellipse",
        ]
        .iter()
        .map(|t| svg.matches(t).count())
        .sum::<usize>()
            + svg.matches("<rect").count().saturating_sub(1);
        if strokes == 0 || svg.contains(">?<") {
            missing.push(name.clone());
        }
    }
    assert!(missing.is_empty(), "sem desenho: {missing:?}");
}

/// Folha de prova: todas as peças da biblioteca desenhadas, com o nome, em páginas SVG.
/// Corre a pedido: `RUSTSIMU_PROVA=<pasta> cargo test --test fase9_tests folha_de_prova -- --ignored`
#[test]
#[ignore]
fn folha_de_prova() {
    let out = std::path::PathBuf::from(std::env::var("RUSTSIMU_PROVA").expect("RUSTSIMU_PROVA"));
    std::fs::create_dir_all(&out).unwrap();
    let mut doc = SchematicDocument::default();
    let mut names = Vec::new();
    for s in cade_simu_rs::symbols::symbol_catalog().iter() {
        let id = doc.next_id();
        let mut it = s.instantiate(id, 300, 300, 0);
        it.show_tag = 0;
        doc.items.push(it);
        names.push((id, format!("{} {}", s.tipo, s.name)));
    }
    cade_simu_rs::pneu::palette::ensure_svg_registrados();
    let dict = cade_simu_rs::dictionary::global_concept_dictionary();
    for e in cade_simu_rs::pneu::palette::entradas_v1() {
        // As válvulas configuráveis não têm conceito: os bornes vêm da entrada.
        let c = dict.get_by_fluidsim_class(e.classe);
        let cade_tipo = c.and_then(|c| c.cade_tipo);
        let id = doc.next_id();
        let mut it = SchematicItem::new_wire(id, cade_tipo.unwrap_or(20000), 300, 300, 300, 300);
        let pins = c.map_or(&e.pins, |c| &c.canonical_pins);
        for (i, p) in pins.iter().take(7).enumerate() {
            it.pins[i] = p.clone();
        }
        if cade_tipo.is_none() {
            it.symbol_id = Some(e.classe.to_string());
            it.qet_type = Some(e.classe.to_string());
        }
        it.symbol_state = Some('0');
        doc.items.push(it);
        names.push((id, format!("{} {}", e.classe, e.name_pt)));
    }
    let (cols, per, w, h) = (6usize, 36usize, 230, 200);
    for (page, chunk) in names.chunks(per).enumerate() {
        let rows = chunk.len().div_ceil(cols);
        let mut svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\"><rect width=\"100%\" height=\"100%\" fill=\"#fff\"/>",
            cols * w,
            rows * h
        );
        for (i, (id, name)) in chunk.iter().enumerate() {
            let (x, y) = ((i % cols) * w, (i / cols) * h);
            let part = cade_simu_rs::export::export_to_svg(&doc, Some(&[*id]), false);
            let part = part
                .trim_start_matches(|c| c != '>')
                .trim_start_matches('>');
            let part = part.trim_start();
            let part = part.replacen(
                "<svg ",
                &format!(
                    "<svg x=\"{}\" y=\"{}\" preserveAspectRatio=\"xMidYMid meet\" data-w ",
                    x + 10,
                    y + 8
                ),
                1,
            );
            // A largura e a altura da célula substituem as do desenho.
            let part = regex_free_size(&part, w - 20, h - 48);
            svg.push_str(&format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"none\" stroke=\"#ccc\"/>",
                x + 2,
                y + 2,
                w - 4,
                h - 4
            ));
            svg.push_str(&part);
            let label: String = name
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .chars()
                .take(40)
                .collect();
            svg.push_str(&format!(
                "<text x=\"{}\" y=\"{}\" font-size=\"11\" font-family=\"DejaVu Sans\">{label}</text>",
                x + 8,
                y + h - 20
            ));
        }
        svg.push_str("</svg>");
        std::fs::write(out.join(format!("folha_de_prova_{:02}.svg", page + 1)), svg).unwrap();
    }
}

/// Troca o `width`/`height` do primeiro `<svg` pelos da célula.
fn regex_free_size(svg: &str, w: usize, h: usize) -> String {
    let start = svg.find("<svg ").unwrap_or(0);
    let end = svg[start..]
        .find('>')
        .map(|e| start + e)
        .unwrap_or(svg.len());
    let mut head = svg[start..end].to_string();
    for attr in ["width", "height"] {
        if let Some(p) = head.find(&format!(" {attr}=\"")) {
            let q = head[p + attr.len() + 3..].find('"').unwrap() + p + attr.len() + 3;
            head.replace_range(p..=q, "");
        }
    }
    head = head.replace(" data-w ", &format!(" width=\"{w}\" height=\"{h}\" "));
    format!("{}{}{}", &svg[..start], head, &svg[end..])
}

#[test]
fn procura_esconde_os_elementos_do_qet_que_ja_sao_nossos() {
    assert!(cade_simu_rs::sovereign::qet_slug_has_native("push-button"));
    assert!(cade_simu_rs::sovereign::qet_slug_has_native("coil"));
    assert!(!cade_simu_rs::sovereign::qet_slug_has_native(
        "um-elemento-que-nao-existe"
    ));
}
