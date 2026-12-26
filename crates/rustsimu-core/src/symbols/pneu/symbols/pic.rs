//! O desenho de um registo do `PIC.BIN` em SVG, com os bornes na grade.

use ct_parser::escala::terminais;
use ct_parser::pic::{fmt, Comando, Registro, UN_POR_GRADE};

use super::{snap_svg_px, un_para_px, TerminalSimbolo};
use crate::model::{GRID_MODULE_PX_300DPI, GRID_MODULE_UNITS, TERMINAL_RADIUS_PX_300DPI};

/// O manômetro, que durante a simulação troca o ponteiro pela leitura.
const MANOMETRO: &str = "152841.PIC";

type Ponto = (f64, f64);

/// Uma forma, em px a partir da âncora.
enum Forma {
    Linha {
        de: Ponto,
        ate: Ponto,
        /// A espessura, quando não é a do desenho.
        traco: Option<f64>,
    },
    Circulo {
        centro: Ponto,
        raio: f64,
        cheio: bool,
    },
    Caixa {
        canto: Ponto,
        lados: Ponto,
    },
    Caminho(String),
}

pub fn svg_pic_cade_com_terminais(
    rec: &Registro,
    haste_pos: Option<f64>,
    extra_terms: &[TerminalSimbolo],
) -> String {
    let mut formas: Vec<Forma> = rec.comandos.iter().filter_map(forma).collect();
    match haste_pos {
        // No manômetro (152841.PIC), a haste diagonal longa do ponteiro (~86 px)
        // é ocultada durante a simulação (haste_pos > 0) para exibir o visor digital
        // de pressão no centro do círculo, preservando apenas a ponta da seta e o bico inferior.
        Some(pos) if rec.nome == MANOMETRO => {
            let ponteiro = |f: &Forma| matches!(f, Forma::Linha { de, ate, .. } if distancia(*ate, *de) > 30.0);
            formas.retain(|f| !(pos > 0.0 && ponteiro(f)));
        }
        Some(pos) if pos.clamp(0.0, 1.0) > 0.02 => formas.push(Forma::Linha {
            de: (0.0, 0.0),
            ate: (un_para_px(UN_POR_GRADE * 2.5 * pos.clamp(0.0, 1.0)), 0.0),
            traco: Some(3.0),
        }),
        _ => {}
    }
    let bornes = bornes(rec, extra_terms);
    for forma in &mut formas {
        if let Forma::Linha { de, ate, .. } = forma {
            encosta(de, ate, &bornes);
        }
    }

    let mut area = Area::default();
    let mut partes: Vec<String> = formas.iter().map(|f| f.svg(&mut area)).collect();
    let r = f64::from(TERMINAL_RADIUS_PX_300DPI);
    for &(cx, cy) in &bornes {
        area.junta((cx - r, cy - r));
        area.junta((cx + r, cy + r));
        partes.push(format!(
            r#"<circle class="qet-terminal" cx="{}" cy="{}" r="{}" fill="black" stroke="none"/>"#,
            fmt(cx),
            fmt(cy),
            fmt(r)
        ));
    }

    let margem = 4.0;
    let (min_x, min_y) = (area.min.0 - margem, area.min.1 - margem);
    let vw = (area.max.0 + margem - min_x).max(8.0);
    let vh = (area.max.1 + margem - min_y).max(8.0);
    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" data-generator="cade2svg" data-standard="48px" viewBox="{vx} {vy} {vw} {vh}" width="{vw}" height="{vh}">
  <g fill="none" stroke="#000" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
{corpo}
  </g>
</svg>
"##,
        vx = fmt(min_x),
        vy = fmt(min_y),
        vw = fmt(vw),
        vh = fmt(vh),
        corpo = partes.join("\n    "),
    )
}

fn distancia(a: Ponto, b: Ponto) -> f64 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

/// A forma de um comando de desenho; `None` nos que não desenham nada.
fn forma(Comando { op, ps }: &Comando) -> Option<Forma> {
    let px = |i: usize| un_para_px(f64::from(ps[i]));
    let ponto = |i: usize| (px(i), px(i + 1));
    let raio = || px(2).max(0.5);
    Some(match *op {
        1 | 7 => Forma::Linha {
            de: ponto(4),
            ate: ponto(6),
            traco: None,
        },
        3 | 5 => Forma::Circulo {
            centro: ponto(4),
            raio: raio(),
            cheio: *op == 5,
        },
        8 => {
            let ((x1, y1), (x2, y2)) = (ponto(4), ponto(6));
            Forma::Caixa {
                canto: (x1.min(x2), y1.min(y2)),
                lados: ((x2 - x1).abs(), (y2 - y1).abs()),
            }
        }
        4 => {
            let ((cx, cy), r) = (ponto(4), raio());
            let extremo = |i: usize| {
                let angulo = (f64::from(ps[i]) / 1024.0).to_radians();
                (cx + r * angulo.cos(), cy + r * angulo.sin())
            };
            let ((x0, y0), (x1, y1)) = (extremo(0), extremo(1));
            let abertura = (f64::from(ps[1] - ps[0]) / 1024.0).rem_euclid(360.0);
            Forma::Caminho(format!(
                "M {} {} A {r} {r} 0 {} 0 {} {}",
                fmt(x0),
                fmt(y0),
                i32::from(abertura > 180.0),
                fmt(x1),
                fmt(y1),
                r = fmt(r)
            ))
        }
        6 => {
            let [a, b, c, d] = [4, 6, 2, 0].map(|i| format!("{} {}", fmt(px(i)), fmt(px(i + 1))));
            Forma::Caminho(format!("M {a} C {b} {c} {d}"))
        }
        _ => return None,
    })
}

/// Bornes na grade 48 px: os da classe, ou todos os do desenho se não houver classe.
fn bornes(rec: &Registro, extra_terms: &[TerminalSimbolo]) -> Vec<Ponto> {
    if extra_terms.is_empty() {
        let na_grade = |un| snap_svg_px(un_para_px(f64::from(un)));
        let do_desenho = terminais(rec);
        let pontos = do_desenho.iter();
        return pontos
            .map(|t| (na_grade(t.x_un), na_grade(t.y_un)))
            .collect();
    }
    let px_por_unidade = f64::from(GRID_MODULE_PX_300DPI) / f64::from(GRID_MODULE_UNITS);
    let na_grade = |unidades: i32| snap_svg_px(f64::from(unidades) * px_por_unidade);
    let mut bornes: Vec<Ponto> = Vec::new();
    for t in extra_terms {
        let (x, y) = (na_grade(t.x), na_grade(t.y));
        let repetido = |b: &Ponto| (b.0 - x).abs() < 1.0 && (b.1 - y).abs() < 1.0;
        if !bornes.iter().any(repetido) {
            bornes.push((x, y));
        }
    }
    bornes
}

/// Atrai extremidades de linha para o borne mais próximo (≤ 24 px = ½ módulo),
/// sem colapsar linhas curtas (como o pescoço de 14.4 px do manômetro 152841) num único ponto.
fn encosta(de: &mut Ponto, ate: &mut Ponto, bornes: &[Ponto]) {
    let atraido = |p: Ponto| {
        let perto = bornes.iter().map(|b| (distancia(p, *b), *b));
        perto
            .filter(|(d, _)| *d <= f64::from(GRID_MODULE_PX_300DPI) * 0.5)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(p, |(_, borne)| borne)
    };
    let (novo_de, novo_ate) = (atraido(*de), atraido(*ate));
    if distancia(novo_de, novo_ate) > 0.5 {
        (*de, *ate) = (novo_de, novo_ate);
    } else if distancia(*de, novo_de) <= distancia(*ate, novo_ate) {
        *de = novo_de;
    } else {
        *ate = novo_ate;
    }
}

/// O retângulo que leva tudo o que se desenha, a partir da âncora.
#[derive(Default)]
struct Area {
    min: Ponto,
    max: Ponto,
}

impl Area {
    fn junta(&mut self, (x, y): Ponto) {
        self.min = (self.min.0.min(x), self.min.1.min(y));
        self.max = (self.max.0.max(x), self.max.1.max(y));
    }
}

impl Forma {
    fn svg(&self, area: &mut Area) -> String {
        match self {
            Self::Linha { de, ate, traco } => {
                area.junta(*de);
                area.junta(*ate);
                let traco = traco.map(|t| format!(r#" stroke-width="{}""#, fmt(t)));
                format!(
                    r#"<line x1="{}" y1="{}" x2="{}" y2="{}"{}/>"#,
                    fmt(de.0),
                    fmt(de.1),
                    fmt(ate.0),
                    fmt(ate.1),
                    traco.unwrap_or_default()
                )
            }
            Self::Circulo {
                centro: (cx, cy),
                raio,
                cheio,
            } => {
                area.junta((cx - raio, cy - raio));
                area.junta((cx + raio, cy + raio));
                format!(
                    r#"<circle cx="{}" cy="{}" r="{}"{}/>"#,
                    fmt(*cx),
                    fmt(*cy),
                    fmt(*raio),
                    if *cheio { r#" fill="black""# } else { "" }
                )
            }
            Self::Caixa {
                canto: (x, y),
                lados: (w, h),
            } => {
                area.junta((*x, *y));
                area.junta((x + w, y + h));
                format!(
                    r#"<rect x="{}" y="{}" width="{}" height="{}"/>"#,
                    fmt(*x),
                    fmt(*y),
                    fmt(*w),
                    fmt(*h)
                )
            }
            Self::Caminho(d) => format!(r#"<path d="{d}"/>"#),
        }
    }
}
