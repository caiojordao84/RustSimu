//! Os projetos de exemplo que vão com o programa.
//!
//! O programa não avisa quando uma TAG se repete entre folhas: esse cuidado é de quem
//! desenha. Por isso os nossos exemplos têm de estar certos.

use std::path::{Path, PathBuf};

use crate::comum::examples;
use rustsimu_core::files::io::load_project;
use rustsimu_core::symbols::ApparatusRole;

/// Os ficheiros de teste servem para experimentar peças, não são exemplos. Em "Ligação três motores" os
/// três relés térmicos usam um só contacto F7: separá-los pede mais contactos no comando.
fn is_known(path: &Path, tag: &str) -> bool {
    let name = path.file_stem().and_then(|n| n.to_str()).unwrap_or("");
    name.contains("teste") || (name == "Ligação três motores" && tag.ends_with("F7"))
}

#[test]
fn os_exemplos_nao_repetem_tags() {
    let mut repeated = Vec::new();
    for path in examples() {
        let project = load_project(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let xref = rustsimu_core::project::xref::collect_project_xrefs(
            &project.pages,
            0,
            &project.pages[0].doc,
        );
        for group in xref.groups.iter().filter(|g| g.has_duplicate_primary) {
            // Um botão com dois contactos desenha-se com a mesma TAG duas vezes.
            let button = group.primary.as_ref().map(|p| p.role);
            if button == Some(ApparatusRole::SwitchOrButton) || is_known(&path, &group.tag) {
                continue;
            }
            repeated.push(format!("{}: {}", path.display(), group.tag));
        }
    }
    assert!(
        repeated.is_empty(),
        "TAGs repetidas:\n{}",
        repeated.join("\n")
    );
}

/// As ligações da lista, somadas, dão as redes do esquema: nem uma a mais nem uma a menos.
/// E todos os relatórios saem com todas as páginas que o índice indica.
#[test]
fn os_relatorios_dos_exemplos_batem_certo_com_o_esquema() {
    use rustsimu_core::export::project_reports::{build, connections, layout, Kind, Page, Project};
    use rustsimu_core::project::xref::compute_connected_components;
    use rustsimu_core::sim::graph::build_network_graph;
    use std::collections::{BTreeSet, HashMap};

    type Pin = (i32, usize);
    let mut listed = 0;
    for path in examples() {
        let file = load_project(&path).unwrap();
        let photos = Default::default();
        let project = Project {
            photos: &photos,
            lang: Default::default(),
            pages: &file.pages,
            parts: &file.parts,
            colors: Default::default(),
            name: "exemplo",
        };
        let wires = connections::collect(project.lang, project.pages, &project.colors);
        listed += wires.len();
        for (n, page) in file.pages.iter().enumerate() {
            let here: Vec<_> = wires.iter().filter(|w| w.page == n).collect();
            // As referências de fio com a mesma TAG não são um fio desenhado.
            let mut items = page.doc.items.clone();
            for item in items.iter_mut().filter(|i| matches!(i.tipo, 4013 | 4014)) {
                item.tag.clear();
            }
            let graph = build_network_graph(&items, 0);
            let net = compute_connected_components(&graph);
            let mut drawn: HashMap<usize, BTreeSet<Pin>> = HashMap::new();
            for (k, nodes) in &graph.item_pin_nodes {
                for (pin, node) in nodes.iter().enumerate() {
                    let pins = drawn.entry(net[*node]).or_default();
                    pins.insert((items[*k].id, pin));
                }
            }
            for item in items.iter().filter(|i| matches!(i.tipo, 4013 | 4014)) {
                if let Some(node) = graph.node_at(item.x1, item.y1) {
                    let pins = drawn.entry(net[node]).or_default();
                    pins.insert((item.id, usize::MAX));
                }
            }
            let mut drawn: Vec<_> = drawn.into_values().filter(|p| p.len() > 1).collect();
            // Dois bornes da mesma peça no mesmo ponto não são uma ligação.
            let count: usize = drawn.iter().map(|p| p.len() - 1).sum();
            assert!(here.len() <= count, "{} folha {}", path.display(), n + 1);

            let mut reported: Vec<BTreeSet<Pin>> = Vec::new();
            for wire in here {
                let ends = [&wire.from, &wire.to].map(|e| (e.item, e.pin.unwrap_or(usize::MAX)));
                let (mut joined, rest): (Vec<_>, Vec<_>) = (reported.into_iter())
                    .partition(|set: &BTreeSet<Pin>| ends.iter().any(|e| set.contains(e)));
                let mut set: BTreeSet<Pin> = joined.drain(..).flatten().collect();
                set.extend(ends);
                reported = rest;
                reported.push(set);
            }
            // Um borne no mesmo ponto que outro da mesma peça conta como esse.
            let at: HashMap<Pin, (i32, usize)> = (graph.item_pin_nodes.iter())
                .flat_map(|(k, nodes)| {
                    let id = items[*k].id;
                    let same = move |(pin, node): (usize, &usize)| ((id, pin), (id, *node));
                    nodes.iter().enumerate().map(same)
                })
                .collect();
            let by_point = |sets: Vec<BTreeSet<Pin>>| {
                let mut sets: Vec<BTreeSet<Pin>> = (sets.into_iter())
                    .map(|s| s.iter().map(|p| *at.get(p).unwrap_or(p)).collect())
                    .filter(|s: &BTreeSet<Pin>| s.len() > 1)
                    .collect();
                sets.sort();
                sets
            };
            drawn = by_point(drawn);
            let reported = by_point(reported);
            assert_eq!(drawn, reported, "{} folha {}", path.display(), n + 1);
        }

        let reports: Vec<_> = Kind::ALL.iter().map(|k| build(&project, *k)).collect();
        let refs: Vec<_> = reports.iter().collect();
        let book = layout(&project, &refs, true);
        for (kind, report) in Kind::ALL.iter().zip(&reports) {
            let shown = (book.iter()).any(|b| matches!(b, Page::Report(k, _) if k == kind));
            assert_eq!(shown, !report.is_empty(), "{}: {kind:?}", path.display());
        }
        let sheets = book.iter().filter(|b| matches!(b, Page::Sheet(_))).count();
        assert_eq!(sheets, file.pages.len());
    }
    println!("{listed} ligações");
    assert!(listed > 0);
}

/// Em cada motor trifásico dos exemplos, com partida direta, inversão ou estrela-triângulo, o
/// fio de cada borne tem a cor da sua fase.
#[test]
fn os_fios_dos_motores_dos_exemplos_tem_a_cor_da_fase() {
    use rustsimu_core::export::project_reports::connections::collect;
    use rustsimu_core::project::wires::Conductor::{L1, L2, L3};

    let mut checked = 0;
    // Nos ficheiros de teste há motores ligados de qualquer maneira.
    let is_test = |p: &PathBuf| {
        p.file_stem()
            .is_some_and(|n| n.to_string_lossy().contains("teste"))
    };
    for path in examples().into_iter().filter(|p| !is_test(p)) {
        let project = load_project(&path).unwrap();
        for wire in collect(Default::default(), &project.pages, &Default::default()) {
            for end in [&wire.from, &wire.to] {
                let items = &project.pages[wire.page].doc.items;
                let motor = items.iter().find(|i| i.id == end.item).unwrap();
                // Os outros 1000 são motores monofásicos e de corrente contínua.
                if !motor.pins.iter().any(|p| p == "W1") || !(1000..2000).contains(&motor.tipo) {
                    continue;
                }
                let phase = match end.label.as_str() {
                    "U1" | "W2" => L1,
                    "V1" | "U2" => L2,
                    "W1" | "V2" => L3,
                    _ => continue,
                };
                let what = format!("{} {}:{}", path.display(), end.tag, end.label);
                assert_eq!(wire.conductor, Some(phase), "{what}");
                checked += 1;
            }
        }
    }
    println!("{checked} bornes de motor");
    assert!(checked > 0);
}

/// O que a verificação encontra nos exemplos. O que lá está é conhecido; um aviso novo é um
/// exemplo que se estragou, ou uma regra que passou a queixar-se do que está certo.
#[test]
fn a_verificacao_dos_exemplos_so_diz_o_que_se_conhece() {
    use rustsimu_core::project::checks::{inspect, Kind};
    let known = [
        // Bobinas a fazer de sensores de nível, sem contactos.
        ("EnchimentodeTanqueFluido", Kind::IdleCoil, 2),
        // A ligação mecânica entre os contactos do B0 está desenhada com um fio.
        ("Exemplo Desconexão", Kind::LooseWire, 1),
    ];
    let mut wrong = Vec::new();
    for path in examples() {
        let name = path.file_stem().and_then(|n| n.to_str()).unwrap_or("");
        // Os de teste têm peças soltas de propósito, e este é um projeto do utilizador.
        if name.contains("teste") || name.starts_with("Linha de estampagem") {
            continue;
        }
        let project = load_project(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
        let found = inspect(Default::default(), &project.pages);
        for finding in &found {
            let same = found.iter().filter(|f| f.kind == finding.kind).count();
            if !known.contains(&(name, finding.kind, same)) {
                wrong.push(format!("{}: {finding:?}", path.display()));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
