//! Peças hidráulicas simuláveis: classes, dados técnicos e símbolos ISO 1219.
//!
//! Ao contrário das classes FluidSIM, os símbolos são desenhados aqui. Os bornes caem sempre no
//! módulo da grelha (48 px = 6 unidades) e `pos ∈ [0, 1]` anima a peça, com `0` em repouso.
//! Os dados técnicos escreviam-se no campo "Valor" da peça (`10 l/min`, `50 bar`,
//! `40/25x200 30 bar`): hoje são ajustes, e aqui só se leem os dos projetos antigos.

use fluidos::oleo::Caudal;

use crate::model::{GRID_MODULE_UNITS, TERMINAL_RADIUS_PX_300DPI};
use crate::symbols::canonical::CanonicalKind;
use crate::symbols::dictionary::{CanonicalConcept, SimulationDomain};
use crate::symbols::pneu::symbols::TerminalSimbolo;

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
) -> PecaHidraulica {
    PecaHidraulica {
        classe,
        concept_id,
        kind,
        tag,
        bornes,
        nome,
        nome_en,
    }
}

const VIAS: &[&str] = &["A", "B", "P", "T"];

/// Conjunto hidráulico, pela ordem da biblioteca.
#[rustfmt::skip]
pub const PECAS: &[PecaHidraulica] = &[
    peca(RESERVATORIO, "hyd.sim.tank", CanonicalKind::PneumaticExhaust, "-T", &["T"], "Reservatório", "Reservoir"),
    peca(BOMBA, "hyd.sim.pump", CanonicalKind::PneumaticSource, "-P", &["P", "S"], "Bomba de vazão constante", "Fixed displacement pump"),
    peca(LIMITADORA, "hyd.sim.valve.relief", CanonicalKind::DirectionalValve, "-V", &["P", "T"], "Limitadora de pressão", "Pressure relief valve"),
    peca("HV22F", "hyd.sim.valve.2_2.plunger_nc", CanonicalKind::DirectionalValve, "-V", &["A", "P"], "Válvula 2/2 de apalpador, NF", "2/2 plunger valve, NC"),
    peca("HV22A", "hyd.sim.valve.2_2.plunger_no", CanonicalKind::DirectionalValve, "-V", &["A", "P"], "Válvula 2/2 de apalpador, NA", "2/2 plunger valve, NO"),
    peca("HV32M", "hyd.sim.valve.3_2.lever", CanonicalKind::DirectionalValve, "-V", &["A", "P", "T"], "Válvula 3/2 de alavanca", "3/2 lever-operated valve"),
    peca(VALVULA_42_ALAVANCA, "hyd.sim.valve.4_2.lever", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/2 de alavanca", "4/2 lever valve"),
    peca("HV42MI", "hyd.sim.valve.4_2.lever_reversed", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/2 de alavanca, P para A em repouso", "4/2 lever-operated valve, P to A at rest"),
    peca("HM43F", "hyd.sim.valve.4_3.lever_closed", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 de alavanca, centro fechado", "4/3 closed-center lever-operated valve"),
    peca("HM43FI", "hyd.sim.valve.4_3.lever_closed_reversed", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 de alavanca, centro fechado, posições trocadas", "4/3 closed-center lever-operated valve, reversed positions"),
    peca("HM43L", "hyd.sim.valve.4_3.lever_floating", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 de alavanca, centro flutuante", "4/3 float-center lever-operated valve"),
    peca("HM43LI", "hyd.sim.valve.4_3.lever_floating_reversed", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 de alavanca, centro flutuante, posições trocadas", "4/3 float-center lever-operated valve, reversed positions"),
    peca("HM43C", "hyd.sim.valve.4_3.lever_tandem", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 de alavanca, centro em circulação", "4/3 tandem-center lever-operated valve"),
    peca("HM43CI", "hyd.sim.valve.4_3.lever_tandem_reversed", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 de alavanca, centro em circulação, posições trocadas", "4/3 tandem-center lever-operated valve, reversed positions"),
    peca(VALVULA_42_SOLENOIDE, "hyd.sim.valve.4_2.solenoid", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/2 solenoide, retorno por mola", "4/2 solenoid valve, spring return"),
    peca("HV42EI", "hyd.sim.valve.4_2.solenoid_reversed", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/2 solenoide, P para A em repouso", "4/2 solenoid valve, P to A at rest"),
    peca(VALVULA_43_FECHADO, "hyd.sim.valve.4_3.closed", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 solenoide, centro fechado", "4/3 solenoid valve, closed centre"),
    peca("HV43FI", "hyd.sim.valve.4_3.closed_reversed", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 solenoide, centro fechado, posições trocadas", "4/3 closed-center solenoid valve, reversed positions"),
    peca("HV43L", "hyd.sim.valve.4_3.floating", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 solenoide, centro flutuante", "4/3 float-center solenoid valve"),
    peca("HV43LI", "hyd.sim.valve.4_3.floating_reversed", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 solenoide, centro flutuante, posições trocadas", "4/3 float-center solenoid valve, reversed positions"),
    peca(VALVULA_43_CIRCULACAO, "hyd.sim.valve.4_3.tandem", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 solenoide, centro em circulação", "4/3 solenoid valve, tandem centre"),
    peca("HV43CI", "hyd.sim.valve.4_3.tandem_reversed", CanonicalKind::DirectionalValve, "-V", VIAS, "Válvula 4/3 solenoide, centro em circulação, posições trocadas", "4/3 tandem-center solenoid valve, reversed positions"),
    peca(RETENCAO, "hyd.sim.valve.check", CanonicalKind::DirectionalValve, "-V", &["2", "1"], "Válvula de retenção", "Check valve"),
    peca(REGULADORA, "hyd.sim.valve.flow", CanonicalKind::DirectionalValve, "-V", &["2", "1"], "Reguladora de caudal", "Flow control valve"),
    peca(REGULADORA_RETENCAO, "hyd.sim.valve.flow_check", CanonicalKind::DirectionalValve, "-V", &["2", "1"], "Reguladora de caudal com retenção", "One-way flow control valve"),
    peca(CILINDRO_DUPLO, "hyd.sim.cylinder.double", CanonicalKind::PneumaticCylinder, "-A", &["A", "B"], "Cilindro hidráulico de duplo efeito", "Double-acting hydraulic cylinder"),
    peca(CILINDRO_SIMPLES, "hyd.sim.cylinder.single", CanonicalKind::PneumaticCylinder, "-A", &["A"], "Cilindro hidráulico de simples efeito", "Single-acting hydraulic cylinder"),
    peca(MOTOR, "hyd.sim.motor", CanonicalKind::PneumaticCylinder, "-MH", &["A", "B"], "Motor hidráulico de dois sentidos", "Bidirectional hydraulic motor"),
    peca(MANOMETRO, "hyd.sim.gauge", CanonicalKind::Passive, "-Z", &["1"], "Manómetro", "Pressure gauge"),
    peca(PRESSOSTATO, "hyd.sim.switch.pressure", CanonicalKind::PressureSwitch, "-B", &["1"], "Pressostato hidráulico", "Hydraulic pressure switch"),
    peca(ACUMULADOR, "hyd.sim.accumulator", CanonicalKind::Passive, "-Z", &["1"], "Acumulador de gás", "Gas-loaded accumulator"),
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

/// Volume em cm³ e pré-carga em kPa de um acumulador (`0,7 l 40 bar`). `None` se o valor não diz
/// nenhum dos dois.
pub fn dados_do_acumulador(valor: &str) -> Option<(u32, u32)> {
    let v = normaliza(valor);
    // Só conta um "l" isolado ou colado ao número, para não ler marcas nem caudais.
    let litros = v.match_indices('l').find_map(|(i, _)| {
        let seguinte = v[i + 1..].chars().next();
        if seguinte.is_some_and(|c| c.is_alphanumeric() || c == '/') {
            return None;
        }
        numero_final(&v[..i])
    });
    let volume = (litros.map(|l| l * 1000.0)).or_else(|| cilindrada_cm3(valor).map(f64::from));
    let carga = numero_antes(&v, &["bar"]).map(|n| n * 100.0);
    volume.or(carga)?;
    Some((
        volume.unwrap_or(1000.0).round().clamp(10.0, 1_000_000.0) as u32,
        carga.unwrap_or(3000.0).round().clamp(0.0, 70_000.0) as u32,
    ))
}

/// As medidas e a carga que um valor como «40/25x200 30 bar» diz de um cilindro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DadosCilindro {
    pub embolo_mm: u32,
    pub haste_mm: u32,
    pub curso_mm: u32,
    /// Pressão no êmbolo necessária para avançar contra a carga.
    pub carga_kpa: u32,
}

impl Default for DadosCilindro {
    fn default() -> Self {
        Self {
            embolo_mm: 40,
            haste_mm: 25,
            curso_mm: 200,
            carga_kpa: 3000,
        }
    }
}

impl DadosCilindro {
    fn area_cm2(mm: u32) -> f64 {
        let cm = f64::from(mm.max(1)) / 10.0;
        std::f64::consts::PI * cm * cm / 4.0
    }

    pub fn area_embolo(&self) -> f64 {
        Self::area_cm2(self.embolo_mm)
    }

    fn area_haste(&self) -> f64 {
        Self::area_cm2(self.haste_mm.min(self.embolo_mm.saturating_sub(1)))
    }

    pub fn area_anular(&self) -> f64 {
        self.area_embolo() - self.area_haste()
    }
}

/// Dimensões `êmbolo/hastexcurso` em milímetros (`40/25x200`) e carga em bar; o que faltar ou
/// não fizer sentido fica com o de origem. `None` se o valor não diz nenhuma das duas.
pub fn dados_cilindro(valor: &str) -> Option<DadosCilindro> {
    let mut dados = DadosCilindro::default();
    let mut diz = false;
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
                diz = true;
            }
        }
    }
    if let Some(n) = numero_antes(&v, &["bar"]) {
        dados.carga_kpa = (n * 100.0).round().clamp(0.0, 70_000.0) as u32;
        diz = true;
    }
    diz.then_some(dados)
}

/// `(cilindrada em cm³, carga em kPa)`. `None` se o valor não diz nenhuma das duas.
pub fn dados_motor(valor: &str) -> Option<(u32, u32)> {
    let carga = numero_antes(&normaliza(valor), &["bar"])
        .map(|n| (n * 100.0).round().clamp(0.0, 70_000.0) as u32);
    let cilindrada = cilindrada_cm3(valor);
    cilindrada.or(carga)?;
    Some((cilindrada.unwrap_or(10), carga.unwrap_or(3000)))
}

// --- Símbolos -------------------------------------------------------------------------------

/// Desenho em construção, em px a 300 DPI relativos à âncora.
#[derive(Default)]
pub(super) struct Desenho {
    corpo: String,
    limites: Option<(f64, f64, f64, f64)>,
    /// Nome e posição em px de cada borne.
    bornes: Vec<(String, f64, f64)>,
    /// Traço de 1 px, o das válvulas desenhadas em `desenhos/`.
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

    /// Letras do símbolo de um instrumento (`V`, `PID`), centradas em `(cx, cy)`.
    pub(super) fn simbolo(&mut self, cx: f64, cy: f64, altura: f64, letras: &str) -> &mut Self {
        // A folha centra as letras por uma largura média de 0,6 da altura.
        let x = cx - 0.3 * altura * letras.len() as f64;
        let y = cy + 0.36 * altura;
        self.corpo.push_str(&format!(
            "    <text x=\"{x:.2}\" y=\"{y:.2}\" font-size=\"{altura}\" font-family=\"Arial, sans-serif\" fill=\"#000\" stroke=\"none\" data-texto=\"exato\">{letras}</text>\n"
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
    if let Some(svg) = crate::symbols::pneu::valvulas_fixas::svg_valvula_fixa(classe, pos) {
        return Some(svg);
    }
    if let Some(svg) = crate::symbols::pneu::svg_editaveis::svg(classe, pos) {
        return Some(svg);
    }
    match classe {
        CILINDRO_DUPLO | CILINDRO_SIMPLES => {
            crate::symbols::pneu::cilindro::svg_cilindro(classe, pos)
        }
        MOTOR => Some(crate::symbols::pneu::motores::svg_motor(pos >= 0.5)),
        _ => None,
    }
}

#[cfg(test)]
mod tests;
