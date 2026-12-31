//! A parte elétrica dos proporcionais: o cartão de valores pedidos, os solenoides e os amplificadores.
//!
//! O número de cada uma está em [`crate::symbols::proportional`].

use crate::model::symbol::{SymbolCategory, SymbolDef, SymbolPin};
use crate::symbols::proportional::{CARD, ONE_CHANNEL, POSITIONED, TWO_CHANNELS, VIEWER};

/// O nome de um borne, onde se liga e onde fica o nome.
type Pin = (&'static str, (i32, i32), (i32, i32));

const PLUS: Pin = ("24V", (0, 0), (1, 0));
const MINUS: Pin = ("0V", (0, 18), (1, 16));
const SIGNAL: Pin = ("w", (-12, 9), (-12, 7));

fn part(
    tipo: i32,
    (name, short_label): (&'static str, &'static str),
    default_tag: &'static str,
    pins: &[Pin],
    bounds: (i32, i32, i32, i32),
) -> SymbolDef {
    let pin = |(index, &(default_label, conn_pos, label_pos))| SymbolPin {
        index,
        default_label,
        conn_pos,
        label_pos,
    };
    SymbolDef {
        tipo,
        category: SymbolCategory::Controllers,
        name,
        short_label,
        default_tag,
        default_value: "",
        pins: pins.iter().enumerate().map(pin).collect(),
        idle_cmds: &[],
        active_cmds: &[],
        bounds,
    }
}

pub(super) fn symbols() -> Vec<SymbolDef> {
    vec![
        // FS412
        part(
            CARD,
            ("Cartão de valores pedidos", "Cartão"),
            "-A",
            &[
                PLUS,
                MINUS,
                ("I1", (-15, 6), (-15, 4)),
                ("I2", (-15, 9), (-15, 7)),
                ("I3", (-15, 12), (-15, 10)),
                ("y", (15, 9), (13, 7)),
            ],
            (-80, 0, 80, 90),
        ),
        // FS420
        part(
            VIEWER,
            ("Solenoide proporcional com indicador de curso", "Curso"),
            "-Y",
            &[("A1", (0, 0), (1, 0)), ("A2", (0, 12), (1, 10))],
            (-20, 0, 65, 60),
        ),
        // FS586
        part(
            POSITIONED,
            ("Solenoide proporcional com posição controlada", "Posição"),
            "-Y",
            &[PLUS, MINUS, SIGNAL],
            (-65, 0, 45, 90),
        ),
        // FS587
        part(
            ONE_CHANNEL,
            ("Amplificador proporcional de um canal", "1 canal"),
            "-Y",
            &[PLUS, MINUS, SIGNAL],
            (-65, 0, 55, 90),
        ),
        // FS588
        part(
            TWO_CHANNELS,
            ("Amplificador proporcional de dois canais", "2 canais"),
            "-Y",
            &[PLUS, MINUS, SIGNAL],
            (-65, 0, 55, 90),
        ),
    ]
}
