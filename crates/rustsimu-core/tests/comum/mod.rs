//! Ajudas que mais de um programa de testes usa. Cada um usa só uma parte delas.
#![allow(dead_code)]

pub mod bancada;
pub mod ct;

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use rustsimu_core::base::cp1252::decode_cad_bytes;
use rustsimu_core::export::ExportOptions;
use rustsimu_core::files::cad::parse_cad_str;
use rustsimu_core::files::io::load_project;
use rustsimu_core::library::{fluid_entries, LibraryPart};
use rustsimu_core::model::{SchematicDocument, SchematicItem};
use rustsimu_core::symbols::canonical::global_dictionary;
use rustsimu_core::symbols::svg_symbol::{get_parsed_svg, ParsedSvgSymbol};
use rustsimu_core::symbols::{find_symbol, symbol_catalog};
use rustsimu_core::text::failure::Failure;

/// Uma pasta só de um teste, que se apaga no fim.
pub struct Pasta(PathBuf);

impl Pasta {
    pub fn nova() -> Self {
        static CRIADAS: AtomicUsize = AtomicUsize::new(0);
        let n = CRIADAS.fetch_add(1, Ordering::Relaxed);
        let nome = format!("rustsimu-teste-{}-{n}", std::process::id());
        let pasta = std::env::temp_dir().join(nome);
        std::fs::create_dir_all(&pasta).expect("criar a pasta do teste");
        Self(pasta)
    }

    pub fn join(&self, nome: impl AsRef<Path>) -> PathBuf {
        self.0.join(nome)
    }
}

impl Drop for Pasta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Só o desenho, sem a moldura nem a legenda.
pub fn sem_moldura() -> ExportOptions {
    ExportOptions {
        include_cajetin: false,
        ..Default::default()
    }
}

/// Lê um `.cad` a partir dos seus bytes.
pub fn parse_cad_bytes(bytes: &[u8]) -> Result<SchematicDocument, Failure> {
    parse_cad_str(&decode_cad_bytes(bytes))
}

/// Abre um projeto e fica só com a folha que estava à vista.
pub fn load_document(path: &Path) -> Result<SchematicDocument, Failure> {
    let mut project = load_project(path)?;
    Ok(project.pages.swap_remove(project.active_page_index).doc)
}

/// Onde fica o borne `idx` de uma peça posta em `x`, `y`.
pub fn pin(tipo: i32, x: i32, y: i32, idx: usize) -> (i32, i32) {
    let sym = find_symbol(tipo).expect("simbolo nativo existe");
    let item = SchematicItem::new_symbol(1, tipo, x, y, "");
    sym.world_pins(&item)[idx].2
}

/// Fio do tipo dado, de um ponto a outro.
pub fn wire_between(id: i32, tipo: i32, a: (i32, i32), b: (i32, i32)) -> SchematicItem {
    SchematicItem::new_wire(id, tipo, a.0, a.1, b.0, b.1)
}

/// Peça do catálogo com a sua TAG.
pub fn sym(id: i32, tipo: i32, x: i32, y: i32, tag: &str) -> SchematicItem {
    let mut item = find_symbol(tipo)
        .unwrap_or_else(|| panic!("tipo {tipo} fora do catálogo"))
        .instantiate(id, x, y, 0);
    item.tag = tag.into();
    item
}

/// Onde fica o borne `pin_idx` de uma peça que já está na folha.
pub fn pin_pos(item: &SchematicItem, pin_idx: usize) -> (i32, i32) {
    let def = find_symbol(item.tipo).expect("symbol def");
    def.world_pins(item)[pin_idx].2
}

/// Fio de comando, de um ponto a outro.
pub fn wire(id: i32, a: (i32, i32), b: (i32, i32)) -> SchematicItem {
    SchematicItem::new_wire(id, 4000, a.0, a.1, b.0, b.1)
}

/// Folha com as peças dadas: número, tipo e TAG.
pub fn sheet(title: &str, parts: &[(i32, i32, &str)]) -> SchematicDocument {
    let mut doc = SchematicDocument::default();
    doc.title_block.title = title.into();
    for &(id, tipo, tag) in parts {
        doc.items
            .push(SchematicItem::new_symbol(id, tipo, 60, 60 * id, tag));
    }
    doc
}

/// Peça de uma das bibliotecas, pelo nome.
pub fn library_item(id: i32, slug: &str, x: i32, y: i32) -> SchematicItem {
    let mut item = SchematicItem::new_symbol(id, 20000, x, y, "-X");
    item.qet_type = Some(slug.to_string());
    item
}

/// Todas as peças da nossa biblioteca, uma vez cada.
pub fn every_part() -> Vec<LibraryPart> {
    let native = symbol_catalog();
    let native = native.iter().map(|s| LibraryPart::Native(s.tipo));
    let fluids = (0..=4).flat_map(fluid_entries);
    let fluids = fluids.map(|e| LibraryPart::Fluid(e.classe.to_string()));
    let mut seen = std::collections::HashSet::new();
    native
        .chain(fluids)
        .filter(|p| seen.insert(p.code()))
        .collect()
}

/// Todas as peças do catálogo, com o desenho já lido.
pub fn catalog_symbols() -> Vec<(String, ParsedSvgSymbol)> {
    let dict = global_dictionary().expect("catálogo");
    dict.elements
        .iter()
        .map(|e| {
            let symbol = get_parsed_svg(&e.slug)
                .unwrap_or_else(|| panic!("'{}' não tem desenho legível", e.slug));
            (e.slug.clone(), symbol)
        })
        .collect()
}

/// Os exemplos e os projetos de ensaio, que não vão com o programa.
pub fn examples() -> Vec<PathBuf> {
    let core = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut found: Vec<PathBuf> = ["../../Projetos", "tests/fixtures/projetos"]
        .iter()
        .flat_map(|dir| std::fs::read_dir(core.join(dir)).expect(dir))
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
