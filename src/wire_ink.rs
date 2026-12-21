//! Tinta dos condutores no ecrã: as cores de `wires` convertidas para o Iced.

use iced::Color;

/// Cor de um tubo de óleo fora da simulação.
pub const OIL_TUBE_INK: Color = Color::from_rgb(0.48, 0.29, 0.07);

pub fn rgb_color(rgb: u32) -> Color {
    Color::from_rgb8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8)
}

fn rgb_value(c: Color) -> u32 {
    let [r, g, b, _] = c.into_rgba8();
    u32::from_be_bytes([0, r, g, b])
}

/// Contorno para um fio que se confunde com o fundo, ou `None` se se vê bem.
pub fn halo_for(wire: Color, sheet: Color) -> Option<Color> {
    crate::wires::halo_for(rgb_value(wire), rgb_value(sheet)).map(rgb_color)
}
