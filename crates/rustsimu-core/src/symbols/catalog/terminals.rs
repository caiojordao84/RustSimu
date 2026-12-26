//! Bornes e réguas.

use crate::model::symbol::{SymbolCategory, SymbolDef};
use crate::symbols::nume_pin;

pub(super) fn symbols() -> Vec<SymbolDef> {
    vec![
        // 4011: Borne Quadrado 1P
        SymbolDef {
            tipo: 4011,
            category: SymbolCategory::WiresConnections,
            name: "Borne Quadrado (1P)",
            short_label: "Borne Quad.",
            default_tag: "-X",
            default_value: "",
            pins: vec![nume_pin(0, "1", 5, 0), nume_pin(1, "1", 5, 15)],
            idle_cmds: &[
                "LINE,+000,+000,+000,+030",
                "LINE,-007,+008,+007,+008",
                "LINE,+007,+008,+007,+022",
                "LINE,+007,+022,-007,+022",
                "LINE,-007,+022,-007,+008",
            ],
            active_cmds: &[
                "LINE,+000,+000,+000,+030",
                "LINE,-007,+008,+007,+008",
                "LINE,+007,+008,+007,+022",
                "LINE,+007,+022,-007,+022",
                "LINE,-007,+022,-007,+008",
            ],
            bounds: (-10, 0, 10, 30),
        },
        // 4012: Borne Redondo 1P
        SymbolDef {
            tipo: 4012,
            category: SymbolCategory::WiresConnections,
            name: "Borne Redondo (1P)",
            short_label: "Borne Red.",
            default_tag: "-X",
            default_value: "",
            pins: vec![nume_pin(0, "1", 5, 0), nume_pin(1, "1", 5, 15)],
            idle_cmds: &["LINE,+000,+000,+000,+030", "ELIP,-007,+008,+007,+022"],
            active_cmds: &["LINE,+000,+000,+000,+030", "ELIP,-007,+008,+007,+022"],
            bounds: (-10, 0, 10, 30),
        },
        // 4015: Régua de Bornes 2P
        SymbolDef {
            tipo: 4015,
            category: SymbolCategory::WiresConnections,
            name: "Régua de Bornes (2P)",
            short_label: "Bornes 2P",
            default_tag: "-X",
            default_value: "",
            pins: vec![
                nume_pin(0, "1", 5, 0),
                nume_pin(1, "2", 35, 0),
                nume_pin(2, "1", 5, 15),
                nume_pin(3, "2", 35, 15),
            ],
            idle_cmds: &[
                "LINE,+000,+000,+000,+030",
                "LINE,+030,+000,+030,+030",
                "ELIP,-006,+009,+006,+021",
                "ELIP,+024,+009,+036,+021",
            ],
            active_cmds: &[
                "LINE,+000,+000,+000,+030",
                "LINE,+030,+000,+030,+030",
                "ELIP,-006,+009,+006,+021",
                "ELIP,+024,+009,+036,+021",
            ],
            bounds: (-13, 0, 43, 30),
        },
        // 4016: Régua de Bornes 3P
        SymbolDef {
            tipo: 4016,
            category: SymbolCategory::WiresConnections,
            name: "Régua de Bornes (3P)",
            short_label: "Bornes 3P",
            default_tag: "-X",
            default_value: "",
            pins: vec![
                nume_pin(0, "1", 5, 0),
                nume_pin(1, "2", 35, 0),
                nume_pin(2, "3", 65, 0),
                nume_pin(3, "1", 5, 15),
                nume_pin(4, "2", 35, 15),
                nume_pin(5, "3", 65, 15),
            ],
            idle_cmds: &[
                "LINE,+000,+000,+000,+030",
                "LINE,+030,+000,+030,+030",
                "LINE,+060,+000,+060,+030",
                "ELIP,-006,+009,+006,+021",
                "ELIP,+024,+009,+036,+021",
                "ELIP,+054,+009,+066,+021",
            ],
            active_cmds: &[
                "LINE,+000,+000,+000,+030",
                "LINE,+030,+000,+030,+030",
                "LINE,+060,+000,+060,+030",
                "ELIP,-006,+009,+006,+021",
                "ELIP,+024,+009,+036,+021",
                "ELIP,+054,+009,+066,+021",
            ],
            bounds: (-13, 0, 73, 30),
        },
        // 4017: Régua de Bornes 4P
        SymbolDef {
            tipo: 4017,
            category: SymbolCategory::WiresConnections,
            name: "Régua de Bornes (4P)",
            short_label: "Bornes 4P",
            default_tag: "-X",
            default_value: "",
            pins: vec![
                nume_pin(0, "1", 5, 0),
                nume_pin(1, "2", 35, 0),
                nume_pin(2, "3", 65, 0),
                nume_pin(3, "4", 95, 0),
                nume_pin(4, "1", 5, 15),
                nume_pin(5, "2", 35, 15),
                nume_pin(6, "3", 65, 15),
                nume_pin(7, "4", 95, 15),
            ],
            idle_cmds: &[
                "LINE,+000,+000,+000,+030",
                "LINE,+030,+000,+030,+030",
                "LINE,+060,+000,+060,+030",
                "LINE,+090,+000,+090,+030",
                "ELIP,-006,+009,+006,+021",
                "ELIP,+024,+009,+036,+021",
                "ELIP,+054,+009,+066,+021",
                "ELIP,+084,+009,+096,+021",
            ],
            active_cmds: &[
                "LINE,+000,+000,+000,+030",
                "LINE,+030,+000,+030,+030",
                "LINE,+060,+000,+060,+030",
                "LINE,+090,+000,+090,+030",
                "ELIP,-006,+009,+006,+021",
                "ELIP,+024,+009,+036,+021",
                "ELIP,+054,+009,+066,+021",
                "ELIP,+084,+009,+096,+021",
            ],
            bounds: (-13, 0, 103, 30),
        },
    ]
}
