//! A fonte de ar (`PPE1`).
//!
//! O resto do tratamento do ar está em `tratamento`, as válvulas de bloqueio, de caudal e de pressão
//! em `bloqueio`, o vácuo em `vacuo`, os blocos de válvulas em `blocos` e os atuadores em
//! `cilindro`, `giratorios` e `musculos`.

use crate::symbols::pneu::hidraulica::Desenho;
use crate::symbols::pneu::symbols::TerminalSimbolo;

/// SVG e bornes de uma destas válvulas, ou `None` se a classe não é uma delas.
pub fn svg_valvula_ar(classe: &str) -> Option<(String, Vec<TerminalSimbolo>)> {
    let mut d = Desenho::fino();
    match classe {
        "PPE1" => {
            d.abre("Ports").linha(&[(0.0, 0.0), (0.0, 12.0)]);
            d.encerra();
            d.abre("Source").circulo(0.0, 24.0, 12.0).triangulo_vazio([
                (0.0, 16.0),
                (-6.928, 28.0),
                (6.928, 28.0),
            ]);
            d.encerra();
            d.borne_px("1", 0.0, 0.0);
        }
        _ => return None,
    }
    Some(d.fecha())
}

#[cfg(test)]
mod tests;
