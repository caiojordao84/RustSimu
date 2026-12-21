//! Os projetos de exemplo que vão com o programa.
//!
//! O programa não avisa quando uma TAG se repete entre folhas: esse cuidado é de quem
//! desenha. Por isso os nossos exemplos têm de estar certos.

use std::path::{Path, PathBuf};

use cade_simu_rs::io::load_project;
use cade_simu_rs::symbols::ApparatusRole;

fn examples() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("Projetos");
    let mut found: Vec<PathBuf> = std::fs::read_dir(dir)
        .expect("pasta Projetos")
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let ext = p.extension().and_then(|e| e.to_str()).unwrap_or_default();
            ["json", "toml", "cad", "qet"].contains(&ext)
        })
        .collect();
    found.sort();
    assert!(!found.is_empty());
    found
}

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
        let xref =
            cade_simu_rs::xref::collect_project_xrefs(&project.pages, 0, &project.pages[0].doc);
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
