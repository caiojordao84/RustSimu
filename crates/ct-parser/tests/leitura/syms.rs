//! Testes do renderizador SYM: associação objeto->símbolo (`dxf_prim_list*`)
//! e paridade byte a byte com os SVGs dourados do `parse_sym.py`.

use ct_parser::{sym, Pagina};

const D_23: &[u8] = include_bytes!("../fixtures/d_23.ct.corpo.txt");
const DIGI001: &[u8] = include_bytes!("../fixtures/digi001.ct.corpo.txt");
const RE1: &[u8] = include_bytes!("../fixtures/re1.ct.corpo.txt");
const TP101: &[u8] = include_bytes!("../fixtures/TP101_17.ct.corpo.txt");

fn parse(corpo: &[u8]) -> Pagina {
    Pagina::parse(corpo).expect("corpus deve decodificar")
}

/// Refs do objeto: só props ` S <nome> V <int>` (sem contexto `F`), última
/// vence — valores conferidos com o `refs` impresso pelo `parse_sym.py`.
#[test]
fn refs_do_objeto_batem() {
    let pag = parse(TP101);
    // O0 WV_5 tem 77 props, mas apenas UMA ` S <nome> V <int>`: o ref do desenho.
    let refs = sym::refs_do_objeto(pag.objetos.get(&0).expect("O0"));
    assert_eq!(refs.len(), 1);
    assert_eq!(refs.get("dxf_prim_list"), Some(&0));
    // O12 CylDGPPAB: base + variante de estado 2.
    let refs = sym::refs_do_objeto(pag.objetos.get(&12).expect("O12"));
    assert_eq!(refs.get("dxf_prim_list"), Some(&1));
    assert_eq!(refs.get("dxf_prim_list2"), Some(&2));
    // O90 TimerClosedP: base + estado 2.
    let refs = sym::refs_do_objeto(pag.objetos.get(&90).expect("O90"));
    assert_eq!(refs.get("dxf_prim_list"), Some(&6));
    assert_eq!(refs.get("dxf_prim_list2"), Some(&7));
}

/// Associação base + estados: O12 -> `SYM 1`/`SYM 2` (estado VAZIO — o exe
/// desenha o curso do cilindro proceduralmente), O90 -> `SYM 6`/`SYM 7`;
/// objetos sem refs ou sem o bloco referenciado ficam sem símbolo.
#[test]
fn associacao_base_e_estados() {
    let pag = parse(TP101);
    let variante = |l: Vec<(String, u32, &ct_parser::Simbolo)>| -> Vec<(String, u32)> {
        l.into_iter().map(|(v, n, _)| (v, n)).collect()
    };
    assert_eq!(
        variante(sym::syms_do_objeto(
            pag.objetos.get(&12).expect("O12"),
            &pag.syms
        )),
        [("base".to_string(), 1), ("estado2".to_string(), 2)]
    );
    assert_eq!(
        variante(sym::syms_do_objeto(
            pag.objetos.get(&90).expect("O90"),
            &pag.syms
        )),
        [("base".to_string(), 6), ("estado2".to_string(), 7)]
    );
    // O estado 2 do cilindro NÃO acrescenta desenho (SYM 2 sem primitivas).
    assert!(pag.syms.get(&2).expect("SYM 2").primitivas.is_empty());

    // digi001: O1 DConnection não tem refs -> sem símbolo.
    let pag = parse(DIGI001);
    assert!(sym::syms_do_objeto(pag.objetos.get(&1).expect("O1"), &pag.syms).is_empty());

    // re1: nenhum bloco SYM no arquivo -> nenhum objeto com símbolo.
    let pag = parse(RE1);
    for o in pag.objetos.values() {
        assert!(sym::syms_do_objeto(o, &pag.syms).is_empty(), "O{}", o.id);
    }
}

/// Paridade byte a byte com os SVGs dourados do `parse_sym.py`, cobrindo todos
/// os tipos de primitiva (1 linha, 2 grossa, 3 círculo, 5 polilinha, 7 texto),
/// o escape `&`, o negrito do "RS" e o SYM vazio (só o frame).
#[test]
fn svg_dourados() {
    type Caso<'a> = (&'a [u8], u32, u32, &'a str);
    let casos: &[Caso] = &[
        // prim 1 + texto simples
        (
            DIGI001,
            0,
            0,
            include_str!("../fixtures/golden/digi001_O0_SourceTrueD_sym0.svg"),
        ),
        // prim 1 + 3 (círculo do nó) + texto
        (
            D_23,
            0,
            0,
            include_str!("../fixtures/golden/d_23_O0_NotD1_sym0.svg"),
        ),
        // texto com escape "&" (operador AND)
        (
            D_23,
            3,
            1,
            include_str!("../fixtures/golden/d_23_O3_AndD1_sym1.svg"),
        ),
        // texto em negrito (f1=1 no "RS")
        (
            D_23,
            11,
            3,
            include_str!("../fixtures/golden/d_23_O11_SelfMaintainingRelayD1_sym3.svg"),
        ),
        // prim 5 (polilinha das setas de fluxo)
        (
            TP101,
            0,
            0,
            include_str!("../fixtures/golden/TP101_17_O0_WV_5_sym0.svg"),
        ),
        // prim 2 (grossa) + 5 + 7
        (
            TP101,
            90,
            6,
            include_str!("../fixtures/golden/TP101_17_O90_TimerClosedP_sym6.svg"),
        ),
        // cilindro: base + estado 2 VAZIO (só o frame do bbox)
        (
            TP101,
            12,
            1,
            include_str!("../fixtures/golden/TP101_17_O12_CylDGPPAB_sym1.svg"),
        ),
        (
            TP101,
            12,
            2,
            include_str!("../fixtures/golden/TP101_17_O12_CylDGPPAB_sym2.svg"),
        ),
    ];
    for &(corpo, id, nsym, dourado) in casos {
        let pag = parse(corpo);
        let obj = pag
            .objetos
            .get(&id)
            .unwrap_or_else(|| panic!("O{id} deve existir"));
        let sim = pag
            .syms
            .get(&nsym)
            .unwrap_or_else(|| panic!("SYM {nsym} deve existir"));
        assert_eq!(
            sym::svg_objeto(obj, sim, true),
            dourado.replace("\r\n", "\n"),
            "O{id} sym{nsym} diverge do Python"
        );
    }
}

/// Circuito completo: paridade ESTRUTURAL com os `circuito.svg` do Python
/// (dimensões do frame + composição por elemento, que não dependem da ordem —
/// o Python pinta na ordem do arquivo, aqui é por `id` crescente).
///
/// Para o TP101 o nº de bboxes vermelhos difere do Python (88): o lib, como o
/// `parse_ct.py`, não enxerga o objeto O61 `152841` (nome PIC numérico, rejeitado
/// por `eh_nome_simb`); o regex frouxo do `parse_sym.py` o captura. Ele não tem
/// refs nem primitivas — só acrescentaria um rect.
#[test]
fn circuito_estrutural() {
    // (nome, corpus, viewBox W/H, px W/H, nº de objetos sem símbolo,
    //  [<line, <circle, <path, <text]) — contagens dos dourados do Python.
    type Caso<'a> = (
        &'a str,
        &'a [u8],
        &'a str,
        &'a str,
        &'a str,
        &'a str,
        usize,
        [usize; 4],
    );
    let casos: [Caso; 4] = [
        (
            "d_23",
            D_23,
            "679936",
            "587992",
            "3187.2",
            "2756.2",
            90,
            [173, 1, 0, 13],
        ),
        (
            "digi001",
            DIGI001,
            "41984",
            "36864",
            "196.8",
            "172.8",
            1,
            [5, 0, 0, 1],
        ),
        (
            "re1",
            RE1,
            "42623",
            "40960",
            "199.8",
            "192",
            5,
            [0, 0, 0, 0],
        ),
        (
            "TP101_17",
            TP101,
            "660040",
            "519619",
            "3093.9",
            "2435.7",
            88,
            [155, 0, 27, 1],
        ),
    ];
    for (nome, corpo, larg, alt, px_l, px_a, sem_sym, elems) in casos {
        let svg = sym::svg_circuito(&parse(corpo));
        assert!(svg.starts_with("<svg "), "{nome}");
        assert_eq!(svg.matches("stroke=\"#c33\"").count(), sem_sym, "{nome}");
        let contagem = [
            svg.matches("<line").count(),
            svg.matches("<circle").count(),
            svg.matches("<path").count(),
            svg.matches("<text").count(),
        ];
        assert_eq!(contagem, elems, "{nome}");
        // 48 px por grade (escala do RustSimu), idem pic::svg_frame.
        assert_eq!(
            svg.matches(&format!(
                "viewBox=\"0 0 {larg} {alt}\" width=\"{px_l}\" height=\"{px_a}\""
            ))
            .count(),
            1,
            "{nome}"
        );
    }
}
