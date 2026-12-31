//! As peças de ar e de óleo: o desenho em cada estado, as vias e os dados técnicos.
//!
//! O cálculo está na crate `fluidos`; a leitura do `PIC.BIN`, na `ct-parser`.

pub mod alimentacao_oleo;
pub mod ar;
pub mod atuadores;
pub mod atuadores_oleo;
pub mod blocos;
pub mod bloqueio;
pub mod bloqueio_oleo;
pub mod bornes_v3;
pub mod caudal_oleo;
pub mod cilindro;
pub mod classe;
mod estados;
pub mod giratorios;
pub mod hidraulica;
pub mod instrumentos;
pub mod medida_oleo;
pub mod medidores;
mod motores;
pub mod musculos;
pub mod palette;
mod pecas_valvula;
pub mod pressao;
pub mod proporcionais;
pub mod qet_hidraulico;
pub mod qet_map;
pub mod regua;
pub mod sensores;
pub mod svg_editaveis;
pub mod symbols;
mod tela;
pub mod tratamento;
pub mod vacuo;
pub mod valvula;
pub mod valvulas_ar;
pub mod valvulas_fixas;

/// Dados técnicos com que uma peça de ar ou de óleo é inserida; vazio se não tiver nenhum.
pub fn valor_inicial(classe: &str) -> &'static str {
    match classe {
        bloqueio::REGULADORA => "100 %",
        bloqueio::PRESSOSTATO | bloqueio::CONVERSOR => "0.3 MPa",
        _ => "",
    }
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
    match proporcionais::canais(classe) {
        0 => {}
        1 => return Some(("Solenoide:", None)),
        _ => return Some(("Solenoide esquerdo:", Some("Solenoide direito:"))),
    }
    match classe {
        "PVWE1"
        | "PVWE2"
        | "PVWE4"
        | valvulas_fixas::TERMINAL
        | h::VALVULA_42_SOLENOIDE
        | "HV42EI" => Some(("Solenoide:", None)),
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
        | h::VALVULA_43_CIRCULACAO
        | "HV43FI"
        | "HV43L"
        | "HV43LI"
        | "HV43CI"
        | blocos::SEGURANCA_5_2
        | blocos::SEGURANCA_3_2 => Some(("Solenoide a:", Some("Solenoide b:"))),
        c if cilindro::tem_curso(c) && !giratorios::e_rotativo(c) && !musculos::e_musculo(c) => {
            Some(("FC recuado:", Some("FC avançado:")))
        }
        c if cilindro::tem_curso(c) => Some(("FC no início:", Some("FC no fim:"))),
        c if proporcionais::canais(c) == 1 => Some(("Solenoide:", None)),
        c if proporcionais::canais(c) == 2 => Some(("Solenoide a:", Some("Solenoide b:"))),
        c if alimentacao_oleo::tem_motor_eletrico(c) => Some(("Motor elétrico:", None)),
        _ => None,
    }
}

pub use qet_map::concept_id_from_qet_pneumatic;
pub use symbols::{
    catalogo_pic, chave_parada, px_adaptador_para_world, svg_v1_classe, TerminalSimbolo,
};
