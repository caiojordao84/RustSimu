//! As peças de controlo: os blocos em circuito, os mesmos em diagrama e as três placas com
//! alimentação de 24 V.
//!
//! O número de cada uma e as entradas que tem estão em [`crate::symbols::control`].

use crate::model::symbol::{SymbolCategory, SymbolDef, SymbolPin};

/// Os nomes dos dois bornes da alimentação: o de cima e o de baixo.
type Supply = (&'static str, &'static str);
type Inputs = &'static [(&'static str, i32)];

fn part(
    tipo: i32,
    (name, short_label): (&'static str, &'static str),
    default_tag: &'static str,
    supply: Option<Supply>,
    inputs: Inputs,
) -> SymbolDef {
    // O corpo das placas é mais largo.
    let side = if supply.is_some_and(|(plus, _)| plus == "24V") {
        15
    } else {
        12
    };
    let mut pins = Vec::new();
    let mut add = |default_label, conn_pos, label_pos| {
        pins.push(SymbolPin {
            index: pins.len(),
            default_label,
            conn_pos,
            label_pos,
        });
    };
    if let Some((plus, minus)) = supply {
        add(plus, (0, 0), (1, 0));
        add(minus, (0, 18), (1, 16));
    }
    for &(input, y) in inputs {
        add(input, (-side, y), (-side, y - 2));
    }
    add("y", (side, 9), (side - 2, 7));
    SymbolDef {
        tipo,
        category: SymbolCategory::Controllers,
        name,
        short_label,
        default_tag,
        default_value: "",
        pins,
        idle_cmds: &[],
        active_cmds: &[],
        bounds: (-5 * side - 5, 0, 5 * side + 5, 90),
    }
}

/// Com a alimentação simétrica entre `A1` e `A2`.
fn circuit(tipo: i32, names: (&'static str, &'static str), inputs: Inputs) -> SymbolDef {
    part(tipo, names, "-A", Some(("A1", "A2")), inputs)
}

/// Só sinais: não tem alimentação.
fn diagram(tipo: i32, names: (&'static str, &'static str), inputs: Inputs) -> SymbolDef {
    part(tipo, names, "-A", None, inputs)
}

/// O comparador atua contactos com a TAG dele, como um relé.
fn card(tipo: i32, names: (&'static str, &'static str), inputs: Inputs) -> SymbolDef {
    let tag = if tipo == crate::symbols::control::COMPARATOR {
        "-K"
    } else {
        "-A"
    };
    part(tipo, names, tag, Some(("24V", "0V")), inputs)
}

pub(super) fn symbols() -> Vec<SymbolDef> {
    vec![
        // FS356
        circuit(
            1135,
            ("Somador de três entradas (circuito)", "Somador"),
            &[("x1", 6), ("x2", 9), ("x3", 12)],
        ),
        // FS357
        circuit(1136, ("Derivador (circuito)", "Derivador"), &[("x", 9)]),
        // FS358
        circuit(
            1137,
            ("Ganho proporcional (circuito)", "Ganho"),
            &[("x", 9)],
        ),
        // FS359
        circuit(
            1138,
            ("Elemento com histerese (circuito)", "Histerese"),
            &[("x", 9)],
        ),
        // FS360
        circuit(1139, ("Integrador (circuito)", "Integrador"), &[("x", 9)]),
        // FS361
        circuit(
            1140,
            ("Atraso de primeira ordem (circuito)", "Atraso PT1"),
            &[("x", 9)],
        ),
        // FS362
        circuit(
            1141,
            ("Atraso de segunda ordem (circuito)", "Atraso PT2"),
            &[("x", 9)],
        ),
        // FS363
        circuit(
            1142,
            ("Amplificador diferencial (circuito)", "Diferença"),
            &[("w", 6), ("x", 12)],
        ),
        // FS364
        circuit(1143, ("Limitador (circuito)", "Limitador"), &[("x", 9)]),
        // FS365
        diagram(
            1144,
            ("Somador de três entradas (diagrama)", "Somador"),
            &[("x1", 6), ("x2", 9), ("x3", 12)],
        ),
        // FS366
        diagram(1145, ("Derivador (diagrama)", "Derivador"), &[("x", 9)]),
        // FS367
        diagram(
            1146,
            ("Ganho proporcional (diagrama)", "Ganho"),
            &[("x", 9)],
        ),
        // FS368
        diagram(
            1147,
            ("Elemento com histerese (diagrama)", "Histerese"),
            &[("x", 9)],
        ),
        // FS369
        diagram(1148, ("Integrador (diagrama)", "Integrador"), &[("x", 9)]),
        // FS370
        diagram(
            1149,
            ("Atraso de primeira ordem (diagrama)", "Atraso PT1"),
            &[("x", 9)],
        ),
        // FS371
        diagram(
            1150,
            ("Atraso de segunda ordem (diagrama)", "Atraso PT2"),
            &[("x", 9)],
        ),
        // FS372
        diagram(
            1151,
            ("Amplificador diferencial (diagrama)", "Diferença"),
            &[("w", 6), ("x", 12)],
        ),
        // FS373
        diagram(1152, ("Limitador (diagrama)", "Limitador"), &[("x", 9)]),
        // FS495
        card(
            1153,
            ("Comparador com histerese", "Comparador"),
            &[("x", 9)],
        ),
        // FS496
        card(1154, ("Controlador PID", "PID"), &[("w", 6), ("x", 12)]),
        // FS497
        card(
            1155,
            ("Controlador de estado", "Estado"),
            &[("w", 6), ("x", 12)],
        ),
    ]
}
