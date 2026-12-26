//! Um símbolo do utilizador como peça da folha: os bornes, o desenho e a etiqueta.

use super::known::leak;
use super::{base, drawing, slug, terminals_of, MOST_TERMINALS, STEP, UNIT};
use crate::model::symbol::{
    Definition, Symbol, SymbolCategory, SymbolDef, SymbolPin, Terminal, DRAWING_ONLY,
};
use crate::symbols::canonical::CanonicalElement;
use crate::text::failure::Failure;
use crate::text::i18n::AppLanguage;

impl Symbol {
    /// Uma peça nossa como símbolo de uma biblioteca, para o utilizador a mudar.
    pub fn from_ours(def: &SymbolDef, lang: AppLanguage) -> Option<Self> {
        let (idle, active) = def.svg_paths()?;
        let read = |path: &str| {
            let text = crate::symbols::svg_symbol::source(path)?;
            Some(drawing::read(&text).ok()?.write())
        };
        let idle = read(idle)?;
        let active = read(active).filter(|a| *a != idle).unwrap_or_default();
        let name = lang.tr(def.name).to_string();
        Some(Self {
            id: slug(&name),
            name,
            group: lang.tr(def.category.title()).to_string(),
            like: format!("t{}", def.tipo),
            tag: String::new(),
            drawing: idle,
            active,
            terminals: terminals_of(def),
        })
    }

    /// Um dos outros símbolos do programa como símbolo de uma biblioteca: desenho da peça nossa
    /// equivalente ou, se não há uma com os mesmos bornes, só um desenho, igual ao da folha.
    pub fn from_extra(element: &CanonicalElement, lang: AppLanguage) -> Result<Self, Failure> {
        let missing = || crate::failure!("Falta o arquivo do desenho.");
        let file = element.file('0').ok_or_else(missing)?;
        let text = crate::symbols::svg_symbol::source(file).ok_or_else(missing)?;
        let name = lang.qet_name(element);
        let like = crate::symbols::dictionary::native_for_slug(&element.slug);
        let same = like.and_then(|t| Self::from_svg(&text, name, &format!("t{t}")).ok());
        let mut out = match same {
            Some(symbol) => symbol,
            None => {
                let parsed =
                    crate::symbols::svg_symbol::get_parsed_svg(file).ok_or_else(missing)?;
                let sketch = drawing::Sketch::on_sheet(&parsed);
                let mut terminals: Vec<Terminal> = Vec::new();
                for (((x, y), _), terminal) in sketch.marks.iter().zip(&element.terminals) {
                    let (x, y) = (x.round() as i32, y.round() as i32);
                    // Alguns têm dois bornes no mesmo ponto, que é uma ligação só.
                    if !terminals.iter().any(|t| (t.x, t.y) == (x, y)) {
                        let name = terminal.name.clone();
                        terminals.push(Terminal { name, x, y });
                    }
                }
                Self {
                    id: slug(name),
                    name: name.to_string(),
                    drawing: sketch.write(),
                    terminals,
                    ..Default::default()
                }
            }
        };
        out.group = match out.base() {
            Some(def) => lang.tr(def.category.title()).to_string(),
            None => String::new(),
        };
        if let Some(active) = element.files.get(1) {
            let text = crate::symbols::svg_symbol::source(active).ok_or_else(missing)?;
            out = out.with_active(&text).unwrap_or(out);
        }
        Ok(out)
    }

    pub(super) fn base(&self) -> Option<&'static SymbolDef> {
        base(&self.like)
    }

    /// Um símbolo novo a partir de um `.svg`, posto à medida da folha.
    pub fn from_svg(text: &str, name: &str, like: &str) -> Result<Self, Failure> {
        Self::from_sketch(&drawing::read(text)?, name, like)
    }

    fn from_sketch(sketch: &drawing::Sketch, name: &str, like: &str) -> Result<Self, Failure> {
        let base = base(like);
        let fitted = drawing::fit(sketch, base)?;
        Ok(Self {
            id: slug(name),
            name: name.trim().to_string(),
            like: base.map(|_| like.to_string()).unwrap_or_default(),
            drawing: fitted.sketch.write(),
            terminals: fitted.terminals,
            ..Default::default()
        })
    }

    /// O mesmo símbolo como desenho de outra peça nossa, ou só desenho com `like` vazio: os bornes
    /// passam a ser os dela, com o desenho à medida.
    pub fn as_part(&self, like: &str) -> Result<Self, Failure> {
        let mut out = Self {
            like: String::new(),
            ..self.clone()
        };
        let Some(part) = base(like) else {
            return Ok(out);
        };
        let made = |text: &str| -> Result<Self, Failure> {
            let mut sketch = drawing::read(text)?;
            // Os bornes que ele já tem ou, se não servem, as pontas soltas do desenho.
            if self.terminals.len() == part.pins.len() {
                let marks = self.terminals.iter();
                let marks = marks.map(|t| ((t.x as f32, t.y as f32), t.name.clone()));
                let found = std::mem::replace(&mut sketch.marks, marks.collect());
                if let Ok(made) = Self::from_sketch(&sketch, &self.name, like) {
                    return Ok(made);
                }
                sketch.marks = found;
            }
            Self::from_sketch(&sketch, &self.name, like)
        };
        let idle = made(&self.drawing)?;
        out.like = idle.like;
        out.drawing = idle.drawing;
        out.terminals = idle.terminals;
        if !self.active.is_empty() {
            let active = made(&self.active).ok();
            let active = active.filter(|a| a.places() == out.places());
            out.active = active.map(|a| a.drawing).unwrap_or_default();
        }
        Ok(out)
    }

    /// O mesmo símbolo com outro desenho, lido de um `.svg`. Os nomes dos bornes ficam, e o desenho
    /// da peça acionada também, se os bornes estão nos mesmos sítios.
    pub fn redrawn(&self, text: &str) -> Result<Self, Failure> {
        let mut made = Self::from_svg(text, &self.name, &self.like)?;
        if made.terminals.len() == self.terminals.len() {
            for (new, old) in made.terminals.iter_mut().zip(&self.terminals) {
                new.name.clone_from(&old.name);
            }
        }
        let keeps = made.places() == self.places();
        Ok(Self {
            drawing: made.drawing,
            terminals: made.terminals,
            active: if keeps {
                self.active.clone()
            } else {
                String::new()
            },
            ..self.clone()
        })
    }

    /// O mesmo símbolo com este desenho quando a peça está acionada.
    pub fn with_active(&self, text: &str) -> Result<Self, Failure> {
        let made = Self::from_svg(text, &self.name, &self.like)?;
        if made.places() != self.places() {
            return Err(crate::failure!(
                "Os bornes deste desenho não estão nos mesmos lugares que os do outro."
            ));
        }
        Ok(Self {
            active: made.drawing,
            ..self.clone()
        })
    }

    fn places(&self) -> Vec<(i32, i32)> {
        self.terminals.iter().map(|t| (t.x, t.y)).collect()
    }

    /// O símbolo para mostrar numa janela, com os bornes e os nomes deles; `active`: acionado.
    pub fn preview(&self, active: bool, dark: bool) -> Option<String> {
        let read = |text: &str| drawing::read(text).ok();
        let idle = read(&self.drawing)?;
        let other = read(&self.active);
        let sketches: Vec<&drawing::Sketch> = std::iter::once(&idle).chain(&other).collect();
        let area = bounds(&self.terminals, sketches.iter().map(|s| s.area()));
        let clear = |area| sketches.iter().all(|s| s.is_clear(area));
        let text = match active && other.is_some() {
            true => &self.active,
            false => &self.drawing,
        };
        let start = text.find("<g")?;
        let shapes = &text[start..text.rfind("</svg>")?];
        // Margem para os nomes dos bornes.
        let (x, y) = (area.0 * UNIT / 5 - 24, area.1 * UNIT / 5 - 24);
        let (w, h) = (area.2 * UNIT / 5 + 24 - x, area.3 * UNIT / 5 + 24 - y);
        let mut out = format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" \
             viewBox=\"{x} {y} {w} {h}\">{shapes}"
        );
        let mark = if dark { "#60A5FA" } else { "#2563EB" };
        for t in &self.terminals {
            let (lx, ly) = label_corner(t, area, clear);
            let (lx, ly) = (lx * UNIT, ly * UNIT + 15);
            let name = t.name.replace('&', "&amp;").replace('<', "&lt;");
            out += &format!(
                "<circle cx=\"{}\" cy=\"{}\" r=\"3.5\" fill=\"{mark}\"/>\
                 <text x=\"{lx}\" y=\"{ly}\" font-size=\"{LABEL}\" fill=\"{mark}\">{name}</text>",
                t.x, t.y
            );
        }
        out += "</svg>";
        Some(crate::symbols::adapt_svg_colors(&out, dark))
    }

    /// O nome ou, sem ele, o identificador.
    pub fn title(&self) -> &str {
        match self.name.trim() {
            "" => &self.id,
            name => name,
        }
    }

    /// Junta o desenho e as regras da folha num símbolo que ela sabe usar.
    pub(super) fn build(&self, id: &str) -> Result<Definition, Failure> {
        let base = match self.like.trim() {
            "" => None,
            code => Some(base(code).ok_or_else(|| {
                crate::failure!("A peça '{}' não existe ou não aceita outro desenho.", code)
            })?),
        };
        let count = self.terminals.len();
        if let Some(ours) = base.filter(|b| b.pins.len() != count) {
            return Err(crate::failure!(
                "Tem {} bornes, e a peça que imita tem {}.",
                count,
                ours.pins.len()
            ));
        }
        if count > MOST_TERMINALS {
            return Err(crate::failure!(
                "Um símbolo tem no máximo {} bornes.",
                MOST_TERMINALS
            ));
        }
        for (i, t) in self.terminals.iter().enumerate() {
            if t.x % STEP != 0 || t.y % STEP != 0 {
                return Err(crate::failure!(
                    "O borne '{}' está fora da grelha: x e y têm de ser múltiplos de {}.",
                    t.name,
                    STEP
                ));
            }
            if self.terminals[..i].iter().any(|o| (o.x, o.y) == (t.x, t.y)) {
                return Err(crate::failure!("Dois bornes estão no mesmo sítio."));
            }
        }
        let idle = drawing::read(&self.drawing)?;
        let active = match self.active.trim() {
            "" => None,
            text => Some(drawing::read(text)?),
        };
        let key = |state: u8| -> &'static str {
            use std::hash::{BuildHasher, BuildHasherDefault, DefaultHasher};
            let hash = BuildHasherDefault::<DefaultHasher>::default().hash_one((id, self));
            leak(format!("biblioteca:{id}#{hash:016x}.{state}"))
        };
        let command = |key: &'static str| -> &'static [&'static str] {
            let command = leak(format!("{}{key}", crate::symbols::SVG_COMMAND));
            Box::leak(Box::new([command]))
        };
        let idle_key = key(0);
        crate::symbols::svg_symbol::register_parsed_svg(idle_key, idle.symbol());
        let active_key = active.as_ref().map_or(idle_key, |sketch| {
            let key = key(1);
            crate::symbols::svg_symbol::register_parsed_svg(key, sketch.symbol());
            key
        });
        let sketches: Vec<&drawing::Sketch> = std::iter::once(&idle).chain(&active).collect();
        let bounds = bounds(&self.terminals, sketches.iter().map(|s| s.area()));
        let clear = |area| sketches.iter().all(|s| s.is_clear(area));
        let pins = self.terminals.iter().enumerate();
        let pins = pins.map(|(index, t)| SymbolPin {
            index,
            default_label: leak(t.name.trim().to_string()),
            conn_pos: (t.x / UNIT, t.y / UNIT),
            label_pos: label_corner(t, bounds, clear),
        });
        let pins = pins.collect();
        let tag = self.tag.trim();
        let mut def = base.cloned().unwrap_or_else(|| SymbolDef {
            tipo: DRAWING_ONLY,
            category: SymbolCategory::AuxiliaryContacts,
            name: leak(self.title().to_string()),
            short_label: "",
            default_tag: "",
            default_value: "",
            pins: Vec::new(),
            idle_cmds: &[],
            active_cmds: &[],
            bounds,
        });
        if !tag.is_empty() {
            def.default_tag = leak(tag.to_string());
        }
        (def.pins, def.bounds) = (pins, bounds);
        (def.idle_cmds, def.active_cmds) = (command(idle_key), command(active_key));
        Ok(Definition {
            id: id.to_string(),
            symbol: self.clone(),
            def,
        })
    }
}

/// O retângulo de uma peça com os bornes e as caixas dos desenhos, em quintos de unidade.
pub(super) fn bounds(
    terminals: &[Terminal],
    drawings: impl Iterator<Item = (f32, f32, f32, f32)>,
) -> (i32, i32, i32, i32) {
    let area = drawings
        .chain(terminals.iter().map(|t| {
            let (x, y) = (t.x as f32, t.y as f32);
            (x, y, x, y)
        }))
        .reduce(|a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)));
    let (x0, y0, x1, y1) = area.unwrap_or_default();
    let unit = UNIT as f32;
    (
        (x0 / unit).floor() as i32 * 5,
        (y0 / unit).floor() as i32 * 5,
        (x1 / unit).ceil() as i32 * 5,
        (y1 / unit).ceil() as i32 * 5,
    )
}

/// Altura do nome de um borne, nas medidas do desenho.
pub(super) const LABEL: i32 = 13;

/// Canto do nome de um borne, em unidades: ao lado do condutor, do lado de dentro, e do lado que
/// estiver livre do desenho. `clear` diz se um retângulo, nas medidas do desenho, está livre.
pub(super) fn label_corner(
    t: &Terminal,
    bounds: (i32, i32, i32, i32),
    clear: impl Fn((f32, f32, f32, f32)) -> bool,
) -> (i32, i32) {
    let (x, y) = (t.x / UNIT, t.y / UNIT);
    let (x0, y0, x1, y1) = (bounds.0 / 5, bounds.1 / 5, bounds.2 / 5, bounds.3 / 5);
    let width = (t.name.trim().chars().count() as f32 * 1.5).ceil() as i32;
    let side = [y - y0, y1 - y, x - x0, x1 - x];
    let nearest = (0..4).min_by_key(|i| side[*i]).unwrap_or(0);
    let places = match nearest {
        0 => [(x + 1, y), (x - 1 - width, y), (x + 1, y - 3)],
        1 => [(x + 1, y - 3), (x - 1 - width, y - 3), (x + 1, y)],
        2 => [(x, y - 3), (x, y + 1), (x - width, y - 3)],
        _ => [(x - width, y - 3), (x - width, y + 1), (x, y - 3)],
    };
    let free = |&(x, y): &(i32, i32)| {
        let unit = UNIT as f32;
        let (x, y) = (x as f32 * unit, y as f32 * unit);
        clear((x, y + 2.0, x + width as f32 * unit, y + 2.4 * unit))
    };
    places.into_iter().find(free).unwrap_or(places[0])
}
