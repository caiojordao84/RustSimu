//! Que peça é e quanto ocupa: o nome, o código, se é uma peça que se compra, e a caixa dela.

use crate::model::symbol::DRAWING_ONLY;
use crate::model::SchematicItem;
use crate::text::i18n::AppLanguage;

/// Caixa que uma peça, fio ou texto ocupa na folha: `(x1, y1, x2, y2)` com folga.
pub fn item_bounds(item: &crate::model::SchematicItem) -> (i32, i32, i32, i32) {
    if item.is_wire() {
        let min_x = item.x1.min(item.x2) - 2;
        let max_x = item.x1.max(item.x2) + 2;
        let min_y = item.y1.min(item.y2) - 2;
        let max_y = item.y1.max(item.y2) + 2;
        (min_x, min_y, max_x, max_y)
    } else if item.is_graphic_object() {
        let min_x = item.x1.min(item.x2) - 2;
        let max_x = item.x1.max(item.x2).max(min_x + 4) + 2;
        let min_y = item.y1.min(item.y2) - 2;
        let max_y = item.y1.max(item.y2).max(min_y + 4) + 2;
        (min_x, min_y, max_x, max_y)
    } else if item.tipo == 8 {
        item.text_world_bounds()
    } else if let Some(sym) = crate::symbols::symbol_of(item) {
        let (bx1, by1, bx2, by2) = (
            sym.bounds.0 / 5,
            sym.bounds.1 / 5,
            sym.bounds.2 / 5,
            sym.bounds.3 / 5,
        );
        let (p1x, p1y) = crate::model::transform_offset(bx1, by1, item.orientation);
        let (p2x, p2y) = crate::model::transform_offset(bx2, by2, item.orientation);
        let min_x = item.x1 + p1x.min(p2x) - 2;
        let max_x = item.x1 + p1x.max(p2x) + 2;
        let min_y = item.y1 + p1y.min(p2y) - 2;
        let max_y = item.y1 + p1y.max(p2y) + 2;
        (min_x, min_y, max_x, max_y)
    } else if let Some(qet_type) = item.symbol_id_or_slug() {
        crate::symbols::pneu::palette::ensure_svg_registrados();
        let drawing = crate::symbols::pneu::valvulas_fixas::desenho_da_peca(item, qet_type);
        if let Some(parsed) = crate::symbols::svg_symbol::get_parsed_svg(&drawing) {
            let (vx, vy, vw, vh) = parsed.view_box;
            let s = parsed.scale_factor();
            let (scale_vx, scale_vy, scale_vw, scale_vh) = (vx * s, vy * s, vw * s, vh * s);
            let (p1x, p1y) =
                crate::model::transform_offset_f32(scale_vx, scale_vy, item.orientation);
            let (p2x, p2y) = crate::model::transform_offset_f32(
                scale_vx + scale_vw,
                scale_vy + scale_vh,
                item.orientation,
            );
            let min_x = item.x1 + p1x.min(p2x).round() as i32 - 3;
            let max_x = item.x1 + p1x.max(p2x).round() as i32 + 3;
            let min_y = item.y1 + p1y.min(p2y).round() as i32 - 3;
            let max_y = item.y1 + p1y.max(p2y).round() as i32 + 3;
            (min_x, min_y, max_x, max_y)
        } else {
            (item.x1 - 6, item.y1 - 6, item.x1 + 6, item.y1 + 6)
        }
    } else if item.is_junction() {
        (item.x1 - 3, item.y1 - 3, item.x1 + 3, item.y1 + 3)
    } else {
        (item.x1 - 6, item.y1 - 6, item.x1 + 6, item.y1 + 6)
    }
}

/// A peça é só um desenho de uma biblioteca: tem bornes, mas não faz nada na simulação.
pub fn is_drawing(item: &SchematicItem) -> bool {
    item.tipo == DRAWING_ONLY && item.library.is_some()
}

/// Código estável do tipo de peça e nome para a lista.
pub(crate) fn identity(item: &SchematicItem) -> (String, String) {
    if !matches!(item.tipo, 0 | 20000) {
        if let Some(sym) = crate::symbols::find_symbol_ref(item.tipo) {
            let name = match item.tipo {
                9000 => "Contator / relé".to_string(),
                _ => sym.name.to_string(),
            };
            return (format!("t{}", item.tipo), name);
        }
        return (format!("t{}", item.tipo), format!("Peça {}", item.tipo));
    }
    if let Some(link) = &item.library {
        let name = link.symbol().map_or(link.key(), |s| s.name);
        return (format!("b{}", link.key()), name.to_string());
    }
    let Some(symbol) = item.symbol_id_or_slug() else {
        return (format!("t{}", item.tipo), "Peça".into());
    };
    if let Some(c) = crate::symbols::pneu::valvula::ConfigValvula::de_codigo(symbol) {
        return (format!("v{}", c.codigo()), c.descricao());
    }
    let class = symbol.trim().to_ascii_uppercase();
    // As peças da paleta de fluidos guardam a classe nos dois campos.
    if item.qet_type.as_deref() == item.symbol_id.as_deref() {
        if let Some(c) =
            crate::symbols::dictionary::global_concept_dictionary().get_by_fluidsim_class(&class)
        {
            return (format!("c{class}"), c.name_pt.clone());
        }
    }
    if let Some(el) = crate::symbols::canonical::global_dictionary().and_then(|d| d.get(symbol)) {
        return (format!("q{}", el.slug), el.name_pt.clone());
    }
    if let Some(c) =
        crate::symbols::dictionary::global_concept_dictionary().get_by_fluidsim_class(&class)
    {
        return (format!("c{class}"), c.name_pt.clone());
    }
    (format!("s{symbol}"), symbol.to_string())
}

/// Nome da peça como aparece na lista.
pub fn part_name(item: &SchematicItem) -> String {
    identity(item).1
}

/// Peça que se compra: tudo menos fios, tubos, ligações, textos, figuras e alimentações.
pub fn is_part(item: &SchematicItem) -> bool {
    if item.is_wire() || item.is_junction() || item.is_graphic() {
        return false;
    }
    // Alimentações: são pontos de ligação à rede, não aparelhos.
    if matches!(item.tipo, 3000..=3011 | 3015 | 3033 | 3034) {
        return false;
    }
    if crate::symbols::identity::is_drawing(item) {
        return true;
    }
    if matches!(item.tipo, 0 | 20000) {
        let Some(symbol) = item.symbol_id_or_slug() else {
            return false;
        };
        // Uma escala no papel, e não uma peça.
        if symbol == crate::symbols::pneu::regua::REGUA {
            return false;
        }
        // As caixas de posição soltas desenham uma válvula; não são uma peça cada uma.
        if let Some(Err(())) = crate::symbols::pneu::qet_hidraulico::simbolo_do_item(item) {
            let slug = crate::symbols::canonical::global_dictionary()
                .and_then(|d| d.get(symbol))
                .map(|e| e.slug.clone())
                .unwrap_or_default();
            if slug.starts_with(|c: char| c.is_ascii_digit()) {
                return false;
            }
        }
    }
    true
}

impl SchematicItem {
    /// Verifica se este item é um sinaleiro luminoso / lâmpada indicadora / piloto.
    /// Contatos auxiliares (7000..=7015) NUNCA são sinalizadores luminosos.
    pub fn is_lamp_or_signaling(&self) -> bool {
        if (7000..=7015).contains(&self.tipo) {
            return false;
        }
        if matches!(self.tipo, 9008..=9013) {
            return true;
        }
        if let Some(ref qet) = self.qet_type {
            let lower = qet.to_lowercase();
            if lower.contains("voyant")
                || lower.contains("lamp")
                || lower.contains("light")
                || lower.contains("pilot")
                || lower.contains("sinaleiro")
                || lower.contains("sinalizador")
                || lower.contains("indicator")
            {
                return true;
            }
        }
        crate::symbols::find_symbol(self.tipo)
            .map(|s| {
                let n = s.name.to_lowercase();
                let sl = s.short_label.to_lowercase();
                n.contains("sinaleiro")
                    || n.contains("piloto")
                    || n.contains("lâmpada")
                    || n.contains("lampada")
                    || n.contains("lamp")
                    || n.contains("sinalizador")
                    || n.contains("indicador")
                    || n.contains("voyant")
                    || sl.contains("piloto")
                    || sl.contains("lamp")
            })
            .unwrap_or(false)
    }

    pub fn new_symbol(id: i32, tipo: i32, x: i32, y: i32, tag: impl Into<String>) -> Self {
        let tag_str = tag.into();
        let mut pins: [String; 9] = Default::default();
        if let Some(sym) = crate::symbols::find_symbol(tipo) {
            for (i, p) in sym.pins.iter().enumerate().take(9) {
                pins[i] = p.default_label.to_string();
            }
        }
        Self {
            id,
            tipo,
            tag: tag_str,
            value: String::new(),
            pins,
            pin_visibility: [1; 9],
            x1: x,
            y1: y,
            x2: 0,
            y2: 0,
            aux_coords: [0, 0, 0, 0],
            color: 0,
            orientation: 0,
            subvariant: 0,
            show_tag: 1,
            show_value: 0,
            extra_int1: 0,
            extra_int2: 0,
            trailing_str: String::new(),
            qet_type: None,
            qet_uuid: None,
            symbol_id: None,
            symbol_state: None,
            group_id: None,
            function: None,
            concept_id: None,
            section: None,
            length_cm: None,
            article: None,
            library: None,
            picture: None,
            params: Default::default(),
        }
    }
}

impl AppLanguage {
    pub fn part_name(self, item: &crate::model::SchematicItem) -> String {
        self.localize_part(item, &crate::symbols::identity::part_name(item))
    }

    pub(crate) fn localize_part(self, item: &crate::model::SchematicItem, name: &str) -> String {
        // Uma peça nativa pode conservar a referência à biblioteca de origem após a importação.
        if !matches!(item.tipo, 0 | 20000) {
            return self.tr(name).to_owned();
        }
        if let Some(id) = item.symbol_id_or_slug() {
            if let Some(valve) = crate::symbols::pneu::valvula::ConfigValvula::de_codigo(id) {
                return valve.descricao_in(self);
            }
            if let Some(el) = crate::symbols::canonical::global_dictionary().and_then(|d| d.get(id))
            {
                return self.qet_name(el).to_owned();
            }
        }
        self.tr(name).to_owned()
    }

    pub fn qet_name(self, el: &crate::symbols::canonical::CanonicalElement) -> &str {
        if let Some(name) = self.find(&el.name_pt) {
            name
        } else if (self == Self::En || el.name_pt.trim().is_empty())
            && !el.name_en.trim().is_empty()
        {
            &el.name_en
        } else {
            &el.name_pt
        }
    }
}
