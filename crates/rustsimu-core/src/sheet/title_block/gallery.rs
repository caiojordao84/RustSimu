//! Os modelos de legenda do programa.

use crate::model::title_block::{Align, Cell, Template, Width};

/// Uma célula com rótulo: `at` é a linha e a coluna, `span` quantas ocupa.
fn cell(at: (usize, usize), span: (usize, usize), label: &str, text: &str) -> Cell {
    Cell {
        row: at.0,
        col: at.1,
        rows: span.0,
        cols: span.1,
        label: label.into(),
        text: text.into(),
        ..Default::default()
    }
}

fn bold(cell: Cell) -> Cell {
    Cell { bold: true, ..cell }
}

fn sized(size: i32, cell: Cell) -> Cell {
    Cell { size, ..cell }
}

/// O carimbo pequeno, no canto (103,5 × 19,8 mm).
pub(super) fn compact() -> Template {
    Template {
        name: "Compacta".into(),
        width: 1035,
        columns: vec![Width::Mm(405), Width::Mm(405), Width::Mm(225)],
        rows: vec![63, 63, 72],
        cells: vec![
            bold(cell((0, 0), (1, 1), "Entidade", "{entidade}")),
            bold(cell((0, 1), (1, 1), "Local e função", "{local} · {funcao}")),
            cell((0, 2), (1, 1), "Data", "{data}"),
            sized(
                26,
                bold(cell((1, 0), (1, 3), "Título", "{titulo} — {subtitulo}")),
            ),
            cell((2, 0), (1, 1), "Autor", "{autor}"),
            cell((2, 1), (1, 1), "Arquivo", "{arquivo}"),
            bold(cell((2, 2), (1, 1), "Folha", "{folha}")),
        ],
        logos: Vec::new(),
        ours: true,
    }
}

/// O carimbo completo, de um lado ao outro da folha (21,6 mm de altura).
pub(super) fn full() -> Template {
    Template {
        name: "Completa".into(),
        width: 0,
        columns: [220, 220, 150, 150, 140, 120].map(Width::Share).to_vec(),
        rows: vec![108, 108],
        cells: vec![
            bold(cell((0, 0), (1, 1), "Autor", "{autor}")),
            cell((0, 1), (1, 1), "Data", "{data}"),
            sized(28, bold(cell((0, 2), (1, 2), "Título", "{titulo}"))),
            bold(cell((0, 4), (1, 1), "Entidade", "{entidade}")),
            bold(cell((0, 5), (1, 1), "Folha", "{folha}")),
            bold(cell((1, 0), (1, 1), "Verificado por", "{verificado}")),
            cell((1, 1), (1, 1), "Data da verificação", "{data_verificacao}"),
            cell((1, 2), (1, 1), "Subtítulo", "{subtitulo}"),
            cell((1, 3), (1, 1), "Local e função", "{local} · {funcao}"),
            cell((1, 4), (1, 1), "Arquivo", "{arquivo}"),
            cell((1, 5), (1, 1), "Revisão", "{revisao}"),
        ],
        logos: Vec::new(),
        ours: true,
    }
}

/// Uma faixa baixa de três colunas, com o título ao meio.
fn strip() -> Template {
    Template {
        name: "Faixa simples".into(),
        columns: vec![Width::Share(220), Width::Rest(1000), Width::Share(220)],
        rows: vec![55, 55],
        cells: vec![
            Cell {
                beside: true,
                ..cell((0, 0), (1, 1), "Autor", "{autor}")
            },
            Cell {
                beside: true,
                ..cell((1, 0), (1, 1), "Data", "{data}")
            },
            Cell {
                align: Align::Center,
                size: 36,
                ..bold(cell((0, 1), (2, 1), "", "{titulo}"))
            },
            Cell {
                beside: true,
                ..cell((0, 2), (1, 1), "Arquivo", "{arquivo}")
            },
            Cell {
                beside: true,
                ..cell((1, 2), (1, 1), "Folha", "{folha}")
            },
        ],
        ours: true,
        ..Default::default()
    }
}

/// Um carimbo de canto com lugar para o logótipo e para três revisões, com as medidas da
/// ISO 7200 (180 mm de largura).
fn with_logo() -> Template {
    // Por extenso, para se encontrarem no catálogo das traduções.
    let revisions = [
        ("{Rev. 3}", "{Alteração 3}", "{Data 3}"),
        ("{Rev. 2}", "{Alteração 2}", "{Data 2}"),
        ("{Rev. 1}", "{Alteração 1}", "{Data 1}"),
    ];
    let head = |col: usize, text: &str| Cell {
        align: Align::Center,
        size: 18,
        ..cell((3, col), (1, 1), "", text)
    };
    let mut cells: Vec<Cell> = (revisions.iter().enumerate())
        .flat_map(|(row, (number, change, date))| {
            let centered = |col: usize, text: &str| Cell {
                align: Align::Center,
                ..cell((row, col), (1, 1), "", text)
            };
            [
                centered(0, number),
                cell((row, 1), (1, 1), "", change),
                centered(2, date),
            ]
        })
        .collect();
    cells.extend([
        head(0, "Rev."),
        head(1, "Alteração"),
        head(2, "Data"),
        bold(cell((0, 3), (4, 1), "", "")),
        bold(cell((0, 4), (2, 1), "Entidade", "{entidade}")),
        cell((2, 4), (2, 1), "Autor", "{autor}"),
        sized(32, bold(cell((0, 5), (2, 2), "Título", "{titulo}"))),
        cell((2, 5), (1, 2), "", "{subtitulo}"),
        Cell {
            beside: true,
            ..cell((3, 5), (1, 1), "Data", "{data}")
        },
        Cell {
            beside: true,
            ..bold(cell((3, 6), (1, 1), "Folha", "{folha}"))
        },
    ]);
    // A célula do logótipo fica vazia, unida, à espera dele.
    Template {
        name: "Com logotipo e revisões".into(),
        width: 1800,
        columns: [120, 310, 180, 250, 320, 320, 300].map(Width::Mm).to_vec(),
        rows: vec![55; 4],
        cells,
        logos: Vec::new(),
        ours: true,
    }
}

/// Os modelos prontos para começar um: os dois do programa e outros dois.
pub fn gallery() -> Vec<Template> {
    vec![compact(), full(), strip(), with_logo()]
}
