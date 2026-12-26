//! QR code de um endereço, para o ler da lista de peças impressa com um telemóvel.

use qrcodegen::{QrCode, QrCodeEcc};

/// O código em SVG, com o centro em (0, 0) e `side` de lado, contando com a margem branca.
/// `None` se o endereço for comprido demais para se ler neste tamanho.
pub(super) fn svg(address: &str, side: f32) -> Option<String> {
    /// Módulos brancos à volta: a página já é branca, chegam dois.
    const QUIET: i32 = 2;
    /// Com mais módulos, cada um ficava com menos de um quarto de milímetro.
    const MOST: i32 = 61;
    // Os leitores não sabem em que codificação vem uma letra com acento.
    let mut plain = String::new();
    for c in address.chars() {
        match c.is_ascii() {
            true => plain.push(c),
            false => (c.to_string().bytes()).for_each(|b| plain.push_str(&format!("%{b:02X}"))),
        }
    }
    let code = QrCode::encode_text(&plain, QrCodeEcc::Low).ok()?;
    let size = code.size();
    if size > MOST {
        return None;
    }
    let step = side / (size + 2 * QUIET) as f32;
    let start = -step * size as f32 / 2.0;
    let mut path = String::new();
    for y in 0..size {
        let mut x = 0;
        while x < size {
            // Os módulos seguidos juntam-se, para não ficarem riscos brancos entre eles.
            let run = (x..size).take_while(|x| code.get_module(*x, y)).count() as i32;
            if run > 0 {
                path.push_str(&format!("M{x} {y}h{run}v1h-{run}z"));
            }
            x += run.max(1);
        }
    }
    Some(format!(
        "<path transform=\"translate({start:.3} {start:.3}) scale({step:.4})\" fill=\"#000000\" shape-rendering=\"crispEdges\" d=\"{path}\"/>"
    ))
}
