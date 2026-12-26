//! O circuito com que o programa abre pela primeira vez.

use crate::model::{SchematicDocument, SchematicItem};
use crate::symbols::find_symbol;

/// Uma folha a encher, com os números das peças por ordem.
struct Sheet {
    doc: SchematicDocument,
    next_id: i32,
}

impl Sheet {
    fn new_id(&mut self) -> i32 {
        self.next_id += 1;
        self.next_id - 1
    }

    fn part(&mut self, tag: &str, tipo: i32, (x, y): (i32, i32), orientation: i32) {
        if let Some(sym) = find_symbol(tipo) {
            let mut item = sym.instantiate(self.new_id(), x, y, orientation);
            item.tag = tag.to_string();
            self.doc.items.push(item);
        }
    }

    fn wire(&mut self, tipo: i32, [x1, y1, x2, y2]: [i32; 4]) {
        let wire = SchematicItem::new_wire(self.new_id(), tipo, x1, y1, x2, y2);
        self.doc.items.push(wire);
    }

    fn junction(&mut self, x: i32, y: i32) {
        let junction = SchematicItem::new_junction(self.new_id(), x, y);
        self.doc.items.push(junction);
    }
}

/// Constrói um circuito completo de **Partida Direta de Motor Trifásico com Selo e Sinalização**
/// (Circuito de Potência à esquerda + Circuito de Comando à direita) nas coordenadas nativas `.cad` (1 passo = 3).
pub fn build_dol_starter_preset() -> SchematicDocument {
    let mut sheet = Sheet {
        doc: SchematicDocument::default(),
        next_id: 1,
    };
    add_power(&mut sheet);
    add_control(&mut sheet);
    sheet.doc
}

/// O circuito de potência: alimentação, guardamotor, contator, relé térmico e motor (X = 24..42).
fn add_power(sheet: &mut Sheet) {
    sheet.part("-X1", 3005, (24, 18), 0);
    sheet.part("-Q1", 6003, (24, 33), 0);
    sheet.part("-KM1", 2001, (24, 51), 0);
    sheet.part("-F1", 6007, (24, 69), 0);
    sheet.part("-M1", 1000, (24, 87), 0);
    // As três fases, de peça em peça, e a terra direita ao motor.
    for x in [24, 30, 36] {
        for (from, to) in [(18, 33), (45, 51), (63, 69), (81, 87)] {
            sheet.wire(4000, [x, from, x, to]);
        }
    }
    sheet.wire(4010, [42, 18, 42, 87]);
}

/// O circuito de comando: fusível, térmico, desliga e liga com o selo ao lado, a bobina e o
/// sinaleiro em paralelo (X = 72..96).
fn add_control(sheet: &mut Sheet) {
    sheet.part("-X2", 3000, (72, 12), 0);
    sheet.part("-F2", 5000, (72, 15), 0);
    sheet.part("-F1", 8017, (72, 30), 0);
    sheet.part("-S0", 8001, (72, 45), 0);
    sheet.part("-S1", 8000, (72, 60), 0);
    sheet.part("-KM1", 7000, (84, 60), 0);
    sheet.part("-KM1", 9000, (72, 78), 0);
    sheet.part("-H1", 9008, (96, 78), 0);
    sheet.part("-X3", 3001, (72, 96), 2);

    sheet.wire(4000, [72, 12, 72, 15]);
    sheet.wire(4000, [72, 27, 72, 30]);
    sheet.wire(4000, [72, 42, 72, 45]);
    sheet.wire(4000, [72, 57, 72, 60]);
    // Paralelo de selo superior (72, 57) -> (84, 57) -> (84, 60)
    sheet.wire(4000, [72, 57, 84, 57]);
    sheet.wire(4000, [84, 57, 84, 60]);
    sheet.junction(72, 57);
    // Paralelo de selo inferior (84, 72) -> (84, 75) -> (72, 75)
    sheet.wire(4000, [72, 72, 72, 78]);
    sheet.wire(4000, [84, 72, 84, 75]);
    sheet.wire(4000, [72, 75, 96, 75]);
    sheet.wire(4000, [96, 75, 96, 78]);
    sheet.junction(72, 75);
    sheet.junction(84, 75);
    // Retorno Neutro (A2 de KM1 e X2 de H1 até N em 72, 96)
    sheet.wire(4009, [72, 90, 72, 96]);
    sheet.wire(4009, [96, 90, 96, 93]);
    sheet.wire(4009, [72, 93, 96, 93]);
    sheet.junction(72, 93);
}
