//! As imagens da folha e as escolhas das figuras e dos textos: à frente ou atrás do esquema, a
//! proporção de uma imagem e o lado para onde um texto se alinha.

use std::path::Path;
use std::sync::{Arc, OnceLock};

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use super::title_block::Logo;
use super::{ProjectPage, SchematicItem};
use crate::base::scene::{Horizontal, Picture};
use crate::text::failure::Failure;

/// Uma figura ou uma imagem à frente do esquema; sem isto fica atrás.
const FRONT: &str = "frente";
/// Uma imagem que enche a caixa, mesmo deformada.
const FREE: &str = "deforma";
/// O lado de um texto: `centro` ou `direita`; sem isto, a esquerda.
const SIDE: &str = "alinha";

/// Lado maior de uma imagem guardada no projeto, em píxeis: numa folha A4 inteira são 170 por
/// polegada.
const PIXELS: u32 = 2000;
const MAX_BYTES: u64 = 40 * 1024 * 1024;

/// Uma imagem da folha, dentro do projeto. As cópias da peça, e as do desfazer, são a mesma.
#[derive(Clone)]
pub struct SheetImage(Arc<Held>);

struct Held {
    file: Logo,
    /// Os píxeis, direitos e espelhados: ler uma imagem é lento para o fazer a cada desenho.
    drawn: [OnceLock<Option<Arc<Picture>>>; 2],
}

impl SheetImage {
    /// Lê uma imagem do disco. Uma muito grande fica mais pequena.
    pub fn read(path: &Path) -> Result<Self, Failure> {
        if crate::base::disk::metadata(path)?.len() > MAX_BYTES {
            return Err(crate::failure!(
                "O arquivo é grande demais para uma imagem da folha."
            ));
        }
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
        Self::of(name.unwrap_or_default(), crate::base::disk::read(path)?)
    }

    pub fn of(name: String, bytes: Vec<u8>) -> Result<Self, Failure> {
        Ok(Self::from(Logo::fitted(name, bytes, PIXELS)?))
    }

    pub fn name(&self) -> &str {
        &self.0.file.name
    }

    /// O ficheiro, com o tipo dele, em base64.
    pub fn file(&self) -> &Logo {
        &self.0.file
    }

    /// Os píxeis; `None` se a imagem não se consegue ler.
    pub fn picture(&self, mirrored: bool) -> Option<Arc<Picture>> {
        let drawn = self.0.drawn[usize::from(mirrored)].get_or_init(|| {
            if !mirrored {
                return self.0.file.fresh_picture();
            }
            let upright = self.picture(false)?;
            let row = upright.width as usize * 4;
            let rows = upright.rgba.chunks_exact(row);
            let turned = rows.flat_map(|r| r.as_chunks::<4>().0.iter().rev().flatten().copied());
            Some(Arc::new(Picture {
                id: !upright.id,
                width: upright.width,
                height: upright.height,
                rgba: turned.collect(),
            }))
        });
        drawn.clone()
    }

    /// Largura sobre altura.
    pub fn ratio(&self) -> Option<f32> {
        let picture = self.picture(false)?;
        Some(picture.width as f32 / picture.height.max(1) as f32)
    }
}

/// Traz para dentro do projeto as imagens que só têm o caminho do ficheiro, como as de um `.cad`,
/// se ele ainda estiver no sítio.
pub fn embed_images(pages: &mut [ProjectPage]) {
    let items = pages.iter_mut().flat_map(|p| &mut p.doc.items);
    for item in items.filter(|i| i.is_image() && i.picture.is_none()) {
        let path = Path::new(item.trailing_str.trim());
        if let Ok(image) = SheetImage::read(path) {
            item.trailing_str = image.name().to_string();
            item.picture = Some(image);
        }
    }
}

impl From<Logo> for SheetImage {
    fn from(file: Logo) -> Self {
        Self(Arc::new(Held {
            file,
            drawn: Default::default(),
        }))
    }
}

impl PartialEq for SheetImage {
    fn eq(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0) || self.0.file == other.0.file
    }
}

impl Eq for SheetImage {}

impl std::fmt::Debug for SheetImage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("SheetImage").field(&self.name()).finish()
    }
}

impl Serialize for SheetImage {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        self.0.file.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for SheetImage {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Logo::deserialize(deserializer).map(Self::from)
    }
}

/// Onde se desenha uma imagem, à volta do centro da caixa dela.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ImagePlace {
    pub center: (f32, f32),
    /// Largura e altura antes de rodar.
    pub size: (f32, f32),
    /// Quartos de volta, no sentido dos ponteiros do relógio, depois de espelhar.
    pub turns: i32,
    /// Espelhada da esquerda para a direita.
    pub mirrored: bool,
}

/// O lado para onde um texto se alinha.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TextSide {
    #[default]
    Left,
    Center,
    Right,
}

impl TextSide {
    pub const ALL: [Self; 3] = [Self::Left, Self::Center, Self::Right];

    /// Nome por traduzir.
    pub fn label(self) -> &'static str {
        match self {
            Self::Left => "À esquerda",
            Self::Center => "Ao centro",
            Self::Right => "À direita",
        }
    }

    pub fn horizontal(self) -> Horizontal {
        match self {
            Self::Left => Horizontal::Left,
            Self::Center => Horizontal::Center,
            Self::Right => Horizontal::Right,
        }
    }

    /// Que parte da largura fica à esquerda do ponto onde o texto se prende.
    pub fn share(self) -> f32 {
        match self {
            Self::Left => 0.0,
            Self::Center => 0.5,
            Self::Right => 1.0,
        }
    }
}

impl SchematicItem {
    pub fn is_image(&self) -> bool {
        self.tipo == 9
    }

    /// Os retângulos, as elipses e as imagens escolhem se ficam atrás ou à frente do esquema.
    pub fn has_layer(&self) -> bool {
        matches!(self.tipo, 2..=5 | 9)
    }

    /// Desenha-se por cima dos fios e das peças.
    pub fn in_front(&self) -> bool {
        self.has_layer() && self.params.contains_key(FRONT)
    }

    pub fn set_in_front(&mut self, front: bool) {
        self.choose(FRONT, front.then_some("1"));
    }

    /// Uma imagem que não se deforma ao esticar.
    pub fn keeps_ratio(&self) -> bool {
        self.is_image() && !self.params.contains_key(FREE)
    }

    pub fn set_keeps_ratio(&mut self, keep: bool) {
        self.choose(FREE, (!keep).then_some("1"));
    }

    pub fn text_side(&self) -> TextSide {
        match self.params.get(SIDE).map(String::as_str) {
            Some("centro") => TextSide::Center,
            Some("direita") => TextSide::Right,
            _ => TextSide::Left,
        }
    }

    pub fn set_text_side(&mut self, side: TextSide) {
        let written = match side {
            TextSide::Left => None,
            TextSide::Center => Some("centro"),
            TextSide::Right => Some("direita"),
        };
        self.choose(SIDE, written);
    }

    fn choose(&mut self, key: &str, value: Option<&str>) {
        match value {
            Some(value) => self.params.insert(key.to_string(), value.to_string()),
            None => self.params.remove(key),
        };
    }

    /// Onde se desenha a imagem desta peça: a caixa toda ou, com a proporção guardada, o que cabe
    /// no meio dela.
    pub fn image_place(&self) -> ImagePlace {
        let (turns, mirrored) = match self.orientation.rem_euclid(8) {
            4 => (0, true),
            5 => (2, true),
            6 => (1, true),
            7 => (3, true),
            turns => (turns, false),
        };
        let w = (self.x2 - self.x1).abs().max(12) as f32;
        let h = (self.y2 - self.y1).abs().max(12) as f32;
        let corner = (self.x1.min(self.x2) as f32, self.y1.min(self.y2) as f32);
        let mut size = if turns % 2 == 0 { (w, h) } else { (h, w) };
        let ratio = self.picture.as_ref().and_then(SheetImage::ratio);
        if let Some(ratio) = ratio.filter(|_| self.keeps_ratio()) {
            size = (size.0.min(size.1 * ratio), size.1.min(size.0 / ratio));
        }
        ImagePlace {
            center: (corner.0 + w / 2.0, corner.1 + h / 2.0),
            size,
            turns,
            mirrored,
        }
    }

    /// Largura sobre altura da caixa de uma imagem, como ela está rodada.
    pub fn image_box_ratio(&self) -> Option<f32> {
        let ratio = self.picture.as_ref()?.ratio()?;
        let lying = self.image_place().turns % 2 == 1;
        Some(if lying { 1.0 / ratio } else { ratio })
    }
}

#[cfg(test)]
mod tests;
