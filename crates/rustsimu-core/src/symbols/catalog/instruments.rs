//! Os aparelhos de medida, o cronómetro e os sensores de força e Hall.

use crate::model::symbol::{SymbolCategory, SymbolDef, SymbolPin};

pub(super) fn symbols() -> Vec<SymbolDef> {
    vec![
        // RS1084
        SymbolDef {
            tipo: 1084,
            category: SymbolCategory::Instruments,
            name: "Multímetro",
            short_label: "Multímetro",
            default_tag: "-P",
            default_value: "",
            pins: vec![
                SymbolPin {
                    index: 0,
                    default_label: "A",
                    conn_pos: (0, 0),
                    label_pos: (1, 0),
                },
                SymbolPin {
                    index: 1,
                    default_label: "mA",
                    conn_pos: (6, 0),
                    label_pos: (7, 0),
                },
                SymbolPin {
                    index: 2,
                    default_label: "COM",
                    conn_pos: (12, 0),
                    label_pos: (13, 0),
                },
                SymbolPin {
                    index: 3,
                    default_label: "V/Ω",
                    conn_pos: (18, 0),
                    label_pos: (20, 0),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-15, -80, 105, 0),
        },
        // FS308
        SymbolDef {
            tipo: 1112,
            category: SymbolCategory::Instruments,
            name: "Ohmímetro",
            short_label: "Ohmímetro",
            default_tag: "-P",
            default_value: "",
            pins: vec![
                SymbolPin {
                    index: 0,
                    default_label: "+",
                    conn_pos: (0, 0),
                    label_pos: (1, 0),
                },
                SymbolPin {
                    index: 1,
                    default_label: "-",
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-15, 0, 15, 60),
        },
        // FS309
        SymbolDef {
            tipo: 1113,
            category: SymbolCategory::Instruments,
            name: "Osciloscópio",
            short_label: "Osciloscópio",
            default_tag: "-P",
            default_value: "",
            pins: vec![
                SymbolPin {
                    index: 0,
                    default_label: "CH1+",
                    conn_pos: (0, 0),
                    label_pos: (1, 0),
                },
                SymbolPin {
                    index: 1,
                    default_label: "CH2+",
                    conn_pos: (12, 0),
                    label_pos: (13, 0),
                },
                SymbolPin {
                    index: 2,
                    default_label: "CH1-",
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
                SymbolPin {
                    index: 3,
                    default_label: "CH2-",
                    conn_pos: (12, 12),
                    label_pos: (13, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-15, 0, 75, 60),
        },
        // FS310
        SymbolDef {
            tipo: 1114,
            category: SymbolCategory::Instruments,
            name: "Medidor de fator de potência",
            short_label: "Fator de potência",
            default_tag: "-P",
            default_value: "",
            pins: vec![
                SymbolPin {
                    index: 0,
                    default_label: "I+",
                    conn_pos: (0, 0),
                    label_pos: (1, 0),
                },
                SymbolPin {
                    index: 1,
                    default_label: "U+",
                    conn_pos: (6, 0),
                    label_pos: (7, 0),
                },
                SymbolPin {
                    index: 2,
                    default_label: "I-",
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
                SymbolPin {
                    index: 3,
                    default_label: "U-",
                    conn_pos: (6, 12),
                    label_pos: (7, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-14, 0, 35, 60),
        },
        // FS311
        SymbolDef {
            tipo: 1115,
            category: SymbolCategory::Instruments,
            name: "Wattímetro",
            short_label: "Wattímetro",
            default_tag: "-P",
            default_value: "",
            pins: vec![
                SymbolPin {
                    index: 0,
                    default_label: "I+",
                    conn_pos: (0, 0),
                    label_pos: (1, 0),
                },
                SymbolPin {
                    index: 1,
                    default_label: "U+",
                    conn_pos: (6, 0),
                    label_pos: (7, 0),
                },
                SymbolPin {
                    index: 2,
                    default_label: "I-",
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
                SymbolPin {
                    index: 3,
                    default_label: "U-",
                    conn_pos: (6, 12),
                    label_pos: (7, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-14, 0, 35, 60),
        },
        // FS312
        SymbolDef {
            tipo: 1116,
            category: SymbolCategory::Instruments,
            name: "Wattímetro trifásico",
            short_label: "Wattímetro 3~",
            default_tag: "-P",
            default_value: "",
            pins: vec![
                SymbolPin {
                    index: 0,
                    default_label: "L1",
                    conn_pos: (0, 0),
                    label_pos: (1, 0),
                },
                SymbolPin {
                    index: 1,
                    default_label: "L2",
                    conn_pos: (6, 0),
                    label_pos: (7, 0),
                },
                SymbolPin {
                    index: 2,
                    default_label: "L3",
                    conn_pos: (12, 0),
                    label_pos: (13, 0),
                },
                SymbolPin {
                    index: 3,
                    default_label: "N",
                    conn_pos: (18, 0),
                    label_pos: (19, 0),
                },
                SymbolPin {
                    index: 4,
                    default_label: "T1",
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
                SymbolPin {
                    index: 5,
                    default_label: "T2",
                    conn_pos: (6, 12),
                    label_pos: (7, 9),
                },
                SymbolPin {
                    index: 6,
                    default_label: "T3",
                    conn_pos: (12, 12),
                    label_pos: (13, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-15, 0, 105, 60),
        },
        // FS313
        SymbolDef {
            tipo: 1117,
            category: SymbolCategory::Instruments,
            name: "Sensor resistivo de força",
            short_label: "Sensor de força",
            default_tag: "-B",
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
        // FS317
        SymbolDef {
            tipo: 1118,
            category: SymbolCategory::Instruments,
            name: "Sensor Hall",
            short_label: "Sensor Hall",
            default_tag: "-B",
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
                SymbolPin {
                    index: 2,
                    default_label: "3",
                    conn_pos: (6, 6),
                    label_pos: (7, 3),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-56, 0, 30, 60),
        },
        // FS421
        SymbolDef {
            tipo: 1119,
            category: SymbolCategory::Instruments,
            name: "Voltímetro",
            short_label: "Voltímetro",
            default_tag: "-P",
            default_value: "",
            pins: vec![
                SymbolPin {
                    index: 0,
                    default_label: "+",
                    conn_pos: (0, 0),
                    label_pos: (1, 0),
                },
                SymbolPin {
                    index: 1,
                    default_label: "-",
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-15, 0, 15, 60),
        },
        // FS422
        SymbolDef {
            tipo: 1120,
            category: SymbolCategory::Instruments,
            name: "Amperímetro",
            short_label: "Amperímetro",
            default_tag: "-P",
            default_value: "",
            pins: vec![
                SymbolPin {
                    index: 0,
                    default_label: "+",
                    conn_pos: (0, 0),
                    label_pos: (1, 0),
                },
                SymbolPin {
                    index: 1,
                    default_label: "-",
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-15, 0, 15, 60),
        },
        // FS439
        SymbolDef {
            tipo: 1121,
            category: SymbolCategory::Instruments,
            name: "Cronômetro",
            short_label: "Cronômetro",
            default_tag: "-P",
            default_value: "",
            pins: vec![
                SymbolPin {
                    index: 0,
                    default_label: "ON",
                    conn_pos: (0, 0),
                    label_pos: (1, 0),
                },
                SymbolPin {
                    index: 1,
                    default_label: "OFF",
                    conn_pos: (6, 0),
                    label_pos: (7, 0),
                },
                SymbolPin {
                    index: 2,
                    default_label: "RST",
                    conn_pos: (12, 0),
                    label_pos: (13, 0),
                },
                SymbolPin {
                    index: 3,
                    default_label: "+",
                    conn_pos: (0, 12),
                    label_pos: (1, 9),
                },
                SymbolPin {
                    index: 4,
                    default_label: "-",
                    conn_pos: (12, 12),
                    label_pos: (13, 9),
                },
            ],
            idle_cmds: &[],
            active_cmds: &[],
            bounds: (-15, 0, 75, 60),
        },
    ]
}
