//! Os símbolos do utilizador que o programa já conhece nesta sessão.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use crate::model::symbol::{Definition, Symbol, VERSION};
use crate::model::SchematicDocument;
use crate::text::failure::Failure;

pub(super) fn leak(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

type Built = HashMap<(String, Symbol), &'static Definition>;
/// Cada símbolo já construído, para o mesmo conteúdo dar sempre a mesma definição.
static BUILT: LazyLock<Mutex<Built>> = LazyLock::new(Default::default);
/// A versão atual de cada símbolo: a da biblioteca instalada ou, sem ela, a do projeto aberto.
pub(super) static KNOWN: LazyLock<Mutex<HashMap<String, &'static Definition>>> =
    LazyLock::new(Default::default);

pub(super) fn lock<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// A definição de um símbolo, com a chave `biblioteca/símbolo`.
pub fn define(id: &str, symbol: &Symbol) -> Result<&'static Definition, Failure> {
    let key = (id.to_string(), symbol.clone());
    if let Some(known) = lock(&BUILT).get(&key) {
        return Ok(known);
    }
    let built: &'static Definition = Box::leak(Box::new(symbol.build(id)?));
    Ok(lock(&BUILT).entry(key).or_insert(built))
}

/// A versão atual do símbolo `id`, para o pôr na folha.
pub fn known(id: &str) -> Option<&'static Definition> {
    lock(&KNOWN).get(id).copied()
}

/// Liga as peças acabadas de ler aos símbolos que vieram com o projeto. Um que falte procura-se nas
/// bibliotecas instaladas; sem ele, a peça mostra o nosso desenho.
pub fn link<'a>(docs: impl IntoIterator<Item = &'a mut SchematicDocument>, symbols: &[Symbol]) {
    let mut found: HashMap<&str, &'static Definition> = HashMap::new();
    for stored in symbols {
        let id = (stored.id.split_once(VERSION)).map_or(stored.id.as_str(), |(id, _)| id);
        let symbol = Symbol {
            id: id.split_once('/').map_or(id, |(_, id)| id).to_string(),
            ..stored.clone()
        };
        if let Ok(definition) = define(id, &symbol) {
            found.insert(&stored.id, definition);
            lock(&KNOWN).entry(id.to_string()).or_insert(definition);
        }
    }
    let items = docs.into_iter().flat_map(|d| &mut d.items);
    for item in items.filter(|i| i.library.is_some()) {
        let Some(link) = item.library.as_ref().filter(|l| l.definition.is_none()) else {
            continue;
        };
        let definition = (found.get(link.key()))
            .copied()
            .or_else(|| known(link.key()));
        if let Some(definition) = definition {
            // Um ficheiro mudado à mão pode pôr o símbolo de uma peça noutra.
            item.library = (definition.def.tipo == item.tipo).then(|| definition.link());
        }
    }
}
