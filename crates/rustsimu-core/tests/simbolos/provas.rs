//! Folhas de prova para rever à vista. Não correm com os outros: `RUSTSIMU_PROVA=<pasta> cargo
//! test --test simbolos prova -- --ignored`.

use crate::bancada::new_doc;
use crate::comum::sem_moldura;
use rustsimu_core::export::{export_to_svg, ExportOptions};
use rustsimu_core::model::{Potential, SchematicDocument, SchematicItem};
use rustsimu_core::symbols::{fine_line, symbol_catalog};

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

/// Folha de prova: todas as peças da biblioteca desenhadas, com o nome, em páginas SVG.
#[test]
#[ignore = "gera SVG para rever à vista"]
fn prova_da_biblioteca() {
    let out = std::path::PathBuf::from(std::env::var("RUSTSIMU_PROVA").expect("RUSTSIMU_PROVA"));
    std::fs::create_dir_all(&out).unwrap();
    let mut doc = SchematicDocument::default();
    let mut names = Vec::new();
    for s in rustsimu_core::symbols::symbol_catalog().iter() {
        let id = doc.next_id();
        let mut it = s.instantiate(id, 300, 300, 0);
        it.show_tag = 0;
        doc.items.push(it);
        names.push((id, format!("{} {}", s.tipo, s.name)));
    }
    rustsimu_core::symbols::pneu::palette::ensure_svg_registrados();
    let dict = rustsimu_core::symbols::dictionary::global_concept_dictionary();
    for e in rustsimu_core::symbols::pneu::palette::entradas_v1() {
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
            let part = rustsimu_core::export::export_to_svg(&doc, Some(&[*id]), sem_moldura());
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

/// Folha com as 157 peças em repouso e acionadas, para ver à vista.
#[test]
#[ignore = "gera SVG para rever à vista"]
fn prova_dos_estados() {
    let dir = std::path::PathBuf::from(std::env::var("RUSTSIMU_PROVA").expect("RUSTSIMU_PROVA"));
    for (nome, faixa) in [
        ("motores", 1000..=1018),
        ("potencia", 1050..=1067),
        ("passivos", 1080..=1082),
        ("semicondutores", 1083..=1104),
        ("termistores_e_potenciometros", 1105..=1111),
        ("aparelhos_e_lampadas", 1112..=1123),
        ("sensores_de_medida", 1124..=1134),
        ("blocos_de_controlo", 1135..=1155),
        ("proporcionais", 1156..=1160),
        ("reles", 1070..=1076),
        ("supervisores", 9040..=9045),
        ("detetores", 7500..=7600),
        ("bobinas", 9000..=9016),
        ("alimentacoes", 3000..=3020),
        ("fusiveis", 5000..=5009),
        ("disjuntores", 6000..=6014),
        ("contactos", 7000..=7015),
        ("botoes", 8000..=8034),
        ("bornes", 4011..=4017),
    ] {
        for ativo in [false, true] {
            let mut doc = new_doc();
            let pecas = symbol_catalog()
                .iter()
                .filter(|s| fine_line(s.tipo) && faixa.contains(&s.tipo));
            for (i, s) in pecas.enumerate() {
                let (x, y) = (20 + (i as i32 % 7) * 54, 20 + (i as i32 / 7) * 33);
                let id = i as i32 + 1;
                doc.items.push(s.instantiate(id, x, y, 0));
                let st = doc.sim.get_mut(id);
                st.active = ativo && !(5000..=5004).contains(&s.tipo);
                st.manual_latched = ativo;
                st.sensor_triggered = ativo;
                st.potential = Potential::DcPos;
            }
            let ids: Vec<i32> = doc.items.iter().map(|i| i.id).collect();
            let opts = ExportOptions {
                simulation: ativo,
                show_terminals: true,
                ..ExportOptions::default()
            };
            let svg = export_to_svg(&doc, Some(&ids), opts);
            std::fs::write(dir.join(format!("{nome}-{}.svg", ativo as u8)), svg).unwrap();
        }
    }
}
