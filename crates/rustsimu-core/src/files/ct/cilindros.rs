//! Que cilindro nosso é cada um do ficheiro, e as medidas que ele traz.
//!
//! O ficheiro diz o carro (`SLEDGE`), quantos êmbolos tem e se amortece. O que nenhuma peça da
//! biblioteca é entra pelo cilindro configurável.

use std::f64::consts::PI;

use ct_parser::Objeto;

use super::ajustes::numero;
use crate::model::SchematicItem;
use crate::symbols::params::{self, actuators as p, air};
use crate::symbols::pneu::cilindro::{
    Amortecimento, Construcao, Haste, CLASSES, CONFIGURAVEL, HASTES_GEMEAS, SEM_HASTE,
    SEM_HASTE_AMORTECIDO,
};

/// Os cilindros em que entram as classes que não são o de uma haste.
pub fn cilindros_do_tipo(tipo: &str) -> &'static [&'static str] {
    match tipo {
        "CylDPZPA" => &[HASTES_GEMEAS],
        "CylDGPPPVAB" => &[SEM_HASTE, SEM_HASTE_AMORTECIDO],
        _ => &[],
    }
}

fn construcao(obj: &Objeto, classe: &str) -> Option<Construcao> {
    let sim = |nome: &str| obj.prop(nome).is_some_and(|v| v.trim() == "T");
    let algum = |lados: [&str; 2]| lados.into_iter().any(sim);
    let base = Construcao::da_classe(classe)?;
    let do_tipo = cilindros_do_tipo(&obj.tipo).first();
    let haste = match do_tipo.and_then(|c| Construcao::da_classe(c)) {
        Some(outra) => outra.haste,
        None if sim("SLEDGE") => Haste::Mecanica,
        None if numero(obj, "PISTON_COUNT") == Some(2.0) => Haste::Gemeas,
        None => base.haste,
    };
    let amortecimento = if algum(["DAMPING_ADJ_L", "DAMPING_ADJ_R"]) {
        Amortecimento::Regulavel
    } else if algum(["DAMPING_L", "DAMPING_R"]) {
        Amortecimento::Fixo
    } else {
        Amortecimento::Nenhum
    };
    Some(Construcao {
        acao: base.acao,
        haste,
        amortecimento,
    })
}

/// A peça da biblioteca feita como o cilindro do ficheiro, ou a configurável. `None` se não é um.
pub(super) fn classe(obj: &Objeto, de_origem: &str) -> Option<&'static str> {
    if !obj.tipo.starts_with("Cyl") {
        return None;
    }
    let feito = construcao(obj, de_origem)?;
    let mut nossas = CLASSES.iter().filter(|c| **c != CONFIGURAVEL);
    let igual = nossas.find(|c| Construcao::da_classe(c) == Some(feito));
    Some(igual.copied().unwrap_or(CONFIGURAVEL))
}

/// A construção, no configurável, e as medidas: o curso (`HUB`, em mm) e onde começa o êmbolo
/// (`S_RESET`), as áreas dos dois lados (cm²), a massa, a inclinação e a fuga entre câmaras.
pub(super) fn ajustes(item: &mut SchematicItem, obj: &Objeto, de_origem: &str) {
    // Quem manda é a posição em milímetros, e não o «avançado ou recolhido» das outras peças.
    item.symbol_state = Some('0');
    let feito = construcao(obj, de_origem).filter(|_| obj.tipo.starts_with("Cyl"));
    if let Some(feito) = feito.filter(|_| item.symbol_id_or_slug() == Some(CONFIGURAVEL)) {
        for (chave, valor) in feito.escolhas() {
            params::set(item, chave, valor);
        }
    }
    let mut numeros = vec![
        (air::STROKE, numero(obj, "HUB")),
        (
            air::PISTON_POSITION,
            numero(obj, "S_RESET").or_else(|| numero(obj, "S")),
        ),
        // Os ficheiros antigos põem massa zero; a nossa começa em 10 g.
        (p::MASS, numero(obj, "MASS").map(|kg| kg.max(0.01))),
        (p::MOUNTING_ANGLE, numero(obj, "ALPHA")),
        (p::LEAKAGE, numero(obj, "GLEAK")),
    ];
    if let Some(cheia) = numero(obj, "A_K").filter(|a| *a > 0.0) {
        let embolos = match feito.is_some_and(|c| c.haste.gemeas()) {
            true => 2.0,
            false => 1.0,
        };
        let diametro = |cm2: f64| (400.0 * cm2.max(0.0) / (PI * embolos)).sqrt();
        numeros.push((p::BORE, Some(diametro(cheia))));
        // O que falta à área anular é a haste; um carro não tem nenhuma.
        let anular = numero(obj, "A_R").filter(|a| *a > 0.0 && *a < cheia);
        numeros.push((p::ROD_DIAMETER, anular.map(|a| diametro(cheia - a))));
    }
    for (chave, valor) in numeros {
        if let Some(valor) = valor {
            let valor = (valor * 100.0).round() / 100.0;
            params::set(item, chave, &valor.to_string());
        }
    }
}
