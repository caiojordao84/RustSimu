//! Peças retiradas do programa: lógica digital, Ladder, GRAFCET, CLP e Arduino.
//!
//! Projetos antigos podem contê-las. São desenhadas como um bloco simples, mantêm os bornes
//! (para os cabos continuarem presos) e são gravadas de volta sem alteração, mas não aparecem
//! na paleta e não são simuladas.

use crate::model::SchematicItem;
use crate::symbols::{find_symbol_ref, SymbolCategory, SymbolDef, SymbolPin};

/// Descrição compacta de uma peça retirada.
struct RetiredPart {
    tipo: i32,
    name: &'static str,
    short_label: &'static str,
    /// Caixa em unidades de desenho (5 por unidade de folha).
    bounds: (i32, i32, i32, i32),
    /// `(rótulo, x, y)` de cada borne, em unidades de folha.
    pins: &'static [(&'static str, i32, i32)],
}

/// Indica se o `tipo` pertence a uma família retirada do programa.
pub const fn is_retired_tipo(tipo: i32) -> bool {
    matches!(tipo, 10000..=10112 | 10200..=10220)
}

/// Indica se o programa já não tem desenho nem simulação próprios para a peça: família retirada
/// ou símbolo que deixou de existir no catálogo. A peça é mantida e gravada tal como estava.
pub fn is_retired_item(item: &SchematicItem) -> bool {
    if is_retired_tipo(item.tipo) {
        return true;
    }
    if item.is_wire() || item.is_junction() || item.is_graphic() {
        return false;
    }
    find_symbol_ref(item.tipo).is_none()
        && item
            .symbol_id_or_slug()
            .is_some_and(|slug| !crate::svg_symbol::has_svg(slug))
}

pub(crate) fn retired_symbol_defs() -> Vec<SymbolDef> {
    PARTS.iter().map(RetiredPart::to_symbol).collect()
}

impl RetiredPart {
    /// Chamado uma única vez por peça (catálogo estático), por isso os comandos podem ser `'static`.
    fn to_symbol(&self) -> SymbolDef {
        let (x1, y1, x2, y2) = self.bounds;
        let label = format!(
            "TEXT,{:+04},{:+04},{}",
            x1 + 3,
            (y1 + y2) / 2,
            self.short_label
        );
        let body: &'static str = format!("RECT,{x1:+04},{y1:+04},{x2:+04},{y2:+04}").leak();
        let cmds: &'static [&'static str] = Box::leak(Box::new([body, label.leak()]));
        SymbolDef {
            tipo: self.tipo,
            category: SymbolCategory::Retired,
            name: self.name,
            short_label: self.short_label,
            default_tag: "",
            default_value: "",
            pins: self
                .pins
                .iter()
                .enumerate()
                .map(|(index, &(default_label, x, y))| SymbolPin {
                    index,
                    default_label,
                    conn_pos: (x, y),
                    label_pos: (x, y),
                })
                .collect(),
            idle_cmds: cmds,
            active_cmds: cmds,
            bounds: self.bounds,
        }
    }
}

#[rustfmt::skip]
const PARTS: &[RetiredPart] = &[
    RetiredPart { tipo: 10000, name: "Porta Lógica AND (&)", short_label: "AND", bounds: (0, -8, 60, 38), pins: &[("I1", 0, 0), ("I2", 0, 6), ("Q", 12, 3)] },
    RetiredPart { tipo: 10010, name: "Porta Lógica OR (>=1)", short_label: "OR", bounds: (0, -8, 60, 38), pins: &[("I1", 0, 0), ("I2", 0, 6), ("Q", 12, 3)] },
    RetiredPart { tipo: 10020, name: "Porta Lógica NAND", short_label: "NAND", bounds: (0, -8, 60, 38), pins: &[("I1", 0, 0), ("I2", 0, 6), ("Q", 12, 3)] },
    RetiredPart { tipo: 10030, name: "Porta Lógica NOR", short_label: "NOR", bounds: (0, -8, 60, 38), pins: &[("I1", 0, 0), ("I2", 0, 6), ("Q", 12, 3)] },
    RetiredPart { tipo: 10056, name: "Porta Lógica Inversora (NOT)", short_label: "NOT", bounds: (0, 0, 60, 30), pins: &[("I", 0, 3), ("Q", 12, 3)] },
    RetiredPart { tipo: 10057, name: "Porta Lógica XOR (=1)", short_label: "XOR", bounds: (0, -8, 60, 38), pins: &[("I1", 0, 0), ("I2", 0, 6), ("Q", 12, 3)] },
    RetiredPart { tipo: 10080, name: "Flip-Flop Biestável RS", short_label: "Biest. RS", bounds: (0, -8, 60, 38), pins: &[("S", 0, 0), ("R", 0, 6), ("Q", 12, 0), ("/Q", 12, 6)] },
    RetiredPart { tipo: 10081, name: "Divisor Binário (Flip-Flop T)", short_label: "Div. Bin.", bounds: (0, -8, 60, 38), pins: &[("CLK", 0, 0), ("R", 0, 6), ("Q", 12, 0), ("/Q", 12, 6)] },
    RetiredPart { tipo: 10082, name: "Temporizador Lógico ao Trabalho (TON)", short_label: "TON Lóg.", bounds: (0, 0, 60, 30), pins: &[("IN", 0, 3), ("Q", 12, 3)] },
    RetiredPart { tipo: 10097, name: "Temporizador Lógico Pulso Conexão (TP)", short_label: "TP Lóg.", bounds: (0, 0, 60, 30), pins: &[("IN", 0, 3), ("Q", 12, 3)] },
    RetiredPart { tipo: 10083, name: "Temporizador Lógico ao Desligar (TOF)", short_label: "TOF Lóg.", bounds: (0, 0, 60, 30), pins: &[("IN", 0, 3), ("Q", 12, 3)] },
    RetiredPart { tipo: 10084, name: "Temporizador Intermitente Lógico", short_label: "Interm.", bounds: (0, 0, 60, 30), pins: &[("EN", 0, 3), ("Q", 12, 3)] },
    RetiredPart { tipo: 10085, name: "Gerador de Pulsos / Clock Lógico", short_label: "Clock Lóg.", bounds: (0, 0, 60, 30), pins: &[("EN", 0, 3), ("Q", 12, 3)] },
    RetiredPart { tipo: 10079, name: "Contador Lógico Crescente (CTU)", short_label: "Cont. CTU", bounds: (0, -8, 60, 38), pins: &[("CU", 0, 0), ("R", 0, 6), ("Q", 12, 3)] },
    RetiredPart { tipo: 10091, name: "Contador Lógico Ascendente/Descendente (CTUD)", short_label: "Cont. CTUD", bounds: (0, -8, 60, 68), pins: &[("CU", 0, 0), ("CD", 0, 6), ("R", 0, 12), ("Q", 12, 6)] },
    RetiredPart { tipo: 10093, name: "Contador Binário 4 bits Crescente (0..15)", short_label: "4b UP", bounds: (0, -8, 60, 56), pins: &[("CLK", 0, 0), ("R", 0, 6), ("Q0", 12, 0), ("Q1", 12, 3), ("Q2", 12, 6), ("Q3", 12, 9)] },
    RetiredPart { tipo: 10094, name: "Contador Binário 4 bits Decrescente (15..0)", short_label: "4b DOWN", bounds: (0, -8, 60, 56), pins: &[("CLK", 0, 0), ("R", 0, 6), ("Q0", 12, 0), ("Q1", 12, 3), ("Q2", 12, 6), ("Q3", 12, 9)] },
    RetiredPart { tipo: 10098, name: "Contador Binário 4 bits ASC/DES", short_label: "4b U/D", bounds: (0, -8, 60, 68), pins: &[("CLK", 0, 0), ("DIR", 0, 6), ("R", 0, 12), ("Q0", 12, 0), ("Q1", 12, 3), ("Q2", 12, 6), ("Q3", 12, 9)] },
    RetiredPart { tipo: 10099, name: "Contador de Décadas BCD 4 bits (0..9)", short_label: "4b BCD", bounds: (0, -8, 60, 56), pins: &[("CLK", 0, 0), ("R", 0, 6), ("Q0", 12, 0), ("Q1", 12, 3), ("Q2", 12, 6), ("Q3", 12, 9)] },
    RetiredPart { tipo: 10096, name: "Decodificador BCD -> 7 Segmentos", short_label: "Dec. BCD", bounds: (0, -8, 60, 98), pins: &[("B0", 0, 0), ("B1", 0, 6), ("B2", 0, 12), ("B3", 0, 18), ("a", 12, 0), ("b", 12, 3), ("c", 12, 6), ("d", 12, 9), ("e", 12, 12), ("f", 12, 15), ("g", 12, 18)] },
    RetiredPart { tipo: 10088, name: "Display Numérico BCD (4 bits)", short_label: "Disp. BCD", bounds: (0, -8, 62, 98), pins: &[("B0", 0, 0), ("B1", 0, 6), ("B2", 0, 12), ("B3", 0, 18)] },
    RetiredPart { tipo: 10089, name: "Display 7 Segmentos (a..g + dp)", short_label: "7 Seg.", bounds: (0, -8, 62, 113), pins: &[("a", 0, 0), ("b", 0, 3), ("c", 0, 6), ("d", 0, 9), ("e", 0, 12), ("f", 0, 15), ("g", 0, 18), ("dp", 0, 21)] },
    RetiredPart { tipo: 10090, name: "Preselector Numérico BCD (0..9)", short_label: "Presel. BCD", bounds: (4, -8, 60, 98), pins: &[("B0", 12, 0), ("B1", 12, 6), ("B2", 12, 12), ("B3", 12, 18)] },
    RetiredPart { tipo: 10086, name: "Entrada Lógica de Teste (Prueba 0/1)", short_label: "Prueba 0/1", bounds: (-20, -10, 32, 10), pins: &[("Q", 6, 0)] },
    RetiredPart { tipo: 10087, name: "Indicador Lógico (Visualiza 0/1)", short_label: "Visualiza", bounds: (0, -10, 38, 10), pins: &[("I", 0, 0)] },
    RetiredPart { tipo: 10050, name: "Contato Ladder NA -[ ]-", short_label: "NA -[ ]-", bounds: (0, -14, 60, 14), pins: &[("1", 0, 0), ("2", 12, 0)] },
    RetiredPart { tipo: 10051, name: "Contato Ladder NF -[/]-", short_label: "NF -[/]-", bounds: (0, -14, 60, 14), pins: &[("1", 0, 0), ("2", 12, 0)] },
    RetiredPart { tipo: 10052, name: "Contato Ladder Borda Ascendente -[P]-", short_label: "Flanco P", bounds: (0, -14, 60, 14), pins: &[("1", 0, 0), ("2", 12, 0)] },
    RetiredPart { tipo: 10053, name: "Contato Ladder Borda Descendente -[N]-", short_label: "Flanco N", bounds: (0, -14, 60, 14), pins: &[("1", 0, 0), ("2", 12, 0)] },
    RetiredPart { tipo: 10092, name: "Contato Ladder First Scan (1º Ciclo)", short_label: "First Scan", bounds: (0, -14, 60, 14), pins: &[("1", 0, 0), ("2", 12, 0)] },
    RetiredPart { tipo: 10060, name: "Bobina Ladder Asignar -( )-", short_label: "Bob. -( )-", bounds: (0, -14, 60, 14), pins: &[("A1", 0, 0), ("A2", 12, 0)] },
    RetiredPart { tipo: 10061, name: "Bobina Ladder Set -(S)-", short_label: "Set -(S)-", bounds: (0, -14, 60, 14), pins: &[("A1", 0, 0), ("A2", 12, 0)] },
    RetiredPart { tipo: 10062, name: "Bobina Ladder Reset -(R)-", short_label: "Reset -(R)-", bounds: (0, -14, 60, 14), pins: &[("A1", 0, 0), ("A2", 12, 0)] },
    RetiredPart { tipo: 10100, name: "GRAFCET Etapa Inicial", short_label: "Etapa Inic.", bounds: (-20, 0, 60, 60), pins: &[("IN", 0, 0), ("OUT", 0, 12), ("ACT", 12, 6)] },
    RetiredPart { tipo: 10101, name: "GRAFCET Etapa", short_label: "Etapa", bounds: (-20, 0, 60, 60), pins: &[("IN", 0, 0), ("OUT", 0, 12), ("ACT", 12, 6)] },
    RetiredPart { tipo: 10102, name: "GRAFCET Transição", short_label: "Transição", bounds: (-16, 0, 30, 60), pins: &[("IN", 0, 0), ("OUT", 0, 12)] },
    RetiredPart { tipo: 10103, name: "GRAFCET Ação Associada", short_label: "Ação", bounds: (0, 12, 90, 48), pins: &[("IN", 0, 6), ("NEXT", 18, 6)] },
    RetiredPart { tipo: 10104, name: "GRAFCET Divergência em E (=)", short_label: "Div. E (=)", bounds: (0, 0, 60, 30), pins: &[("IN", 6, 0), ("O1", 0, 6), ("O2", 12, 6)] },
    RetiredPart { tipo: 10105, name: "GRAFCET Convergência em E (=)", short_label: "Conv. E (=)", bounds: (0, 0, 60, 30), pins: &[("I1", 0, 0), ("I2", 12, 0), ("OUT", 6, 6)] },
    RetiredPart { tipo: 10106, name: "GRAFCET Linha de Enlace", short_label: "Enlace", bounds: (-4, 0, 4, 60), pins: &[("1", 0, 0), ("2", 0, 12)] },
    RetiredPart { tipo: 10107, name: "GRAFCET Enlace de Entrada (Destino)", short_label: "Entr. Salto", bounds: (-10, 4, 16, 30), pins: &[("OUT", 0, 6)] },
    RetiredPart { tipo: 10108, name: "GRAFCET Enlace de Saída (Origem)", short_label: "Saída Salto", bounds: (-10, 0, 16, 26), pins: &[("IN", 0, 0)] },
    RetiredPart { tipo: 10109, name: "GRAFCET Divergência em OU (-)", short_label: "Div. OU", bounds: (0, 0, 60, 30), pins: &[("IN", 6, 0), ("O1", 0, 6), ("O2", 12, 6)] },
    RetiredPart { tipo: 10110, name: "GRAFCET Convergência em OU (-)", short_label: "Conv. OU", bounds: (0, 0, 60, 30), pins: &[("I1", 0, 0), ("I2", 12, 0), ("OUT", 6, 6)] },
    RetiredPart { tipo: 10111, name: "GRAFCET Macro Etapa", short_label: "Macro Etapa", bounds: (-20, 0, 60, 60), pins: &[("IN", 0, 0), ("OUT", 0, 12), ("ACT", 12, 6)] },
    RetiredPart { tipo: 10112, name: "GRAFCET Conector Bifurcação Y", short_label: "Enlace Y", bounds: (0, 0, 60, 30), pins: &[("1", 6, 0), ("2", 0, 6), ("3", 12, 6)] },
    RetiredPart { tipo: 10200, name: "Tabela de Entradas PC_SIMU (I)", short_label: "IN PC_SIMU", bounds: (0, 0, 120, 90), pins: &[] },
    RetiredPart { tipo: 10201, name: "Tabela de Saídas PC_SIMU (Q)", short_label: "OUT PC_SIMU", bounds: (0, 0, 120, 90), pins: &[] },
    RetiredPart { tipo: 10202, name: "CLP Siemens LOGO! 8 (24RCE)", short_label: "LOGO! 8", bounds: (0, 0, 276, 150), pins: &[("P1", 0, 0), ("P2", 6, 0), ("I1", 12, 0), ("I2", 18, 0), ("I3", 24, 0), ("I4", 30, 0), ("I5", 36, 0), ("I6", 42, 0), ("I7", 48, 0), ("I8", 54, 0), ("Q1.1", 0, 30), ("Q1.2", 6, 30), ("Q2.1", 12, 30), ("Q2.2", 18, 30), ("Q3.1", 24, 30), ("Q3.2", 30, 30), ("Q4.1", 36, 30), ("Q4.2", 42, 30)] },
    RetiredPart { tipo: 10214, name: "Módulo Expansão LOGO! DM8 (4DI/4DO)", short_label: "LOGO! DM8", bounds: (0, 0, 216, 120), pins: &[("L+", 0, 0), ("M", 6, 0), ("I9", 12, 0), ("I10", 18, 0), ("I11", 24, 0), ("I12", 30, 0), ("Q5.1", 0, 24), ("Q5.2", 6, 24), ("Q6.1", 12, 24), ("Q6.2", 18, 24), ("Q7.1", 24, 24), ("Q7.2", 30, 24), ("Q8.1", 36, 24), ("Q8.2", 42, 24)] },
    RetiredPart { tipo: 10203, name: "CLP Siemens S7-1200 CPU 1214C (14DI/10DO)", short_label: "S7-1200", bounds: (0, 0, 246, 150), pins: &[("L+", 0, 0), ("M", 3, 0), ("1M", 6, 0), ("I0.0", 9, 0), ("I0.1", 12, 0), ("I0.2", 15, 0), ("I0.3", 18, 0), ("I0.4", 21, 0), ("I0.5", 24, 0), ("I0.6", 27, 0), ("I0.7", 30, 0), ("I1.0", 33, 0), ("I1.1", 36, 0), ("I1.2", 39, 0), ("I1.3", 42, 0), ("I1.4", 45, 0), ("I1.5", 48, 0), ("3L+", 0, 30), ("3M", 3, 30), ("Q0.0", 6, 30), ("Q0.1", 9, 30), ("Q0.2", 12, 30), ("Q0.3", 15, 30), ("Q0.4", 18, 30), ("Q0.5", 21, 30), ("Q0.6", 24, 30), ("Q0.7", 27, 30), ("Q1.0", 30, 30), ("Q1.1", 33, 30)] },
    RetiredPart { tipo: 10215, name: "Módulo S7-1200 SM 1223 (8DI/8DO)", short_label: "SM 1223", bounds: (0, 0, 144, 120), pins: &[("L+", 0, 0), ("M", 3, 0), ("I2.0", 6, 0), ("I2.1", 9, 0), ("I2.2", 12, 0), ("I2.3", 15, 0), ("I2.4", 18, 0), ("I2.5", 21, 0), ("I2.6", 24, 0), ("I2.7", 27, 0), ("3L+", 0, 24), ("3M", 3, 24), ("Q2.0", 6, 24), ("Q2.1", 9, 24), ("Q2.2", 12, 24), ("Q2.3", 15, 24), ("Q2.4", 18, 24), ("Q2.5", 21, 24), ("Q2.6", 24, 24), ("Q2.7", 27, 24)] },
    RetiredPart { tipo: 10204, name: "Módulo Entrada Digital PLC (8DI)", short_label: "PLC 8DI", bounds: (0, 0, 144, 90), pins: &[("L+", 0, 0), ("M", 3, 0), ("I0.0", 6, 0), ("I0.1", 9, 0), ("I0.2", 12, 0), ("I0.3", 15, 0), ("I0.4", 18, 0), ("I0.5", 21, 0), ("I0.6", 24, 0), ("I0.7", 27, 0)] },
    RetiredPart { tipo: 10205, name: "Módulo Saída Digital PLC (8DO)", short_label: "PLC 8DO", bounds: (0, 0, 144, 90), pins: &[("3L+", 0, 18), ("3M", 3, 18), ("Q0.0", 6, 18), ("Q0.1", 9, 18), ("Q0.2", 12, 18), ("Q0.3", 15, 18), ("Q0.4", 18, 18), ("Q0.5", 21, 18), ("Q0.6", 24, 18), ("Q0.7", 27, 18)] },
    RetiredPart { tipo: 10206, name: "CPU PLC Digital", short_label: "PLC CPU", bounds: (0, 0, 90, 90), pins: &[("L+", 0, 0), ("M", 6, 0), ("PE", 12, 0)] },
    RetiredPart { tipo: 10207, name: "Fonte Alimentação PLC 24VCC", short_label: "Fonte PLC", bounds: (0, 0, 90, 90), pins: &[("L", 0, 0), ("N", 6, 0), ("PE", 12, 0), ("+24V", 0, 18), ("0V", 6, 18)] },
    RetiredPart { tipo: 10208, name: "Módulo I/O Digital Misto PLC (4DI/4DO)", short_label: "PLC 4DI/4DO", bounds: (0, 0, 96, 90), pins: &[("L+", 0, 0), ("M", 3, 0), ("I0.0", 6, 0), ("I0.1", 9, 0), ("I0.2", 12, 0), ("I0.3", 15, 0), ("Q0.0", 6, 18), ("Q0.1", 9, 18), ("Q0.2", 12, 18), ("Q0.3", 15, 18)] },
    RetiredPart { tipo: 10209, name: "CLP Siemens S7-1500 CPU", short_label: "S7-1500 CPU", bounds: (0, 0, 108, 120), pins: &[("L+", 0, 0), ("M", 6, 0), ("PE", 12, 0)] },
    RetiredPart { tipo: 10210, name: "Módulo Siemens S7-1500 (8DI/8DO)", short_label: "S7-1500 I/O", bounds: (0, 0, 144, 120), pins: &[("L+", 0, 0), ("M", 3, 0), ("I0.0", 6, 0), ("I0.1", 9, 0), ("I0.2", 12, 0), ("I0.3", 15, 0), ("I0.4", 18, 0), ("I0.5", 21, 0), ("I0.6", 24, 0), ("I0.7", 27, 0), ("3L+", 0, 24), ("3M", 3, 24), ("Q0.0", 6, 24), ("Q0.1", 9, 24), ("Q0.2", 12, 24), ("Q0.3", 15, 24), ("Q0.4", 18, 24), ("Q0.5", 21, 24), ("Q0.6", 24, 24), ("Q0.7", 27, 24)] },
    RetiredPart { tipo: 10211, name: "Estação Remota Siemens ET-200", short_label: "ET-200 IM", bounds: (0, 0, 96, 120), pins: &[("L+", 0, 0), ("M", 6, 0), ("PE", 12, 0)] },
    RetiredPart { tipo: 10212, name: "Módulo Siemens ET-200 8DI", short_label: "ET-200 8DI", bounds: (0, 0, 144, 90), pins: &[("L+", 0, 0), ("M", 3, 0), ("I0.0", 6, 0), ("I0.1", 9, 0), ("I0.2", 12, 0), ("I0.3", 15, 0), ("I0.4", 18, 0), ("I0.5", 21, 0), ("I0.6", 24, 0), ("I0.7", 27, 0)] },
    RetiredPart { tipo: 10213, name: "Módulo Siemens ET-200 8DO", short_label: "ET-200 8DO", bounds: (0, 0, 144, 90), pins: &[("3L+", 0, 18), ("3M", 3, 18), ("Q0.0", 6, 18), ("Q0.1", 9, 18), ("Q0.2", 12, 18), ("Q0.3", 15, 18), ("Q0.4", 18, 18), ("Q0.5", 21, 18), ("Q0.6", 24, 18), ("Q0.7", 27, 18)] },
    RetiredPart { tipo: 10220, name: "Placa Microcontroladora Arduino UNO", short_label: "Arduino UNO", bounds: (0, 0, 216, 120), pins: &[("D0", 0, 0), ("D1", 3, 0), ("D2", 6, 0), ("D3", 9, 0), ("D4", 12, 0), ("D5", 15, 0), ("D6", 18, 0), ("D7", 21, 0), ("D8", 24, 0), ("D9", 27, 0), ("D10", 30, 0), ("D11", 33, 0), ("D12", 36, 0), ("D13", 39, 0), ("GND", 42, 0), ("VIN", 0, 24), ("5V", 3, 24), ("3V3", 6, 24), ("GND", 9, 24), ("RST", 12, 24), ("A0", 15, 24), ("A1", 18, 24), ("A2", 21, 24), ("A3", 24, 24), ("A4", 27, 24), ("A5", 30, 24)] },
];
