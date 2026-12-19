//! Peças hidráulicas simuláveis: classes, dados técnicos e símbolos ISO 1219.
//!
//! Ao contrário das classes FluidSIM, os símbolos são desenhados aqui. Os bornes caem sempre no
//! módulo da grelha (48 px = 6 unidades) e `pos ∈ [0, 1]` anima a peça, com `0` em repouso.
//! Os dados técnicos são escritos no campo "Valor" da peça (`10 l/min`, `50 bar`,
//! `40/25x200 30 bar`), para servirem também à lista de peças.

use crate::canonical::CanonicalKind;
use crate::dictionary::{CanonicalConcept, SimulationDomain};
use crate::model::{GRID_MODULE_UNITS, TERMINAL_RADIUS_PX_300DPI};
use crate::pneu::symbols::{svg_pal1, TerminalSimbolo};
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

    pub(super) fn caixa(&mut self, x: f64, y: f64, w: f64, h: f64) -> &mut Self {
        self.corpo.push_str(&format!(
            "    <rect x=\"{x:.2}\" y=\"{y:.2}\" width=\"{w:.2}\" height=\"{h:.2}\" fill=\"#ffffff\"/>\n"
        ));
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

    /// Linha com ponta cheia no último ponto.
    pub(super) fn seta(&mut self, de: (f64, f64), para: (f64, f64)) -> &mut Self {
        let (dx, dy) = (para.0 - de.0, para.1 - de.1);
        let n = dx.hypot(dy).max(1e-6);
        let (ux, uy) = (dx / n, dy / n);
        let base = (para.0 - ux * 12.0, para.1 - uy * 12.0);
        self.linha(&[de, base]);
        self.triangulo([
            para,
            (base.0 - uy * 5.0, base.1 + ux * 5.0),
            (base.0 + uy * 5.0, base.1 - ux * 5.0),
        ])
    }

    pub(super) fn texto(&mut self, x: f64, y: f64, conteudo: &str) -> &mut Self {
        self.corpo.push_str(&format!(
            "    <text x=\"{x:.2}\" y=\"{y:.2}\" font-size=\"13\" font-family=\"Inter, sans-serif\" font-weight=\"bold\" fill=\"#0f172a\" stroke=\"none\">{conteudo}</text>\n"
        ));
        self.inclui(x, y - 12.0);
        self.inclui(x + 9.0, y);
        self
    }

    /// Borne em módulos da grelha.
    pub(super) fn borne(&mut self, nome: &str, mx: i32, my: i32) -> &mut Self {
        self.borne_px(nome, f64::from(mx) * 48.0, f64::from(my) * 48.0)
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

    pub(super) fn mola(&mut self, x: f64, y: f64, largura: f64) -> &mut Self {
        let p = largura / 6.0;
        let pontos: Vec<(f64, f64)> = (0..=6)
            .map(|i| {
                let dy = match i {
                    0 | 6 => 0.0,
                    i if i % 2 == 1 => -10.0,
                    _ => 10.0,
                };
                (x + f64::from(i) * p, y + dy)
            })
            .collect();
        self.linha(&pontos)
    }

    /// Solenoide (caixa com diagonal) com o canto superior esquerdo em `(x, y)`.
    pub(super) fn solenoide(&mut self, x: f64, y: f64) -> &mut Self {
        self.caixa(x, y, 36.0, 36.0)
            .linha(&[(x, y + 36.0), (x + 36.0, y)])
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
        let svg = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" data-generator=\"cade2svg\" data-standard=\"48px\" viewBox=\"{vx:.2} {vy:.2} {vw:.2} {vh:.2}\" width=\"{vw:.2}\" height=\"{vh:.2}\">\n  <g fill=\"none\" stroke=\"#111827\" stroke-width=\"2.2\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n{}{bornes}  </g>\n</svg>\n",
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
///
/// Nas 4/3, `pos` de `0` a `0,5` leva a válvula do centro ao lado `a`, e de `0,5` a `1` do centro
/// ao lado `b`.
pub fn svg_hidraulico(classe: &str, pos: f64) -> Option<(String, Vec<TerminalSimbolo>)> {
    let pos = pos.clamp(0.0, 1.0);
    let mut d = Desenho::default();
    match classe {
        RESERVATORIO => {
            d.linha(&[(0.0, 0.0), (0.0, 36.0)])
                .linha(&[(-28.0, 16.0), (-28.0, 44.0), (28.0, 44.0), (28.0, 16.0)])
                .borne("T", 0, 0);
        }
        BOMBA => {
            d.linha(&[(0.0, 0.0), (0.0, 48.0)])
                .linha(&[(0.0, 144.0), (0.0, 192.0)])
                .circulo(0.0, 96.0, 48.0)
                .triangulo([(0.0, 50.0), (-14.0, 74.0), (14.0, 74.0)])
                .linha(&[(48.0, 92.0), (72.0, 92.0)])
                .linha(&[(48.0, 100.0), (72.0, 100.0)])
                .texto(8.0, 14.0, "P")
                .texto(8.0, 190.0, "S")
                .borne("P", 0, 0)
                .borne("S", 0, 4);
        }
        LIMITADORA => {
            // Fechada em repouso: a seta só fica alinhada com as vias quando descarrega.
            let x = -14.0 * (1.0 - pos);
            d.linha(&[(0.0, 0.0), (0.0, 48.0)])
                .linha(&[(0.0, 144.0), (0.0, 192.0)])
                .caixa(-48.0, 48.0, 96.0, 96.0)
                .seta((x, 48.0), (x, 144.0))
                .mola(48.0, 96.0, 42.0)
                .seta((52.0, 122.0), (86.0, 70.0))
                .tracejada(&[(0.0, 24.0), (-68.0, 24.0), (-68.0, 96.0), (-48.0, 96.0)])
                .texto(8.0, 14.0, "P")
                .texto(8.0, 190.0, "T")
                .borne("P", 0, 0)
                .borne("T", 0, 4);
        }
        VALVULA_42_SOLENOIDE | VALVULA_42_ALAVANCA => {
            let dx = 96.0 * pos;
            let x = -24.0 + dx;
            d.caixa(x - 96.0, 48.0, 96.0, 96.0)
                .caixa(x, 48.0, 96.0, 96.0);
            vias_paralelas(&mut d, x - 96.0);
            vias_cruzadas(&mut d, x);
            if classe == VALVULA_42_SOLENOIDE {
                d.solenoide(x - 132.0, 78.0).mola(x + 96.0, 96.0, 36.0);
            } else {
                d.linha(&[(x - 96.0, 112.0), (x - 120.0, 112.0), (x - 134.0, 70.0)])
                    .circulo(x - 136.0, 64.0, 6.0)
                    .linha(&[(x - 112.0, 112.0), (x - 108.0, 122.0), (x - 104.0, 112.0)]);
            }
            vias_externas(&mut d);
        }
        VALVULA_43_FECHADO | VALVULA_43_CIRCULACAO => {
            let dx = if pos <= 0.5 {
                192.0 * pos
            } else {
                -192.0 * (pos - 0.5)
            };
            let x = -24.0 + dx;
            d.caixa(x - 96.0, 48.0, 96.0, 96.0)
                .caixa(x, 48.0, 96.0, 96.0)
                .caixa(x + 96.0, 48.0, 96.0, 96.0);
            vias_paralelas(&mut d, x - 96.0);
            vias_cruzadas(&mut d, x + 96.0);
            if classe == VALVULA_43_FECHADO {
                for vx in [x + 24.0, x + 72.0] {
                    tampao(&mut d, vx, 48.0, 14.0);
                    tampao(&mut d, vx, 144.0, -14.0);
                }
            } else {
                for vx in [x + 24.0, x + 72.0] {
                    tampao(&mut d, vx, 48.0, 14.0);
                }
                d.linha(&[
                    (x + 24.0, 144.0),
                    (x + 24.0, 116.0),
                    (x + 72.0, 116.0),
                    (x + 72.0, 144.0),
                ]);
            }
            d.solenoide(x - 132.0, 54.0)
                .mola(x - 132.0, 124.0, 36.0)
                .solenoide(x + 192.0, 54.0)
                .mola(x + 192.0, 124.0, 36.0)
                .texto(x - 118.0, 48.0, "a")
                .texto(x + 206.0, 48.0, "b");
            vias_externas(&mut d);
        }
        RETENCAO => {
            d.linha(&[(0.0, 96.0), (0.0, 62.0)])
                .linha(&[(-16.0, 46.0), (0.0, 62.0), (16.0, 46.0)])
                .circulo(0.0, 41.0, 13.0)
                .linha(&[(0.0, 28.0), (0.0, 0.0)])
                .texto(8.0, 14.0, "2")
                .texto(8.0, 94.0, "1")
                .borne("2", 0, 0)
                .borne("1", 0, 2);
        }
        REGULADORA => {
            d.linha(&[(0.0, 0.0), (0.0, 96.0)]);
            estrangulamento(&mut d, 0.0, 48.0);
            d.texto(8.0, 14.0, "2")
                .texto(8.0, 94.0, "1")
                .borne("2", 0, 0)
                .borne("1", 0, 2);
        }
        REGULADORA_RETENCAO => {
            d.linha(&[(0.0, 0.0), (0.0, 144.0)]);
            estrangulamento(&mut d, 0.0, 72.0);
            // Retenção em paralelo: livre de 2 para 1.
            d.linha(&[(0.0, 24.0), (56.0, 24.0), (56.0, 55.0)])
                .linha(&[(40.0, 72.0), (56.0, 55.0), (72.0, 72.0)])
                .circulo(56.0, 74.0, 13.0)
                .linha(&[(56.0, 87.0), (56.0, 120.0), (0.0, 120.0)])
                .texto(8.0, 14.0, "2")
                .texto(8.0, 142.0, "1")
                .borne("2", 0, 0)
                .borne("1", 0, 3);
        }
        CILINDRO_DUPLO => {
            let px = 4.0 + pos * 116.0;
            let fim = 216.0 + pos * 116.0;
            d.linha(&[(0.0, 0.0), (0.0, -24.0)])
                .linha(&[(144.0, 0.0), (144.0, -24.0)])
                .linha(&[
                    (168.0, -56.0),
                    (168.0, -84.0),
                    (-18.0, -84.0),
                    (-18.0, -24.0),
                    (168.0, -24.0),
                    (168.0, -50.0),
                ])
                .linha(&[(px, -84.0), (px, -24.0)])
                .linha(&[(px + 10.0, -84.0), (px + 10.0, -24.0)])
                .linha(&[
                    (px + 10.0, -58.0),
                    (fim, -58.0),
                    (fim, -50.0),
                    (px + 10.0, -50.0),
                ])
                .texto(-16.0, -4.0, "A")
                .texto(152.0, -4.0, "B")
                .borne("A", 0, 0)
                .borne("B", 3, 0);
        }
        CILINDRO_SIMPLES => {
            let (svg, mut bornes) = svg_pal1(pos);
            bornes[0].nome = "A".into();
            return Some((svg, bornes));
        }
        MOTOR => {
            d.linha(&[(0.0, 0.0), (0.0, 48.0)])
                .linha(&[(0.0, 144.0), (0.0, 192.0)])
                .circulo(0.0, 96.0, 48.0)
                .triangulo([(0.0, 74.0), (-14.0, 50.0), (14.0, 50.0)])
                .triangulo([(0.0, 118.0), (-14.0, 142.0), (14.0, 142.0)])
                .linha(&[(48.0, 92.0), (72.0, 92.0)])
                .linha(&[(48.0, 100.0), (72.0, 100.0)])
                .linha(&[(82.0, 78.0), (88.0, 96.0), (82.0, 114.0)])
                .texto(8.0, 14.0, "A")
                .texto(8.0, 190.0, "B")
                .borne("A", 0, 0)
                .borne("B", 0, 4);
        }
        MANOMETRO => {
            d.linha(&[(0.0, 0.0), (0.0, -20.0)])
                .circulo(0.0, -52.8, 32.8);
            // Em simulação o ponteiro dá lugar à leitura.
            if pos == 0.0 {
                d.seta((14.0, -36.0), (-16.0, -70.0));
            }
            d.borne("1", 0, 0);
        }
        ACUMULADOR => {
            // Cápsula com o gás em cima; a separação sobe à medida que entra óleo.
            let arco = |cy: f64, sinal: f64| -> Vec<(f64, f64)> {
                (0..=12)
                    .map(|i| {
                        let a = std::f64::consts::PI * f64::from(i) / 12.0;
                        (-24.0 * a.cos(), cy - sinal * 24.0 * a.sin())
                    })
                    .collect()
            };
            let nivel = -48.0 - 60.0 * pos;
            d.linha(&[(0.0, 0.0), (0.0, -24.0)])
                .linha(&arco(-48.0, -1.0))
                .linha(&arco(-120.0, 1.0))
                .linha(&[(-24.0, -48.0), (-24.0, -120.0)])
                .linha(&[(24.0, -48.0), (24.0, -120.0)])
                .linha(&[(-24.0, nivel), (24.0, nivel)])
                .linha(&[
                    (0.0, nivel - 3.0),
                    (-9.0, nivel - 18.0),
                    (9.0, nivel - 18.0),
                    (0.0, nivel - 3.0),
                ])
                .borne("1", 0, 0);
        }
        PRESSOSTATO => {
            d.linha(&[(0.0, 0.0), (0.0, -24.0)])
                .caixa(-36.0, -84.0, 72.0, 60.0)
                .linha(&[(-22.0, -24.0), (-8.0, -44.0), (8.0, -44.0), (22.0, -24.0)])
                .linha(&[(0.0, -44.0), (0.0, -56.0)])
                .linha(&[(-26.0, -66.0), (-12.0, -66.0)])
                .linha(&[(12.0, -66.0), (26.0, -66.0)])
                .linha(&[(-12.0, -66.0), (13.0, -78.0 + 12.0 * pos)])
                .borne("1", 0, 0);
        }
        _ => return None,
    }
    Some(d.fecha())
}

/// Vias fixas A, B, P e T das direcionais, por cima das caixas móveis.
fn vias_externas(d: &mut Desenho) {
    for (nome, mx) in [("A", 0), ("B", 1)] {
        let x = f64::from(mx) * 48.0;
        d.linha(&[(x, 0.0), (x, 48.0)])
            .texto(x - 14.0, 12.0, nome)
            .borne(nome, mx, 0);
    }
    for (nome, mx) in [("P", 0), ("T", 1)] {
        let x = f64::from(mx) * 48.0;
        d.linha(&[(x, 144.0), (x, 192.0)])
            .texto(x - 14.0, 190.0, nome)
            .borne(nome, mx, 4);
    }
}

fn vias_paralelas(d: &mut Desenho, x: f64) {
    d.seta((x + 24.0, 144.0), (x + 24.0, 48.0))
        .seta((x + 72.0, 48.0), (x + 72.0, 144.0));
}

fn vias_cruzadas(d: &mut Desenho, x: f64) {
    d.seta((x + 24.0, 144.0), (x + 72.0, 48.0))
        .seta((x + 24.0, 48.0), (x + 72.0, 144.0));
}

pub(super) fn tampao(d: &mut Desenho, x: f64, y: f64, comprimento: f64) {
    let fim = y + comprimento;
    d.linha(&[(x, y), (x, fim)])
        .linha(&[(x - 9.0, fim), (x + 9.0, fim)]);
}

/// Estrangulamento regulável sobre uma linha vertical.
fn estrangulamento(d: &mut Desenho, x: f64, y: f64) {
    d.linha(&[(x - 14.0, y - 14.0), (x - 6.0, y), (x - 14.0, y + 14.0)])
        .linha(&[(x + 14.0, y - 14.0), (x + 6.0, y), (x + 14.0, y + 14.0)])
        .seta((x - 26.0, y + 20.0), (x + 26.0, y - 20.0));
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
