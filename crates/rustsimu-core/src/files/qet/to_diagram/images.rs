//! As imagens da folha, e o que os textos têm de nosso.
//!
//! O formato só sabe rodar uma imagem e aumentá-la por igual. Uma espelhada, deformada ou em SVG
//! escreve-se já desenhada, em PNG, e a original vai num atributo nosso.

use std::collections::HashMap;

use super::super::attributes::{common_attributes, params};
use super::super::QetImage;
use crate::base::encoding::{decode_base64, encode_base64};
use crate::model::title_block::Logo;
use crate::model::{SchematicItem, SheetImage};

/// A largura e a altura da moldura de um texto; sem ele, o texto não a tem.
pub(in crate::files::qet) const TEXT_BOX: &str = "cade_text_box";

/// O tipo do ficheiro original, quando a imagem escrita é a desenhada.
const KIND: &str = "cade_image_kind";
const ORIGINAL: &str = "cade_image";
const NAME: &str = "cade_image_name";

pub(super) fn text_attributes(item: &SchematicItem) -> HashMap<String, String> {
    let mut out: HashMap<_, _> = params(item).collect();
    if item.subvariant == 1 {
        let size = ((item.x2 - item.x1).abs(), (item.y2 - item.y1).abs());
        out.insert(TEXT_BOX.into(), format!("{},{}", size.0, size.1));
    }
    out
}

/// A imagem de `item`, com `scale` unidades do ficheiro por unidade da folha.
pub(super) fn of(item: &SchematicItem, scale: f32) -> Option<QetImage> {
    let image = item.picture.as_ref()?;
    let place = item.image_place();
    let picture = image.picture(place.mirrored)?;
    let file = image.file();
    let (mut w, mut h) = (picture.width as f32, picture.height as f32);
    let size = place.size.0 * scale / w;
    let mut attributes = common_attributes(item);
    let mut put = |name: &str, value: String| attributes.insert(name.to_string(), value);
    let even = (size * h - place.size.1 * scale).abs() < 0.5;
    let data = if even && !place.mirrored && file.kind != "svg+xml" {
        file.data.clone()
    } else {
        let drawn =
            image::RgbaImage::from_raw(picture.width, picture.height, picture.rgba.clone())?;
        let tall = (w * place.size.1 / place.size.0).round().max(1.0) as u32;
        let drawn = match even {
            true => drawn,
            false => image::imageops::resize(
                &drawn,
                picture.width,
                tall,
                image::imageops::FilterType::Triangle,
            ),
        };
        (w, h) = (drawn.width() as f32, drawn.height() as f32);
        let mut png = std::io::Cursor::new(Vec::new());
        drawn.write_to(&mut png, image::ImageFormat::Png).ok()?;
        put(KIND, file.kind.clone());
        put(ORIGINAL, file.data.clone());
        encode_base64(png.get_ref())
    };
    put("cade_id", item.id.to_string());
    put(NAME, file.name.clone());
    if place.mirrored {
        put("cade_mirrored", "1".into());
    }
    let sides = ((item.x2 - item.x1).abs(), (item.y2 - item.y1).abs());
    put("cade_box", format!("{},{}", sides.0, sides.1));
    Some(QetImage {
        x: place.center.0 * scale - w / 2.0,
        y: place.center.1 * scale - h / 2.0,
        rotation: place.turns * 90,
        size,
        data,
        raw_attributes: attributes,
    })
}

/// O ficheiro de uma imagem da folha: o original ou, sem ele, o que lá está. `None` se não se lê.
pub(in crate::files::qet) fn read_file(image: &QetImage) -> Option<SheetImage> {
    let own = |name: &str| image.raw_attributes.get(name).cloned();
    let name = own(NAME).unwrap_or_else(|| "imagem".into());
    if let (Some(kind), Some(data)) = (own(KIND), own(ORIGINAL)) {
        let original = SheetImage::from(Logo { name, kind, data });
        return original.picture(false).is_some().then_some(original);
    }
    SheetImage::of(name, decode_base64(&image.data)?).ok()
}

/// A largura e a altura, em píxeis, da imagem escrita no ficheiro.
pub(in crate::files::qet) fn written_size(image: &QetImage) -> Option<(f32, f32)> {
    let bytes = std::io::Cursor::new(decode_base64(&image.data)?);
    let reader = image::ImageReader::new(bytes).with_guessed_format().ok()?;
    let (w, h) = reader.into_dimensions().ok()?;
    Some((w as f32, h as f32))
}
