//! A ordem em que se espera ver nomes com números: K2 antes de K10.

use std::cmp::Ordering;

/// Ordem de TAGs que trata os números como números: `K2` antes de `K10`.
pub fn natural_cmp(a: &str, b: &str) -> Ordering {
    fn chunks(s: &str) -> Vec<Result<u64, String>> {
        let mut out = Vec::new();
        let mut rest = s.trim().trim_start_matches('-');
        while let Some(c) = rest.chars().next() {
            let digit = c.is_ascii_digit();
            let end = rest
                .find(|ch: char| ch.is_ascii_digit() != digit)
                .unwrap_or(rest.len());
            let (part, tail) = rest.split_at(end);
            out.push(if digit {
                Ok(part.parse().unwrap_or(u64::MAX))
            } else {
                Err(part.to_uppercase())
            });
            rest = tail;
        }
        out
    }
    chunks(a).cmp(&chunks(b)).then_with(|| a.cmp(b))
}
