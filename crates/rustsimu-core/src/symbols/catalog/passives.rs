//! Condensadores, bobina, termístores, varístor, LDR e potenciómetros.

use crate::model::symbol::{SymbolCategory, SymbolDef, SymbolPin};
use crate::symbols::nume_pin;

pub(super) fn symbols() -> Vec<SymbolDef> {
    vec![
        // FS284
        SymbolDef {
            tipo: 1080,
            category: SymbolCategory::PowerElectronics,
            name: "Capacitor",
            short_label: "Capacitor",
            default_tag: "-C",
            default_value: "",
            pins: vec![nume_pin(0, "1", 5, 0), nume_pin(1, "2", 5, 45)],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-14, 0, 14, 60),
        },
        // FS285
        SymbolDef {
            tipo: 1081,
            category: SymbolCategory::PowerElectronics,
            name: "Capacitor polarizado",
            short_label: "Capacitor polarizado",
            default_tag: "-C",
            default_value: "",
            pins: vec![nume_pin(0, "+", 5, 0), nume_pin(1, "-", 5, 45)],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-14, 0, 14, 60),
        },
        // FS286
        SymbolDef {
            tipo: 1082,
            category: SymbolCategory::PowerElectronics,
            name: "Indutor",
            short_label: "Indutor",
            default_tag: "-L",
            default_value: "",
            pins: vec![nume_pin(0, "1", 5, 0), nume_pin(1, "2", 5, 45)],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-14, 0, 14, 60),
        },
        // FS276
        SymbolDef {
            tipo: 1105,
            category: SymbolCategory::PowerElectronics,
            name: "Termistor NTC",
            short_label: "Termistor NTC",
            default_tag: "-R",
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
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-25, 0, 14, 60),
        },
        // FS277
        SymbolDef {
            tipo: 1106,
            category: SymbolCategory::PowerElectronics,
            name: "Termistor PTC",
            short_label: "Termistor PTC",
            default_tag: "-R",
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
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-25, 0, 14, 60),
        },
        // FS278
        SymbolDef {
            tipo: 1107,
            category: SymbolCategory::PowerElectronics,
            name: "Varistor VDR",
            short_label: "Varistor",
            default_tag: "-R",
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
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-25, 0, 14, 60),
        },
        // FS279
        SymbolDef {
            tipo: 1108,
            category: SymbolCategory::PowerElectronics,
            name: "Fotorresistor LDR",
            short_label: "LDR",
            default_tag: "-R",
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
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-37, 0, 14, 60),
        },
        // FS280
        SymbolDef {
            tipo: 1109,
            category: SymbolCategory::PowerElectronics,
            name: "LDR com lâmpada",
            short_label: "LDR + lâmpada",
            default_tag: "-R",
            default_value: "",
            pins: vec![
                SymbolPin {
                    index: 0,
                    default_label: "X1",
                    conn_pos: (-12, 0),
                    label_pos: (-11, 0),
                },
                SymbolPin {
                    index: 1,
                    default_label: "X2",
                    conn_pos: (-12, 12),
                    label_pos: (-11, 9),
                },
                SymbolPin {
                    index: 2,
                    default_label: "1",
                    conn_pos: (0, 0),
                    label_pos: (1, 0),
                },
                SymbolPin {
                    index: 3,
                    default_label: "2",
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-78, 0, 14, 60),
        },
        // FS282
        SymbolDef {
            tipo: 1110,
            category: SymbolCategory::PowerElectronics,
            name: "Potenciômetro",
            short_label: "Potenciômetro",
            default_tag: "-R",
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
                    conn_pos: (6, 6),
                    label_pos: (4, 3),
                },
                SymbolPin {
                    index: 2,
                    default_label: "3",
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-7, 0, 30, 60),
        },
        // FS283
        SymbolDef {
            tipo: 1111,
            category: SymbolCategory::PowerElectronics,
            name: "Potenciômetro duplo",
            short_label: "Potenciômetro duplo",
            default_tag: "-R",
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
                    conn_pos: (6, 6),
                    label_pos: (4, 3),
                },
                SymbolPin {
                    index: 2,
                    default_label: "3",
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
                SymbolPin {
                    index: 3,
                    default_label: "4",
                    conn_pos: (18, 0),
                    label_pos: (19, 0),
                },
                SymbolPin {
                    index: 4,
                    default_label: "5",
                    conn_pos: (12, 6),
                    label_pos: (13, 3),
                },
                SymbolPin {
                    index: 5,
                    default_label: "6",
                    conn_pos: (18, 12),
                    label_pos: (19, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-7, 0, 97, 60),
        },
    ]
}
