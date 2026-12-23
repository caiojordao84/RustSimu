//! Simulação e símbolos pneumáticos / eletropneumáticos (branch `pneumatica`).
//!
//! Contrato, motor de ar, escala e leitura do `PIC.BIN` vivem na crate `ct-parser`.

pub mod ar;
pub mod atuadores;
pub mod bornes_v3;
pub mod cilindro;
pub mod hidraulica;
mod motores;
pub mod palette;
mod pecas_valvula;
pub mod pressao;
pub mod qet_hidraulico;
pub mod qet_map;
pub mod svg_editaveis;
pub mod symbols;
pub mod valvula;
pub mod valvulas_ar;
pub mod valvulas_fixas;

pub use ct_parser::{contrato, escala, motor, oleo, pic, ErroParse};

pub use contrato::{
    CursoCilindro, EstadoCarretel, EstadoPistao, NoFluido, GRADE_PX, RAIO_BORNE_PX,
};
pub use motor::{valvula_5_2, ComandoEletrico, Dispositivo, MotorFluidos, Porta};
/// Dados técnicos com que uma peça de ar ou de óleo é inserida; vazio se não tiver nenhum.
pub fn valor_inicial(classe: &str) -> &'static str {
    if classe == ar::REGULADORA {
        return ar::ABERTURA_INICIAL;
    }
    hidraulica::peca_da_classe(classe).map_or("", |p| p.valor_inicial)
}

/// Explicação do campo "Valor" e leitura que o simulador faz dele.
pub fn descricao_valor(classe: &str, valor: &str) -> Option<(&'static str, String)> {
    descricao_valor_in(Default::default(), classe, valor)
}

pub fn descricao_valor_in(
    lang: crate::i18n::AppLanguage,
    classe: &str,
    valor: &str,
) -> Option<(&'static str, String)> {
    if classe == ar::REGULADORA {
        return Some((
            "Abertura (1 a 100 %):",
            format!("{} %", ar::abertura(valor)),
        ));
    }
    hidraulica::descricao_valor_in(lang, classe, valor)
}

/// Nomes dos campos de vínculo elétrico de uma classe (ver `SchematicItem::fluid_links`).
pub fn vinculos_da_classe(classe: &str) -> Option<(&'static str, Option<&'static str>)> {
    use hidraulica as h;
    use qet_hidraulico as q;
    if let Some(c) = valvula::ConfigValvula::de_codigo(classe) {
        return match c.solenoides().as_slice() {
            [] => None,
            [valvula::LadoId::Esquerdo] => Some(("Solenoide (esquerdo):", None)),
            [_] => Some(("Solenoide (direito):", None)),
            _ => Some(("Solenoide esquerdo:", Some("Solenoide direito:"))),
        };
    }
    match classe {
        "PVWE1" | "PVWE2" | "PVWE4" | h::VALVULA_42_SOLENOIDE => Some(("Solenoide:", None)),
        q::V22_FECHADA
        | q::V22_ABERTA
        | q::V32_FECHADA
        | q::V32_ABERTA
        | q::V42_FECHADA
        | q::V42_ABERTA => Some(("Solenoide:", None)),
        "PVWE3"
        | ar::VALVULA_53_FECHADO
        | ar::VALVULA_53_ESCAPE
        | ar::VALVULA_53_PRESSAO
        | h::VALVULA_43_FECHADO
        | h::VALVULA_43_CIRCULACAO => Some(("Solenoide a:", Some("Solenoide b:"))),
        "PAL1" | "PAL2" | h::CILINDRO_DUPLO | h::CILINDRO_SIMPLES => {
            Some(("FC recuado:", Some("FC avançado:")))
        }
        h::BOMBA => Some(("Motor elétrico:", None)),
        _ => None,
    }
}

pub use qet_map::concept_id_from_qet_pneumatic;
pub use symbols::{catalogo_pic, px_adaptador_para_world, svg_v1_classe, TerminalSimbolo};
