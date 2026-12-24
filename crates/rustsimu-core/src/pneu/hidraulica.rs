//! Peças hidráulicas simuláveis: classes, dados técnicos e símbolos ISO 1219.
//!
//! Ao contrário das classes FluidSIM, os símbolos são desenhados aqui. Os bornes caem sempre no
//! módulo da grelha (48 px = 6 unidades) e `pos ∈ [0, 1]` anima a peça, com `0` em repouso.
//! Os dados técnicos são escritos no campo "Valor" da peça (`10 l/min`, `50 bar`,
//! `40/25x200 30 bar`), para servirem também à lista de peças.

use crate::canonical::CanonicalKind;
use crate::dictionary::{CanonicalConcept, SimulationDomain};
use crate::model::{GRID_MODULE_UNITS, TERMINAL_RADIUS_PX_300DPI};
use crate::pneu::symbols::TerminalSimbolo;
use ct_parser::oleo::{Caudal, Centro43, DadosCilindro};

pub const RESERVATORIO: &str = "HTANQ";
pub const BOMBA: &str = "HBOMB";
pub const LIMITADORA: &str = "HLIMP";
pub const VALVULA_42_SOLENOIDE: &str = "HV42E";
pub const VALVULA_42_ALAVANCA: &str = "HV42M";
pub const VALVULA_43_FECHADO: &str = "HV43F";
pub const VALVULA_43_CIRCULACAO: &str = "HV43C";
pub const RETENCAO: &str = "HRETN";
pub const REGULADORA: &str = "HREGB";
pub const REGULADORA_RETENCAO: &str = "HREGU";
pub const CILINDRO_DUPLO: &str = "HCILD";
pub const CILINDRO_SIMPLES: &str = "HCILS";
pub const MOTOR: &str = "HMOTO";
pub const MANOMETRO: &str = "HMANO";
pub const PRESSOSTATO: &str = "HPRES";
pub const ACUMULADOR: &str = "HACUM";

/// Peça hidráulica tal como aparece na biblioteca.
pub struct PecaHidraulica {
    pub classe: &'static str,
    pub concept_id: &'static str,
    kind: CanonicalKind,
    pub tag: &'static str,
    bornes: &'static [&'static str],
    nome: &'static str,
    nome_en: &'static str,
    /// Dados técnicos com que a peça é inserida; vazio se não tiver nenhum.
    pub valor_inicial: &'static str,
}

#[allow(clippy::too_many_arguments)]
const fn peca(
    classe: &'static str,
    concept_id: &'static str,
    kind: CanonicalKind,
    tag: &'static str,
    bornes: &'static [&'static str],
    nome: &'static str,
    nome_en: &'static str,
    valor_inicial: &'static str,
) -> PecaHidraulica {
    PecaHidraulica {
        classe,
        concept_id,
        kind,
        tag,
        bornes,
        nome,
        nome_en,
        valor_inicial,
    }
}

const VIAS: &[&str] = &["A", "B", "P", "T"];

/// Conjunto hidráulico, pela ordem da biblioteca.
#[rustfmt::skip]
pub const PECAS: &[PecaHidraulica] = &[
    peca(RESERVATORIO, "hyd.sim.tank", CanonicalKind::PneumaticExhaust, "-T", &["T"], "Reservatório", "Reservoir", ""),
    peca(BOMBA, "hyd.sim.pump", CanonicalKind::PneumaticSource, "-P", &["P", "S"], "Bomba de caudal constante", "Fixed displacement pump", "10 l/min"),
    peca(LIMITADORA, "hyd.sim.valve.relief", CanonicalKind::DirectionalValve, "-V", &["P", "T"], "Limitadora de pressão", "Pressure relief valve", "50 bar"),
    peca(VALVULA_42_SOLENOIDE, "hyd.sim.valve.4_2.solenoid", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/2 solenoide, retorno por mola", "4/2 solenoid valve, spring return", ""),
    peca(VALVULA_42_ALAVANCA, "hyd.sim.valve.4_2.lever", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/2 de alavanca", "4/2 lever valve", ""),
    peca(VALVULA_43_FECHADO, "hyd.sim.valve.4_3.closed", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 solenoide, centro fechado", "4/3 solenoid valve, closed centre", ""),
    peca(VALVULA_43_CIRCULACAO, "hyd.sim.valve.4_3.tandem", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 solenoide, centro em circulação", "4/3 solenoid valve, tandem centre", ""),
    peca(RETENCAO, "hyd.sim.valve.check", CanonicalKind::DirectionalValve, "-V", &["2", "1"], "Válvula de retenção", "Check valve", ""),
    peca(REGULADORA, "hyd.sim.valve.flow", CanonicalKind::DirectionalValve, "-V", &["2", "1"], "Reguladora de caudal", "Flow control valve", "5 l/min"),
    peca(REGULADORA_RETENCAO, "hyd.sim.valve.flow_check", CanonicalKind::DirectionalValve, "-V", &["2", "1"], "Reguladora de caudal com retenção", "One-way flow control valve", "5 l/min"),
    peca(CILINDRO_DUPLO, "hyd.sim.cylinder.double", CanonicalKind::PneumaticCylinder, "-A", &["A", "B"], "Cilindro hidráulico de duplo efeito", "Double-acting hydraulic cylinder", "40/25x200 30 bar"),
    peca(CILINDRO_SIMPLES, "hyd.sim.cylinder.single", CanonicalKind::PneumaticCylinder, "-A", &["A"], "Cilindro hidráulico de simples efeito", "Single-acting hydraulic cylinder", "40/25x200 30 bar"),
    peca(MOTOR, "hyd.sim.motor", CanonicalKind::PneumaticCylinder, "-MH", &["A", "B"], "Motor hidráulico de dois sentidos", "Bidirectional hydraulic motor", "10 cm3 30 bar"),
    peca(MANOMETRO, "hyd.sim.gauge", CanonicalKind::Passive, "-Z", &["1"], "Manómetro", "Pressure gauge", ""),
    peca(PRESSOSTATO, "hyd.sim.switch.pressure", CanonicalKind::PressureSwitch, "-B", &["1"], "Pressostato hidráulico", "Hydraulic pressure switch", "40 bar"),
    peca(ACUMULADOR, "hyd.sim.accumulator", CanonicalKind::Passive, "-Z", &["1"], "Acumulador de gás", "Gas-loaded accumulator", "1 l 30 bar"),
];

pub fn peca_da_classe(classe: &str) -> Option<&'static PecaHidraulica> {
    PECAS.iter().find(|p| p.classe == classe)
}

pub(crate) fn conceitos() -> impl Iterator<Item = CanonicalConcept> {
    PECAS.iter().map(|p| CanonicalConcept {
        concept_id: p.concept_id.to_string(),
        domain: SimulationDomain::Hydraulic,
        kind: p.kind,
        contact_form: None,
        coil_behavior: None,
        poles: p.bornes.len() as u8,
        default_symbol_id: None,
        variant_symbol_ids: Vec::new(),
        default_tag_prefix: p.tag.to_string(),
        canonical_pins: p.bornes.iter().map(|b| (*b).to_string()).collect(),
        name_pt: p.nome.to_string(),
        name_en: p.nome_en.to_string(),
        cade_tipo: None,
        qet_primary_path: None,
        qet_aliases: Vec::new(),
        fluidsim_class: Some(p.classe.to_string()),
        simular: true,
    })
}

/// Posição central de uma válvula 4/3; `None` para as outras classes.
pub fn centro_43(classe: &str) -> Option<Centro43> {
    match classe {
        VALVULA_43_FECHADO => Some(Centro43::Fechado),
        VALVULA_43_CIRCULACAO => Some(Centro43::Circulacao),
        _ => None,
    }
}

// --- Dados técnicos -------------------------------------------------------------------------

/// Número escrito imediatamente antes de uma das unidades.
fn numero_antes(texto: &str, unidades: &[&str]) -> Option<f64> {
    unidades
        .iter()
        .find_map(|u| numero_final(&texto[..texto.find(u)?]))
}

fn numero_final(texto: &str) -> Option<f64> {
    let numero = |c: char| c.is_ascii_digit() || c == '.';
    let texto = texto.trim_end();
    texto[texto.trim_end_matches(numero).len()..].parse().ok()
}

fn normaliza(valor: &str) -> String {
    valor.trim().to_lowercase().replace(',', ".")
}

/// Pressão em kPa; um número sem unidade é lido em bar.
pub fn pressao_kpa(valor: &str) -> Option<u32> {
    let v = normaliza(valor);
    numero_antes(&v, &["bar"])
        .map(|n| n * 100.0)
        .or_else(|| numero_antes(&v, &["mpa"]).map(|n| n * 1000.0))
        .or_else(|| numero_antes(&v, &["psi"]).map(|n| n * 6.894_76))
        .or_else(|| v.parse::<f64>().ok().map(|n| n * 100.0))
        .map(|kpa| kpa.round().clamp(0.0, 70_000.0) as u32)
}

/// Caudal em centésimos de l/min; um número sem unidade é lido em l/min.
pub fn caudal(valor: &str) -> Option<Caudal> {
    let v = normaliza(valor);
    numero_antes(&v, &["l/min", "lpm"])
        .or_else(|| v.parse().ok())
        .map(|l| (l * 100.0).round().clamp(0.0, 100_000.0) as Caudal)
}

/// Cilindrada em cm³ por rotação.
pub fn cilindrada_cm3(valor: &str) -> Option<u32> {
    numero_antes(&normaliza(valor), &["cm3", "cm³"]).map(|n| n.round().clamp(1.0, 10_000.0) as u32)
}

/// Volume em cm³ e pré-carga em kPa de um acumulador (`0,7 l 40 bar`).
pub fn dados_acumulador(valor: &str) -> (u32, u32) {
    let v = normaliza(valor);
    // Só conta um "l" isolado ou colado ao número, para não ler marcas nem caudais.
    let litros = v.match_indices('l').find_map(|(i, _)| {
        let seguinte = v[i + 1..].chars().next();
        if seguinte.is_some_and(|c| c.is_alphanumeric() || c == '/') {
            return None;
        }
        numero_final(&v[..i])
    });
    let volume = litros
        .map(|l| l * 1000.0)
        .or_else(|| cilindrada_cm3(valor).map(f64::from))
        .unwrap_or(1000.0);
    let carga = numero_antes(&v, &["bar"]).map_or(3000.0, |n| n * 100.0);
    (
        volume.round().clamp(10.0, 1_000_000.0) as u32,
        carga.round().clamp(0.0, 70_000.0) as u32,
    )
}

/// Dimensões `êmbolo/hastexcurso` em milímetros (`40/25x200`) e carga em bar; o que faltar ou
/// não fizer sentido fica com o valor inicial.
pub fn dados_cilindro(valor: &str) -> DadosCilindro {
    let mut dados = DadosCilindro::default();
    let v = normaliza(valor).replace('×', "x");
    for t in v.split_whitespace() {
        let medidas = t.split_once('/').and_then(|(embolo, resto)| {
            let (haste, curso) = resto.split_once('x')?;
            Some((
                embolo.parse::<u32>().ok()?,
                haste.parse::<u32>().ok()?,
                curso.parse::<u32>().ok()?,
            ))
        });
        if let Some((embolo, haste, curso)) = medidas {
            if (1..=1000).contains(&embolo) && (1..embolo).contains(&haste) && curso > 0 {
                dados.embolo_mm = embolo;
                dados.haste_mm = haste;
                dados.curso_mm = curso.min(20_000);
            }
        }
    }
    if let Some(n) = numero_antes(&v, &["bar"]) {
        dados.carga_kpa = (n * 100.0).round().clamp(0.0, 70_000.0) as u32;
    }
    dados
}

/// Explicação do campo "Valor" e leitura que o simulador faz dele.
pub fn descricao_valor(classe: &str, valor: &str) -> Option<(&'static str, String)> {
    descricao_valor_in(Default::default(), classe, valor)
}

pub(crate) fn descricao_valor_in(
    lang: crate::i18n::AppLanguage,
    classe: &str,
    valor: &str,
) -> Option<(&'static str, String)> {
    let bar = |kpa: u32| f64::from(kpa) / 100.0;
    let lpm = |c: Caudal| f64::from(c) / 100.0;
    let inicial = peca_da_classe(classe)?.valor_inicial;
    Some(match classe {
        BOMBA => (
            "Caudal da bomba:",
            format!("{} l/min", lpm(caudal_ou(valor, inicial))),
        ),
        REGULADORA | REGULADORA_RETENCAO => (
            "Caudal regulado:",
            format!("{} l/min", lpm(caudal_ou(valor, inicial))),
        ),
        LIMITADORA | PRESSOSTATO => (
            "Pressão de ajuste:",
            format!("{} bar", bar(pressao_ou(valor, inicial))),
        ),
        CILINDRO_DUPLO | CILINDRO_SIMPLES => {
            let d = dados_cilindro(valor);
            (
                "Êmbolo/haste x curso (mm) e carga:",
                lang.format(
                    "Ø{} mm, haste {} mm, curso {} mm, carga {} bar",
                    &[&d.embolo_mm, &d.haste_mm, &d.curso_mm, &bar(d.carga_kpa)],
                ),
            )
        }
        ACUMULADOR => {
            let (cm3, carga) = dados_acumulador(valor);
            (
                "Volume e pré-carga de gás:",
                lang.format(
                    "{} l, pré-carga {} bar",
                    &[&(f64::from(cm3) / 1000.0), &bar(carga)],
                ),
            )
        }
        MOTOR => {
            let (cm3, carga) = dados_motor(valor);
            (
                "Cilindrada e carga:",
                lang.format("{} cm³/rot, carga {} bar", &[&cm3, &bar(carga)]),
            )
        }
        _ => return None,
    })
}

pub fn caudal_ou(valor: &str, inicial: &str) -> Caudal {
    caudal(valor).or_else(|| caudal(inicial)).unwrap_or(0)
}

pub fn pressao_ou(valor: &str, inicial: &str) -> u32 {
    pressao_kpa(valor)
        .or_else(|| pressao_kpa(inicial))
        .unwrap_or(0)
}

/// `(cilindrada em cm³, carga em kPa)`.
pub fn dados_motor(valor: &str) -> (u32, u32) {
    let carga = numero_antes(&normaliza(valor), &["bar"])
        .map_or(3000, |n| (n * 100.0).round().clamp(0.0, 70_000.0) as u32);
    (cilindrada_cm3(valor).unwrap_or(10), carga)
}

// --- Símbolos -------------------------------------------------------------------------------

/// Desenho em construção, em px a 300 DPI relativos à âncora.
#[derive(Default)]
pub(super) struct Desenho {
    corpo: String,
    limites: Option<(f64, f64, f64, f64)>,
    /// Nome e posição em px de cada borne.
    bornes: Vec<(String, f64, f64)>,
    /// Traço de 1 px, o das válvulas desenhadas em `Docs/Estilo-Valvulas-SVG`.
    fino: bool,
    /// Há fundos opacos que tapam o que vem antes: a folha desenha pela ordem do documento.
    por_ordem: bool,
}

impl Desenho {
    pub(super) fn inclui(&mut self, x: f64, y: f64) {
        let (x0, y0, x1, y1) = self.limites.unwrap_or((x, y, x, y));
        self.limites = Some((x0.min(x), y0.min(y), x1.max(x), y1.max(y)));
    }

    pub(super) fn linha(&mut self, pontos: &[(f64, f64)]) -> &mut Self {
        self.poli(pontos, r#"fill="none""#)
    }

    pub(super) fn tracejada(&mut self, pontos: &[(f64, f64)]) -> &mut Self {
        self.poli(pontos, r#"fill="none" stroke-dasharray="6 5""#)
    }

    pub(super) fn poli(&mut self, pontos: &[(f64, f64)], estilo: &str) -> &mut Self {
        // Segmento a segmento: o leitor de SVG da folha trata cada `line` por si.
        for par in pontos.windows(2) {
            let ((x1, y1), (x2, y2)) = (par[0], par[1]);
            self.corpo.push_str(&format!(
                "    <line x1=\"{x1:.2}\" y1=\"{y1:.2}\" x2=\"{x2:.2}\" y2=\"{y2:.2}\" {estilo}/>\n"
            ));
            self.inclui(x1, y1);
            self.inclui(x2, y2);
        }
        self
    }

    pub(super) fn triangulo(&mut self, p: [(f64, f64); 3]) -> &mut Self {
        self.corpo.push_str(&format!(
            "    <polygon points=\"{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}\" fill=\"#000\"/>\n",
            p[0].0, p[0].1, p[1].0, p[1].1, p[2].0, p[2].1
        ));
        for (x, y) in p {
            self.inclui(x, y);
        }
        self
    }

    pub(super) fn triangulo_vazio(&mut self, p: [(f64, f64); 3]) -> &mut Self {
        self.corpo.push_str(&format!(
            "    <polygon points=\"{:.2},{:.2} {:.2},{:.2} {:.2},{:.2}\" fill=\"none\"/>\n",
            p[0].0, p[0].1, p[1].0, p[1].1, p[2].0, p[2].1
        ));
        for (x, y) in p {
            self.inclui(x, y);
        }
        self
    }

    /// Começa uma camada com nome, para se reconhecer cada parte num editor de SVG.
    pub(super) fn abre(&mut self, camada: &str) -> &mut Self {
        self.corpo.push_str(&format!("    <g id=\"{camada}\">\n"));
        self
    }

    pub(super) fn encerra(&mut self) -> &mut Self {
        self.corpo.push_str("    </g>\n");
        self
    }

    /// Põe os bornes pela ordem dada.
    pub(super) fn ordena_bornes(&mut self, ordem: &[(&'static str, i32, i32)]) -> &mut Self {
        self.bornes
            .sort_by_key(|b| ordem.iter().position(|o| o.0 == b.0).unwrap_or(usize::MAX));
        self
    }

    pub(super) fn caixa(&mut self, x: f64, y: f64, w: f64, h: f64) -> &mut Self {
        self.corpo.push_str(&format!(
            "    <rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{w:.2}\" height=\"{h:.2}\" fill=\"#ffffff\"/>\n"
        ));
        self.inclui(x, y);
        self.inclui(x + w, y + h);
        self
    }

    /// Retângulo cheio, sem traço (vedante do êmbolo).
    pub(super) fn caixa_cheia(&mut self, x: f64, y: f64, w: f64, h: f64) -> &mut Self {
        self.corpo.push_str(&format!(
            "    <rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{w:.2}\" height=\"{h:.2}\" fill=\"#000\" stroke=\"none\"/>\n"
        ));
        self.inclui(x, y);
        self.inclui(x + w, y + h);
        self
    }

    /// Retângulo com o fundo da folha: tapa o que está por trás (a mola atrás da haste).
    pub(super) fn caixa_fundo(&mut self, x: f64, y: f64, w: f64, h: f64) -> &mut Self {
        self.corpo.push_str(&format!(
            "    <rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{w:.2}\" height=\"{h:.2}\" fill=\"white\"/>\n"
        ));
        self.por_ordem = true;
        self.inclui(x, y);
        self.inclui(x + w, y + h);
        self
    }

    pub(super) fn circulo(&mut self, cx: f64, cy: f64, r: f64) -> &mut Self {
        self.corpo.push_str(&format!(
            "    <circle cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{r:.2}\" fill=\"none\"/>\n"
        ));
        self.inclui(cx - r, cy - r);
        self.inclui(cx + r, cy + r);
        self
    }

    /// Desenho com traço de 1 px.
    pub(super) fn fino() -> Self {
        Self {
            fino: true,
            ..Self::default()
        }
    }

    pub(super) fn disco(&mut self, cx: f64, cy: f64, r: f64) -> &mut Self {
        self.corpo.push_str(&format!(
            "    <circle cx=\"{cx:.2}\" cy=\"{cy:.2}\" r=\"{r:.2}\" fill=\"#000\" stroke=\"none\"/>\n"
        ));
        self.inclui(cx - r, cy - r);
        self.inclui(cx + r, cy + r);
        self
    }

    /// Texto pequeno (6,5 px), o dos números das vias.
    pub(super) fn letra(&mut self, x: f64, y: f64, conteudo: &str) -> &mut Self {
        self.corpo.push_str(&format!(
            "    <text x=\"{x:.2}\" y=\"{y:.2}\" font-size=\"6.5\" font-family=\"Arial, sans-serif\" font-weight=\"bold\" fill=\"#000\" stroke=\"none\" data-texto=\"exato\">{conteudo}</text>\n"
        ));
        self.inclui(x, y - 6.0);
        self.inclui(x + 4.5 * conteudo.len() as f64, y);
        self
    }

    /// `M` de um motor elétrico, centrado em `(cx, cy)`. É texto, e não traços, para a folha o manter
    /// direito numa peça rodada.
    pub(super) fn letra_motor(&mut self, cx: f64, cy: f64) -> &mut Self {
        // A folha centra as letras rodadas por uma largura média; o `M` é mais largo, e a origem
        // reparte a diferença pelos dois casos.
        let (x, y) = (cx - 8.7, cy + 8.6);
        self.corpo.push_str(&format!(
            "    <text x=\"{x:.2}\" y=\"{y:.2}\" font-size=\"24\" font-family=\"Arial, sans-serif\" fill=\"#000\" stroke=\"none\" data-texto=\"exato\">M</text>\n"
        ));
        self
    }

    /// Borne em px; tem de cair na grelha de 24 px.
    pub(super) fn borne_px(&mut self, nome: &str, x: f64, y: f64) -> &mut Self {
        debug_assert!(
            x % 24.0 == 0.0 && y % 24.0 == 0.0,
            "borne {nome} fora da grelha"
        );
        self.bornes.push((nome.to_string(), x, y));
        self.inclui(x, y);
        self
    }

    pub(super) fn fecha(&self) -> (String, Vec<TerminalSimbolo>) {
        let raio = f64::from(TERMINAL_RADIUS_PX_300DPI);
        let (x0, y0, x1, y1) = self.limites.unwrap_or_default();
        let folga = raio + 4.0;
        let (vx, vy) = (x0 - folga, y0 - folga);
        let (vw, vh) = (x1 - x0 + 2.0 * folga, y1 - y0 + 2.0 * folga);
        let bornes: String = self
            .bornes
            .iter()
            .map(|(nome, x, y)| {
                format!(
                    "    <circle class=\"qet-terminal\" cx=\"{x}\" cy=\"{y}\" r=\"{raio}\" fill=\"#000\" stroke=\"none\" data-name=\"{nome}\"/>\n"
                )
            })
            .collect();
        let traco = if self.fino { 1.0 } else { 1.5 };
        let ordem = if self.por_ordem {
            " data-ordem=\"documento\""
        } else {
            ""
        };
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" data-generator=\"cade2svg\" data-standard=\"48px\"{ordem} viewBox=\"{vx:.2} {vy:.2} {vw:.2} {vh:.2}\" width=\"{vw:.2}\" height=\"{vh:.2}\">\n  <g fill=\"none\" stroke=\"#111827\" stroke-width=\"{traco}\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n{}{bornes}  </g>\n</svg>\n",
            self.corpo
        );
        // 48 px = um módulo = GRID_MODULE_UNITS unidades da folha.
        let por_px = f64::from(GRID_MODULE_UNITS as i32) / 48.0;
        let terminais = self
            .bornes
            .iter()
            .map(|(nome, x, y)| TerminalSimbolo {
                nome: nome.clone(),
                x: (x * por_px).round() as i32,
                y: (y * por_px).round() as i32,
            })
            .collect();
        (svg, terminais)
    }
}

/// SVG e bornes de uma peça hidráulica.
pub fn svg_hidraulico(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let pos = pos.clamp(0.0, 1.0);
    if let Some(svg) = crate::pneu::valvulas_fixas::svg_valvula_fixa(classe, pos) {
        return Some(svg);
    }
    if let Some(svg) = crate::pneu::svg_editaveis::svg(classe, pos) {
        return Some(svg);
    }
    match classe {
        CILINDRO_DUPLO | CILINDRO_SIMPLES => crate::pneu::cilindro::svg_cilindro(classe, pos),
        MOTOR => crate::pneu::valvulas_ar::svg_motor(classe, pos >= 0.5),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valores_tecnicos_aceitam_as_unidades_habituais() {
        assert_eq!(pressao_kpa("50 bar"), Some(5000));
        assert_eq!(pressao_kpa("5,5 MPa"), Some(5500));
        assert_eq!(pressao_kpa("63"), Some(6300));
        assert_eq!(pressao_kpa("abc"), None);
        assert_eq!(caudal("2,5 l/min"), Some(250));
        assert_eq!(caudal("Bosch 10 l/min 50 bar"), Some(1000));
        assert_eq!(caudal("12"), Some(1200));
        assert_eq!(dados_motor("16 cm3 45 bar"), (16, 4500));
        assert_eq!(dados_acumulador("Hydac SBL 0,7 l 40 bar"), (700, 4000));
        assert_eq!(dados_acumulador("2l"), (2000, 3000));
        assert_eq!(dados_acumulador("São José ção 2 l"), (2000, 3000));
        assert_eq!(dados_acumulador(""), (1000, 3000));
    }

    #[test]
    fn medidas_do_cilindro() {
        let d = dados_cilindro("63/36x400 80 bar");
        assert_eq!(
            (d.embolo_mm, d.haste_mm, d.curso_mm, d.carga_kpa),
            (63, 36, 400, 8000)
        );
        // Haste maior do que o êmbolo não existe: ficam as medidas iniciais.
        assert_eq!(dados_cilindro("25/40x200"), DadosCilindro::default());
        assert_eq!(dados_cilindro(""), DadosCilindro::default());
    }

    #[test]
    fn todas_as_pecas_tem_simbolo_com_os_bornes_declarados() {
        for p in PECAS {
            for pos in [0.0, 0.25, 0.5, 0.75, 1.0] {
                let (svg, bornes) = svg_hidraulico(p.classe, pos).expect(p.classe);
                let nomes: Vec<&str> = bornes.iter().map(|b| b.nome.as_str()).collect();
                assert_eq!(nomes, p.bornes, "{}", p.classe);
                crate::svg_symbol::parse_svg_content(&svg).expect(p.classe);
            }
            if !p.valor_inicial.is_empty() {
                assert!(descricao_valor(p.classe, p.valor_inicial).is_some());
            }
        }
    }
}
