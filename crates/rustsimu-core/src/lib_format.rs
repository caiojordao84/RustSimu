//! Leitor, escritor e gerenciador de bibliotecas customizadas (`.lib` / `LIBRERIAS.CFG`)
//! do CADe_SIMU, incluindo normalização automática ao grid padronizado (`[G-04]`).
//!
//! RE: `Librerias.cpp` (`0x008aa1b0`, `0x008ab4a0`) e `Simbolo.cpp` (`0x008b50c0`, `0x008b6350`).

use crate::failure::Failure;
use std::path::Path;

use crate::cp1252::{decode_cp1252, encode_cp1252};
use crate::grid_norm::{snap_to_grid, snap_to_subgrid, GRID_STEP, SUB_GRID_STEP};
use crate::symbols::VectorPrimitive;

/// Limite máximo nativo de bibliotecas e símbolos por biblioteca em `Librerias.cpp`.
// RE: 0x008aa3b8 (`cmp $0x14, 0xbe93a0`)
pub const MAX_LIBRARIES: usize = 20;
pub const MAX_SYMBOLS_PER_LIB: usize = 20;

/// Cabeçalho nativo do índice `LIBRERIAS.CFG` e dos arquivos `%s.lib`.
pub const LIBRERIAS_CFG_HEADER: &str = "CADe_SIMU";
pub const LIB_FILE_HEADER: &str = "CADe_SIMU_LIB";

/// Primitiva vetorial editável dentro de um símbolo `.lib` (`DLG 133`, `Simbolo.cpp`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LibPrimitive {
    Linea {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
    },
    Elipse {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
    },
    Arco {
        x1: i32,
        y1: i32,
        x2: i32,
        y2: i32,
        x3: i32,
        y3: i32,
        x4: i32,
        y4: i32,
    },
    Relleno {
        pts: Vec<(i32, i32)>,
    },
    /// Borne / pino de conexão (`NUMERO`) alinhado ao grid padronizado.
    Numero {
        x: i32,
        y: i32,
        label: String,
    },
    Texto {
        x: i32,
        y: i32,
        content: String,
    },
}

impl LibPrimitive {
    pub fn kind_name(&self) -> &'static str {
        match self {
            LibPrimitive::Linea { .. } => "LINEA",
            LibPrimitive::Elipse { .. } => "ELIPSE",
            LibPrimitive::Arco { .. } => "ARCO",
            LibPrimitive::Relleno { .. } => "RELLENO",
            LibPrimitive::Numero { .. } => "NUMERO",
            LibPrimitive::Texto { .. } => "TEXTO",
        }
    }

    fn serialize_line(&self) -> String {
        match self {
            LibPrimitive::Linea { x1, y1, x2, y2 } => format!("LINEA,{x1},{y1},{x2},{y2}"),
            LibPrimitive::Elipse { x1, y1, x2, y2 } => format!("ELIPSE,{x1},{y1},{x2},{y2}"),
            LibPrimitive::Arco {
                x1,
                y1,
                x2,
                y2,
                x3,
                y3,
                x4,
                y4,
            } => format!("ARCO,{x1},{y1},{x2},{y2},{x3},{y3},{x4},{y4}"),
            LibPrimitive::Relleno { pts } => {
                let coords = pts
                    .iter()
                    .map(|(x, y)| format!("{x},{y}"))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("RELLENO,{coords}")
            }
            LibPrimitive::Numero { x, y, label } => {
                let clean = label.replace([',', '\r', '\n'], "_");
                format!("NUMERO,{x},{y},{clean}")
            }
            LibPrimitive::Texto { x, y, content } => {
                let clean = content.replace([',', '\r', '\n'], " ");
                format!("TEXTO,{x},{y},{clean}")
            }
        }
    }

    fn parse_line(line: &str) -> Option<Self> {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            return None;
        }
        let parts: Vec<&str> = trimmed.split(',').collect();
        let head = parts.first()?.trim().to_ascii_uppercase();
        match head.as_str() {
            "LINEA" | "LINE" if parts.len() >= 5 => Some(LibPrimitive::Linea {
                x1: parts[1].trim().parse().ok()?,
                y1: parts[2].trim().parse().ok()?,
                x2: parts[3].trim().parse().ok()?,
                y2: parts[4].trim().parse().ok()?,
            }),
            "ELIPSE" | "ELIP" if parts.len() >= 5 => Some(LibPrimitive::Elipse {
                x1: parts[1].trim().parse().ok()?,
                y1: parts[2].trim().parse().ok()?,
                x2: parts[3].trim().parse().ok()?,
                y2: parts[4].trim().parse().ok()?,
            }),
            "ARCO" if parts.len() >= 9 => Some(LibPrimitive::Arco {
                x1: parts[1].trim().parse().ok()?,
                y1: parts[2].trim().parse().ok()?,
                x2: parts[3].trim().parse().ok()?,
                y2: parts[4].trim().parse().ok()?,
                x3: parts[5].trim().parse().ok()?,
                y3: parts[6].trim().parse().ok()?,
                x4: parts[7].trim().parse().ok()?,
                y4: parts[8].trim().parse().ok()?,
            }),
            "RELLENO" | "POLI" if parts.len() >= 7 => {
                let mut pts = Vec::new();
                for pair in parts[1..].as_chunks::<2>().0 {
                    let x = pair[0].trim().parse().ok()?;
                    let y = pair[1].trim().parse().ok()?;
                    pts.push((x, y));
                }
                Some(LibPrimitive::Relleno { pts })
            }
            "NUMERO" if parts.len() >= 4 => Some(LibPrimitive::Numero {
                x: parts[1].trim().parse().ok()?,
                y: parts[2].trim().parse().ok()?,
                label: parts[3..].join(",").trim().to_string(),
            }),
            "TEXTO" | "TEXT" if parts.len() >= 4 => Some(LibPrimitive::Texto {
                x: parts[1].trim().parse().ok()?,
                y: parts[2].trim().parse().ok()?,
                content: parts[3..].join(",").trim().to_string(),
            }),
            _ => None,
        }
    }

    fn bounds_points(&self, out: &mut Vec<(i32, i32)>) {
        match self {
            LibPrimitive::Linea { x1, y1, x2, y2 } | LibPrimitive::Elipse { x1, y1, x2, y2 } => {
                out.push((*x1, *y1));
                out.push((*x2, *y2));
            }
            LibPrimitive::Arco { x1, y1, x2, y2, .. } => {
                out.push((*x1, *y1));
                out.push((*x2, *y2));
            }
            LibPrimitive::Relleno { pts } => out.extend_from_slice(pts),
            LibPrimitive::Numero { x, y, .. } | LibPrimitive::Texto { x, y, .. } => {
                out.push((*x, *y));
            }
        }
    }

    fn transform(&mut self, ox: i32, oy: i32, target_ox: i32, target_oy: i32, beta: f32) {
        let map_x = |v: i32| -> i32 { target_ox + ((v - ox) as f32 * beta).round() as i32 };
        let map_y = |v: i32| -> i32 { target_oy + ((v - oy) as f32 * beta).round() as i32 };
        match self {
            LibPrimitive::Linea { x1, y1, x2, y2 } | LibPrimitive::Elipse { x1, y1, x2, y2 } => {
                *x1 = map_x(*x1);
                *y1 = map_y(*y1);
                *x2 = map_x(*x2);
                *y2 = map_y(*y2);
            }
            LibPrimitive::Arco {
                x1,
                y1,
                x2,
                y2,
                x3,
                y3,
                x4,
                y4,
            } => {
                *x1 = map_x(*x1);
                *y1 = map_y(*y1);
                *x2 = map_x(*x2);
                *y2 = map_y(*y2);
                *x3 = map_x(*x3);
                *y3 = map_y(*y3);
                *x4 = map_x(*x4);
                *y4 = map_y(*y4);
            }
            LibPrimitive::Relleno { pts } => {
                for (px, py) in pts.iter_mut() {
                    *px = map_x(*px);
                    *py = map_y(*py);
                }
            }
            LibPrimitive::Numero { x, y, .. } => {
                *x = snap_to_subgrid(map_x(*x));
                *y = snap_to_subgrid(map_y(*y));
            }
            LibPrimitive::Texto { x, y, .. } => {
                *x = map_x(*x);
                *y = map_y(*y);
            }
        }
    }
}

/// Definição de um símbolo personalizado armazenado em biblioteca `.lib`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomSymbol {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub primitives: Vec<LibPrimitive>,
}

impl Default for CustomSymbol {
    fn default() -> Self {
        Self::new_sample("Bloco Auxiliar")
    }
}

impl CustomSymbol {
    /// Cria um símbolo didático de exemplo já alinhado ao grid `6u` / `3u`.
    pub fn new_sample(name: &str) -> Self {
        Self {
            name: name.to_string(),
            width: 18,
            height: 18,
            primitives: vec![
                LibPrimitive::Linea {
                    x1: 3,
                    y1: 3,
                    x2: 15,
                    y2: 3,
                },
                LibPrimitive::Linea {
                    x1: 15,
                    y1: 3,
                    x2: 15,
                    y2: 15,
                },
                LibPrimitive::Linea {
                    x1: 15,
                    y1: 15,
                    x2: 3,
                    y2: 15,
                },
                LibPrimitive::Linea {
                    x1: 3,
                    y1: 15,
                    x2: 3,
                    y2: 3,
                },
                LibPrimitive::Numero {
                    x: 9,
                    y: 0,
                    label: "1".to_string(),
                },
                LibPrimitive::Numero {
                    x: 9,
                    y: 18,
                    label: "2".to_string(),
                },
                LibPrimitive::Texto {
                    x: 6,
                    y: 9,
                    content: "U".to_string(),
                },
            ],
        }
    }

    /// Retorna todos os pinos (`NUMERO`) do símbolo em coordenadas de mundo `.lib` (unidades CADe).
    pub fn pins(&self) -> Vec<(i32, i32, &str)> {
        self.primitives
            .iter()
            .filter_map(|p| match p {
                LibPrimitive::Numero { x, y, label } => Some((*x, *y, label.as_str())),
                _ => None,
            })
            .collect()
    }

    /// Gera um SVG padronizado a 300 DPI (`data-standard="48px"`, terminais `r="4.0"`).
    pub fn to_svg_48px(&self) -> String {
        let s = 8.0f32; // 1u CADe = 8.0 px a 300 DPI (6u = 48px)
        let mut pts = Vec::new();
        for p in &self.primitives {
            p.bounds_points(&mut pts);
        }
        let (min_u_x, min_u_y, max_u_x, max_u_y) = if pts.is_empty() {
            (0, 0, self.width.max(12), self.height.max(12))
        } else {
            let mut lx = i32::MAX;
            let mut ly = i32::MAX;
            let mut hx = i32::MIN;
            let mut hy = i32::MIN;
            for &(px, py) in &pts {
                lx = lx.min(px);
                ly = ly.min(py);
                hx = hx.max(px);
                hy = hy.max(py);
            }
            (lx, ly, hx.max(lx + 6), hy.max(ly + 6))
        };

        let margin = 16.0f32;
        let vx = min_u_x as f32 * s - margin;
        let vy = min_u_y as f32 * s - margin;
        let vw = ((max_u_x - min_u_x) as f32 * s + margin * 2.0).max(48.0);
        let vh = ((max_u_y - min_u_y) as f32 * s + margin * 2.0).max(48.0);

        let mut svg = String::new();
        svg.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
        svg.push_str(&format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{vw:.1}\" height=\"{vh:.1}\" viewBox=\"{vx:.1} {vy:.1} {vw:.1} {vh:.1}\" data-generator=\"cade2svg\" data-standard=\"48px\">\n"
        ));
        svg.push_str(&format!("  <title>{}</title>\n", self.name));
        svg.push_str(
            "  <g stroke=\"#111827\" stroke-width=\"2.4\" fill=\"none\" stroke-linecap=\"round\" stroke-linejoin=\"round\">\n",
        );

        for prim in &self.primitives {
            match prim {
                LibPrimitive::Linea { x1, y1, x2, y2 } => {
                    svg.push_str(&format!(
                        "    <line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" />\n",
                        *x1 as f32 * s,
                        *y1 as f32 * s,
                        *x2 as f32 * s,
                        *y2 as f32 * s
                    ));
                }
                LibPrimitive::Elipse { x1, y1, x2, y2 } => {
                    let cx = (*x1 + *x2) as f32 * 0.5 * s;
                    let cy = (*y1 + *y2) as f32 * 0.5 * s;
                    let rx = (*x2 - *x1).abs().max(1) as f32 * 0.5 * s;
                    let ry = (*y2 - *y1).abs().max(1) as f32 * 0.5 * s;
                    svg.push_str(&format!(
                        "    <ellipse cx=\"{cx:.1}\" cy=\"{cy:.1}\" rx=\"{rx:.1}\" ry=\"{ry:.1}\" />\n"
                    ));
                }
                LibPrimitive::Arco {
                    x1,
                    y1,
                    x2,
                    y2,
                    x3,
                    y3,
                    x4,
                    y4,
                } => {
                    let geom = VectorPrimitive::arc_geometry(
                        *x1 * 5,
                        *y1 * 5,
                        *x2 * 5,
                        *y2 * 5,
                        *x3 * 5,
                        *y3 * 5,
                        *x4 * 5,
                        *y4 * 5,
                    );
                    let f = 1.6f32;
                    let large = if geom.large_arc { 1 } else { 0 };
                    svg.push_str(&format!(
                        "    <path d=\"M {:.2} {:.2} A {:.2} {:.2} 0 {large} 0 {:.2} {:.2}\" />\n",
                        geom.start_x * f,
                        geom.start_y * f,
                        geom.rx * f,
                        geom.ry * f,
                        geom.end_x * f,
                        geom.end_y * f
                    ));
                }
                LibPrimitive::Relleno { pts } => {
                    let pts_str = pts
                        .iter()
                        .map(|(x, y)| format!("{:.1},{:.1}", *x as f32 * s, *y as f32 * s))
                        .collect::<Vec<_>>()
                        .join(" ");
                    svg.push_str(&format!(
                        "    <polygon points=\"{pts_str}\" fill=\"#cbd5e1\" fill-opacity=\"0.55\" />\n"
                    ));
                }
                LibPrimitive::Texto { x, y, content } => {
                    svg.push_str(&format!(
                        "    <text x=\"{:.1}\" y=\"{:.1}\" font-size=\"14\" fill=\"#111827\" stroke=\"none\">{content}</text>\n",
                        *x as f32 * s,
                        *y as f32 * s
                    ));
                }
                LibPrimitive::Numero { x, y, label } => {
                    svg.push_str(&format!(
                        "    <circle class=\"qet-terminal\" cx=\"{:.1}\" cy=\"{:.1}\" r=\"4.0\" fill=\"#dc2626\" stroke=\"none\" data-label=\"{label}\" />\n",
                        *x as f32 * s,
                        *y as f32 * s
                    ));
                }
            }
        }

        svg.push_str("  </g>\n</svg>\n");
        svg
    }
}

/// Biblioteca `.lib` contendo até `MAX_SYMBOLS_PER_LIB` símbolos customizados.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CustomLibrary {
    pub name: String,
    pub symbols: Vec<CustomSymbol>,
}

impl CustomLibrary {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            symbols: Vec::new(),
        }
    }
}

/// `[G-04]` Redimensiona automaticamente um símbolo customizado `.lib` para o grid `6.0 u` / `3.0 u`.
///
/// Detecta o menor passo diferente de zero entre pinos `NUMERO` e aplica o fator
/// `beta = 6.0 / delta` (mantendo `beta = 1.0` quando já está exatamente no sub-grid `3.0 u`
/// ou no módulo `6.0 u`) sobre todas as primitivas (`LINEA`, `ELIPSE`, `ARCO`, `RELLENO`,
/// `NUMERO`, `TEXTO`), alinhando a origem ao sub-grid `3.0 u`. Retorna o fator `beta` aplicado.
pub fn normalize_custom_symbol_to_grid(sym: &mut CustomSymbol) -> f32 {
    let pins: Vec<(i32, i32)> = sym
        .primitives
        .iter()
        .filter_map(|p| match p {
            LibPrimitive::Numero { x, y, .. } => Some((*x, *y)),
            _ => None,
        })
        .collect();

    let mut min_delta: Option<i32> = None;
    for i in 0..pins.len() {
        for j in (i + 1)..pins.len() {
            let dx = (pins[i].0 - pins[j].0).abs();
            let dy = (pins[i].1 - pins[j].1).abs();
            for d in [dx, dy] {
                if d > 0 {
                    min_delta = Some(match min_delta {
                        Some(cur) => cur.min(d),
                        None => d,
                    });
                }
            }
        }
    }

    let delta = min_delta.unwrap_or(GRID_STEP) as f32;
    let beta =
        if (delta - SUB_GRID_STEP as f32).abs() < 1e-3 || (delta - GRID_STEP as f32).abs() < 1e-3 {
            1.0
        } else {
            (GRID_STEP as f32 / delta).clamp(0.1, 12.0)
        };

    let mut all_pts = Vec::new();
    for p in &sym.primitives {
        p.bounds_points(&mut all_pts);
    }

    let (orig_x, orig_y) = if let Some(&(px, py)) = pins.first() {
        (px, py)
    } else if let Some(&(fx, fy)) = all_pts.first() {
        (fx, fy)
    } else {
        (0, 0)
    };

    let target_ox = snap_to_subgrid((orig_x as f32 * beta).round() as i32);
    let target_oy = snap_to_subgrid((orig_y as f32 * beta).round() as i32);

    for prim in &mut sym.primitives {
        prim.transform(orig_x, orig_y, target_ox, target_oy, beta);
    }

    sym.width = snap_to_grid(((sym.width.max(6) as f32) * beta).round() as i32).max(GRID_STEP);
    sym.height = snap_to_grid(((sym.height.max(6) as f32) * beta).round() as i32).max(GRID_STEP);

    beta
}

/// Faz o parsing de `LIBRERIAS.CFG` (`"CADe_SIMU*<lib1>*<lib2>*#"` em CP-1252).
// RE: 0x008aa1b0 (`LIBRERIAS.CFG`, prefixo `CADe_SIMU`, delimitador `*`, terminador `#`, máx 20)
pub fn parse_librerias_cfg(bytes: &[u8]) -> Result<Vec<String>, Failure> {
    let text = decode_cp1252(bytes);
    if !text.starts_with(LIBRERIAS_CFG_HEADER) {
        return Err(crate::failure!(
            "Arquivo LIBRERIAS.CFG inválido: cabeçalho 'CADe_SIMU' ausente."
        ));
    }
    let body = &text[LIBRERIAS_CFG_HEADER.len()..];
    let mut libs = Vec::new();
    for raw in body.split('*') {
        let stop_at_hash = raw.split('#').next().unwrap_or("").trim();
        if !stop_at_hash.is_empty() {
            libs.push(stop_at_hash.to_string());
            if libs.len() >= MAX_LIBRARIES {
                break;
            }
        }
        if raw.contains('#') {
            break;
        }
    }
    Ok(libs)
}

/// Serializa a lista de bibliotecas para `LIBRERIAS.CFG` em CP-1252.
pub fn serialize_librerias_cfg(names: &[String]) -> Result<Vec<u8>, Failure> {
    if names.len() > MAX_LIBRARIES {
        return Err(crate::failure!(
            "Excedido o número máximo de bibliotecas ({}).",
            MAX_LIBRARIES
        ));
    }
    let mut out = String::from(LIBRERIAS_CFG_HEADER);
    for name in names {
        let clean = name.trim().replace(['*', '#'], "");
        if !clean.is_empty() {
            out.push('*');
            out.push_str(&clean);
        }
    }
    out.push_str("*#");
    Ok(encode_cp1252(&out))
}

/// Faz o parsing de um arquivo `%s.lib`, validando o cabeçalho `"CADe_SIMU_LIB"`
/// e aplicando `[G-04]` automaticamente em cada símbolo importado.
// RE: 0x008aa4d2..0x008ab649 (`"\"%.s.lib\" No es una librerias CADe_SIMU "`)
pub fn parse_lib_bytes(lib_name: &str, bytes: &[u8]) -> Result<CustomLibrary, Failure> {
    let text = decode_cp1252(bytes);
    let mut lines = text.lines();
    let first_line = lines.next().unwrap_or("").trim();
    if !first_line.starts_with(LIB_FILE_HEADER) {
        return Err(crate::failure!(
            "'{}.lib' não é uma biblioteca CADe_SIMU válida.",
            lib_name
        ));
    }

    let mut lib = CustomLibrary::new(lib_name);
    let mut current: Option<CustomSymbol> = None;

    for raw_line in lines {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(rest) = line.strip_prefix("@SYM*") {
            if let Some(mut sym) = current.take() {
                normalize_custom_symbol_to_grid(&mut sym);
                if lib.symbols.len() < MAX_SYMBOLS_PER_LIB {
                    lib.symbols.push(sym);
                }
            }
            let parts: Vec<&str> = rest.split('*').collect();
            let name = parts
                .first()
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .unwrap_or("Simbolo")
                .to_string();
            let width = parts
                .get(1)
                .and_then(|s| s.trim().parse::<i32>().ok())
                .unwrap_or(18);
            let height = parts
                .get(2)
                .and_then(|s| s.trim().parse::<i32>().ok())
                .unwrap_or(18);
            current = Some(CustomSymbol {
                name,
                width,
                height,
                primitives: Vec::new(),
            });
            continue;
        }

        if let Some(prim) = LibPrimitive::parse_line(line) {
            if current.is_none() {
                current = Some(CustomSymbol {
                    name: format!("Simbolo {}", lib.symbols.len() + 1),
                    width: 18,
                    height: 18,
                    primitives: Vec::new(),
                });
            }
            if let Some(ref mut sym) = current {
                sym.primitives.push(prim);
            }
        }
    }

    if let Some(mut sym) = current {
        normalize_custom_symbol_to_grid(&mut sym);
        if lib.symbols.len() < MAX_SYMBOLS_PER_LIB {
            lib.symbols.push(sym);
        }
    }

    Ok(lib)
}

/// Serializa uma biblioteca `%s.lib` em bytes CP-1252 compatíveis com o parser nativo.
pub fn serialize_lib_bytes(lib: &CustomLibrary) -> Result<Vec<u8>, Failure> {
    if lib.symbols.len() > MAX_SYMBOLS_PER_LIB {
        return Err(crate::failure!(
            "Excedido o número máximo de símbolos na biblioteca ({}).",
            MAX_SYMBOLS_PER_LIB
        ));
    }
    let mut out = String::from(LIB_FILE_HEADER);
    for sym in &lib.symbols {
        out.push('*');
        out.push_str(&sym.name.replace(['*', '#'], "_"));
    }
    out.push_str("*#\n");

    for sym in &lib.symbols {
        let clean_name = sym.name.replace(['*', '#'], "_");
        out.push_str(&format!(
            "@SYM*{clean_name}*{}*{}*{}\n",
            sym.width,
            sym.height,
            sym.primitives.len()
        ));
        for prim in &sym.primitives {
            out.push_str(&prim.serialize_line());
            out.push('\n');
        }
    }

    Ok(encode_cp1252(&out))
}

/// Gerenciador de bibliotecas `.lib` em memória e em disco (`DLG 132`, `Librerias.cpp`).
#[derive(Debug, Clone)]
pub struct LibraryManager {
    pub libraries: Vec<CustomLibrary>,
}

impl Default for LibraryManager {
    fn default() -> Self {
        Self::new_default()
    }
}

impl LibraryManager {
    pub fn new_default() -> Self {
        let mut lib = CustomLibrary::new("Usuario");
        lib.symbols.push(CustomSymbol::new_sample("Bloco Auxiliar"));
        Self {
            libraries: vec![lib],
        }
    }

    pub fn load_from_dir(dir: &Path) -> Result<Self, Failure> {
        let cfg_path = dir.join("LIBRERIAS.CFG");
        let cfg_bytes = std::fs::read(&cfg_path)
            .map_err(|e| crate::failure!("Falha ao ler '{}': {}", cfg_path.display(); e))?;
        let names = parse_librerias_cfg(&cfg_bytes)?;
        let mut libraries = Vec::with_capacity(names.len());
        for name in names {
            let lib_path = dir.join(format!("{name}.lib"));
            let lib_bytes = std::fs::read(&lib_path)
                .map_err(|e| crate::failure!("Falha ao ler '{}': {}", lib_path.display(); e))?;
            libraries.push(parse_lib_bytes(&name, &lib_bytes)?);
        }
        Ok(Self { libraries })
    }

    pub fn save_to_dir(&self, dir: &Path) -> Result<(), Failure> {
        std::fs::create_dir_all(dir)
            .map_err(|e| crate::failure!("Falha ao criar a pasta '{}': {}", dir.display(); e))?;
        let names: Vec<String> = self.libraries.iter().map(|l| l.name.clone()).collect();
        let cfg_bytes = serialize_librerias_cfg(&names)?;
        std::fs::write(dir.join("LIBRERIAS.CFG"), cfg_bytes)
            .map_err(|e| crate::failure!("Falha ao gravar '{}': {}", "LIBRERIAS.CFG"; e))?;

        for lib in &self.libraries {
            let bytes = serialize_lib_bytes(lib)?;
            std::fs::write(dir.join(format!("{}.lib", lib.name)), bytes).map_err(
                |e| crate::failure!("Falha ao gravar '{}': {}", format!("{}.lib", lib.name); e),
            )?;
        }
        Ok(())
    }

    pub fn create_library(&mut self, name: &str) -> Result<usize, Failure> {
        let clean = name.trim();
        if clean.is_empty() {
            return Err(crate::failure!("Informe um nome válido para a biblioteca."));
        }
        if self.libraries.len() >= MAX_LIBRARIES {
            return Err(crate::failure!(
                "Limite máximo de {} bibliotecas atingido.",
                MAX_LIBRARIES
            ));
        }
        if self
            .libraries
            .iter()
            .any(|l| l.name.eq_ignore_ascii_case(clean))
        {
            return Err(crate::failure!("Essa biblioteca já existe."));
        }
        self.libraries.push(CustomLibrary::new(clean));
        Ok(self.libraries.len() - 1)
    }

    pub fn delete_library(&mut self, idx: usize) -> Result<(), Failure> {
        if self.libraries.len() <= 1 {
            return Err(crate::failure!("Mantenha ao menos uma biblioteca ativa."));
        }
        if idx >= self.libraries.len() {
            return Err(crate::failure!("Biblioteca selecionada inválida."));
        }
        self.libraries.remove(idx);
        Ok(())
    }

    pub fn upsert_symbol(&mut self, lib_idx: usize, sym: CustomSymbol) -> Result<usize, Failure> {
        let lib = self
            .libraries
            .get_mut(lib_idx)
            .ok_or_else(|| crate::failure!("Biblioteca selecionada inválida."))?;
        if let Some(pos) = lib
            .symbols
            .iter()
            .position(|s| s.name.eq_ignore_ascii_case(&sym.name))
        {
            lib.symbols[pos] = sym;
            Ok(pos)
        } else {
            if lib.symbols.len() >= MAX_SYMBOLS_PER_LIB {
                return Err(crate::failure!(
                    "Limite máximo de {} símbolos na biblioteca atingido.",
                    MAX_SYMBOLS_PER_LIB
                ));
            }
            lib.symbols.push(sym);
            Ok(lib.symbols.len() - 1)
        }
    }

    pub fn delete_symbol(&mut self, lib_idx: usize, sym_idx: usize) -> Result<(), Failure> {
        let lib = self
            .libraries
            .get_mut(lib_idx)
            .ok_or_else(|| crate::failure!("Biblioteca selecionada inválida."))?;
        if sym_idx >= lib.symbols.len() {
            return Err(crate::failure!("Símbolo selecionado inválido."));
        }
        lib.symbols.remove(sym_idx);
        Ok(())
    }
}
