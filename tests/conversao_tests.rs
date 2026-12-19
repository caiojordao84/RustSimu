//! Fase 6: gravar noutro formato e reabrir não pode mudar o que está ligado a quê.

use cade_simu_rs::conversion::{after_import, for_cad_export, item_label};
use cade_simu_rs::model::{ProjectPage, SchematicDocument, SchematicItem};
use cade_simu_rs::{io, sim, xref};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// Rótulo estável de uma peça: o mesmo antes e depois da conversão.
fn label(i: &SchematicItem) -> String {
    let kind = i
        .symbol_id_or_slug()
        .map(str::to_string)
        .unwrap_or_else(|| i.tipo.to_string());
    match i.tag.trim() {
        "" => format!("{kind}@{},{}", i.x1, i.y1),
        tag => format!("{kind}{tag}"),
    }
}

fn is_device(i: &SchematicItem) -> bool {
    !i.is_wire() && !i.is_junction() && !i.is_graphic()
}

fn devices(d: &SchematicDocument) -> BTreeMap<String, (i32, String)> {
    d.items
        .iter()
        .filter(|i| is_device(i))
        .map(|i| (label(i), (i.tipo, i.value.clone())))
        .collect()
}

/// Grupos de bornes no mesmo nó, sem as peças em `skip`.
fn nets(d: &SchematicDocument, skip: &BTreeSet<String>) -> BTreeSet<BTreeSet<String>> {
    let g = sim::graph::build_network_graph(&d.items, 0);
    let comp = xref::compute_connected_components(&g);
    let mut by_node: BTreeMap<usize, BTreeSet<String>> = BTreeMap::new();
    for (idx, nodes) in &g.item_pin_nodes {
        let it = &d.items[*idx];
        if !is_device(it) || skip.contains(&label(it)) {
            continue;
        }
        for (pin, node) in nodes.iter().enumerate() {
            by_node
                .entry(comp[*node])
                .or_default()
                .insert(format!("{}#{pin}", label(it)));
        }
    }
    by_node.into_values().filter(|s| s.len() > 1).collect()
}

fn projects() -> Vec<(String, Vec<ProjectPage>)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Projetos");
    let mut files: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    assert!(files.len() >= 10, "{files:?}");
    files
        .into_iter()
        .map(|f| {
            let name = f.file_stem().unwrap().to_string_lossy().to_string();
            (name, io::load_project(&f).unwrap().pages)
        })
        .collect()
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("rustsimu_conversao_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join(name)
}

#[test]
fn json_toml_e_qet_mantem_todas_as_ligacoes() {
    for (name, pages) in projects() {
        for ext in ["json", "toml", "qet"] {
            let path = temp(&format!("rt.{ext}"));
            io::save_project(&path, &pages, 0).unwrap();
            let back = io::load_project(&path).unwrap().pages;
            assert_eq!(back.len(), pages.len(), "{name}.{ext}: folhas");
            for (a, b) in pages.iter().zip(&back) {
                let none = BTreeSet::new();
                assert_eq!(devices(&a.doc), devices(&b.doc), "{name}.{ext}: peças");
                assert_eq!(
                    nets(&a.doc, &none),
                    nets(&b.doc, &none),
                    "{name}.{ext}: ligações"
                );
            }
        }
    }
}

#[test]
fn cad_perde_so_o_que_o_relatorio_anuncia() {
    let mut fluid_projects = 0;
    for (name, pages) in projects() {
        for (i, page) in pages.iter().enumerate() {
            let report = for_cad_export(&page.doc, pages.len(), false);
            let bytes = cade_simu_rs::export::export_to_cad(&page.doc, true);
            let back = io::parse_cad_bytes(&bytes).unwrap();

            let announced: BTreeSet<String> = page
                .doc
                .items
                .iter()
                .filter(|it| report.dropped.contains(&item_label(it)))
                .map(label)
                .collect();
            let before = devices(&page.doc);
            let after = devices(&back);
            let lost: BTreeSet<String> = before
                .keys()
                .filter(|k| !after.contains_key(*k))
                .cloned()
                .collect();
            let lost_parts: BTreeSet<String> = lost
                .iter()
                .filter(|k| {
                    page.doc
                        .items
                        .iter()
                        .any(|it| &label(it) == *k && cade_simu_rs::parts::is_part(it))
                })
                .cloned()
                .collect();
            assert_eq!(lost_parts, announced, "{name} folha {i}");
            assert!(
                after.keys().all(|k| before.contains_key(k)),
                "{name} folha {i}: peças novas"
            );
            assert_eq!(
                nets(&page.doc, &lost),
                nets(&back, &lost),
                "{name} folha {i}: ligações"
            );
            if !announced.is_empty() {
                fluid_projects += 1;
            }
        }
    }
    assert!(
        fluid_projects >= 2,
        "a pneumática e a hidráulica não cabem no .cad"
    );
}

#[test]
fn ct_le_se_mas_nao_se_grava() {
    let pages = projects().remove(0).1;
    let err = io::save_project(&temp("x.ct"), &pages, 0)
        .unwrap_err()
        .to_string();
    assert!(err.contains("não os grava"), "{err}");
    assert!(!cade_simu_rs::export::ExportFormat::ALL
        .iter()
        .any(|f| f.extension() == "ct"));
}

#[test]
fn relatorio_de_importacao_cad() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Projetos");
    let pages = io::load_project(&dir.join("Partida Direta.cad"))
        .unwrap()
        .pages;
    let report = after_import("Importação".into(), &pages, Vec::new());
    assert!(report.is_clean(), "{report:?}");
    assert!(report.converted >= 10, "{report:?}");

    // Uma peça que o simulador não conhece aparece como desenho.
    let mut pages = pages;
    let id = pages[0].doc.next_id();
    let mut odd = SchematicItem::new_wire(id, 20000, 30, 30, 30, 30);
    odd.symbol_id = Some("simbolo-que-nao-existe".into());
    odd.tag = "-X9".into();
    pages[0].doc.items.push(odd);
    let report = after_import("Importação".into(), &pages, vec!["Objeto \"x\"".into()]);
    assert_eq!(report.drawing_only.len(), 1, "{report:?}");
    assert!(report.drawing_only[0].starts_with("-X9:"), "{report:?}");
    assert!(report.summary().contains("1 só como desenho"));
    assert!(report.summary().contains("1 de fora"));
}

#[test]
fn exportar_cad_com_varias_folhas_avisa() {
    let all = projects();
    let (name, pages) = all
        .iter()
        .find(|(n, _)| n.starts_with("Prensa"))
        .expect("Prensa");
    let report = for_cad_export(&pages[1].doc, pages.len(), true);
    assert_eq!(report.notes.len(), 2, "{name}: {report:?}");
    assert!(report.dropped.is_empty(), "a folha elétrica passa toda");
}

#[test]
fn marca_e_modelo_vao_para_os_campos_do_qelectrotech() {
    use cade_simu_rs::parts::{build_rows, PartsList};
    let all = projects();
    let pages = &all.iter().find(|(n, _)| n == "Partida Direta").unwrap().1;
    let mut list = PartsList::default();
    let rows = build_rows(pages, &list);
    let km = rows
        .iter()
        .find(|r| r.tags.iter().any(|t| t.contains("KM1")))
        .expect("KM1");
    let entry = list.entry_mut(&km.key);
    entry.brand = "Schneider & Co".into();
    entry.model = "LC1D09".into();

    let path = temp("marca.qet");
    io::save_project_with_parts(&path, pages, 0, &list).unwrap();
    let xml = std::fs::read_to_string(&path).unwrap();
    assert!(
        xml.contains(r#"<elementInformation name="manufacturer" show="1">Schneider &amp; Co</elementInformation>"#),
        "marca no elemento"
    );
    assert!(xml.contains(r#"name="manufacturer_reference" show="1">LC1D09<"#));

    // Sem a lista do RustSimu, os campos dos elementos chegam para a refazer.
    let start = xml.find("<property name=\"rustsimu_lista_pecas\"").unwrap();
    let end = start + xml[start..].find("</property>").unwrap() + "</property>".len();
    let foreign = format!("{}{}", &xml[..start], &xml[end..]);
    let project = cade_simu_rs::qet::load_qet_from_str(&foreign).unwrap();
    assert!(project.parts.is_empty());
    let back: Vec<ProjectPage> = (0..project.diagrams.len())
        .map(|i| {
            ProjectPage::new(
                i + 1,
                "F",
                cade_simu_rs::qet::diagram_to_document(&project, i),
            )
        })
        .collect();
    let rebuilt = cade_simu_rs::qet::parts_from_elements(&project, &back);
    let data = &rebuilt.entries[&km.key];
    assert_eq!(
        (data.brand.as_str(), data.model.as_str()),
        ("Schneider & Co", "LC1D09")
    );
}
