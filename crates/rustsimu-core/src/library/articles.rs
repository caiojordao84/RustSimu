//! O catálogo de artigos do utilizador: o que ele compra, com a referência, a marca, a
//! descrição, o preço, a unidade, a ficha técnica e uma fotografia.
//!
//! Fica fora dos projetos, numa pasta da aplicação, e serve a todos. Cada artigo pode ter uma
//! peça da biblioteca: ao colocá-la na folha, o aparelho fica com o artigo
//! ([`SchematicItem::article`]) e o projeto leva uma cópia dos dados na lista de peças, para se
//! ver igual noutro computador. Só as fotografias ficam apenas no catálogo.

use crate::base::disk::OnDisk as _;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use web_time::SystemTime;

use serde::{Deserialize, Serialize};

use crate::library::LibraryPart;
use crate::model::parts_list::{ManualLine, PartData, PartsList};
use crate::model::{ProjectPage, SchematicItem};
use crate::project::parts::{self, Row};
use crate::text::failure::Failure;
use crate::text::i18n::AppLanguage;

/// As fotografias reduzem-se a isto, no lado maior.
const PHOTO_SIDE: u32 = 480;
const FILE: &str = "artigos.toml";
const PHOTOS: &str = "fotos";

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Article {
    /// Só dentro do catálogo. Não volta a ser usado depois de apagado o artigo.
    pub id: u32,
    pub reference: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub brand: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// Tal como foi escrito, como na lista de peças.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub price: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub unit: String,
    /// O que se escreve na folha ao lado da peça: `9 A`; num cabo, o tipo.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub value: String,
    /// Endereço da ficha técnica.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub link: String,
    /// O que põe na folha; ver [`Article::on_sheet`].
    #[serde(skip_serializing_if = "String::is_empty")]
    pub part: String,
    /// Ficheiro da fotografia, na pasta do catálogo.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub photo: String,
}

/// O que um artigo é na folha.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum OnSheet {
    Part(LibraryPart),
    /// Um traço por cima dos fios.
    Cable,
    /// Não se desenha: calha, tampa, armário. Vai para a lista de peças numa linha à mão.
    Nothing,
}

const CABLE: &str = "cabo";

impl OnSheet {
    pub fn code(&self) -> String {
        match self {
            Self::Part(part) => part.code(),
            Self::Cable => CABLE.to_string(),
            Self::Nothing => String::new(),
        }
    }

    /// O que um elemento da folha é na biblioteca.
    pub fn of(item: &SchematicItem) -> Self {
        match item.is_cable() {
            true => Self::Cable,
            // Com o desenho de uma biblioteca é a mesma peça, e a mesma no catálogo.
            false => match LibraryPart::of(item) {
                Some(LibraryPart::User(_)) if item.tipo != 20000 => {
                    Self::Part(LibraryPart::Native(item.tipo))
                }
                part => part.map_or(Self::Nothing, Self::Part),
            },
        }
    }

    pub fn name(&self, lang: AppLanguage) -> String {
        match self {
            Self::Part(part) => part.name(lang),
            Self::Cable => lang.tr("Cabo").to_string(),
            Self::Nothing => String::new(),
        }
    }

    pub fn in_domain(&self, domain: u8) -> bool {
        match self {
            Self::Part(part) => part.in_domain(domain),
            Self::Cable => domain == 0,
            Self::Nothing => false,
        }
    }
}

/// `marca|referência`: o que identifica um artigo num projeto.
fn code(brand: &str, reference: &str) -> String {
    format!("{}|{}", brand.trim().replace('|', "/"), reference.trim())
}

/// Para comparar sem ligar a maiúsculas nem a espaços: `lc1 d09` é `LC1D09`.
fn plain(text: &str) -> String {
    let kept = text.chars().filter(|c| !c.is_whitespace());
    kept.flat_map(char::to_lowercase).collect()
}

fn same_text(a: &str, b: &str) -> bool {
    plain(a) == plain(b)
}

impl Article {
    pub fn code(&self) -> String {
        code(&self.brand, &self.reference)
    }

    pub fn on_sheet(&self) -> OnSheet {
        match self.part.as_str() {
            CABLE => OnSheet::Cable,
            code => LibraryPart::from_code(code).map_or(OnSheet::Nothing, OnSheet::Part),
        }
    }

    /// `Schneider LC1D09`
    pub fn name(&self) -> String {
        format!("{} {}", self.brand.trim(), self.reference.trim())
            .trim()
            .to_string()
    }

    /// Nada escrito nem escolhido.
    pub fn is_blank(&self) -> bool {
        *self
            == Self {
                id: self.id,
                ..Default::default()
            }
    }

    /// Os dados que vão para a lista de peças de um projeto.
    pub fn data(&self) -> PartData {
        PartData {
            model: self.reference.trim().to_string(),
            brand: self.brand.trim().to_string(),
            price: self.price.trim().to_string(),
            title: self.description.trim().to_string(),
            unit: self.unit.trim().to_string(),
            link: self.link.trim().to_string(),
            excluded: false,
        }
    }

    /// Uma linha da lista escrita à mão, para o que não se desenha na folha.
    pub fn manual_line(&self) -> ManualLine {
        let mut data = self.data();
        ManualLine {
            description: std::mem::take(&mut data.title),
            quantity: "1".into(),
            data,
        }
    }

    fn matches(&self, words: &[String]) -> bool {
        let text = [&self.reference, &self.brand, &self.description, &self.value]
            .map(|t| t.to_lowercase())
            .join(" ");
        words.iter().all(|w| text.contains(w))
    }
}

/// Endereço que um navegador abre; `None` se não é um. O `https://` pode faltar.
pub fn web_address(link: &str) -> Option<String> {
    let link = link.trim();
    if link.is_empty() || link.chars().any(|c| c.is_whitespace() || c.is_control()) {
        return None;
    }
    let host = match link.split_once("://") {
        Some((scheme, rest))
            if ["http", "https"]
                .iter()
                .any(|s| scheme.eq_ignore_ascii_case(s)) =>
        {
            rest
        }
        Some(_) => return None,
        None => link,
    };
    let host = host.split(['/', '?', '#']).next().unwrap_or_default();
    // `mailto:` e parecidos não têm um ponto antes dos dois pontos.
    let name = host.split(':').next().unwrap_or_default();
    if name.is_empty() || !(name.contains('.') || link.contains("://")) {
        return None;
    }
    Some(match link.contains("://") {
        true => link.to_string(),
        false => format!("https://{link}"),
    })
}

/// Fotografias em JPEG, pela marca e referência ([`Article::code`]).
pub type Photos = BTreeMap<String, Arc<Vec<u8>>>;

/// A fotografia de uma linha da lista, se o catálogo a tem.
pub fn photo_of<'a>(photos: &'a Photos, data: &PartData) -> Option<&'a Arc<Vec<u8>>> {
    photos.get(&code(&data.brand, &data.model))
}

#[derive(Serialize, Deserialize)]
struct Stored {
    version: u32,
    /// Número do próximo artigo.
    #[serde(default)]
    next: u32,
    #[serde(default)]
    articles: Vec<Article>,
}

/// O catálogo e a pasta onde se guarda (sem ela, só dura esta sessão).
#[derive(Debug, Default)]
pub struct Catalog {
    dir: Option<PathBuf>,
    articles: Vec<Article>,
    next: u32,
    /// Há alterações por guardar.
    dirty: bool,
    /// Quando o ficheiro foi lido ou escrito pela última vez.
    seen: Option<SystemTime>,
}

fn modified(path: &Path) -> Option<SystemTime> {
    crate::base::disk::metadata(path)
        .and_then(|m| m.modified())
        .ok()
}

impl Catalog {
    /// Lê o catálogo de `dir`. Um ficheiro que não se consegue ler é posto de lado, nunca
    /// substituído; o erro diz onde ficou, e o catálogo começa vazio.
    pub fn open(dir: PathBuf) -> (Self, Option<Failure>) {
        let path = dir.join(FILE);
        let empty = |dir| Self {
            dir,
            next: 1,
            ..Default::default()
        };
        let text = match crate::base::disk::read_to_string(&path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return (empty(Some(dir)), None),
            Err(e) => {
                let error = crate::failure!("Não abriu o catálogo de artigos: {}"; e);
                return (empty(None), Some(error));
            }
        };
        let stored: Stored = match toml::from_str(&text) {
            Ok(stored) => stored,
            Err(_) => {
                let aside = (1..)
                    .map(|n| dir.join(format!("artigos-ilegivel-{n}.toml")))
                    .find(|p| !p.on_disk())
                    .unwrap_or_else(|| dir.join("artigos-ilegivel.toml"));
                return match crate::base::disk::rename(&path, &aside) {
                    Ok(()) => {
                        let error = crate::failure!(
                            "O catálogo de artigos estava danificado e começou de novo. O antigo ficou em {}.",
                            aside.display()
                        );
                        (empty(Some(dir)), Some(error))
                    }
                    Err(e) => {
                        let error = crate::failure!("Não abriu o catálogo de artigos: {}"; e);
                        (empty(None), Some(error))
                    }
                };
            }
        };
        let highest = stored.articles.iter().map(|a| a.id).max().unwrap_or(0);
        let mut catalog = Self {
            seen: modified(&path),
            next: stored.next.max(highest.saturating_add(1)).max(1),
            articles: stored.articles,
            dir: Some(dir),
            dirty: false,
        };
        // Dois artigos com o mesmo número (o ficheiro foi mudado à mão): o segundo muda.
        let mut taken = std::collections::HashSet::new();
        for i in 0..catalog.articles.len() {
            if !taken.insert(catalog.articles[i].id) {
                catalog.articles[i].id = catalog.next;
                taken.insert(catalog.next);
                catalog.next += 1;
                catalog.dirty = true;
            }
        }
        (catalog, None)
    }

    /// Volta a ler o ficheiro se outra janela do programa o mudou e aqui não há nada por
    /// guardar. Diz se mudou.
    pub fn reload(&mut self) -> bool {
        let Some(dir) = self.dir.clone().filter(|_| !self.dirty) else {
            return false;
        };
        if modified(&dir.join(FILE)) == self.seen {
            return false;
        }
        let path = dir.join(FILE);
        let (read, error) = Self::open(dir);
        if error.is_none() {
            *self = read;
            return true;
        }
        // O ficheiro estragou-se e foi posto de lado: volta a escrever-se o que aqui está.
        self.dirty = !path.on_disk();
        false
    }

    /// Guarda o que mudou.
    pub fn save(&mut self) -> Result<(), Failure> {
        if !self.dirty {
            return Ok(());
        }
        let Some(dir) = &self.dir else {
            return Ok(());
        };
        crate::base::disk::create_dir_all(dir)?;
        let kept = self.articles.iter().filter(|a| !a.is_blank());
        let stored = Stored {
            version: 1,
            next: self.next,
            articles: kept.cloned().collect(),
        };
        let text = toml::to_string_pretty(&stored)
            .map_err(|e| crate::failure!("Falha ao gerar o conteúdo TOML: {}"; e))?;
        let path = dir.join(FILE);
        crate::base::paths::atomic_write(&path, text)?;
        self.seen = modified(&path);
        self.dirty = false;
        Ok(())
    }

    pub fn is_empty(&self) -> bool {
        self.articles.is_empty()
    }

    pub fn get(&self, id: u32) -> Option<&Article> {
        self.articles.iter().find(|a| a.id == id)
    }

    /// Muda um artigo; o número dele não muda.
    pub fn edit(&mut self, id: u32, change: impl FnOnce(&mut Article)) {
        if let Some(article) = self.articles.iter_mut().find(|a| a.id == id) {
            let before = article.clone();
            change(article);
            article.id = id;
            self.dirty |= *article != before;
        }
    }

    /// Junta um artigo e devolve o número dele.
    pub fn add(&mut self, article: Article) -> u32 {
        let id = self.next.max(1);
        self.next = id + 1;
        self.articles.push(Article { id, ..article });
        self.dirty = true;
        id
    }

    /// Apaga o artigo e a fotografia. Os projetos que o usam ficam com os seus dados.
    pub fn remove(&mut self, id: u32) {
        let photo = self.get(id).map(|a| a.photo.clone()).unwrap_or_default();
        self.articles.retain(|a| a.id != id);
        self.delete_photo(&photo);
        self.dirty = true;
    }

    /// Tira os artigos onde não se chegou a escrever nada.
    pub fn drop_blank(&mut self) {
        self.articles.retain(|a| !a.is_blank());
    }

    /// Os artigos com todas as palavras de `query`, por ordem de marca e referência.
    pub fn search(&self, query: &str) -> Vec<&Article> {
        let words: Vec<String> = (query.to_lowercase().split_whitespace())
            .map(String::from)
            .collect();
        let mut found: Vec<&Article> = (self.articles.iter())
            .filter(|a| a.matches(&words))
            .collect();
        found.sort_by(|a, b| {
            (a.brand.to_lowercase().cmp(&b.brand.to_lowercase()))
                .then_with(|| crate::base::order::natural_cmp(&a.reference, &b.reference))
                .then(a.id.cmp(&b.id))
        });
        found
    }

    /// O artigo desta marca e referência.
    pub fn find(&self, brand: &str, reference: &str) -> Option<&Article> {
        if reference.trim().is_empty() {
            return None;
        }
        let mut all = self.articles.iter();
        all.find(|a| same_text(&a.reference, reference) && same_text(&a.brand, brand))
    }

    /// Há outro artigo com a mesma marca e referência.
    pub fn is_repeated(&self, article: &Article) -> bool {
        !article.reference.trim().is_empty()
            && self.articles.iter().any(|a| {
                a.id != article.id
                    && same_text(&a.reference, &article.reference)
                    && same_text(&a.brand, &article.brand)
            })
    }

    // --- Fotografias ------------------------------------------------------------------------

    fn photo_path(&self, name: &str) -> Option<PathBuf> {
        // O nome vem de um ficheiro: não pode apontar para fora da pasta.
        let plain = Path::new(name).file_name()?.to_str()?;
        (plain == name).then_some(())?;
        Some(self.dir.as_ref()?.join(PHOTOS).join(name))
    }

    fn delete_photo(&self, name: &str) {
        if let Some(path) = self.photo_path(name) {
            let _ = crate::base::disk::remove_file(path);
        }
    }

    /// Fica com uma cópia reduzida da imagem `bytes`.
    pub fn set_photo(&mut self, id: u32, bytes: &[u8]) -> Result<(), Failure> {
        self.store_photo(id, &reduce(bytes)?)
    }

    fn store_photo(&mut self, id: u32, small: &[u8]) -> Result<(), Failure> {
        let old = match self.get(id) {
            Some(article) => article.photo.clone(),
            None => return Ok(()),
        };
        // Um nome novo de cada vez, para não se ver a fotografia anterior.
        let turn = old.rsplit_once('-').and_then(|(_, n)| {
            let n: u32 = n.strip_suffix(".jpg")?.parse().ok()?;
            Some(n.wrapping_add(1))
        });
        let name = format!("{id}-{}.jpg", turn.unwrap_or(1));
        let path = self.photo_path(&name).ok_or_else(|| {
            crate::failure!("O catálogo não tem pasta onde guardar a fotografia.")
        })?;
        if let Some(dir) = path.parent() {
            crate::base::disk::create_dir_all(dir)?;
        }
        crate::base::paths::atomic_write(&path, small)?;
        self.edit(id, |a| a.photo = name);
        self.delete_photo(&old);
        Ok(())
    }

    pub fn remove_photo(&mut self, id: u32) {
        let old = self.get(id).map(|a| a.photo.clone()).unwrap_or_default();
        self.edit(id, |a| a.photo.clear());
        self.delete_photo(&old);
    }

    /// A fotografia de um artigo, em JPEG.
    pub fn photo(&self, article: &Article) -> Option<Vec<u8>> {
        crate::base::disk::read(self.photo_path(&article.photo)?).ok()
    }

    /// A fotografia para o ecrã, com `side` pontos no lado maior: largura, altura e os pontos
    /// em RGB.
    pub fn picture(&self, article: &Article, side: u32) -> Option<(u32, u32, Vec<u8>)> {
        let photo = image::load_from_memory(&self.photo(article)?).ok()?;
        let photo = match photo.width().max(photo.height()) > side {
            true => photo.thumbnail(side, side),
            false => photo,
        };
        Some((photo.width(), photo.height(), photo.into_rgb8().into_raw()))
    }

    /// As fotografias das linhas de uma lista de peças.
    pub fn photos(&self, rows: &[Row]) -> Photos {
        let found = rows.iter().filter_map(|r| {
            let article = self.find(&r.data.brand, &r.data.model)?;
            let bytes = self.photo(article)?;
            Some((code(&r.data.brand, &r.data.model), Arc::new(bytes)))
        });
        found.collect()
    }
}

/// Reduz uma imagem e passa-a a JPEG, direita e sobre fundo branco.
fn reduce(bytes: &[u8]) -> Result<Vec<u8>, Failure> {
    use image::{DynamicImage, ImageDecoder, ImageReader, RgbImage};
    let unread = |e: image::ImageError| crate::failure!("Não leu a imagem: {}", e);
    let reader = ImageReader::new(std::io::Cursor::new(bytes)).with_guessed_format()?;
    let mut decoder = reader.into_decoder().map_err(unread)?;
    // As fotografias dos telemóveis dizem à parte para que lado estão viradas.
    let turn = decoder.orientation().map_err(unread)?;
    let mut photo = DynamicImage::from_decoder(decoder).map_err(unread)?;
    photo.apply_orientation(turn);
    if photo.width().max(photo.height()) > PHOTO_SIDE {
        let filter = image::imageops::FilterType::CatmullRom;
        photo = photo.resize(PHOTO_SIDE, PHOTO_SIDE, filter);
    }
    let photo = photo.to_rgba8();
    let over_white = |c: u8, a: u8| {
        let (c, a) = (u32::from(c), u32::from(a));
        ((c * a + 255 * (255 - a)) / 255) as u8
    };
    let plain = RgbImage::from_fn(photo.width(), photo.height(), |x, y| {
        let [r, g, b, a] = photo.get_pixel(x, y).0;
        image::Rgb([r, g, b].map(|c| over_white(c, a)))
    });
    let mut out = Vec::new();
    let encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 85);
    plain.write_with_encoder(encoder).map_err(unread)?;
    Ok(out)
}

// --- No projeto -----------------------------------------------------------------------------

/// Dá o artigo ao aparelho do elemento `id` da folha `page`: a todas as peças com a mesma TAG,
/// ou a todos os traços de um cabo. `None` tira-o. O valor do artigo, se o tiver, escreve-se na
/// peça principal. Diz se alguma coisa mudou.
pub fn assign(pages: &mut [ProjectPage], page: usize, id: i32, article: Option<&Article>) -> bool {
    let value = article.map(|a| a.value.trim()).filter(|v| !v.is_empty());
    set(pages, page, id, article.map(Article::code), value)
}

fn set(
    pages: &mut [ProjectPage],
    page: usize,
    id: i32,
    article: Option<String>,
    value: Option<&str>,
) -> bool {
    let item = (pages.get(page)).and_then(|p| p.doc.items.iter().find(|i| i.id == id));
    let Some(item) = item
        .filter(|i| i.is_cable() || crate::symbols::identity::is_part(i))
        .cloned()
    else {
        return false;
    };
    let mut own: Vec<(usize, &mut SchematicItem)> = (pages.iter_mut().enumerate())
        .flat_map(|(n, p)| p.doc.items.iter_mut().map(move |i| (n, i)))
        .filter(|(n, i)| (*n, i.id) == (page, id) || parts::same_device(&item, i))
        .collect();
    let main = (own.iter().enumerate())
        .min_by_key(|(_, (_, i))| (parts::priority(i), i.tipo))
        .map(|(k, _)| k);
    let mut changed = false;
    for (k, (_, part)) in own.iter_mut().enumerate() {
        let before = (part.article.clone(), part.value.clone());
        part.article.clone_from(&article);
        if let Some(value) = value.filter(|_| Some(k) == main || part.is_cable()) {
            part.value = value.to_string();
        }
        changed |= before != (part.article.clone(), part.value.clone());
    }
    changed
}

/// Dá o artigo a todos os aparelhos da linha `key` da lista de peças.
pub fn assign_row(pages: &mut [ProjectPage], key: &str, article: Option<&Article>) -> bool {
    let mut changed = false;
    for (page, id) in parts::devices_of(pages, key) {
        changed |= assign(pages, page, id, article);
    }
    changed
}

/// Prepara uma peça acabada de colocar: o artigo e o valor dele, que fica à vista.
pub fn dress(item: &mut SchematicItem, article: &Article) {
    item.article = Some(article.code());
    let value = article.value.trim();
    if !value.is_empty() {
        item.value = value.to_string();
        if !item.is_cable() {
            item.show_value = 1;
        }
    }
}

/// Põe na lista de peças do projeto a cópia dos dados do artigo. O que lá está escrito fica: o
/// preço pode ter sido mudado só neste projeto. Ver [`refresh`].
pub fn adopt(list: &mut PartsList, article: &Article) {
    let entry = list.entry_mut(&parts::article_key(&article.code()));
    fill(entry, article.data());
}

/// Junta a `data` o que lhe falta.
fn fill(data: &mut PartData, new: PartData) {
    for (own, new) in [
        (&mut data.model, new.model),
        (&mut data.brand, new.brand),
        (&mut data.price, new.price),
        (&mut data.title, new.title),
        (&mut data.unit, new.unit),
        (&mut data.link, new.link),
    ] {
        if own.trim().is_empty() {
            *own = new;
        }
    }
}

/// Copia para o projeto os dados dos artigos que as peças trazem e ele ainda não tem: vieram
/// coladas de outro. Diz se juntou algum.
pub fn adopt_missing(list: &mut PartsList, pages: &[ProjectPage], catalog: &Catalog) -> bool {
    let before = list.entries.len();
    let codes = pages.iter().flat_map(|p| &p.doc.items);
    for code in codes.filter_map(|i| i.article.as_deref()) {
        if list.entries.contains_key(&parts::article_key(code)) {
            continue;
        }
        if let Some(article) = catalog.articles.iter().find(|a| a.code() == code) {
            adopt(list, article);
        }
    }
    list.entries.len() != before
}

/// Traz do catálogo o preço, a descrição, a unidade e a ficha técnica das peças do projeto, com
/// artigo ou só com a mesma marca e modelo. O que está vazio no catálogo não apaga nada. Devolve
/// quantas linhas mudaram.
pub fn refresh(list: &mut PartsList, catalog: &Catalog) -> usize {
    let update = |old: &mut String, new: String| {
        if !new.is_empty() {
            *old = new;
        }
    };
    let bring = |data: &mut PartData| -> Option<String> {
        let new = catalog.find(&data.brand, &data.model)?.data();
        update(&mut data.price, new.price);
        update(&mut data.unit, new.unit);
        update(&mut data.link, new.link);
        Some(new.title)
    };
    let mut changed = 0;
    for (key, data) in &mut list.entries {
        let before = data.clone();
        if let Some(title) = bring(data).filter(|_| crate::model::parts_list::is_article_key(key)) {
            update(&mut data.title, title);
        }
        changed += usize::from(*data != before);
    }
    for line in &mut list.manual {
        let before = line.clone();
        if let Some(title) = bring(&mut line.data) {
            update(&mut line.description, title);
        }
        changed += usize::from(*line != before);
    }
    changed
}

/// Um artigo com o que uma linha da lista já tem: os dados escritos, e a peça e o valor da folha.
pub fn draft(pages: &[ProjectPage], row: &Row) -> Article {
    let main = parts::devices_of(pages, &row.key).into_iter().next();
    let main = main.and_then(|(p, id)| pages[p].doc.items.iter().find(|i| i.id == id));
    let data = &row.data;
    let title = match data.title.trim() {
        "" => row.name.trim(),
        title => title,
    };
    Article {
        id: 0,
        reference: data.model.trim().to_string(),
        brand: data.brand.trim().to_string(),
        description: title.to_string(),
        price: data.price.trim().to_string(),
        unit: data.unit.trim().to_string(),
        value: main.map_or(String::new(), |i| i.value.trim().to_string()),
        link: data.link.trim().to_string(),
        part: main.map_or(String::new(), |i| OnSheet::of(i).code()),
        photo: String::new(),
    }
}

/// Junta ao catálogo o que uma linha da lista tem escrito, e dá o artigo aos aparelhos dela, para
/// ficarem ligados; o que está escrito na folha não muda. Se o artigo já lá está, usa-se esse.
/// `None` se a linha não tem modelo.
pub fn keep(
    catalog: &mut Catalog,
    pages: &mut [ProjectPage],
    list: &mut PartsList,
    row: &Row,
) -> Option<u32> {
    let data = &row.data;
    if data.model.trim().is_empty() {
        return None;
    }
    let known = catalog.find(&data.brand, &data.model).map(|a| a.id);
    let id = known.unwrap_or_else(|| catalog.add(draft(pages, row)));
    if row.manual.is_none() && !crate::model::parts_list::is_article_key(&row.key) {
        let article = catalog.get(id)?.clone();
        for (page, id) in parts::devices_of(pages, &row.key) {
            set(pages, page, id, Some(article.code()), None);
        }
        // O preço deste projeto fica; do catálogo vem o que lhe falta.
        let entry = list.entry_mut(&parts::article_key(&article.code()));
        let excluded = data.excluded;
        *entry = PartData {
            model: String::new(),
            brand: String::new(),
            excluded,
            ..data.clone()
        };
        fill(entry, article.data());
    }
    Some(id)
}

mod prices;
mod transfer;
pub use prices::{Change, Column, Field, PriceTable, Quote, MAX_NEW};
pub use transfer::{Incoming, Merged};

#[cfg(test)]
mod tests;
