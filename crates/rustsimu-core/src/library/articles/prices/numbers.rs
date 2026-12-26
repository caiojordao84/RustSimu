//! Ler um preço escrito de qualquer maneira: vírgula ou ponto, milhares e moeda.

use crate::base::spreadsheet::Value;

/// O primeiro número de um texto: `R$ 1.234,56 / un` → `1.234,56`. `None` sem número ou se é
/// negativo.
fn number(text: &str) -> Option<String> {
    let start = text.find(|c: char| c.is_ascii_digit())?;
    let before = text[..start].trim_end_matches([',', '.']);
    if before.trim_end().ends_with(['-', '\u{2212}']) {
        return None;
    }
    let mut found = String::new();
    // `,50` vale 0,50; em `Rs. 50`, o ponto é da moeda.
    if before.is_empty() && start > 0 {
        found.push_str(&text[..start]);
    }
    let mut rest = text[start..].chars().peekable();
    while let Some(c) = rest.next() {
        let more = rest.peek().is_some_and(char::is_ascii_digit);
        match c {
            '0'..='9' => found.push(c),
            ',' | '.' if more => found.push(c),
            // Milhares separados por espaço ou apóstrofo.
            ' ' | '\u{a0}' | '\u{202f}' | '\u{2009}' | '\'' | '’' if more => {}
            _ => break,
        }
    }
    Some(found)
}

/// O que um número escrito diz do separador decimal.
#[derive(Clone, Copy)]
enum Mark {
    /// Não tem nenhum separador.
    Whole,
    Sure(char),
    /// `1.234` tanto pode ser mil e tal como um e pouco.
    Unsure(char),
}

fn mark(number: &str) -> Mark {
    let Some(at) = number.rfind([',', '.']) else {
        return Mark::Whole;
    };
    let (before, last) = (&number[..at], number[at..].chars().next().unwrap_or(','));
    let decimals = number.len() - at - 1;
    if before.contains(last) {
        // `1.234.567`: é de milhares.
        Mark::Sure(if last == ',' { '.' } else { ',' })
    } else if before.contains([',', '.']) || decimals != 3 || matches!(before, "" | "0") {
        Mark::Sure(last)
    } else {
        Mark::Unsure(last)
    }
}

/// O separador decimal de uma coluna de preços, para os valores que sozinhos não o dizem.
pub(super) fn decimal_mark<'a>(values: impl Iterator<Item = &'a Value>) -> char {
    // Vírgulas menos pontos.
    let (mut sure, mut unsure, mut count, mut whole) = (0, 0, 0, 0);
    let side = |c: char| if c == ',' { 1 } else { -1 };
    for value in values {
        let Value::Text(text) = value else { continue };
        match number(text).map(|n| mark(&n)) {
            None => {}
            Some(Mark::Whole) => whole += 1,
            Some(Mark::Sure(c)) => sure += side(c),
            Some(Mark::Unsure(c)) => {
                unsure += side(c);
                count += 1;
            }
        }
    }
    let comma = if sure != 0 {
        sure > 0
    } else if whole == 0 && count >= 3 && i32::abs(unsure) == count {
        // Todos com três casas, sem um único valor redondo: são decimais.
        unsure > 0
    } else {
        unsure <= 0
    };
    if comma {
        ','
    } else {
        '.'
    }
}

/// O preço em cêntimos, arredondado. Zero é um preço por dizer.
pub(super) fn cents(value: &Value, decimal: char) -> Option<i64> {
    let amount = match value {
        Value::Number(n) => *n,
        Value::Text(text) => {
            let number = number(text)?;
            let decimal = match mark(&number) {
                Mark::Sure(c) => c,
                _ => decimal,
            };
            let kept: String = (number.chars())
                .filter(|c| c.is_ascii_digit() || *c == decimal)
                .map(|c| if c == decimal { '.' } else { c })
                .collect();
            kept.parse().ok()?
        }
    };
    let cents = (amount * 100.0 + 1e-6).round();
    (cents > 0.0 && cents < 1e13).then_some(cents as i64)
}
