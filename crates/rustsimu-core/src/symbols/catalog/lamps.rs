//! A lâmpada com terra e a de dois filamentos. O sinaleiro está em `coils.rs`.

use crate::model::symbol::{SymbolCategory, SymbolDef, SymbolPin};

pub(super) fn symbols() -> Vec<SymbolDef> {
    vec![
        // FS425
        SymbolDef {
            tipo: 1122,
            category: SymbolCategory::CoilsTimersLamps,
            name: "Lâmpada com terra",
            short_label: "Lâmpada com PE",
            default_tag: "-H",
            default_value: "",
            pins: vec![
                SymbolPin {
                    index: 0,
                    default_label: "X1",
                    conn_pos: (0, 0),
                    label_pos: (1, 0),
                },
                SymbolPin {
                    index: 1,
                    default_label: "X2",
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
                SymbolPin {
                    index: 2,
                    default_label: "PE",
                    conn_pos: (6, 6),
                    label_pos: (7, 3),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-18, 0, 30, 60),
        },
        // FS426
        SymbolDef {
            tipo: 1123,
            category: SymbolCategory::CoilsTimersLamps,
            name: "Lâmpada de dois filamentos",
            short_label: "Lâmpada 2 filamentos",
            default_tag: "-H",
            default_value: "",
            pins: vec![
                SymbolPin {
                    index: 0,
                    default_label: "1",
                    conn_pos: (0, 0),
                    label_pos: (1, 0),
                },
                SymbolPin {
                    index: 1,
                    default_label: "2",
                    conn_pos: (6, 0),
                    label_pos: (7, 0),
                },
                SymbolPin {
                    index: 2,
                    default_label: "COM",
                    conn_pos: (3, 12),
                    label_pos: (4, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-16, 0, 46, 60),
        },
    ]
}
