//! Renderizador dos SYMs textuais do `.ct` (blocos `BEGINSYM`/`SYM`) para SVG —
//! o desenho por estado de cada objeto da página.
//!
//! Vínculo objeto->símbolo (validado nos 4 corpus + RE):
//!
//! ```text
//! propriedade `dxf_prim_list V <n>` do objeto -> bloco `SYM <n>` (base)
//! variantes `dxf_prim_list2..5 V <m>` = símbolo do estado 2..5
//!   RE: 0x531b80 @0x53c871 usa dxf_prim_list2..5 p/ a classe 0x44 conforme o
//!   valor 1..4; cilindro 0x5d usa 2/3 conforme o curso.
//!   TP101: O12 CylDGPPAB tem base `SYM 1` + estado2 `SYM 2` VAZIO (o curso
//!   avançado não acrescenta desenho); O90 TimerClosedP idem (`SYM 6`/`7`).
//! ```
//!
//! Frame: coords do SYM são RELATIVAS AO CANTO SUPERIOR ESQUERDO do bbox do
//! objeto (`bbox = [x1, y1, x2, y2]`), y+ para baixo, unidade 1/10240 de grade.
//! Confirmado por dimensões exatas: NotD1 O0 bbox 49152x36864 = extensão exata
//! do SYM 0 de d_23.
//!
//! Gramática das primitivas (inventário dos corpus):
//!
//! ```text
//! 1 x1 y1 x2 y2                    linha
//! 2 x1 y1 x2 y2 f g h              linha grossa (h=3 -> caneta 3x = 768)
//! 3 x y d cor esp                  círculo centro (x,y) DIÂMETRO d, cor RGB;
//!                                  esp != 0 = preenchido
//! 5 x1 y1 x2 y2 x3 y3 x4 y4 f      POLILINHA aberta de 4 pontos (decidido
//!                                  visualmente — a hipótese bézier gerava
//!                                  ganchos curvos nas setas de fluxo); uso
//!                                  da flag f além disso desconhecido (f=0)
//! 7 x y size f1 f2 f3 f4 <texto>   texto em (x,y); altura ~ size x 512
//!                                  unidades; f1 != 0 = negrito ("RS")
//! ```
//!
//! Partes móveis (pistão/haste, alavanca do SwitchD) NÃO estão no SYM — o exe
//! as desenha por estado proceduralmente.
//!
//! Especificação de referência: `analise/scripts/parse_sym.py` (galeria
//! `decifrados/syms_svg/index.html` validada visualmente — digitais d_23
//! perfeitos: NOT "1", AND "&" com nó de junção, RS bold, ">1").
//! Fixtures: corpus `tests/fixtures/*.ct.corpo.txt` + SVGs dourados gerados
//! pelo Python (paridade byte a byte).

use std::collections::BTreeMap;

use crate::pic::{fmt, svg_frame};
use crate::{Objeto, Pagina, Primitiva, Simbolo};

/// Caneta padrão em unidades (`PEN` do parse_sym.py); o frame tracejado usa
/// `512 512` (2x a caneta).
const PEN: f64 = 256.0;

/// Escapa `&`, `<` e `>` no texto (ordem do Python: `&` primeiro).
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Inteiro no início do valor — espelho do regex `(-?\d+)` do Python: sinal
/// opcional seguido de dígitos, ancorado no começo (`"12 34"` -> `12`,
/// `"(1 2)"` -> nada).
fn prefixo_int(s: &str) -> Option<i64> {
    let (neg, resto) = match s.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, s),
    };
    let fim = resto
        .bytes()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(resto.len());
    if fim == 0 {
        return None;
    }
    resto[..fim]
        .parse::<i64>()
        .ok()
        .map(|v| if neg { -v } else { v })
}

/// Pares `nome -> inteiro` das propriedades ` S <nome> V <int>` do objeto — os
/// "refs" do parse_sym.py (regex `^ S (\w+) V (-?\d+)`; a última ocorrência
/// vence). Propriedades `F <ctx>` (contexto) ficam de fora, como no regex.
pub fn refs_do_objeto(obj: &Objeto) -> BTreeMap<String, i64> {
    let mut refs = BTreeMap::new();
    for p in &obj.props {
        if p.contexto.is_none() && p.tipo == 'V' {
            if let Some(n) = prefixo_int(&p.valor) {
                refs.insert(p.nome.clone(), n);
            }
        }
    }
    refs
}

/// Símbolos do objeto na ordem base + estados 2..5: `[(variante, nº, &Simbolo)]`
/// (espelho de `syms_do_obj` do parse_sym.py).
///
/// Só entram nºs presentes em `pagina.syms` — nº negativo é pulado (as chaves
/// do Rust são `u32`; nos corpus todos os SYM são não-negativos).
pub fn syms_do_objeto<'a>(
    obj: &Objeto,
    syms: &'a BTreeMap<u32, Simbolo>,
) -> Vec<(String, u32, &'a Simbolo)> {
    let refs = refs_do_objeto(obj);
    let mut saida = Vec::new();
    let tenta = |variante: String, chave: &str, saida: &mut Vec<(String, u32, &'a Simbolo)>| {
        if let Some(&n) = refs.get(chave) {
            if let Ok(n) = u32::try_from(n) {
                if let Some(s) = syms.get(&n) {
                    saida.push((variante, n, s));
                }
            }
        }
    };
    tenta("base".into(), "dxf_prim_list", &mut saida);
    for k in 2..=5 {
        tenta(
            format!("estado{k}"),
            &format!("dxf_prim_list{k}"),
            &mut saida,
        );
    }
    saida
}

/// Uma primitiva no frame local (`tx`,`ty` = origem do bbox) — paridade byte a
/// byte com `prim_svg` do parse_sym.py.
///
/// Primitivas de tipo desconhecido ou com menos campos que o necessário saem
/// vazias (idem Python, cujos `elif` também não casam).
pub fn prim_svg(tx: f64, ty: f64, prim: &Primitiva) -> String {
    let n = |i: usize| prim.nums[i] as f64;
    let partes: Vec<String> = match prim.tipo {
        1 if prim.nums.len() >= 4 => vec![format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\"/>",
            fmt(tx + n(0)),
            fmt(ty + n(1)),
            fmt(tx + n(2)),
            fmt(ty + n(3))
        )],
        2 if prim.nums.len() >= 4 => vec![format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke-width=\"{}\"/>",
            fmt(tx + n(0)),
            fmt(ty + n(1)),
            fmt(tx + n(2)),
            fmt(ty + n(3)),
            fmt(PEN * 3.0) // h=3 -> caneta 3x
        )],
        3 if prim.nums.len() >= 5 => {
            let (x, y, d, cor, esp) = (n(0), n(1), n(2), prim.nums[3], prim.nums[4]);
            let preenchido = if esp != 0 {
                format!("fill=\"#{cor:06x}\"")
            } else {
                "fill=\"none\"".to_string()
            };
            vec![format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"{}\" stroke=\"#{cor:06x}\" {preenchido}/>",
                fmt(tx + x),
                fmt(ty + y),
                fmt(d / 2.0)
            )]
        }
        5 if prim.nums.len() >= 8 => vec![format!(
            "<path d=\"M {} {} L {} {} L {} {} L {} {}\"/>",
            fmt(tx + n(0)),
            fmt(ty + n(1)),
            fmt(tx + n(2)),
            fmt(ty + n(3)),
            fmt(tx + n(4)),
            fmt(ty + n(5)),
            fmt(tx + n(6)),
            fmt(ty + n(7))
        )],
        7 if prim.nums.len() >= 7 => {
            let h = n(2) * 512.0; // altura da fonte em unidades
            let peso = if prim.nums[3] != 0 {
                "font-weight=\"bold\""
            } else {
                "" // como no Python: campo vazio deixa DOIS espaços no SVG
            };
            vec![format!(
                "<text x=\"{}\" y=\"{}\" font-size=\"{}\" {} fill=\"#000\" \
                 text-anchor=\"middle\" dominant-baseline=\"central\">{}</text>",
                fmt(tx + n(0)),
                fmt(ty + n(1)),
                fmt(h),
                peso,
                esc(&prim.texto)
            )]
        }
        _ => Vec::new(),
    };
    partes.join("\n")
}

/// SVG de um objeto com um dos seus símbolos: prims no canto superior esquerdo
/// do bbox e, com `mostrar_frame`, o retângulo tracejado do bbox (como nos
/// dourados por objeto do parse_sym.py).
pub fn svg_objeto(obj: &Objeto, simbolo: &Simbolo, mostrar_frame: bool) -> String {
    let (w, h) = (
        (obj.bbox[2] - obj.bbox[0]) as f64,
        (obj.bbox[3] - obj.bbox[1]) as f64,
    );
    let mut partes = Vec::new();
    if mostrar_frame {
        partes.push(format!(
            "<rect x=\"0\" y=\"0\" width=\"{}\" height=\"{}\" stroke=\"#ccc\" \
             stroke-width=\"{}\" stroke-dasharray=\"512 512\"/>",
            fmt(w),
            fmt(h),
            fmt(PEN)
        ));
    }
    for p in &simbolo.primitivas {
        partes.push(prim_svg(0.0, 0.0, p));
    }
    svg_frame(w, h, PEN, &partes.join("\n"))
}

/// SVG do circuito inteiro: só o símbolo base de cada objeto, no frame do
/// circuito; objetos sem símbolo ganham o bbox tracejado vermelho.
///
/// Paridade ESTRUTURAL com o `circuito.svg` do parse_sym.py: dimensões e
/// composição batem, mas a ordem de pintura difere — o Python pinta na ordem
/// do arquivo, aqui a iteração é por `id` crescente (`BTreeMap`).
pub fn svg_circuito(pagina: &Pagina) -> String {
    let mut x0 = i64::MAX;
    let mut y0 = i64::MAX;
    let mut x1 = i64::MIN;
    let mut y1 = i64::MIN;
    for o in pagina.objetos.values() {
        x0 = x0.min(o.bbox[0]);
        y0 = y0.min(o.bbox[1]);
        x1 = x1.max(o.bbox[2]);
        y1 = y1.max(o.bbox[3]);
    }
    let mut partes = Vec::new();
    for o in pagina.objetos.values() {
        let lista = syms_do_objeto(o, &pagina.syms);
        let (tx, ty) = ((o.bbox[0] - x0) as f64, (o.bbox[1] - y0) as f64);
        match lista.first() {
            Some((_, _, s)) => {
                for p in &s.primitivas {
                    partes.push(prim_svg(tx, ty, p));
                }
            }
            None => partes.push(format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" stroke=\"#c33\" \
                 stroke-width=\"{}\" stroke-dasharray=\"512 512\"/>",
                fmt(tx),
                fmt(ty),
                fmt((o.bbox[2] - o.bbox[0]) as f64),
                fmt((o.bbox[3] - o.bbox[1]) as f64),
                fmt(PEN)
            )),
        }
    }
    if x0 > x1 || y0 > y1 {
        return svg_frame(0.0, 0.0, PEN, "");
    }
    svg_frame((x1 - x0) as f64, (y1 - y0) as f64, PEN, &partes.join("\n"))
}
