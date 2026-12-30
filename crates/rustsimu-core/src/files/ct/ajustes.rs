//! Os ajustes que cada peça traz no ficheiro: pressões, aberturas, tempos e contagens.

use ct_parser::Objeto;

use crate::model::SchematicItem;
use crate::symbols::params::{self, air, flow, supply};

/// Uma propriedade numérica do ficheiro.
pub(super) fn numero(obj: &Objeto, nome: &str) -> Option<f64> {
    let valor: f64 = obj.prop(nome)?.trim().parse().ok()?;
    valor.is_finite().then_some(valor)
}

/// Até duas casas decimais, sem zeros a mais.
fn escrito(v: f64) -> String {
    ((v * 100.0).round() / 100.0).to_string()
}

fn pressao(item: &mut SchematicItem, bar: f64) {
    item.pins[1] = "MPa".to_string();
    item.pins[2] = ((bar.clamp(0.0, 20.0) * 100.0).round() / 1000.0).to_string();
}

/// Fonte de ar comprimido: pressão (`P_LIM`, em bar) e caudal máximo (`FLOW`, em l/min).
pub(super) fn fonte(item: &mut SchematicItem, obj: &Objeto) {
    pressao(item, numero(obj, "P_LIM").unwrap_or(6.0));
    item.pins[3] = "l/min".to_string();
    let caudal = numero(obj, "FLOW").unwrap_or(1000.0);
    item.pins[4] = escrito(caudal.clamp(0.0, 5000.0));
}

/// As propriedades que são um ajuste nosso com a mesma unidade, em qualquer peça de ar que o tenha:
/// a abertura (%), os caudais nominais (l/min), o volume (l), o atraso (s), a contagem e a razão
/// entre as áreas.
pub(super) fn do_ar(item: &mut SchematicItem, obj: &Objeto) {
    let Some(peca) = params::of(item).filter(|_| item.tipo == 20000) else {
        return;
    };
    for (nome, chave) in [
        ("LEVEL", air::OPENING),
        ("NN_FLOW", air::NOMINAL_FLOW),
        ("NN_FLOW", supply::REGULATOR_FLOW),
        ("R_H_R", flow::RETURN_FLOW),
        ("VOL", air::VOLUME),
        ("DELAY_TIME", flow::DELAY),
        ("N", flow::COUNT),
        ("M", flow::AREA_RATIO),
    ] {
        if let Some(valor) = numero(obj, nome).filter(|_| peca.param(chave).is_some()) {
            params::set(item, chave, &valor.to_string());
        }
    }
}

/// Pressostato ou válvula que a pressão comuta: a pressão a que muda (`P_SOLL`, em bar).
pub(super) fn pressostato(item: &mut SchematicItem, obj: &Objeto) {
    if let Some(bar) = numero(obj, "P_SOLL") {
        // Cada peça tem o ajuste na unidade da ficha dela.
        let param = params::of(item).and_then(|p| p.param(flow::SWITCH_PRESSURE));
        let in_bar =
            param.is_some_and(|p| matches!(p.kind, params::Kind::Number { unit: "bar", .. }));
        let value = if in_bar { bar } else { bar / 10.0 };
        params::set(item, flow::SWITCH_PRESSURE, &value.to_string());
    }
}

/// Reguladora ou unidade de conservação: a pressão pedida à saída (`P_SOLL`, em bar).
pub(super) fn reguladora(item: &mut SchematicItem, obj: &Objeto) {
    if let Some(bar) = numero(obj, "P_SOLL") {
        pressao(item, bar);
    }
}

/// As formas de onda pelo número em `FUNCTION`: a ordem dos desenhos que o gerador traz no ficheiro.
const ONDAS: [&str; 5] = ["square", "sine", "triangle", "dc", "profile"];
/// Os limites da saída de um gerador do ficheiro (V).
const LIMITE_DO_GERADOR: f64 = 10.0;

/// Gerador de funções: a onda (`FUNCTION`), a frequência (`FREQ`, em Hz), a amplitude (`AMP`) e o
/// deslocamento (`YOFFSET`), em volts.
pub(super) fn gerador(item: &mut SchematicItem, obj: &Objeto) {
    let onda = numero(obj, "FUNCTION").and_then(|n| ONDAS.get(n as usize));
    if let Some(onda) = onda {
        params::set(item, "wave", onda);
    }
    for (nome, chave) in [("FREQ", "hz"), ("AMP", "amplitude"), ("YOFFSET", "offset")] {
        if let Some(valor) = numero(obj, nome) {
            params::set(item, chave, &valor.to_string());
        }
    }
    // Lá, uma tensão constante é só o deslocamento. Na nossa peça soma-se-lhe a amplitude.
    if onda == Some(&"dc") {
        params::set(item, "amplitude", "0");
    }
    params::set(item, "low", &(-LIMITE_DO_GERADOR).to_string());
    params::set(item, "high", &LIMITE_DO_GERADOR.to_string());
}

/// Relé temporizado: o atraso (`DELAY_TIME`, em segundos).
pub(super) fn rele_temporizado(item: &mut SchematicItem, obj: &Objeto) {
    if let Some(segundos) = numero(obj, "DELAY_TIME").filter(|s| *s > 0.0) {
        item.pins[3] = segundos.to_string();
    }
}

/// Contador: os impulsos ao fim dos quais atua (`N`).
pub(super) fn contador(item: &mut SchematicItem, obj: &Objeto) {
    if let Some(impulsos) = numero(obj, "N").filter(|n| *n >= 1.0) {
        item.value = (impulsos.round() as u32).to_string();
    }
}
