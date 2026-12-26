//! Levar o catálogo para outro computador ou aparelho: um `.zip` com os artigos e as fotografias.

use std::collections::HashMap;

use super::*;

/// Os artigos de um catálogo exportado, com as fotografias prontas a guardar.
#[derive(Debug)]
pub struct Incoming {
    articles: Vec<(Article, Option<Vec<u8>>)>,
    /// Fotografias que faltam no ficheiro ou não se leem.
    lost: usize,
}

/// O que aconteceu, ou vai acontecer, ao juntar outro catálogo a este.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Merged {
    pub added: usize,
    /// Já cá estavam e mudaram.
    pub updated: usize,
    /// Já cá estavam com outros dados.
    pub different: usize,
    /// Fotografias que não se leram ou não se guardaram.
    pub lost_photos: usize,
}

/// Os campos escritos de um artigo; os dois primeiros dizem qual ele é.
fn fields(a: &mut Article) -> [&mut String; 8] {
    [
        &mut a.reference,
        &mut a.brand,
        &mut a.description,
        &mut a.price,
        &mut a.unit,
        &mut a.value,
        &mut a.link,
        &mut a.part,
    ]
}

/// O que diz qual é o artigo: a marca e a referência ou, sem ela, a descrição.
fn identity(a: &Article) -> [String; 3] {
    let reference = plain(&a.reference);
    let description = match reference.is_empty() {
        true => plain(&a.description),
        false => String::new(),
    };
    [plain(&a.brand), reference, description]
}

/// Os artigos de cá que ainda não têm par no ficheiro, por [`identity`].
type Unpaired = HashMap<[String; 3], Vec<u32>>;

/// Junta a `mine` o que `other` tem: só o que falta, ou tudo com `replace`. Um campo vazio nunca
/// apaga um escrito. Diz se havia algum campo escrito dos dois lados com dados diferentes.
fn join(mine: &mut Article, other: &Article, replace: bool) -> bool {
    let mut different = false;
    let mut other = other.clone();
    let pairs = fields(mine).into_iter().zip(fields(&mut other));
    for (i, (mine, other)) in pairs.enumerate() {
        let (old, new) = (mine.trim(), other.trim());
        // `lc1 d09` e `LC1D09` são a mesma referência: fica a que os projetos já usam.
        if new.is_empty() || old == new || (i < 2 && same_text(old, new)) {
            continue;
        }
        different |= !old.is_empty();
        if old.is_empty() || replace {
            *mine = new.to_string();
        }
    }
    different
}

impl Incoming {
    /// Lê um ficheiro feito por [`Catalog::export`], também se alguém o abriu e voltou a
    /// comprimir com a pasta.
    pub fn read(bytes: &[u8]) -> Result<Self, Failure> {
        let wrong = || crate::failure!("Este arquivo não é um catálogo de artigos.");
        let files = crate::base::archive::unzip(bytes).ok_or_else(wrong)?;
        let is_list = |name: &str| name == FILE || name.ends_with(&format!("/{FILE}"));
        let (name, text) = files.iter().find(|(n, _)| is_list(n)).ok_or_else(wrong)?;
        let folder = name.strip_suffix(FILE).unwrap_or_default();
        let text = std::str::from_utf8(text).map_err(|_| wrong())?;
        let stored: Stored = toml::from_str(text).map_err(|_| wrong())?;
        let photos: HashMap<&str, &Vec<u8>> = files.iter().map(|(n, b)| (n.as_str(), b)).collect();
        let mut lost = 0;
        let articles = stored.articles.into_iter().filter(|a| !a.is_blank());
        let articles = articles.map(|mut article| {
            let name = std::mem::take(&mut article.photo);
            let path = format!("{folder}{PHOTOS}/{name}");
            let photo = (photos.get(path.as_str())).and_then(|bytes| small(bytes).ok());
            lost += usize::from(photo.is_none() && !name.is_empty());
            (article, photo)
        });
        Ok(Self {
            articles: articles.collect(),
            lost,
        })
    }

    pub fn is_empty(&self) -> bool {
        self.articles.is_empty()
    }
}

impl Catalog {
    /// O catálogo num `.zip`: os artigos e as fotografias deles.
    pub fn export(&self) -> Result<Vec<u8>, Failure> {
        let mut photos = Vec::new();
        let kept = self.articles.iter().filter(|a| !a.is_blank());
        let articles = kept.cloned().map(|mut article| {
            match self.photo(&article) {
                Some(bytes) => photos.push((format!("{PHOTOS}/{}", article.photo), bytes)),
                None => article.photo.clear(),
            }
            article
        });
        let stored = Stored {
            version: 1,
            next: self.next,
            articles: articles.collect(),
        };
        let text = toml::to_string_pretty(&stored)
            .map_err(|e| crate::failure!("Falha ao gerar o conteúdo TOML: {}"; e))?;
        let mut files = vec![(FILE.to_string(), text.into_bytes())];
        files.extend(photos);
        Ok(crate::base::archive::zip(&files)?)
    }

    fn unpaired(&self) -> Unpaired {
        let mut all = Unpaired::new();
        for article in &self.articles {
            all.entry(identity(article)).or_default().push(article.id);
        }
        all
    }

    /// O artigo daqui que é o mesmo que `other`, e que deixa de estar em `unpaired`: de vários,
    /// um sem dados diferentes, se o houver.
    fn twin(&self, other: &Article, unpaired: &mut Unpaired) -> Option<&Article> {
        let ids = unpaired.get_mut(&identity(other))?;
        let equal = |id: &u32| {
            self.get(*id)
                .is_some_and(|a| !join(&mut a.clone(), other, false))
        };
        let at = ids.iter().position(equal).unwrap_or(0);
        (at < ids.len())
            .then(|| ids.remove(at))
            .and_then(|id| self.get(id))
    }

    /// O que [`Catalog::import`] vai fazer, sem mudar nada.
    pub fn compare(&self, incoming: &Incoming) -> Merged {
        let mut found = Merged {
            lost_photos: incoming.lost,
            ..Default::default()
        };
        let mut unpaired = self.unpaired();
        for (other, photo) in &incoming.articles {
            let Some(mine) = self.twin(other, &mut unpaired) else {
                found.added += 1;
                continue;
            };
            let theirs = photo.as_ref();
            let photo_differs =
                theirs.is_some_and(|t| self.photo(mine).is_some_and(|mine| mine != *t));
            found.different += usize::from(join(&mut mine.clone(), other, false) || photo_differs);
        }
        found
    }

    /// Junta os artigos de outro catálogo. Os que já cá estão ficam com o que lhes falta; onde os
    /// dados são diferentes, ficam os de cá ou, com `replace`, os do ficheiro.
    pub fn import(&mut self, incoming: &Incoming, replace: bool) -> Merged {
        let mut done = self.compare(incoming);
        let mut unpaired = self.unpaired();
        for (other, photo) in &incoming.articles {
            let twin = self.twin(other, &mut unpaired).cloned();
            let id = match &twin {
                Some(mine) => {
                    self.edit(mine.id, |a| {
                        join(a, other, replace);
                    });
                    mine.id
                }
                None => self.add(other.clone()),
            };
            let old = twin.as_ref().and_then(|a| self.photo(a));
            let new = photo.as_ref().filter(|_| old.is_none() || replace);
            if let Some(bytes) = new.filter(|bytes| old.as_ref() != Some(*bytes)) {
                done.lost_photos += usize::from(self.store_photo(id, bytes).is_err());
            }
            done.updated += usize::from(twin.is_some_and(|before| self.get(id) != Some(&before)));
        }
        done
    }
}

/// A fotografia tal como está se já é das nossas, para não perder qualidade cada vez que muda de
/// aparelho; senão, reduzida.
fn small(bytes: &[u8]) -> Result<Vec<u8>, Failure> {
    use image::{metadata::Orientation, ColorType, DynamicImage, ImageDecoder, ImageFormat};
    let ours = || {
        let reader = image::ImageReader::new(std::io::Cursor::new(bytes));
        let reader = reader.with_guessed_format().ok()?;
        (reader.format() == Some(ImageFormat::Jpeg)).then_some(())?;
        let mut decoder = reader.into_decoder().ok()?;
        let (w, h) = decoder.dimensions();
        let plain = w.max(h) <= PHOTO_SIDE
            && decoder.color_type() == ColorType::Rgb8
            && decoder.orientation().ok()? == Orientation::NoTransforms;
        plain.then_some(())?;
        // Um ficheiro cortado só se nota ao ler os pontos.
        DynamicImage::from_decoder(decoder).ok()
    };
    match ours() {
        Some(_) => Ok(bytes.to_vec()),
        None => reduce(bytes),
    }
}
