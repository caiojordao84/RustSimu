use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, OnceLock};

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
#[derive(Debug, Clone)]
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
}

impl Default for SvgPen {
    fn default() -> Self {
        Self {
            width: 1.0,
            alert: false,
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
    if let Some(resolved) = crate::paths::resolve_resource_path(rel_path) {
        return resolved;
    }
    // Se não encontrou diretamente, tenta resolver via dicionário canônico D2 (ID 5hex ou slug)
    if let Some(dict) = crate::canonical::global_dictionary() {
        if let Some(resolved) = dict.resolve_svg_path(rel_path, None) {
            return resolved;
        }
    }
    Path::new(rel_path).to_path_buf()
}

pub(crate) const CUP_REST: &str = "Docs/Estilo-Valvulas-SVG/fontes-ar/vacuum_suction_cup_rest.svg";
pub(crate) const CUP_ACTIVE: &str = "Docs/Estilo-Valvulas-SVG/fontes-ar/vacuum_suction_cup_act.svg";

/// A instalação e o APK não precisam levar a pasta de documentação.
pub(crate) fn embedded_svg(path: &str) -> Option<&'static str> {
    match path {
        CUP_REST => Some(include_str!(
            "../../../Docs/Estilo-Valvulas-SVG/fontes-ar/vacuum_suction_cup_rest.svg"
        )),
        CUP_ACTIVE => Some(include_str!(
            "../../../Docs/Estilo-Valvulas-SVG/fontes-ar/vacuum_suction_cup_act.svg"
        )),
        _ => crate::pneu::svg_editaveis::vacuostato(path),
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
    crate::pneu::palette::ensure_svg_registrados();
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
    if let Some(svg) = crate::pneu::atuadores::svg_da_chave(path_str) {
        let parsed = parse_svg_content(&svg).ok()?;
        register_parsed_svg(path_str, parsed.clone());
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
    if crate::pneu::valvula::e_configuravel(path_str) {
        let parsed = parse_svg_content(&crate::pneu::valvula::svg_da_chave(path_str)?).ok()?;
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

    let content = std::fs::read_to_string(&path).ok()?;
    let parsed = parse_svg_content(&content).ok()?;

    if let Ok(mut guard) = cache.lock() {
        guard.insert(key, parsed.clone());
    }

    Some(parsed)
}

/// Separa, na chave de um desenho, o ficheiro do fusível intacto da máscara dos polos fundidos.
pub(crate) const BLOWN_POLES: &str = "#fundidos=";

/// Fusível com os polos de `mask` fundidos (bit 0 = primeira fase). O ficheiro `-1` traz o
/// primeiro polo fundido; os outros são esse polo, um módulo (48 px) mais à direita cada.
fn with_blown_poles(intact: &str, mask: u8) -> Option<ParsedSvgSymbol> {
    const MODULE: f32 = 48.0;
    let mut symbol = get_parsed_svg(intact)?;
    let blown = get_parsed_svg(&intact.replace("-0.svg", "-1.svg"))?;
    // Módulo em que a forma está; os bornes não mudam.
    let pole = |shape: &SvgShape| -> Option<u8> {
        let x = match shape {
            SvgShape::Line { x1, x2, .. } => (x1 + x2) / 2.0,
            SvgShape::Rect { x, w, .. } => x + w / 2.0,
            _ => return None,
        };
        Some((x / MODULE).round() as u8)
    };
    let mut drawn: Vec<(SvgShape, SvgPen)> = symbol
        .shapes_with_pens()
        .filter(|(s, _)| pole(s).is_none_or(|p| mask & (1 << p) == 0))
        .map(|(s, pen)| (s.clone(), pen))
        .collect();
    for p in (0..8u8).filter(|p| mask & (1 << p) != 0) {
        for (shape, pen) in blown.shapes_with_pens().filter(|(s, _)| pole(s) == Some(0)) {
            let mut shape = shape.clone();
            let dx = MODULE * f32::from(p);
            match &mut shape {
                SvgShape::Line { x1, x2, .. } => {
                    *x1 += dx;
                    *x2 += dx;
                }
                SvgShape::Rect { x, .. } => *x += dx,
                _ => {}
            }
            drawn.push((shape, pen));
        }
    }
    (symbol.shapes, symbol.pens) = drawn.into_iter().unzip();
    Some(symbol)
}

/// Separa o ficheiro de repouso dos semicondutores a conduzir. Ver [`with_conducting`].
/// Separa o desenho do motor a girar do ângulo (décimos de grau) e do sentido da seta.
pub(crate) const TURNING: &str = "#giro=";

/// O motor com a seta rodada `tenths` décimos de grau em torno do eixo. O ficheiro tem a seta no
/// sentido horário; no outro (`dir` negativo) é espelhada antes de rodar. O eixo é o centro do
/// círculo mais pequeno: a carcaça ou, no rotor bobinado, o rotor.
fn with_turned_arrow(turning: &str, tenths: i32, dir: i32) -> Option<ParsedSvgSymbol> {
    let mut symbol = get_parsed_svg(turning)?;
    let (cx, cy, _) = symbol
        .shapes
        .iter()
        .filter_map(|shape| match shape {
            SvgShape::Circle {
                cx,
                cy,
                r,
                is_terminal: false,
                ..
            } => Some((*cx, *cy, *r)),
            _ => None,
        })
        .min_by(|a, b| a.2.total_cmp(&b.2))?;
    let (sin, cos) = (tenths as f32 / 10.0).to_radians().sin_cos();
    for shape in &mut symbol.shapes {
        // Nestes desenhos só a seta é feita de um arco e de um triângulo.
        if let SvgShape::Polyline { points } | SvgShape::Polygon { points, .. } = shape {
            for (x, y) in points {
                let (dx, dy) = (*x - cx, (*y - cy) * if dir < 0 { -1.0 } else { 1.0 });
                (*x, *y) = (cx + dx * cos - dy * sin, cy + dx * sin + dy * cos);
            }
        }
    }
    Some(symbol)
}

pub(crate) const CONDUCTING: &str = "#conduz=";

/// Desenho de repouso com os semicondutores de `mask` cheios (bit 0 = primeiro triângulo).
fn with_conducting(idle: &str, mask: u16) -> Option<ParsedSvgSymbol> {
    let mut symbol = get_parsed_svg(idle)?;
    let triangles = symbol.shapes.iter_mut().filter_map(|shape| match shape {
        SvgShape::Polygon { fill, .. } => Some(fill),
        _ => None,
    });
    for (i, fill) in triangles.enumerate() {
        if mask & (1 << i) != 0 {
            *fill = SvgFill::Solid;
        }
    }
    Some(symbol)
}

/// Marca o desenho de uma bobina normal com retenção. Ver [`with_latching_band`].
pub(crate) const LATCHING_COIL: &str = "#retencao";

/// Bobina normal com a faixa da biestável (diagonal) encostada à esquerda da caixa.
fn with_latching_band(coil: &str) -> Option<ParsedSvgSymbol> {
    /// Lado esquerdo da caixa, largura da faixa, topo e fundo (px).
    const BOX: (f32, f32, f32, f32) = (-24.0, 16.0, 32.0, 64.0);
    let (right, width, top, bottom) = BOX;
    let left = right - width;
    let mut symbol = get_parsed_svg(coil)?;
    symbol.shapes.push(SvgShape::Polyline {
        points: vec![(right, top), (left, top), (left, bottom), (right, bottom)],
    });
    symbol.shapes.push(SvgShape::Line {
        x1: left,
        y1: bottom,
        x2: right,
        y2: top,
        dashed: false,
    });
    symbol.pens.extend([SvgPen::default(); 2]);
    Some(symbol)
}

/// Marca o desenho de um detetor com saída NPN. Ver [`with_npn_output`].
pub(crate) const NPN_OUTPUT: &str = "#npn";

/// Detetor com o contacto entre a saída e o `−`: o mesmo contacto do ficheiro PNP, virado ao
/// contrário na altura. A marca, o losango e a caixa, à esquerda do contacto, ficam como estão.
fn with_npn_output(pnp: &str) -> Option<ParsedSvgSymbol> {
    /// O contacto e os condutores estão à direita desta coordenada (px).
    const CONTACT_LEFT: f32 = -12.0;
    const HEIGHT: f32 = 96.0;
    let mut symbol = get_parsed_svg(pnp)?;
    for shape in &mut symbol.shapes {
        match shape {
            SvgShape::Line { x1, y1, x2, y2, .. } if x1.min(*x2) > CONTACT_LEFT => {
                (*y1, *y2) = (HEIGHT - *y1, HEIGHT - *y2);
            }
            SvgShape::Polyline { points } if points.iter().all(|p| p.0 > CONTACT_LEFT) => {
                for p in points {
                    p.1 = HEIGHT - p.1;
                }
            }
            _ => {}
        }
    }
    Some(symbol)
}

/// Marca o desenho de um detetor de três bornes ligado a dois fios. Ver [`with_two_wire_output`].
pub(crate) const TWO_WIRE_OUTPUT: &str = "#2fios";

/// Detetor de três bornes ligado a dois fios: o contacto fica entre o `+` e o `−`, e o borne da
/// saída fica solto na borda da caixa.
fn with_two_wire_output(pnp: &str) -> Option<ParsedSvgSymbol> {
    /// Borda direita e borda de baixo da caixa (px).
    const BOX: (f32, f32) = (34.0, 76.0);
    let mut symbol = get_parsed_svg(pnp)?;
    // O condutor que vai do eixo da lâmina à saída.
    let output = symbol.shapes.iter().position(
        |s| matches!(s, SvgShape::Polyline { points } if points.last() == Some(&(44.0, 48.0))),
    )?;
    let SvgShape::Polyline { points } = &mut symbol.shapes[output] else {
        return None;
    };
    let (hinge, pin) = (points[0], *points.last()?);
    *points = vec![(BOX.0, pin.1), pin];
    symbol.shapes.push(SvgShape::Polyline {
        points: vec![hinge, (hinge.0, BOX.1)],
    });
    symbol.pens.push(SvgPen::default());
    Some(symbol)
}

/// Obtém um símbolo SVG compilado do cache ou disco a partir do ID canônico/slug e estado ('0', '1', etc.).
pub fn get_parsed_canonical_svg(id_or_slug: &str, state: char) -> Option<ParsedSvgSymbol> {
    let cache_key = format!("canonical:{}:{}", id_or_slug.trim(), state);
    let cache = PARSED_CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    {
        if let Ok(guard) = cache.lock() {
            if let Some(parsed) = guard.get(&cache_key) {
                return Some(parsed.clone());
            }
        }
    }

    let path = if let Some(dict) = crate::canonical::global_dictionary() {
        dict.resolve_svg_path(id_or_slug, Some(state))
    } else {
        None
    }?;

    let content = std::fs::read_to_string(&path).ok()?;
    let parsed = parse_svg_content(&content).ok()?;

    if let Ok(mut guard) = cache.lock() {
        guard.insert(cache_key, parsed.clone());
        guard.insert(path.to_string_lossy().to_string(), parsed.clone());
    }

    Some(parsed)
}

/// Faz o parse do XML de um SVG gerado pelo conversor QET.
pub fn parse_svg_content(xml: &str) -> Result<ParsedSvgSymbol, String> {
    let doc = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
    let root = doc.root_element();

    let mut view_box = if let Some(vb) = root.attribute("viewBox") {
        let parts: Vec<f32> = vb
            .split_whitespace()
            .filter_map(|s| s.parse::<f32>().ok())
            .collect();
        if parts.len() == 4 {
            (parts[0], parts[1], parts[2], parts[3])
        } else {
            (0.0, 0.0, 100.0, 100.0)
        }
    } else {
        (0.0, 0.0, 100.0, 100.0)
    };

    // Desenhos nossos (convertidos do CADe_SIMU ou feitos com a skill simbolos-rustsimu):
    // a origem é a âncora e 1 unidade = 8 px, sem normalizar como os símbolos externos.
    let is_cade_svg = root
        .attribute("data-generator")
        .map(|g| g == "cade2svg" || g == "rustsimu-simbolos")
        .unwrap_or(false);

    let is_qet_native = false;

    let base_width: Option<f32> = root.attribute("data-traco").and_then(|v| v.parse().ok());
    let mut pens: Vec<SvgPen> = Vec::new();
    let mut shapes = Vec::new();
    let mut terminal_points: Vec<(f32, f32)> = Vec::new();

    // Itera pelos nós do SVG
    for node in root.descendants() {
        if !node.is_element() {
            continue;
        }

        let mut fill = parse_svg_fill_attr(node.attribute("fill"));
        let pen = base_width.map_or_else(SvgPen::default, |base| SvgPen {
            width: match (node.attribute("stroke"), node.attribute("stroke-width")) {
                (Some("none"), _) => 0.0,
                (_, Some(w)) => w.parse().map_or(1.0, |w: f32| w / base),
                _ => 1.0,
            },
            alert: node.attribute("data-aviso").is_some(),
        });
        if pen.alert && fill == SvgFill::Tint {
            fill = SvgFill::Solid;
        }

        match node.tag_name().name() {
            "line" => {
                let x1 = node
                    .attribute("x1")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let y1 = node
                    .attribute("y1")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let x2 = node
                    .attribute("x2")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let y2 = node
                    .attribute("y2")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let dashed = node.attribute("stroke-dasharray").is_some();
                shapes.push(SvgShape::Line {
                    x1,
                    y1,
                    x2,
                    y2,
                    dashed,
                });
            }
            "path" => {
                if let Some(arc_attr) = node.attribute("data-arc") {
                    let nums: Vec<f32> = arc_attr
                        .split(',')
                        .filter_map(|s| s.trim().parse().ok())
                        .collect();
                    if nums.len() == 6 {
                        let pts = qet_arc_to_polyline(
                            nums[0], nums[1], nums[2], nums[3], nums[4], nums[5],
                        );
                        if pts.len() >= 2 {
                            shapes.push(SvgShape::Polyline { points: pts });
                        }
                    }
                } else if let Some(d_attr) = node.attribute("d") {
                    let pts = parse_svg_path_d(d_attr);
                    if pts.len() >= 2 {
                        shapes.push(SvgShape::Polyline { points: pts });
                    }
                }
            }
            "polyline" => {
                if let Some(pts_str) = node.attribute("points") {
                    let pts = parse_points(pts_str);
                    if !pts.is_empty() {
                        shapes.push(SvgShape::Polyline { points: pts });
                    }
                }
            }
            "polygon" => {
                if let Some(pts_str) = node.attribute("points") {
                    let pts = parse_points(pts_str);
                    if !pts.is_empty() {
                        shapes.push(SvgShape::Polygon { points: pts, fill });
                    }
                }
            }
            "circle" => {
                let cx = node
                    .attribute("cx")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let cy = node
                    .attribute("cy")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let r = node
                    .attribute("r")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(1.5);
                let is_terminal = node
                    .attribute("class")
                    .map(|c| c.contains("qet-terminal"))
                    .unwrap_or(false);

                if is_terminal {
                    terminal_points.push((cx, cy));
                }
                shapes.push(SvgShape::Circle {
                    cx,
                    cy,
                    r,
                    is_terminal,
                    fill,
                });
            }
            "ellipse" => {
                let cx = node
                    .attribute("cx")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let cy = node
                    .attribute("cy")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let rx = node
                    .attribute("rx")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(5.0);
                let ry = node
                    .attribute("ry")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(5.0);
                shapes.push(SvgShape::Ellipse {
                    cx,
                    cy,
                    rx,
                    ry,
                    fill,
                });
            }
            "rect" => {
                let x = node
                    .attribute("x")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let y = node
                    .attribute("y")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let w = node
                    .attribute("width")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let h = node
                    .attribute("height")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let dashed = node.attribute("stroke-dasharray").is_some();
                shapes.push(SvgShape::Rect {
                    x,
                    y,
                    w,
                    h,
                    dashed,
                    fill,
                });
            }
            "text" => {
                let x = node
                    .attribute("x")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let y = node
                    .attribute("y")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(0.0);
                let size = node
                    .attribute("font-size")
                    .and_then(|v| v.parse().ok())
                    .unwrap_or(10.0);
                let rotation = node
                    .attribute("transform")
                    .and_then(|t| {
                        if let Some(idx) = t.find("rotate(") {
                            let rest = &t[idx + 7..];
                            let num_str = rest.split([' ', ')', ',']).next()?;
                            num_str.parse::<f32>().ok()
                        } else {
                            None
                        }
                    })
                    .unwrap_or(0.0);
                let text = node.text().unwrap_or("").trim().to_string();
                if !text.is_empty() {
                    shapes.push(SvgShape::Text {
                        x,
                        y,
                        text,
                        size,
                        rotation,
                        exata: node.attribute("data-texto") == Some("exato"),
                    });
                }
            }
            _ => {}
        }
        pens.resize(shapes.len(), pen);
    }

    // Por omissão, fundos primeiro, depois traços e por fim cheios e textos. Um desenho com
    // `data-ordem="documento"` (a haste à frente da mola) desenha-se pela ordem em que está.
    let por_ordem = root.attribute("data-ordem") == Some("documento");
    let mut drawn: Vec<(SvgShape, SvgPen)> = shapes.into_iter().zip(pens).collect();
    drawn.sort_by_key(|(s, _)| match s {
        _ if por_ordem => 0,
        SvgShape::Rect { dashed: true, .. } => 0,
        SvgShape::Circle {
            fill: SvgFill::White,
            ..
        }
        | SvgShape::Ellipse {
            fill: SvgFill::White,
            ..
        }
        | SvgShape::Rect {
            fill: SvgFill::White,
            ..
        }
        | SvgShape::Polygon {
            fill: SvgFill::White,
            ..
        } => 1,
        SvgShape::Line { .. } | SvgShape::Polyline { .. } => 2,
        SvgShape::Circle {
            fill: SvgFill::Solid,
            ..
        }
        | SvgShape::Ellipse {
            fill: SvgFill::Solid,
            ..
        }
        | SvgShape::Rect {
            fill: SvgFill::Solid,
            ..
        }
        | SvgShape::Polygon {
            fill: SvgFill::Solid,
            ..
        } => 4,
        SvgShape::Text { .. } => 5,
        _ => 3,
    });
    let (mut shapes, mut pens): (Vec<_>, Vec<_>) = drawn.into_iter().unzip();
    if base_width.is_none() {
        pens.clear();
    }

    let legacy_scale = calculate_normalized_scale(&terminal_points, is_cade_svg);
    let mut normalized_scale = legacy_scale;
    let mut pre_grid_terminals = Vec::new();
    if !is_cade_svg {
        // Com menos de dois bornes não há passo a medir: vale o padrão declarado no ficheiro
        // (48 px por módulo), e não o dos elementos QET originais (20 px).
        if terminal_points.len() < 2 && root.attribute("data-standard") == Some("48px") {
            normalized_scale = crate::model::GRID_MODULE_UNITS / 48.0;
        }
        let before: Vec<(f32, f32)> = terminal_coords(&shapes)
            .into_iter()
            .map(|(x, y)| (x * legacy_scale, y * legacy_scale))
            .collect();
        let fitted = crate::grid_fit::fit_to_grid(&mut shapes, &mut view_box, normalized_scale);
        normalized_scale = fitted.unwrap_or(normalized_scale);
        if fitted.is_some() || normalized_scale != legacy_scale {
            pre_grid_terminals = before;
        }
    }

    let terminals = terminal_coords(&shapes);
    let range = |axis: fn(&(f32, f32)) -> f32| {
        terminals.iter().map(axis).fold(None, |acc, v| match acc {
            None => Some((v, v)),
            Some((lo, hi)) => Some((f32::min(lo, v), f32::max(hi, v))),
        })
    };
    let (min_term_x, max_term_x) = range(|p| p.0).unwrap_or((0.0, 0.0));
    let (term_top_y, term_bottom_y) = range(|p| p.1)
        .filter(|_| terminals.len() >= 2)
        .unwrap_or((view_box.1 + 9.0, view_box.1 + view_box.3 - 9.0));

    Ok(ParsedSvgSymbol {
        view_box,
        shapes,
        pens,
        term_top_y,
        term_bottom_y,
        min_term_x,
        max_term_x,
        is_cade_svg,
        is_qet_native,
        normalized_scale,
        pre_grid_terminals,
    })
}

/// Bornes em coordenadas do SVG, pela ordem das formas.
pub(crate) fn terminal_coords(shapes: &[SvgShape]) -> Vec<(f32, f32)> {
    shapes
        .iter()
        .filter_map(|s| match s {
            SvgShape::Circle {
                cx,
                cy,
                is_terminal: true,
                ..
            } => Some((*cx, *cy)),
            _ => None,
        })
        .collect()
}

/// Calcula a escala normalizada isotrópica para que a distância entre bornes adjacentes
/// obedeça à regra rígida de 6.0 unidades CADe (4 mm / 48 px a 300 DPI / 1 módulo do grid).
pub fn calculate_normalized_scale(term_points: &[(f32, f32)], is_cade_svg: bool) -> f32 {
    if is_cade_svg {
        // Se já está padronizado para 48 px entre bornes (300 DPI), a escala é 1:8 (0.125 = 6.0 / 48.0).
        // Se for arquivo legado com 30 px, a escala é 1:5 (0.20 = 6.0 / 30.0).
        for i in 0..term_points.len() {
            for j in (i + 1)..term_points.len() {
                let dx = (term_points[i].0 - term_points[j].0).abs();
                let dy = (term_points[i].1 - term_points[j].1).abs();
                if dy <= 2.5 && dx >= 20.0 {
                    if (dx - 48.0).abs() < 5.0 {
                        return 0.125;
                    } else if (dx - 30.0).abs() < 5.0 {
                        return 0.20;
                    }
                }
            }
        }
        // Sem par horizontal que decida: usa a escala legada se só ela puser os bornes na sub-grade.
        let aligned = |scale: f32| {
            term_points.iter().all(|p| {
                [p.0, p.1].iter().all(|v| {
                    let steps = v * scale / crate::model::SUB_GRID_UNITS;
                    (steps - steps.round()).abs() < 0.01
                })
            })
        };
        if !aligned(0.125) && aligned(0.20) {
            return 0.20;
        }
        return 0.125; // Padrão padronizado 48 px (1 CADe unit = 8.0 px)
    }

    // Deduplica terminais sobrepostos (< 0.5 px)
    let mut unique_terms: Vec<(f32, f32)> = Vec::new();
    for &pt in term_points {
        if !unique_terms
            .iter()
            .any(|u| (u.0 - pt.0).abs() < 0.5 && (u.1 - pt.1).abs() < 0.5)
        {
            unique_terms.push(pt);
        }
    }

    if unique_terms.len() < 2 {
        return 0.30; // Padrão base QET (20 px -> 6.0 unidades) ou blocos sem bornes
    }

    // 1. Procura pares horizontais de bornes (mesmo nível Y, fases adjacentes L1/L2/L3 ou 1/3/5)
    let mut min_dx = f32::MAX;
    for i in 0..unique_terms.len() {
        for j in (i + 1)..unique_terms.len() {
            let dx = (unique_terms[i].0 - unique_terms[j].0).abs();
            let dy = (unique_terms[i].1 - unique_terms[j].1).abs();
            if dy <= 2.5 && dx >= 5.0 && dx < min_dx {
                min_dx = dx;
            }
        }
    }

    if min_dx < 1e7 {
        if min_dx >= 15.0 {
            return crate::model::GRID_MODULE_UNITS / min_dx;
        } else {
            // Passo de sub-grid (ex: 24 px -> 3.0 unidades CADe)
            return crate::model::SUB_GRID_UNITS / min_dx.max(1.0);
        }
    }

    // 2. Procura pares verticais de bornes (mesma coluna X, ex: bobinas A1-A2, contatos simples)
    let mut min_dy = f32::MAX;
    for i in 0..unique_terms.len() {
        for j in (i + 1)..unique_terms.len() {
            let dx = (unique_terms[i].0 - unique_terms[j].0).abs();
            let dy = (unique_terms[i].1 - unique_terms[j].1).abs();
            if dx <= 2.5 && dy >= 8.0 && dy < min_dy {
                min_dy = dy;
            }
        }
    }

    if min_dy < 1e7 {
        if (min_dy - 48.0).abs() <= 5.0 {
            return crate::model::GRID_MODULE_UNITS / 48.0;
        } else if (min_dy - 96.0).abs() <= 5.0 {
            return (crate::model::GRID_MODULE_UNITS * 2.0) / 96.0;
        } else if min_dy >= 35.0 {
            return (crate::model::GRID_MODULE_UNITS * 2.0) / min_dy;
        } else if min_dy >= 15.0 {
            return crate::model::GRID_MODULE_UNITS / min_dy;
        }
    }

    0.125
}

pub fn parse_svg_fill_attr(fill_opt: Option<&str>) -> SvgFill {
    let Some(f) = fill_opt else {
        return SvgFill::None;
    };
    let f = f.trim().to_ascii_lowercase();
    if f.is_empty() || f == "none" {
        SvgFill::None
    } else if f == "black" || f == "#000000" || f == "#000" {
        SvgFill::Solid
    } else if f == "white"
        || f == "#ffffff"
        || f == "#fff"
        || f.contains("white")
        || f.contains("ivory")
    {
        SvgFill::White
    } else {
        SvgFill::Tint
    }
}

pub fn qet_arc_to_polyline(
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    start_deg: f32,
    angle_deg: f32,
) -> Vec<(f32, f32)> {
    let rx = w / 2.0;
    let ry = h / 2.0;
    let cx = x + rx;
    let cy = y + ry;

    let steps = 16;
    let mut points = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let deg = start_deg + angle_deg * t;
        let rad = -deg * std::f32::consts::PI / 180.0;
        points.push((cx + rx * rad.cos(), cy + ry * rad.sin()));
    }
    points
}

/// Lê o próximo número em ponto flutuante de um fluxo de caracteres SVG.
fn read_next_num(chars: &mut std::iter::Peekable<std::str::Chars>) -> Option<f32> {
    while let Some(&c) = chars.peek() {
        if c.is_whitespace() || c == ',' {
            chars.next();
        } else {
            break;
        }
    }
    let mut num_str = String::new();
    while let Some(&c) = chars.peek() {
        if c.is_ascii_digit() || c == '.' {
            num_str.push(c);
            chars.next();
        } else if c == '-' || c == '+' {
            if num_str.is_empty() || num_str.ends_with('e') || num_str.ends_with('E') {
                num_str.push(c);
                chars.next();
            } else {
                break;
            }
        } else if (c == 'e' || c == 'E') && !num_str.is_empty() {
            num_str.push(c);
            chars.next();
        } else {
            break;
        }
    }
    num_str.parse::<f32>().ok()
}

/// Converte um atributo `d` de `<path>` SVG em uma polilinha aproximada `Vec<(f32, f32)>`.
///
/// Suporta:
/// 1. Comandos de arco SVG: `M x1 y1 A rx ry rot large_arc sweep x2 y2`
/// 2. Sequências de linhas retas: `M x y`, `L x y`, `l x y`
/// 3. Curvas cúbicas de Bézier: `C cp1x cp1y cp2x cp2y x y`
fn parse_svg_path_d(d: &str) -> Vec<(f32, f32)> {
    if d.contains('A') || d.contains('a') {
        return parse_svg_arc_d(d);
    }

    let mut pts: Vec<(f32, f32)> = Vec::new();
    let mut current_pt = (0.0f32, 0.0f32);

    let mut chars = d.chars().peekable();
    let mut cmd = 'M';

    while let Some(&c) = chars.peek() {
        if c.is_alphabetic() {
            cmd = c;
            chars.next();
            if cmd == 'Z' || cmd == 'z' {
                if let Some(&first) = pts.first() {
                    pts.push(first);
                }
            }
            continue;
        }
        if c.is_whitespace() || c == ',' {
            chars.next();
            continue;
        }

        match cmd {
            'M' | 'm' => {
                if let (Some(x), Some(y)) = (read_next_num(&mut chars), read_next_num(&mut chars)) {
                    current_pt = if cmd == 'm' && !pts.is_empty() {
                        (current_pt.0 + x, current_pt.1 + y)
                    } else {
                        (x, y)
                    };
                    pts.push(current_pt);
                    cmd = if cmd == 'm' { 'l' } else { 'L' };
                }
            }
            'L' | 'l' => {
                if let (Some(x), Some(y)) = (read_next_num(&mut chars), read_next_num(&mut chars)) {
                    current_pt = if cmd == 'l' {
                        (current_pt.0 + x, current_pt.1 + y)
                    } else {
                        (x, y)
                    };
                    pts.push(current_pt);
                }
            }
            'C' | 'c' => {
                if let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x3), Some(y3)) = (
                    read_next_num(&mut chars),
                    read_next_num(&mut chars),
                    read_next_num(&mut chars),
                    read_next_num(&mut chars),
                    read_next_num(&mut chars),
                    read_next_num(&mut chars),
                ) {
                    let (p0x, p0y) = current_pt;
                    let (cp1x, cp1y) = if cmd == 'c' {
                        (p0x + x1, p0y + y1)
                    } else {
                        (x1, y1)
                    };
                    let (cp2x, cp2y) = if cmd == 'c' {
                        (p0x + x2, p0y + y2)
                    } else {
                        (x2, y2)
                    };
                    let (p3x, p3y) = if cmd == 'c' {
                        (p0x + x3, p0y + y3)
                    } else {
                        (x3, y3)
                    };

                    let steps = 8;
                    for step in 1..=steps {
                        let t = step as f32 / steps as f32;
                        let omt = 1.0 - t;
                        let omt2 = omt * omt;
                        let omt3 = omt2 * omt;
                        let t2 = t * t;
                        let t3 = t2 * t;

                        let px =
                            omt3 * p0x + 3.0 * omt2 * t * cp1x + 3.0 * omt * t2 * cp2x + t3 * p3x;
                        let py =
                            omt3 * p0y + 3.0 * omt2 * t * cp1y + 3.0 * omt * t2 * cp2y + t3 * p3y;
                        pts.push((px, py));
                    }
                    current_pt = (p3x, p3y);
                }
            }
            _ => {
                let _ = read_next_num(&mut chars);
            }
        }
    }

    if pts.is_empty() {
        let tokens: Vec<f32> = d
            .replace(['M', 'L', 'C', 'Z', 'm', 'l', 'c', 'z', ','], " ")
            .split_whitespace()
            .filter_map(|s| s.parse::<f32>().ok())
            .collect();
        for &[x, y] in tokens.as_chunks::<2>().0 {
            pts.push((x, y));
        }
    }

    pts
}

/// Converte um comando SVG `<path d="M x1 y1 A rx ry rot large_arc sweep x2 y2">` em polilinha.
fn parse_svg_arc_d(d: &str) -> Vec<(f32, f32)> {
    let tokens: Vec<f32> = d
        .replace(['M', 'A', 'L', ','], " ")
        .split_whitespace()
        .filter_map(|s| s.parse::<f32>().ok())
        .collect();
    // Formato "M x1 y1 A rx ry 0 large_arc sweep x2 y2" -> 9 números
    if tokens.len() >= 9 {
        let (x1, y1) = (tokens[0], tokens[1]);
        let (mut rx, mut ry) = (tokens[2].abs(), tokens[3].abs());
        let large_arc = tokens[5] > 0.5;
        let sweep = tokens[6] > 0.5;
        let (x2, y2) = (tokens[7], tokens[8]);

        if rx < 0.01 || ry < 0.01 || ((x1 - x2).abs() < 0.01 && (y1 - y2).abs() < 0.01) {
            return vec![(x1, y1), (x2, y2)];
        }

        // Parametrização padrão W3C SVG Endpoint-to-Center Arc
        let dx2 = (x1 - x2) / 2.0;
        let dy2 = (y1 - y2) / 2.0;
        let lambda = (dx2 * dx2) / (rx * rx) + (dy2 * dy2) / (ry * ry);
        if lambda > 1.0 {
            let s = lambda.sqrt();
            rx *= s;
            ry *= s;
        }
        let rx2 = rx * rx;
        let ry2 = ry * ry;
        let num = (rx2 * ry2 - rx2 * dy2 * dy2 - ry2 * dx2 * dx2).max(0.0);
        let den = (rx2 * dy2 * dy2 + ry2 * dx2 * dx2).max(1e-6);
        let sign = if large_arc == sweep { -1.0 } else { 1.0 };
        let coef = sign * (num / den).sqrt();
        let cxp = coef * (rx * dy2 / ry);
        let cyp = coef * (-ry * dx2 / rx);
        let cx = cxp + (x1 + x2) / 2.0;
        let cy = cyp + (y1 + y2) / 2.0;

        let start_ang = ((y1 - cy) / ry).atan2((x1 - cx) / rx);
        let end_ang = ((y2 - cy) / ry).atan2((x2 - cx) / rx);
        let mut d_ang = end_ang - start_ang;
        let two_pi = 2.0 * std::f32::consts::PI;
        if sweep && d_ang < 0.0 {
            d_ang += two_pi;
        } else if !sweep && d_ang > 0.0 {
            d_ang -= two_pi;
        }
        if (large_arc && d_ang.abs() < std::f32::consts::PI)
            || (!large_arc && d_ang.abs() > std::f32::consts::PI)
        {
            if d_ang >= 0.0 {
                d_ang -= two_pi;
            } else {
                d_ang += two_pi;
            }
        }

        let steps = 16;
        let mut pts = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let a = start_ang + d_ang * (i as f32 / steps as f32);
            pts.push((cx + rx * a.cos(), cy + ry * a.sin()));
        }
        return pts;
    }
    Vec::new()
}

fn parse_points(s: &str) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for token in s.split_whitespace() {
        let coords: Vec<&str> = token.split(',').collect();
        if coords.len() == 2 {
            if let (Ok(x), Ok(y)) = (coords[0].parse::<f32>(), coords[1].parse::<f32>()) {
                out.push((x, y));
            }
        }
    }
    out
}
