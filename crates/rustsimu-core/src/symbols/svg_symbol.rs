//! O desenho de uma peça a partir do SVG dela: lê-se uma vez, na nossa escala, e guarda-se.

mod parse;
mod states;
mod terminals;

use crate::symbols::held;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use states::{
    with_blown_poles, with_command, with_conducting, with_latching_band, with_lights,
    with_npn_output, with_ruler, with_sensor_state, with_turned_arrow, with_two_wire_output,
};

pub use parse::{parse_svg_content, parse_svg_fill_attr, qet_arc_to_polyline};
pub(crate) use states::{
    BLOWN_POLES, CONDUCTING, LATCHING_COIL, LIGHTS, NPN_OUTPUT, PROPORTIONAL, RULER, SENSING,
    TURNING, TWO_WIRE_OUTPUT,
};
pub use terminals::calculate_normalized_scale;
pub(crate) use terminals::{distance, inward, terminal_coords, terminal_stubs, STUB_REACH};

/// Modo de preenchimento interno de formas vetoriais QET/SVG.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SvgFill {
    None,
    /// Preenchimento sólido na cor do traço (`filling:black`, `fill="black"`): escovas de motor, placas de bateria, junções.
    Solid,
    /// Preenchimento opaco branco/fundo (`filling:white`, `filling:HTMLWhiteIvory`, `fill="white"`): rotor de motor, fundo de diagramas.
    White,
    /// Preenchimento colorido translúcido suave (`filling:lightgray`, `filling:blue`, etc.).
    Tint,
}

/// Primitivas vetoriais geométricas extraídas de um ficheiro SVG do QElectroTech.
#[derive(Debug, Clone, PartialEq)]
pub enum SvgShape {
    Line {
        x1: f32,
        y1: f32,
        x2: f32,
        y2: f32,
        dashed: bool,
    },
    Polyline {
        points: Vec<(f32, f32)>,
    },
    Polygon {
        points: Vec<(f32, f32)>,
        fill: SvgFill,
    },
    Circle {
        cx: f32,
        cy: f32,
        r: f32,
        is_terminal: bool,
        fill: SvgFill,
    },
    Ellipse {
        cx: f32,
        cy: f32,
        rx: f32,
        ry: f32,
        fill: SvgFill,
    },
    Rect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        dashed: bool,
        fill: SvgFill,
    },
    Text {
        x: f32,
        y: f32,
        text: String,
        size: f32,
        rotation: f32,
        /// `data-texto="exato"`: tamanho e linha de base como no SVG, à escala do desenho, sem o
        /// tamanho mínimo de leitura. Os outros textos dos símbolos `cade2svg` desenham-se com o
        /// dobro do tamanho e `y` no topo das letras.
        exata: bool,
    },
}

/// Traço de uma forma, nos desenhos que declaram o traço de base (`data-traco`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SvgPen {
    /// Espessura em relação ao traço de base da peça; `0` numa forma só com preenchimento.
    pub width: f32,
    /// `data-aviso`: fica a vermelho (fusível fundido, relé disparado, descarga), seja qual for
    /// a cor da peça.
    pub alert: bool,
    /// `data-luz`: tem a cor da luz de um LED.
    pub light: Option<SvgLight>,
}

/// A luz de um canal de um LED.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SvgLight {
    /// 1 ou 2.
    pub channel: u8,
    pub rgb: [u8; 3],
    /// De 1 a 4: a parte da luz que se vê no corpo aceso.
    pub glow: u8,
}

impl SvgLight {
    /// Quanto a luz tapa o que está por baixo.
    pub fn opacity(&self) -> f32 {
        f32::from(self.glow.clamp(1, 4)) / 4.0
    }

    /// A cor sobre papel branco.
    pub fn on_paper(&self, opacity: f32) -> String {
        let [r, g, b] = (self.rgb).map(|c| 255.0 + (f32::from(c) - 255.0) * opacity);
        format!("#{:02x}{:02x}{:02x}", r as u8, g as u8, b as u8)
    }
}

impl Default for SvgPen {
    fn default() -> Self {
        Self {
            width: 1.0,
            alert: false,
            light: None,
        }
    }
}

/// Símbolo vetorial SVG pronto para ser renderizado no Canvas do CADe_SIMU.
#[derive(Debug, Clone)]
pub struct ParsedSvgSymbol {
    pub view_box: (f32, f32, f32, f32),
    pub shapes: Vec<SvgShape>,
    /// Traço de cada forma, pela mesma ordem. Vazio se o desenho só usa o traço de base.
    pub pens: Vec<SvgPen>,
    pub term_top_y: f32,
    pub term_bottom_y: f32,
    pub min_term_x: f32,
    pub max_term_x: f32,
    pub is_cade_svg: bool,
    pub is_qet_native: bool,
    pub normalized_scale: f32,
    /// Bornes antes do ajuste à grade, em unidades de folha e pela ordem de `terminals()`.
    /// Vazio se o símbolo já estava alinhado. Serve para religar projetos antigos.
    pub pre_grid_terminals: Vec<(f32, f32)>,
}

impl ParsedSvgSymbol {
    /// As formas com o traço de cada uma.
    pub fn shapes_with_pens(&self) -> impl Iterator<Item = (&SvgShape, SvgPen)> {
        self.shapes
            .iter()
            .enumerate()
            .map(|(i, shape)| (shape, self.pens.get(i).copied().unwrap_or_default()))
    }

    /// Posição dos bornes relativa à origem, em unidades de folha.
    pub fn terminals(&self) -> Vec<(f32, f32)> {
        self.shapes
            .iter()
            .filter_map(|shape| match shape {
                SvgShape::Circle {
                    cx,
                    cy,
                    is_terminal: true,
                    ..
                } => Some(self.map_point(*cx, *cy, 1.0)),
                _ => None,
            })
            .collect()
    }

    /// Fator de escala isotrópico para renderização e posicionamento na grade rígida.
    ///
    /// - Se for um diagrama QET nativo completo (`is_qet_native`), mantém escala 1:1.
    /// - Para símbolos (CADe ou externos), utiliza a escala normalizada calculada com base na regra de bornes de 4 mm (6.0 unidades).
    #[inline]
    pub fn scale_factor(&self) -> f32 {
        if self.is_qet_native {
            1.0
        } else {
            self.normalized_scale
        }
    }

    /// Altura das letras de um texto do símbolo, em unidades da folha, e que parte dela fica por
    /// cima do ponto do texto.
    pub fn text_size(&self, size: f32, exact: bool) -> (f32, f32) {
        if exact {
            (size * self.scale_factor(), 0.78)
        } else if self.is_qet_native {
            (size * 1.15, 0.82)
        } else if self.is_cade_svg {
            (size * 0.25, 0.0)
        } else {
            (size * self.scale_factor(), 0.82)
        }
    }

    /// Escala dos comprimentos (raios), a mesma que [`Self::map_point`] aplica às coordenadas.
    pub fn length_scale(&self, target_span: f32) -> f32 {
        let span = (self.term_bottom_y - self.term_top_y).abs();
        if self.is_cade_svg {
            self.scale_factor()
        } else if target_span > 1.0 && span > 0.1 {
            target_span / span
        } else if self.is_qet_native {
            1.0
        } else {
            self.scale_factor()
        }
    }

    /// Mapeia uma coordenada local do SVG `(sx, sy)` para o sistema de coordenadas de grade do CADe_SIMU.
    ///
    /// - Se o SVG foi gerado a partir do CADe (`is_cade_svg`), a escala é exatamente 1:5 (divisão por 5.0).
    /// - Se for um símbolo externo adaptado aos pinos do CADe (`target_span > 1.0`), interpola verticalmente entre os bornes.
    /// - Se for um diagrama QET nativo completo (`is_qet_native`), mantém a escala 1:1 em pixels do projeto QET original.
    /// - Se for um símbolo da biblioteca externa (QET, Multisim, EPLAN), aplica a escala normalizada isotrópica
    ///   para garantir espaçamento rígido de 6.0 unidades CADe (4 mm / 48 px a 300 DPI) entre bornes de fase.
    pub fn map_point(&self, sx: f32, sy: f32, target_span: f32) -> (f32, f32) {
        if self.is_cade_svg {
            let s = self.scale_factor();
            (sx * s, sy * s)
        } else if target_span > 1.0 && (self.term_bottom_y - self.term_top_y).abs() > 0.1 {
            let svg_span_y = (self.term_bottom_y - self.term_top_y).abs();
            let scale_y = target_span / svg_span_y;
            let span_x = (self.max_term_x - self.min_term_x).abs();
            let scale_x = self.scale_factor();
            let local_x = if span_x >= 15.0 {
                (sx - self.min_term_x) * scale_x
            } else {
                (sx - self.min_term_x) * scale_y
            };
            let local_y = (sy - self.term_top_y) * scale_y;
            (local_x, local_y)
        } else if self.is_qet_native {
            (sx, sy)
        } else {
            let s = self.scale_factor();
            (sx * s, sy * s)
        }
    }
}

/// Resolve o caminho de um SVG relativo ou absoluto.
pub fn resolve_svg_path(rel_path: &str) -> PathBuf {
    if let Some(resolved) = crate::base::paths::resolve_resource_path(rel_path) {
        return resolved;
    }
    // Se não encontrou diretamente, tenta resolver via dicionário canônico D2 (ID 5hex ou slug)
    if let Some(dict) = crate::symbols::canonical::global_dictionary() {
        if let Some(resolved) = dict.resolve_svg_path(rel_path, None) {
            return resolved;
        }
    }
    Path::new(rel_path).to_path_buf()
}

pub(crate) const CUP_REST: &str = "desenhos/fontes-ar/vacuum_suction_cup_rest.svg";
pub(crate) const CUP_ACTIVE: &str = "desenhos/fontes-ar/vacuum_suction_cup_act.svg";

/// A instalação e o APK não precisam levar a pasta de documentação.
pub(crate) fn embedded_svg(path: &str) -> Option<&'static str> {
    match path {
        CUP_REST => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/desenhos/fontes-ar/vacuum_suction_cup_rest.svg"
        ))),
        CUP_ACTIVE => Some(include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/desenhos/fontes-ar/vacuum_suction_cup_act.svg"
        ))),
        _ => crate::symbols::pneu::svg_editaveis::vacuostato(path),
    }
}

/// O texto do ficheiro de um dos nossos desenhos.
pub(crate) fn source(path: &str) -> Option<String> {
    match embedded_svg(path) {
        Some(text) => Some(text.to_string()),
        None => crate::base::disk::read_to_string(resolve_svg_path(path)).ok(),
    }
}

static PARSED_CACHE: OnceLock<Mutex<HashMap<String, ParsedSvgSymbol>>> = OnceLock::new();

/// Registra explicitamente um símbolo SVG/QET no cache em memória.
pub fn register_parsed_svg(key: &str, symbol: ParsedSvgSymbol) {
    let cache = PARSED_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Ok(mut guard) = cache.lock() {
        guard.insert(key.to_string(), symbol);
    }
}

/// Indica se existe desenho para o símbolo (catálogo em disco ou classes do FluidSIM).
pub fn has_svg(path_str: &str) -> bool {
    crate::symbols::pneu::palette::ensure_svg_registrados();
    get_parsed_svg(path_str).is_some()
}

/// Obtém um símbolo SVG compilado do cache ou faz o parse do disco.
pub fn get_parsed_svg(path_str: &str) -> Option<ParsedSvgSymbol> {
    let cache = PARSED_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    {
        if let Ok(guard) = cache.lock() {
            // Verifica primeiro chave direta (ex: URI QET embed://...)
            if let Some(parsed) = guard.get(path_str) {
                return Some(parsed.clone());
            }
        }
    }

    if let Some(content) = embedded_svg(path_str) {
        let parsed = parse_svg_content(content).ok()?;
        register_parsed_svg(path_str, parsed.clone());
        return Some(parsed);
    }

    // Atuadores com eletroválvula embutida: o desenho segue a posição da simulação.
    if let Some(svg) = crate::symbols::pneu::atuadores::svg_da_chave(path_str) {
        let parsed = parse_svg_content(&svg).ok()?;
        register_parsed_svg(path_str, parsed.clone());
        return Some(parsed);
    }

    // O indicador de estado: a peça atuada, com a seta.
    for (end, right) in [(held::LEFT, false), (held::RIGHT, true)] {
        if let Some(rest) = path_str.strip_suffix(end) {
            let parsed = held::with_arrow(get_parsed_svg(rest)?, right)?;
            register_parsed_svg(path_str, parsed.clone());
            return Some(parsed);
        }
    }

    // A régua de um cilindro: com a simulação a correr, haveria um desenho por posição.
    if let Some((svg, keep)) = crate::symbols::pneu::regua::svg_da_chave(path_str) {
        let parsed = parse_svg_content(&svg).ok()?;
        if keep {
            register_parsed_svg(path_str, parsed.clone());
        }
        return Some(parsed);
    }

    // Fusíveis: os polos fundidos trocam de desenho um a um.
    if let Some((intact, poles)) = path_str.split_once(BLOWN_POLES) {
        let parsed = with_blown_poles(intact, poles.parse().ok()?)?;
        register_parsed_svg(path_str, parsed.clone());
        return Some(parsed);
    }

    // Motores: a seta de giro no ângulo e no sentido da simulação. Não vai para a cache, que
    // ficaria com um desenho por ângulo.
    if let Some((turning, at)) = path_str.split_once(TURNING) {
        let (tenths, dir) = at.split_once(':')?;
        return with_turned_arrow(turning, tenths.parse().ok()?, dir.parse().ok()?);
    }

    // Eletrónica de potência: cada triângulo é cheio ou vazado conforme conduz ou não.
    if let Some((idle, on)) = path_str.split_once(CONDUCTING) {
        let parsed = with_conducting(idle, on.parse().ok()?)?;
        register_parsed_svg(path_str, parsed.clone());
        return Some(parsed);
    }

    // Sensores de medida: onde vai a saída e quais estão ligadas.
    if let Some((rest, look)) = path_str.split_once(SENSING) {
        let parsed = with_sensor_state(rest, look.parse().ok()?)?;
        register_parsed_svg(path_str, parsed.clone());
        return Some(parsed);
    }

    // Peças de controlo: onde vai a saída na régua.
    if let Some((rest, look)) = path_str.split_once(RULER) {
        let parsed = with_ruler(rest, look.parse().ok()?)?;
        register_parsed_svg(path_str, parsed.clone());
        return Some(parsed);
    }

    // Peças elétricas dos proporcionais: a régua, o valor escolhido e a borboleta.
    if let Some((rest, state)) = path_str.split_once(PROPORTIONAL) {
        let parsed = with_command(rest, state)?;
        register_parsed_svg(path_str, parsed.clone());
        return Some(parsed);
    }

    // LED: a cor e o brilho de cada canal.
    if let Some((file, lights)) = path_str.split_once(LIGHTS) {
        let parsed = with_lights(file, lights)?;
        register_parsed_svg(path_str, parsed.clone());
        return Some(parsed);
    }

    // Detetores com saída NPN ou de dois fios.
    let output = (path_str.strip_suffix(NPN_OUTPUT).map(with_npn_output)).or_else(|| {
        path_str
            .strip_suffix(TWO_WIRE_OUTPUT)
            .map(with_two_wire_output)
    });
    if let Some(parsed) = output {
        let parsed = parsed?;
        register_parsed_svg(path_str, parsed.clone());
        return Some(parsed);
    }

    // Bobina com retenção.
    if let Some(coil) = path_str.strip_suffix(LATCHING_COIL) {
        let parsed = with_latching_band(coil)?;
        register_parsed_svg(path_str, parsed.clone());
        return Some(parsed);
    }

    // Válvulas configuráveis: o desenho sai do código, gerado a pedido.
    if crate::symbols::pneu::valvula::e_configuravel(path_str) {
        let parsed =
            parse_svg_content(&crate::symbols::pneu::valvula::svg_da_chave(path_str)?).ok()?;
        register_parsed_svg(path_str, parsed.clone());
        return Some(parsed);
    }

    let path = resolve_svg_path(path_str);
    let key = path.to_string_lossy().to_string();

    {
        if let Ok(guard) = cache.lock() {
            if let Some(parsed) = guard.get(&key) {
                return Some(parsed.clone());
            }
        }
    }

    let content = crate::base::disk::read_to_string(&path).ok()?;
    let parsed = parse_svg_content(&content).ok()?;

    if let Ok(mut guard) = cache.lock() {
        guard.insert(key, parsed.clone());
    }

    Some(parsed)
}

#[cfg(test)]
mod tests;
