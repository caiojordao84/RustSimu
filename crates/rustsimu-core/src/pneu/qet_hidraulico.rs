//! Símbolos hidráulicos do QElectroTech que entram na simulação.
//!
//! Cada símbolo aponta para a classe que o simula e diz a que via corresponde cada borne, pela
//! ordem dos bornes no ficheiro. Ficam só como desenho as caixas de posição soltas, as carcaças
//! de servoválvula, o cilindro telescópico e o conjunto de haste dupla com ferramenta.

use crate::model::SchematicItem;
use ct_parser::contrato::{EstadoCarretel, ParVias, Valvula};

use crate::pneu::hidraulica as h;

/// 2/2 elétrica, fechada em repouso.
pub const V22_FECHADA: &str = "QV22F";
/// 2/2 elétrica, aberta em repouso.
pub const V22_ABERTA: &str = "QV22A";
/// Torneira: fechada até ser acionada na folha.
pub const V22_MANUAL: &str = "QV22M";
/// 3/2 elétrica: em repouso A–T, acionada P–A.
pub const V32_FECHADA: &str = "QV32F";
/// 3/2 elétrica: em repouso P–A, acionada A–T.
pub const V32_ABERTA: &str = "QV32A";
pub const V32_MANUAL: &str = "QV32M";
/// Duas posições: em repouso tudo fechado, acionada P–B e A–T.
pub const V42_FECHADA: &str = "QV42F";
/// Duas posições: em repouso tudo aberto, acionada P–A e B–T.
pub const V42_ABERTA: &str = "QV42A";
/// Filtro ou permutador: o óleo passa nos dois sentidos.
pub const PASSAGEM: &str = "QPASS";

/// Símbolo da biblioteca com comportamento.
#[derive(Debug)]
pub struct Simbolo {
    pub slug: &'static str,
    pub classe: &'static str,
    pub vias: &'static [&'static str],
}

const fn s(slug: &'static str, classe: &'static str, vias: &'static [&'static str]) -> Simbolo {
    Simbolo { slug, classe, vias }
}

/// Nas válvulas de três vias de corpo simples, o óleo sai sempre pelo lado direito (A), vindo do
/// esquerdo (P) quando acionadas e ligado ao de baixo (T) em repouso. Uma unidade bomba-motor
/// trabalha como bomba.
#[rustfmt::skip]
pub const SIMBOLOS: &[Simbolo] = &[
    s("hydraulic_accumulator", h::ACUMULADOR, &["1"]),
    s("pipings_under_level", h::RESERVATORIO, &["T"]),
    // As duas caixas do desenho trazem bornes; os da mesma via estão ligados entre si.
    s("control_valve_normally_closed_2-2", V22_FECHADA, &["P'", "A", "A'", "P"]),
    s("control_valve_normally_open_2-2", V22_ABERTA, &["P", "P'", "A", "A'"]),
    s("control_valve_3-2", V32_ABERTA, &["P", "A", "T"]),
    s("control_valve_3-2_2", V32_FECHADA, &["T", "P", "A"]),
    // Desenhada ao contrário da 4/2 do RustSimu: em repouso P sai pela via da esquerda, que faz
    // aqui de B.
    s("control_valve_4-2", h::VALVULA_42_SOLENOIDE, &["P", "T", "A", "B"]),
    s("control_valve_center_close_4-2", V42_FECHADA, &["P", "T", "B", "A"]),
    s("control_valve_center_open_4-2", V42_ABERTA, &["P", "T", "B", "A"]),
    // O vértice da sede aponta para a entrada.
    s("check_valve", h::RETENCAO, &["2", "1"]),
    s("manual_valve", V22_MANUAL, &["P", "A"]),
    s("valve_-_manual", V22_MANUAL, &["P", "A"]),
    s("motorized_valve", V22_FECHADA, &["P", "A"]),
    s("valve_-_electromagnetic_control", V22_FECHADA, &["P", "A"]),
    s("pressure_independent_control_valve", h::REGULADORA, &["1", "2"]),
    s("three-way_valve", V32_MANUAL, &["P", "T", "A"]),
    s("three-way_valve_-_manual", V32_MANUAL, &["A", "P", "T"]),
    s("motorized_three-way_valve", V32_FECHADA, &["A", "P", "T"]),
    s("three-way_valve-control_electromagnetic", V32_FECHADA, &["A", "P", "T"]),
    s("pressostat", h::PRESSOSTATO, &["1"]),
    s("double_acting_cylinders_left", h::CILINDRO_DUPLO, &["B", "A"]),
    s("double_acting_cylinders_right", h::CILINDRO_DUPLO, &["A", "B"]),
    s("hydraulic_cylinder_1", h::CILINDRO_DUPLO, &["B", "A"]),
    s("hydraulic_cylinder_2", h::CILINDRO_DUPLO, &["A", "B"]),
    s("hydraulic_cylinder_3", h::CILINDRO_SIMPLES, &["A"]),
    s("single_acting_cylinder_-_returned_by_spring", h::CILINDRO_SIMPLES, &["A"]),
    // O terceiro borne é o veio ou o dreno: não conta para o circuito.
    s("fixed_displacement_hydraulic_pump", h::BOMBA, &["P", "S", "dreno"]),
    s("variable_displacement_hydraulic_pump", h::BOMBA, &["P", "S", "dreno"]),
    s("hydraulic_pump_1", h::BOMBA, &["S", "P"]),
    s("hydraulic_pump_2", h::BOMBA, &["P", "S"]),
    s("pump_hydraulic_motor_1", h::BOMBA, &["P", "S"]),
    s("pump_hydraulic_motor_2", h::BOMBA, &["P", "S"]),
    s("pump_hydraulic_motor_3", h::BOMBA, &["P", "S"]),
    s("hydraulic_motor_1", h::MOTOR, &["A", "B"]),
    s("hydraulic_motor_2", h::MOTOR, &["A", "B"]),
    s("hydraulic_motor_3", h::MOTOR, &["A", "B"]),
    s("water_oil_exchanger", PASSAGEM, &["1", "2"]),
    s("filter", PASSAGEM, &["1", "2"]),
];

/// Símbolo do catálogo que desenha o item, se for hidráulico: `Err` se for só desenho.
pub fn simbolo_do_item(item: &SchematicItem) -> Option<Result<&'static Simbolo, ()>> {
    if !matches!(item.tipo, 0 | 20000) {
        return None;
    }
    let el = crate::canonical::global_dictionary()?.get(item.symbol_id_or_slug()?)?;
    (el.family == "hydraulic").then(|| SIMBOLOS.iter().find(|s| s.slug == el.slug).ok_or(()))
}

/// Prefixo da TAG com que um destes símbolos é inserido; as válvulas precisam do `-V` para se
/// ligarem sozinhas ao solenoide.
pub fn prefixo_tag(slug: &str) -> Option<&'static str> {
    let classe = SIMBOLOS.iter().find(|s| s.slug == slug)?.classe;
    if valvula(classe).is_some() {
        return Some("-V");
    }
    h::peca_da_classe(classe).map(|p| p.tag)
}

/// Classes que só existem para estes símbolos e por isso não aparecem na biblioteca.
pub fn classe_propria(classe: &str) -> bool {
    valvula(classe).is_some() || classe == PASSAGEM
}

/// Válvula acionada à mão, na folha.
pub fn manual(classe: &str) -> bool {
    matches!(classe, V22_MANUAL | V32_MANUAL)
}

/// Pares de vias ligados por construção.
pub fn unioes(classe: &str) -> &'static [(&'static str, &'static str)] {
    match classe {
        V22_FECHADA | V22_ABERTA => &[("P", "P'"), ("A", "A'")],
        PASSAGEM => &[("1", "2")],
        _ => &[],
    }
}

/// Válvula de duas posições de uma classe própria, em repouso.
pub fn valvula(classe: &str) -> Option<Valvula> {
    type Pares = &'static [(&'static str, &'static str)];
    let (repouso, acionado): (Pares, Pares) = match classe {
        V22_FECHADA | V22_MANUAL => (&[], &[("P", "A")]),
        V22_ABERTA => (&[("P", "A")], &[]),
        V32_FECHADA | V32_MANUAL => (&[("A", "T")], &[("P", "A")]),
        V32_ABERTA => (&[("P", "A")], &[("A", "T")]),
        V42_FECHADA => (&[], &[("P", "B"), ("A", "T")]),
        V42_ABERTA => (
            &[("P", "T"), ("P", "A"), ("P", "B")],
            &[("P", "A"), ("B", "T")],
        ),
        _ => return None,
    };
    let pares = |p: Pares| p.iter().map(|(a, b)| ParVias::novo(*a, *b)).collect();
    Some(Valvula::nova(
        EstadoCarretel::Repouso,
        vec![
            (EstadoCarretel::Repouso, pares(repouso)),
            (EstadoCarretel::Acionado, pares(acionado)),
        ],
        Vec::new(),
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn todos_os_simbolos_existem_e_tem_os_bornes_declarados() {
        let dic = crate::canonical::global_dictionary().unwrap();
        for s in SIMBOLOS {
            let el = dic.get(s.slug).expect(s.slug);
            assert_eq!(el.family, "hydraulic", "{}", s.slug);
            let svg = crate::svg_symbol::get_parsed_svg(s.slug).expect(s.slug);
            assert_eq!(svg.terminals().len(), s.vias.len(), "{}", s.slug);
            assert!(el.is_wireable(), "{}", s.slug);
        }
    }
}
