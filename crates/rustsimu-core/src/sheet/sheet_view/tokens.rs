//! As cores da folha, em claro e em escuro.

use crate::base::scene::Color;

/// Cores do tema que a folha usa.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SheetTokens {
    pub bg_canvas: Color,
    pub workspace: Color,
    pub grid: Color,
    pub s1: Color,
    pub s2: Color,
    pub border: Color,
    pub text: Color,
    pub text2: Color,
    pub primary: Color,
    pub danger: Color,
    pub amber: Color,
    pub focus: Color,
    pub w_cmd: Color,
    pub ink: Color,
    pub sheet: Color,
    pub sheet_line: Color,
    pub success: Color,
    /// Lâmpadas: verde, vermelha, amarela, azul, branca, laranja (códigos 1, 2, 3, 4, 0, 5).
    pub lamps: [Color; 6],
}

impl SheetTokens {
    /// As cores do tema escuro do programa.
    pub fn dark() -> Self {
        let c = Color::from_hex;
        Self {
            bg_canvas: c(0x121316),
            workspace: c(0x121316),
            grid: c(0x2A2C31),
            s1: c(0x1B1C20),
            s2: c(0x1E2024),
            border: c(0x2A2C31),
            text: c(0xE7E5E0),
            text2: c(0xA3A09A),
            primary: c(0x6E9BEA),
            danger: c(0xE5484D),
            amber: c(0xE0A23F),
            focus: c(0x6E9BEA),
            w_cmd: Color::from_rgb(0.94, 0.58, 0.50),
            ink: c(0xC9C6BF),
            sheet: c(0x1C1D21),
            sheet_line: c(0xC9C6BF),
            success: c(0x22C55E),
            lamps: [0x16A34A, 0xDC2626, 0xCA8A04, 0x2563EB, 0xF1F5F9, 0xEA580C].map(c),
        }
    }

    /// As cores do tema claro do programa.
    pub fn light() -> Self {
        let c = Color::from_hex;
        Self {
            bg_canvas: c(0xFFFFFF),
            workspace: c(0xE6E4DE),
            grid: c(0xDDDBD4),
            s1: c(0xF7F6F3),
            s2: c(0xFFFFFF),
            border: c(0xDAD8D1),
            text: c(0x1C1C1A),
            text2: c(0x5E5C55),
            primary: c(0x1D5FD1),
            danger: c(0xB42318),
            amber: c(0xA15C00),
            focus: c(0x1D5FD1),
            w_cmd: Color::from_rgb(0.55, 0.18, 0.12),
            ink: c(0x1C1C1A),
            sheet: c(0xFFFFFF),
            sheet_line: c(0x1C1C1A),
            success: c(0x16A34A),
            lamps: [0x16A34A, 0xDC2626, 0xCA8A04, 0x2563EB, 0xE2E8F0, 0xEA580C].map(c),
        }
    }

    pub fn lamp_color(&self, code: i32) -> Color {
        match code {
            2 => self.lamps[1],
            3 => self.lamps[2],
            4 => self.lamps[3],
            0 => self.lamps[4],
            5 => self.lamps[5],
            _ => self.lamps[0],
        }
    }
}

/// Cor de um tubo de óleo fora da simulação.
/// Uma linha de sinal, que não é um condutor.
pub const SIGNAL_INK: Color = Color::from_rgb(0.43, 0.16, 0.85);
pub const OIL_TUBE_INK: Color = Color::from_rgb(0.48, 0.29, 0.07);

/// Contorno para um fio que se confunde com o fundo, ou `None` se se vê bem.
pub fn halo_for(wire: Color, sheet: Color) -> Option<Color> {
    crate::project::wires::halo_for(wire.hex(), sheet.hex()).map(Color::from_hex)
}

const DARK_PAPER: [f32; 3] = [0x1c as f32, 0x1d as f32, 0x21 as f32];
const LIGHT_INK: [f32; 3] = [0xd2 as f32, 0xcf as f32, 0xc8 as f32];

/// Uma cor escolhida para papel claro, levada para o papel escuro: os cinzentos invertem-se
/// entre a tinta clara e o papel, e as cores ganham luz que chegue para se lerem sem mudar
/// de tom (as mais escuras continuam mais escuras que as claras).
pub fn ink_on_dark(rgb: [u8; 3]) -> [u8; 3] {
    let c = rgb.map(f32::from);
    let max = c.iter().copied().fold(0.0, f32::max);
    let min = c.iter().copied().fold(255.0, f32::min);
    let light = (max + min) / 510.0;
    let result = if max - min < 48.0 {
        std::array::from_fn(|i| LIGHT_INK[i] + (DARK_PAPER[i] - LIGHT_INK[i]) * light)
    } else {
        // Fundos claros ficam escuros; o resto fica com luz que chegue para se ler.
        // As mais escuras continuam mais escuras: a cor de um tubo diz a pressão.
        let target = if light > 0.8 {
            0.22
        } else {
            0.46 + 0.42 * light
        };
        // Afasta cada componente do meio na mesma proporção: a luz muda, o tom fica.
        let room = |l: f32| (1.0 - (2.0 * l - 1.0).abs()).max(0.01);
        let scale = room(target) / room(light);
        c.map(|v| target * 255.0 + (v - light * 255.0) * scale.min(1.0))
    };
    result.map(|v| v.round().clamp(0.0, 255.0) as u8)
}
