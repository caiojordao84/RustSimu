//! As partes elétricas dos sensores de medida: o encoder, as de pressão e de vazão, o transmissor de
//! posição e o conversor de sinais.
//!
//! As de pressão e de vazão recebem a leitura da peça de ar ou de óleo com a mesma TAG.

use crate::model::symbol::{SymbolCategory, SymbolDef, SymbolPin};

/// A alimentação está por cima; as saídas à direita, e a entrada do conversor à esquerda.
const PLUS: SymbolPin = pin(0, "+", (0, 0));
const MINUS: SymbolPin = pin(1, "-", (6, 0));

const fn pin(index: usize, default_label: &'static str, conn_pos: (i32, i32)) -> SymbolPin {
    let label_pos = match conn_pos {
        (x, 0) => (x + 1, 0),
        // Por cima do condutor.
        (x, y) => (x, y - 2),
    };
    SymbolPin {
        index,
        default_label,
        conn_pos,
        label_pos,
    }
}

fn sensor(
    tipo: i32,
    (name, short_label): (&'static str, &'static str),
    outputs: &[SymbolPin],
) -> SymbolDef {
    SymbolDef {
        tipo,
        category: SymbolCategory::Instruments,
        name,
        short_label,
        default_tag: "-B",
        default_value: "",
        pins: [&[PLUS, MINUS], outputs].concat(),
        idle_cmds: &[],
        active_cmds: &[],
        bounds: (-25, 0, 65, 75),
    }
}

pub(super) fn symbols() -> Vec<SymbolDef> {
    vec![
        // FS428
        sensor(
            1124,
            ("Encoder de deslocamento", "Encoder"),
            &[pin(2, "U", (12, 6))],
        ),
        // FS429
        sensor(
            1125,
            ("Sensor de pressão de ar (parte elétrica)", "Pressão de ar"),
            &[pin(2, "U", (12, 6))],
        ),
        // FS430
        sensor(
            1126,
            (
                "Sensor de pressão de óleo (parte elétrica)",
                "Pressão de óleo",
            ),
            &[pin(2, "U", (12, 6))],
        ),
        // FS431
        sensor(
            1127,
            (
                "Pressostato eletrônico de óleo (parte elétrica)",
                "Pressostato de óleo",
            ),
            &[
                pin(2, "U", (12, 6)),
                pin(3, "Q1", (12, 9)),
                pin(4, "Q2", (12, 12)),
            ],
        ),
        // FS432
        sensor(
            1128,
            ("Medidor de vazão de ar (parte elétrica)", "Vazão de ar"),
            &[pin(2, "U", (12, 6))],
        ),
        // FS433
        sensor(
            1129,
            ("Medidor de vazão de óleo (parte elétrica)", "Vazão de óleo"),
            &[pin(2, "U", (12, 6))],
        ),
        // FS434
        sensor(
            1130,
            (
                "Sensor de pressão com duas saídas (parte elétrica)",
                "Pressão, 2 saídas",
            ),
            &[pin(2, "Q1", (12, 6)), pin(3, "Q2", (12, 9))],
        ),
        // FS435
        sensor(
            1131,
            (
                "Sensor de pressão com visor (parte elétrica)",
                "Pressão com visor",
            ),
            &[pin(2, "U", (12, 6)), pin(3, "Q", (12, 9))],
        ),
        // FS436
        sensor(
            1132,
            ("Sensor de vazão (parte elétrica)", "Vazão, 3 saídas"),
            &[
                pin(2, "U", (12, 6)),
                pin(3, "Q1", (12, 9)),
                pin(4, "Q2", (12, 12)),
            ],
        ),
        // FS437
        sensor(
            1133,
            ("Transmissor de posição", "Posição"),
            &[pin(2, "U", (12, 6)), pin(3, "I", (12, 9))],
        ),
        // FS438
        sensor(
            1134,
            ("Conversor de sinais", "Conversor"),
            &[
                pin(2, "Q1", (12, 6)),
                pin(3, "Q2", (12, 9)),
                pin(4, "IN", (-9, 9)),
            ],
        ),
    ]
}
