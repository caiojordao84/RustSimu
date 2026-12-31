//! O desenho da régua: a escala, as marcas com o nome do sensor e onde está o cilindro.

use std::borrow::Cow;
use std::fmt::Write as _;

use super::{curso_mm, e_regua, marcas, Marca, REGUA};
use crate::base::scene::CHAR_WIDTH;
use crate::model::SchematicItem;

/// Onde a escala começa e quanto mede, em px a contar da âncora: o caminho do êmbolo no desenho.
const INICIO: f64 = 20.0;
const CURSO: f64 = 80.0;
const LINHA: f64 = 6.0;
/// O tamanho das letras.
const NOME: f64 = 14.0;
const PONTA: f64 = 11.0;

/// O que separa a peça das marcas dela na chave do desenho, e as partes umas das outras. São
/// caracteres que não se escrevem num nome.
const CHAVE: &str = "#regua=";
const PARTE: char = '\u{1f}';

/// O desenho desta régua, com a simulação parada. As outras peças ficam com a classe.
pub fn desenho_da_folha<'a>(item: &SchematicItem, classe: &'a str) -> Cow<'a, str> {
    if !e_regua(item) {
        return Cow::Borrowed(classe);
    }
    let mut chave = format!("{REGUA}{CHAVE}{}", curso_mm(item));
    for m in marcas(item) {
        let _ = write!(
            chave,
            "{PARTE}{}{PARTE}{}{PARTE}{}",
            m.nome, m.de_mm, m.ate_mm
        );
    }
    Cow::Owned(chave)
}

/// O desenho com a simulação a correr. `estado` junta as marcas ligadas e a posição do cilindro:
/// ver [`crate::sim::fluids`].
pub(crate) fn a_mexer(desenho: &str, estado: u64) -> Option<String> {
    let resto = desenho.strip_prefix(REGUA)?.strip_prefix(CHAVE)?;
    Some(format!("{REGUA}{CHAVE}{estado}:{resto}"))
}

/// O SVG de uma chave de [`desenho_da_folha`] ou de [`a_mexer`], e se vale a pena guardá-lo.
pub(crate) fn svg_da_chave(chave: &str) -> Option<(String, bool)> {
    let resto = chave.strip_prefix(REGUA)?.strip_prefix(CHAVE)?;
    let mut partes = resto.split(PARTE);
    let primeira = partes.next()?;
    let (estado, curso) = match primeira.split_once(':') {
        Some((estado, curso)) => (Some(estado.parse::<u64>().ok()?), curso),
        None => (None, primeira),
    };
    let mut lidas = Vec::new();
    while let Some(nome) = partes.next() {
        lidas.push(Marca {
            nome: nome.into(),
            de_mm: partes.next()?.parse().ok()?,
            ate_mm: partes.next()?.parse().ok()?,
        });
    }
    let vivo = estado.map(super::separa);
    Some((svg(curso.parse().ok()?, &lidas, vivo), estado.is_none()))
}

/// Põe os nomes lado a lado: os que não cabem por cima da marca afastam-se dela.
fn espalha(meios: &[f64], larguras: &[f64]) -> Vec<f64> {
    let mut nomes = meios.to_vec();
    for _ in 0..60 {
        for k in 1..nomes.len() {
            let falta = (larguras[k - 1] + larguras[k]) / 2.0 - (nomes[k] - nomes[k - 1]);
            if falta > 0.0 {
                nomes[k - 1] -= falta / 2.0;
                nomes[k] += falta / 2.0;
            }
        }
    }
    nomes
}

/// `vivo`: que marcas estão ligadas (um bit por cada) e onde está o cilindro, em milésimos.
pub(super) fn svg(curso_mm: f64, marcas: &[Marca], vivo: Option<(u64, u64)>) -> String {
    let em = |mm: f64| INICIO + CURSO * (mm / curso_mm).clamp(0.0, 1.0);
    let largura =
        |texto: &str, letra: f64| texto.chars().count() as f64 * letra * f64::from(CHAR_WIDTH);
    let mut formas = String::new();
    let mut linha = |[x1, y1, x2, y2]: [f64; 4], traco: f64, extra: &str| {
        let _ = writeln!(
            formas,
            r#"    <line x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}" stroke-width="{traco}"{extra}/>"#
        );
    };
    linha([INICIO, LINHA, INICIO + CURSO, LINHA], 1.6, "");
    for k in 0..5 {
        let x = INICIO + CURSO / 4.0 * f64::from(k);
        let alto = if k % 4 == 0 { 5.0 } else { 3.0 };
        linha([x, LINHA - alto, x, LINHA], 1.0, "");
    }

    let mut ordem: Vec<usize> = (0..marcas.len()).collect();
    let meio = |k: usize| (em(marcas[k].de_mm) + em(marcas[k].ate_mm)) / 2.0;
    ordem.sort_by(|a, b| meio(*a).total_cmp(&meio(*b)));
    let meios: Vec<f64> = ordem.iter().map(|k| meio(*k)).collect();
    let larguras: Vec<f64> = (ordem.iter())
        .map(|k| largura(&marcas[*k].nome, NOME) + 5.0)
        .collect();
    let nomes = espalha(&meios, &larguras);
    let mut textos = String::new();
    let mut texto = |x: f64, y: f64, letra: f64, dito: &str, extra: &str| {
        let dito = crate::base::encoding::xml_escape(dito);
        let _ = writeln!(
            textos,
            r##"    <text x="{x:.2}" y="{y:.2}" font-size="{letra}" data-texto="exato" stroke="none" fill="#000"{extra}>{dito}</text>"##
        );
    };
    let mut barras = String::new();
    for ((k, x), (nome, larga)) in (ordem.iter().zip(&meios)).zip(nomes.iter().zip(&larguras)) {
        let marca = &marcas[*k];
        let ligada = vivo.is_some_and(|(ligadas, _)| ligadas >> k & 1 == 1);
        let extra = if ligada { r#" data-aviso="1""# } else { "" };
        let (de, ate) = (em(marca.de_mm), em(marca.ate_mm));
        if ate > de {
            let _ = writeln!(
                barras,
                r##"    <rect x="{de:.2}" y="{:.2}" width="{:.2}" height="5" stroke="none" fill="#000"{extra}/>"##,
                LINHA - 2.5,
                ate - de
            );
        }
        linha([*x, LINHA, *x, LINHA - 7.0], 1.6, extra);
        linha([*x, LINHA - 7.0, *nome, LINHA - 14.0], 1.6, extra);
        let inicio = nome - (larga - 5.0) / 2.0;
        texto(inicio, LINHA - 17.0, NOME, &marca.nome, extra);
    }
    let fim = curso_mm.to_string();
    texto(
        INICIO - 6.0 - largura("0", PONTA),
        LINHA + 4.0,
        PONTA,
        "0",
        "",
    );
    texto(INICIO + CURSO + 6.0, LINHA + 4.0, PONTA, &fim, "");
    if let Some((_, pos)) = vivo {
        let x = INICIO + CURSO * pos.min(1000) as f64 / 1000.0;
        let (alto, baixo) = (LINHA + 2.0, LINHA + 9.0);
        let _ = writeln!(
            barras,
            r##"    <polygon points="{x:.2},{alto} {:.2},{baixo} {:.2},{baixo}" stroke="none" fill="#2563eb" data-luz="1"/>"##,
            x - 4.0,
            x + 4.0
        );
    }

    let dos_nomes = nomes.iter().zip(&larguras);
    let esquerda = (dos_nomes.clone().map(|(x, l)| x - l / 2.0)).fold(4.0, f64::min);
    let direita = dos_nomes
        .map(|(x, l)| x + l / 2.0)
        .fold(INICIO + CURSO + 8.0 + largura(&fim, PONTA), f64::max);
    let topo = if marcas.is_empty() { -4.0 } else { -26.0 };
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" data-generator="rustsimu-simbolos" data-standard="48px" data-traco="1.6" viewBox="{esquerda:.2} {topo} {:.2} {:.2}">
  <g fill="none" stroke="#111827" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round">
{formas}{barras}{textos}  </g>
</svg>
"##,
        direita - esquerda,
        LINHA + 10.0 - topo
    )
}
