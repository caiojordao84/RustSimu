//! Tinta dos condutores no ecrã: as cores de `wires` convertidas para o Iced, e o
//! contorno que um fio ganha quando se confunde com o fundo da folha.

use iced::Color;

/// Cor de um tubo de óleo fora da simulação.
pub const OIL_TUBE_INK: Color = Color::from_rgb(0.48, 0.29, 0.07);

pub fn rgb_color(rgb: u32) -> Color {
    Color::from_rgb8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

fn channel(c: f32) -> f32 {
    if c <= 0.03928 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

/// Luminância relativa (WCAG).
pub fn luminance(c: Color) -> f32 {
    0.2126 * channel(c.r) + 0.7152 * channel(c.g) + 0.0722 * channel(c.b)
}

/// Contraste entre duas cores (1 a 21, WCAG).
pub fn contrast(a: Color, b: Color) -> f32 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

/// Contraste mínimo de um fio com a folha; abaixo disto ganha contorno.
pub const MIN_CONTRAST: f32 = 3.0;

/// Contorno para um fio que se confunde com o fundo, ou `None` se se vê bem.
pub fn halo_for(wire: Color, sheet: Color) -> Option<Color> {
    if contrast(wire, sheet) >= MIN_CONTRAST {
        return None;
    }
    Some(if luminance(sheet) < 0.2 {
        rgb_color(0xCBD5E1)
    } else {
        rgb_color(0x121417)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contraste_e_contorno() {
        let white = rgb_color(0xFFFFFF);
        let dark = rgb_color(0x121417);
        // L2 preto: lê-se no claro, precisa de contorno no escuro.
        assert!(halo_for(rgb_color(0x262B31), white).is_none());
        assert!(halo_for(rgb_color(0x262B31), dark).is_some());
        // Um fio branco no tema claro ganha contorno escuro.
        assert!(luminance(halo_for(white, white).unwrap()) < 0.1);
    }
}
