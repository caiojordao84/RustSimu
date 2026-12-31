//! O logótipo de uma legenda: a imagem vai dentro do modelo, para seguir com o projeto.

use crate::base::tables::HashMap;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::sync::{Arc, LazyLock, Mutex};

use serde::{Deserialize, Serialize};

use crate::base::encoding::{decode_base64, encode_base64};
use crate::base::letters::create_usvg_options;
use crate::base::scene::Picture;
use crate::text::failure::Failure;

/// Lado maior de uma imagem guardada no modelo, em píxeis: chega para imprimir.
const SIDE: u32 = 1200;
/// Lado maior com que um SVG se mostra no ecrã.
const DRAWN: f32 = 900.0;
/// Um ficheiro maior do que isto não é um logótipo.
const MAX_BYTES: u64 = 20 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Logo {
    pub name: String,
    /// `svg+xml`, `png` ou `jpeg`.
    pub kind: String,
    /// O ficheiro, em base64.
    pub data: String,
}

type Drawn = HashMap<u64, Option<Arc<Picture>>>;
/// Ler uma imagem é lento para o fazer a cada desenho da folha.
static DRAWN_LOGOS: LazyLock<Mutex<Drawn>> = LazyLock::new(Mutex::default);

impl Logo {
    /// Lê uma imagem do disco. Uma muito grande fica mais pequena.
    pub fn read(path: &Path) -> Result<Self, Failure> {
        let size = crate::base::disk::metadata(path)?.len();
        if size > MAX_BYTES {
            return Err(crate::failure!(
                "O arquivo é grande demais para um logotipo."
            ));
        }
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
        Self::of(name.unwrap_or_default(), crate::base::disk::read(path)?)
    }

    pub fn of(name: String, bytes: Vec<u8>) -> Result<Self, Failure> {
        Self::fitted(name, bytes, SIDE)
    }

    /// Uma imagem com mais de `side` píxeis de lado fica com esse tamanho.
    pub(crate) fn fitted(name: String, bytes: Vec<u8>, side: u32) -> Result<Self, Failure> {
        let logo = |kind: &str, bytes: &[u8]| Self {
            name: name.clone(),
            kind: kind.to_string(),
            data: encode_base64(bytes),
        };
        let bad = || crate::failure!("Não é uma imagem que se consiga ler.");
        let made = match image::guess_format(&bytes) {
            Ok(format) => {
                let picture = image::load_from_memory(&bytes).map_err(|_| bad())?;
                let small = picture.width().max(picture.height()) <= side;
                match format {
                    image::ImageFormat::Png if small => logo("png", &bytes),
                    image::ImageFormat::Jpeg if small => logo("jpeg", &bytes),
                    _ => {
                        let picture = match small {
                            true => picture,
                            false => {
                                picture.resize(side, side, image::imageops::FilterType::Lanczos3)
                            }
                        };
                        // Uma fotografia em PNG ficava várias vezes maior.
                        let photo = format == image::ImageFormat::Jpeg;
                        let (kind, format) = match photo {
                            true => ("jpeg", image::ImageFormat::Jpeg),
                            false => ("png", image::ImageFormat::Png),
                        };
                        let mut out = std::io::Cursor::new(Vec::new());
                        picture.write_to(&mut out, format).map_err(|_| bad())?;
                        logo(kind, out.get_ref())
                    }
                }
            }
            Err(_) => logo("svg+xml", &bytes),
        };
        match made.fresh_picture() {
            Some(_) => Ok(made),
            None => Err(bad()),
        }
    }

    pub fn address(&self) -> Arc<str> {
        format!("data:image/{};base64,{}", self.kind, self.data).into()
    }

    /// Os píxeis, para o ecrã; `None` se a imagem não se consegue ler.
    pub fn picture(&self) -> Option<Arc<Picture>> {
        let id = self.id();
        let mut known = DRAWN_LOGOS.lock().unwrap_or_else(|e| e.into_inner());
        known.entry(id).or_insert_with(|| self.draw(id)).clone()
    }

    fn id(&self) -> u64 {
        let mut hasher = std::hash::DefaultHasher::new();
        (&self.kind, &self.data).hash(&mut hasher);
        hasher.finish()
    }

    /// Os píxeis lidos agora, para quem os guarda.
    pub(crate) fn fresh_picture(&self) -> Option<Arc<Picture>> {
        self.draw(self.id())
    }

    fn draw(&self, id: u64) -> Option<Arc<Picture>> {
        let bytes = decode_base64(&self.data)?;
        let (width, height, rgba) = if self.kind == "svg+xml" {
            let tree = resvg::usvg::Tree::from_data(&bytes, &create_usvg_options()).ok()?;
            let size = tree.size();
            let scale = DRAWN / size.width().max(size.height());
            let (w, h) = (
                (size.width() * scale).ceil().max(1.0) as u32,
                (size.height() * scale).ceil().max(1.0) as u32,
            );
            let mut pixmap = resvg::tiny_skia::Pixmap::new(w, h)?;
            let turn = resvg::tiny_skia::Transform::from_scale(scale, scale);
            resvg::render(&tree, turn, &mut pixmap.as_mut());
            let straight = pixmap.pixels().iter().flat_map(|p| {
                let c = p.demultiply();
                [c.red(), c.green(), c.blue(), c.alpha()]
            });
            (w, h, straight.collect())
        } else {
            let picture = image::load_from_memory(&bytes).ok()?.into_rgba8();
            (picture.width(), picture.height(), picture.into_raw())
        };
        Some(Arc::new(Picture {
            id,
            width,
            height,
            rgba,
        }))
    }
}
