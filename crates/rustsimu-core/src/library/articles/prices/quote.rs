//! Comparar uma tabela com o catálogo e aceitar os preços novos.

use std::collections::{HashMap, HashSet};

use super::{Offer, PriceTable, MAX_NEW};
use crate::library::articles::*;

/// O que a tabela muda num artigo.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Change {
    /// O artigo do catálogo, ou `None` se é novo.
    pub id: Option<u32>,
    /// O que a tabela diz.
    pub offer: Article,
    /// O preço que o catálogo tem, se é outro (vazio, se não tinha nenhum).
    pub old_price: Option<String>,
}

/// O que uma tabela faz ao catálogo, sem lhe ter mexido.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Quote {
    /// Artigos do catálogo com outro preço ou a que falta algum dado.
    pub changed: Vec<Change>,
    /// Artigos que o catálogo não tem.
    pub new: Vec<Change>,
    /// Artigos do catálogo que já estão iguais.
    pub same: usize,
    /// Referências que voltam a aparecer: vale a primeira.
    pub repeated: usize,
    /// Referências que o catálogo tem em várias marcas, sem a tabela dizer qual é.
    pub unsure: usize,
}

/// Só letras e algarismos: `6ES7 214-1AG40` é `6ES72141AG40`. A vírgula de um número fica, porque
/// `4G1,5` não é `4G15`.
fn bare(text: &str) -> String {
    let chars: Vec<char> = text.chars().filter(|c| !c.is_whitespace()).collect();
    let digit = |at: Option<usize>| {
        at.and_then(|at| chars.get(at))
            .is_some_and(char::is_ascii_digit)
    };
    let mut out = String::new();
    for (i, c) in chars.iter().enumerate() {
        if c.is_alphanumeric() {
            out.extend(c.to_lowercase());
        } else if matches!(c, ',' | '.') && digit(i.checked_sub(1)) && digit(Some(i + 1)) {
            out.push('.');
        }
    }
    out
}

/// `Schneider` e `Schneider Electric` são a mesma marca.
fn same_brand(a: &str, b: &str) -> bool {
    let (a, b) = (bare(a), bare(b));
    let (short, long) = if a.len() < b.len() { (a, b) } else { (b, a) };
    short == long || (short.chars().count() >= 3 && long.starts_with(&short))
}

/// Preenche o que falta em `mine`. Diz se mudou alguma coisa.
fn complete(mine: &mut Article, offer: &Article) -> bool {
    let mut any = false;
    for (mine, offer) in [
        (&mut mine.brand, &offer.brand),
        (&mut mine.description, &offer.description),
        (&mut mine.unit, &offer.unit),
        (&mut mine.link, &offer.link),
    ] {
        if mine.trim().is_empty() && !offer.is_empty() {
            *mine = offer.clone();
            any = true;
        }
    }
    any
}

impl Catalog {
    /// O que as linhas da tabela com todas as palavras de `query` mudam no catálogo.
    pub fn quote(&self, table: &PriceTable, query: &str) -> Quote {
        let words: Vec<String> = (query.to_lowercase().split_whitespace())
            .map(String::from)
            .collect();
        let mut exact: HashMap<String, Vec<&Article>> = HashMap::new();
        let mut loose: HashMap<String, Vec<&Article>> = HashMap::new();
        for article in &self.articles {
            let reference = plain(&article.reference);
            if !reference.is_empty() {
                let bare = bare(&article.reference);
                exact.entry(reference).or_default().push(article);
                // Num código curto, um sinal a menos já é outra peça.
                if bare.chars().count() >= 6 {
                    loose.entry(bare).or_default().push(article);
                }
            }
        }
        // Um artigo que a tabela tem tal e qual não se dá a uma linha só parecida.
        let written: HashSet<String> = (table.offers.iter())
            .map(|o| plain(&o.article.reference))
            .collect();
        for articles in loose.values_mut() {
            articles.retain(|a| !written.contains(&plain(&a.reference)));
        }
        let mut quote = Quote::default();
        let mut seen = HashSet::new();
        let mut used = HashSet::new();
        for Offer { article, cents } in &table.offers {
            if !words.is_empty() && !article.matches(&words) {
                continue;
            }
            let reference = plain(&article.reference);
            let known = exact.get(&reference);
            let known = known.or_else(|| loose.get(&bare(&article.reference)));
            if !seen.insert((reference, plain(&article.brand))) {
                quote.repeated += 1;
                continue;
            }
            let known = known.map_or(&[][..], |k| &k[..]);
            let branded = |test: fn(&str, &str) -> bool| {
                let mut all = known.iter();
                all.find(|a| test(&a.brand, &article.brand)).copied()
            };
            let mine = if !article.brand.is_empty() {
                branded(same_text)
                    .or_else(|| branded(|a, b| !a.trim().is_empty() && same_brand(a, b)))
                    .or_else(|| branded(|a, _| a.trim().is_empty()))
            } else if known.len() > 1 {
                quote.unsure += 1;
                continue;
            } else {
                known.first().copied()
            };
            let Some(mine) = mine else {
                quote.new.push(Change {
                    id: None,
                    offer: article.clone(),
                    old_price: None,
                });
                continue;
            };
            if !used.insert(mine.id) {
                quote.repeated += 1;
                continue;
            }
            let other_price = parts::parse_price(&mine.price) != Some(*cents);
            if other_price || complete(&mut mine.clone(), article) {
                quote.changed.push(Change {
                    id: Some(mine.id),
                    offer: article.clone(),
                    old_price: other_price.then(|| mine.price.trim().to_string()),
                });
            } else {
                quote.same += 1;
            }
        }
        quote
    }

    /// Passa ao catálogo o que a tabela diz: os preços, e os dados que faltavam. Com `add`, junta
    /// também os artigos novos.
    pub fn accept(&mut self, quote: &Quote, add: bool) -> Merged {
        let mut done = Merged::default();
        for change in &quote.changed {
            let Some(id) = change.id.filter(|id| self.get(*id).is_some()) else {
                continue;
            };
            self.edit(id, |a| {
                if change.old_price.is_some() {
                    a.price = change.offer.price.clone();
                }
                complete(a, &change.offer);
            });
            done.updated += 1;
        }
        if add && quote.new.len() <= MAX_NEW {
            for change in &quote.new {
                self.add(change.offer.clone());
                done.added += 1;
            }
        }
        done
    }
}
