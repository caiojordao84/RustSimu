use std::collections::HashSet;

use super::*;
use crate::base::paths::{find_symbols_dir, resolve_resource_path};

fn all() -> &'static CanonicalDictionary {
    global_dictionary().expect("as bibliotecas do programa")
}

#[test]
fn cada_simbolo_tem_os_seus_desenhos_e_nenhum_sobra() {
    let dir = find_symbols_dir().unwrap();
    let mut named = HashSet::new();
    for e in &all().elements {
        assert!(!e.files.is_empty(), "{}", e.id);
        for file in &e.files {
            // Sem distinguir maiúsculas, como no Windows e no macOS.
            assert!(named.insert(file.to_lowercase()), "{file} de dois símbolos");
            assert!(resolve_resource_path(file).is_some(), "falta {file}");
        }
    }
    for library in [IEC, QET] {
        for entry in std::fs::read_dir(dir.join(library)).unwrap().flatten() {
            let name = entry.file_name().into_string().unwrap();
            let path = format!("{}/{library}/{name}", crate::base::paths::SYMBOLS);
            let known = name == FILE || named.contains(&path.to_lowercase());
            assert!(known, "{path} não é de nenhum símbolo");
        }
    }
}

#[test]
fn cada_simbolo_tem_um_id_so_seu() {
    let mut ids = HashSet::new();
    let mut ours = 0;
    for e in &all().elements {
        let hex = |c: char| c.is_ascii_digit() || ('A'..='F').contains(&c);
        assert!(e.id.len() == 5 && e.id.chars().all(hex), "{}", e.id);
        assert!(ids.insert(&e.id), "{} repetido", e.id);
        assert!(!e.slug.is_empty() && !e.name_pt.is_empty(), "{}", e.id);
        let known = [OURS, "electric", "pneumatic", "hydraulic"];
        assert!(known.contains(&e.family.as_str()), "{}: {}", e.id, e.family);
        assert_eq!(e.tipo.is_some(), e.family == OURS, "{}", e.id);
        ours += usize::from(e.family == OURS);
    }
    assert!(ours > 170 && ids.len() - ours > 2000);
}

#[test]
fn os_bornes_de_um_simbolo_tem_nomes_diferentes() {
    // Nas nossas são os da peça, e o neutro de um disjuntor é N em cima e em baixo.
    let extra = all().elements.iter().filter(|e| e.tipo.is_none());
    for e in extra.filter(|e| e.is_wireable()) {
        let mut names = HashSet::new();
        for t in &e.terminals {
            assert!(!t.name.trim().is_empty(), "{}: borne sem nome", e.id);
            assert!(names.insert(t.name.trim()), "{}: {} repetido", e.id, t.name);
        }
    }
}

/// A bancada e a ligação de eixos só têm veio, e um desenho do utilizador não o leva.
const ONLY_SHAFT: [i32; 2] = [crate::symbols::TEST_BENCH, crate::symbols::SHAFT_LINK];

/// O que o ficheiro diz de cada peça nossa é o que o programa tem.
#[test]
fn a_biblioteca_iec_diz_o_mesmo_que_as_pecas() {
    let bases: HashSet<i32> = crate::library::libraries::bases().map(|d| d.tipo).collect();
    let ours = all().elements.iter().filter(|e| e.tipo.is_some());
    let mut seen = HashSet::new();
    for e in ours {
        let def = crate::symbols::find_symbol_ref(e.tipo.unwrap()).expect(&e.id);
        assert!(seen.insert(def.tipo), "{} tem dois símbolos", def.tipo);
        assert_eq!(e.name_pt, def.name, "{}", e.id);
        let theirs = crate::library::libraries::terminals_of(def);
        let theirs = theirs.iter().map(|t| (t.name.as_str(), t.x, t.y));
        let written = (e.terminals.iter()).map(|t| (t.name.as_str(), t.x as i32, t.y as i32));
        let sorted = |terminals: Vec<(_, _, _)>| {
            let mut terminals = terminals;
            terminals.sort_unstable();
            terminals
        };
        let (written, theirs) = (sorted(written.collect()), sorted(theirs.collect()));
        assert_eq!(written, theirs, "{}", e.name_pt);
    }
    let bases: HashSet<i32> = bases.into_iter().chain(ONLY_SHAFT).collect();
    assert_eq!(seen, bases);
}

/// Quem copiar a pasta para as suas bibliotecas fica com as mesmas peças.
#[test]
fn a_pasta_iec_abre_como_biblioteca_do_utilizador() {
    let home = std::env::temp_dir().join(format!("rustsimu-iec-{}", std::process::id()));
    let copy = home.join(IEC);
    std::fs::create_dir_all(&copy).unwrap();
    for file in std::fs::read_dir(find_symbols_dir().unwrap().join(IEC)).unwrap() {
        let file = file.unwrap();
        std::fs::copy(file.path(), copy.join(file.file_name())).unwrap();
    }
    let libraries = crate::library::libraries::Libraries::open(home.clone());
    let library = &libraries.list[0];
    assert_eq!(library.title(), IEC);
    let refused: Vec<_> = library.problems.iter().map(|p| p.name.as_str()).collect();
    let mut only_shaft = ONLY_SHAFT.map(|t| crate::symbols::find_symbol_ref(t).unwrap().name);
    only_shaft.sort_unstable();
    assert_eq!(refused, only_shaft, "{:?}", library.problems);
    for symbol in &library.symbols {
        let def = crate::library::libraries::base(&symbol.like).expect(&symbol.name);
        let ours = crate::model::symbol::Symbol::from_ours(def, Default::default()).unwrap();
        assert_eq!(symbol.terminals, ours.terminals, "{}", symbol.name);
        assert_eq!(symbol.drawing, ours.drawing, "{}", symbol.name);
        // Uma fonte acionada desenha-se igual: a cópia não leva o segundo desenho.
        let same = symbol.active == ours.active;
        let twice = ours.active.is_empty() && symbol.active == symbol.drawing;
        assert!(same || twice, "{}", symbol.name);
    }
    assert_eq!(
        library.symbols.len(),
        crate::library::libraries::bases().count()
    );
    std::fs::remove_dir_all(&home).unwrap();
}

/// Cada um dos outros símbolos se pode copiar para uma biblioteca do utilizador, menos os que têm
/// mais bornes do que uma peça leva.
#[test]
fn os_outros_simbolos_copiam_se_com_os_bornes_deles() {
    use crate::library::libraries::define;
    use crate::model::symbol::Symbol;
    let extra: Vec<_> = all().elements.iter().filter(|e| e.tipo.is_none()).collect();
    let copy = |e: &CanonicalElement| {
        let made = Symbol::from_extra(e, Default::default());
        let made = made.and_then(|s| define(&e.id, &s).map(|_| s));
        let symbol = match made {
            Ok(symbol) => symbol,
            Err(error) => {
                assert!(e.terminals.len() > 9, "{} {}: {error}", e.id, e.slug);
                return (0, 1);
            }
        };
        if symbol.like.is_empty() {
            let named =
                |t: &&crate::model::symbol::Terminal| e.terminals.iter().any(|o| o.name == t.name);
            let known = symbol.terminals.iter().filter(named).count();
            assert_eq!(known, symbol.terminals.len(), "{} {}", e.id, e.slug);
        }
        (usize::from(!symbol.like.is_empty()), 0)
    };
    let done: Vec<(usize, usize)> = std::thread::scope(|scope| {
        let some = |part: usize| {
            let extra = extra.iter().skip(part).step_by(4);
            scope.spawn(move || extra.map(|e| copy(e)).collect::<Vec<_>>())
        };
        let threads: Vec<_> = (0..4).map(some).collect();
        threads
            .into_iter()
            .flat_map(|t| t.join().unwrap())
            .collect()
    });
    let parts: usize = done.iter().map(|d| d.0).sum();
    let many: usize = done.iter().map(|d| d.1).sum();
    assert!(parts > 10, "só {parts} são desenhos de peças nossas");
    assert!(many < 500, "{many} não se copiam");
}
