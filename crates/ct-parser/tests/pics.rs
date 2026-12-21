//! Testes do PIC.BIN: paridade com o `parse_pic.py` validado (binário real +
//! SVGs dourados byte a byte).

use ct_parser::pic::{parse_pic_bin, render_svg, Comando};

const PIC_BIN: &[u8] = include_bytes!("../../rustsimu-core/src/pneu/PIC.BIN");

fn registro(nome: &str) -> ct_parser::pic::Registro {
    let regs = parse_pic_bin(PIC_BIN).expect("PIC.BIN deve decodificar");
    regs.into_iter()
        .find(|r| r.nome == nome)
        .unwrap_or_else(|| panic!("{nome} deve existir no catálogo"))
}

/// Contagem global e histograma de opcodes (valores do Python sobre o arquivo real).
#[test]
fn catalogo_e_histograma() {
    let regs = parse_pic_bin(PIC_BIN).expect("PIC.BIN deve decodificar");
    assert_eq!(regs.len(), 347);
    let total: usize = regs.iter().map(|r| r.n as usize).sum();
    assert_eq!(total, 13385);
    // payload 441705 = 13385 x 33 exato (validado no parser)
    assert_eq!(PIC_BIN.len() - 2 - 347 * 36, 441705);

    let mut hist = [0usize; 256];
    for r in &regs {
        for c in &r.comandos {
            hist[c.op as usize] += 1;
        }
    }
    let esperado: [(u8, usize); 12] = [
        (1, 10640),
        (3, 152),
        (4, 105),
        (5, 189),
        (6, 884),
        (7, 198),
        (8, 174),
        (10, 317),
        (11, 209),
        (13, 56),
        (14, 12),
        (15, 449),
    ];
    for (op, n) in esperado {
        assert_eq!(hist[op as usize], n, "opcode {op}");
    }
    assert_eq!(hist[2], 0, "op 2 não ocorre");
}

/// Record âncora: manômetro 152841 — W/H/X0/Y0 conferidos byte a byte e o
/// círculo do dial (centro (0,-12288) raio 9216 => dial no topo, bico embaixo).
#[test]
fn manometro_152841() {
    let r = registro("152841.PIC");
    assert_eq!(r.n, 9);
    assert_eq!((r.w, r.h, r.x0, r.y0), (18432, 21504, 9216, 21504));
    let circ = r
        .comandos
        .iter()
        .find(|c| c.op == 3)
        .expect("dial deve ser um círculo op3");
    assert_eq!(
        circ,
        &Comando {
            op: 3,
            ps: [0, 0, 9216, 0, 0, -12288, 0, 0]
        }
    );
}

/// Paridade byte a byte com os SVGs dourados do `parse_pic.py`
/// (sem arcos — op4 — para não depender de cos/sin).
#[test]
fn svg_dourados() {
    for nome in ["152840.PIC", "152841.PIC", "PAL2A.PIC"] {
        let rec = registro(nome);
        let meu = render_svg(&rec, 256.0, true);
        let fixture = match nome {
            "152840.PIC" => include_str!("fixtures/golden/152840.svg"),
            "152841.PIC" => include_str!("fixtures/golden/152841.svg"),
            _ => include_str!("fixtures/golden/PAL2A.svg"),
        };
        assert_eq!(
            meu,
            fixture.replace("\r\n", "\n"),
            "SVG de {nome} diverge do Python"
        );
    }
}

/// Todos os 347 records renderizam sem pânico (cobertura de superfície).
#[test]
fn renderiza_tudo() {
    let regs = parse_pic_bin(PIC_BIN).expect("PIC.BIN deve decodificar");
    let n: usize = regs.iter().map(|r| render_svg(r, 256.0, false).len()).sum();
    assert!(n > 0);
}
