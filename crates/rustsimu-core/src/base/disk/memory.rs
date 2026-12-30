//! O disco em memória do navegador.
//!
//! Quem o usa pode saber de cada mudança ([`on_change`]), para a guardar, e repor o que guardou da
//! última vez ([`put_back`]).

use std::collections::BTreeMap;
use std::io::{self, Read, Write};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use web_time::SystemTime;

#[derive(Clone)]
enum Node {
    Folder,
    File(Arc<[u8]>, SystemTime),
}

/// Um ficheiro mudou: o caminho e o que lá está agora, ou `None` se foi apagado.
pub type Listener = fn(&Path, Option<(&[u8], SystemTime)>);

static LISTENER: Mutex<Option<Listener>> = Mutex::new(None);
static DISK: Mutex<BTreeMap<PathBuf, Node>> = Mutex::new(BTreeMap::new());

fn disk() -> MutexGuard<'static, BTreeMap<PathBuf, Node>> {
    DISK.lock().unwrap_or_else(|e| e.into_inner())
}

fn missing() -> io::Error {
    io::ErrorKind::NotFound.into()
}

/// Passa a chamar `listener` em cada mudança. Ele não pode mexer no disco.
pub fn on_change(listener: Listener) {
    *LISTENER.lock().unwrap_or_else(|e| e.into_inner()) = Some(listener);
}

fn changed(path: &Path, now: Option<&Node>) {
    let listener = *LISTENER.lock().unwrap_or_else(|e| e.into_inner());
    let Some(listener) = listener else { return };
    match now {
        Some(Node::File(bytes, time)) => listener(path, Some((bytes, *time))),
        Some(Node::Folder) => {}
        None => listener(path, None),
    }
}

/// Repõe o que se guardou noutra visita, ou o que mudou noutro separador, sem avisar ninguém.
/// Sem conteúdo, o ficheiro foi apagado.
pub fn put_back(path: &Path, content: Option<(Vec<u8>, SystemTime)>) {
    let path = clean(path);
    let mut disk = disk();
    let Some((bytes, time)) = content else {
        disk.remove(&path);
        return;
    };
    for folder in path.ancestors().skip(1).filter(|p| *p != Path::new("/")) {
        disk.entry(folder.to_path_buf()).or_insert(Node::Folder);
    }
    disk.insert(path, Node::File(bytes.into(), time));
}

/// Sem `.` nem `..`, e sempre a partir da raiz.
fn clean(path: &Path) -> PathBuf {
    let mut out = PathBuf::from("/");
    for part in path.components() {
        match part {
            Component::Normal(name) => out.push(name),
            Component::ParentDir => {
                out.pop();
            }
            _ => {}
        }
    }
    out
}

/// Põe no disco os ficheiros de um pacote: `[tamanho do nome][nome][tamanho][bytes]`…, com os
/// tamanhos em 32 bits, tudo comprimido com gzip.
pub fn unpack(packed: &[u8], root: &Path) -> io::Result<usize> {
    let mut all = Vec::new();
    flate2::read::GzDecoder::new(packed).read_to_end(&mut all)?;
    let mut rest = all.as_slice();
    let mut count = 0;
    while !rest.is_empty() {
        let mut take = |n: usize| -> io::Result<&[u8]> {
            if rest.len() < n {
                return Err(io::ErrorKind::UnexpectedEof.into());
            }
            let (now, after) = rest.split_at(n);
            rest = after;
            Ok(now)
        };
        let size = |b: &[u8]| u32::from_le_bytes([b[0], b[1], b[2], b[3]]) as usize;
        let n = size(take(4)?);
        let name = std::str::from_utf8(take(n)?)
            .map_err(io::Error::other)?
            .to_string();
        let n = size(take(4)?);
        let bytes = take(n)?.to_vec();
        let path = root.join(name);
        if let Some(parent) = path.parent() {
            create_dir_all(parent)?;
        }
        write(&path, bytes)?;
        count += 1;
    }
    Ok(count)
}

pub struct Metadata {
    size: Option<u64>,
    time: SystemTime,
}

impl Metadata {
    pub fn is_dir(&self) -> bool {
        self.size.is_none()
    }

    pub fn is_file(&self) -> bool {
        self.size.is_some()
    }

    #[allow(clippy::len_without_is_empty)]
    pub fn len(&self) -> u64 {
        self.size.unwrap_or(0)
    }

    pub fn modified(&self) -> io::Result<SystemTime> {
        Ok(self.time)
    }
}

pub fn metadata(path: impl AsRef<Path>) -> io::Result<Metadata> {
    let path = clean(path.as_ref());
    if path == Path::new("/") {
        let time = SystemTime::UNIX_EPOCH;
        return Ok(Metadata { size: None, time });
    }
    Ok(match disk().get(&path).ok_or_else(missing)? {
        Node::Folder => Metadata {
            size: None,
            time: SystemTime::UNIX_EPOCH,
        },
        Node::File(bytes, time) => Metadata {
            size: Some(bytes.len() as u64),
            time: *time,
        },
    })
}

pub fn canonicalize(path: impl AsRef<Path>) -> io::Result<PathBuf> {
    metadata(&path).map(|_| clean(path.as_ref()))
}

pub fn read(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
    match disk().get(&clean(path.as_ref())) {
        Some(Node::File(bytes, _)) => Ok(bytes.to_vec()),
        _ => Err(missing()),
    }
}

pub fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
    String::from_utf8(read(path)?).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

pub fn write(path: impl AsRef<Path>, content: impl AsRef<[u8]>) -> io::Result<()> {
    let node = Node::File(content.as_ref().into(), SystemTime::now());
    let path = clean(path.as_ref());
    disk().insert(path.clone(), node.clone());
    changed(&path, Some(&node));
    Ok(())
}

pub fn copy(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<u64> {
    let bytes = read(from)?;
    write(to, &bytes)?;
    Ok(bytes.len() as u64)
}

pub fn create_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
    let path = clean(path.as_ref());
    let mut disk = disk();
    for folder in path.ancestors().filter(|p| *p != Path::new("/")) {
        disk.entry(folder.to_path_buf()).or_insert(Node::Folder);
    }
    Ok(())
}

pub fn remove_file(path: impl AsRef<Path>) -> io::Result<()> {
    let path = clean(path.as_ref());
    disk().remove(&path).ok_or_else(missing)?;
    changed(&path, None);
    Ok(())
}

pub fn remove_dir(path: impl AsRef<Path>) -> io::Result<()> {
    if read_dir(&path)?.next().is_some() {
        return Err(io::ErrorKind::DirectoryNotEmpty.into());
    }
    remove_file(path)
}

pub fn remove_dir_all(path: impl AsRef<Path>) -> io::Result<()> {
    let path = clean(path.as_ref());
    let mut gone = Vec::new();
    disk().retain(|p, _| {
        let stays = !p.starts_with(&path);
        if !stays {
            gone.push(p.clone());
        }
        stays
    });
    gone.iter().for_each(|p| changed(p, None));
    Ok(())
}

pub fn rename(from: impl AsRef<Path>, to: impl AsRef<Path>) -> io::Result<()> {
    let (from, to) = (clean(from.as_ref()), clean(to.as_ref()));
    let node = disk().remove(&from).ok_or_else(missing)?;
    disk().insert(to.clone(), node.clone());
    changed(&from, None);
    changed(&to, Some(&node));
    Ok(())
}

pub struct DirEntry(PathBuf);

impl DirEntry {
    pub fn path(&self) -> PathBuf {
        self.0.clone()
    }

    pub fn file_name(&self) -> std::ffi::OsString {
        self.0.file_name().unwrap_or_default().to_os_string()
    }
}

pub fn read_dir(path: impl AsRef<Path>) -> io::Result<std::vec::IntoIter<io::Result<DirEntry>>> {
    let path = clean(path.as_ref());
    if !metadata(&path)?.is_dir() {
        return Err(io::ErrorKind::NotADirectory.into());
    }
    let inside = |(p, _): &(&PathBuf, &Node)| p.starts_with(&path);
    let found: Vec<_> = (disk().range(path.clone()..).take_while(inside))
        .filter(|(p, _)| p.parent() == Some(&path))
        .map(|(p, _)| Ok(DirEntry(p.clone())))
        .collect();
    Ok(found.into_iter())
}

/// Um ficheiro aberto para escrever.
#[derive(Debug)]
pub struct File(PathBuf);

impl File {
    pub fn create(path: impl AsRef<Path>) -> io::Result<Self> {
        write(&path, [])?;
        Ok(Self(clean(path.as_ref())))
    }

    pub fn options() -> OpenOptions {
        OpenOptions
    }

    pub fn sync_all(&self) -> io::Result<()> {
        Ok(())
    }

    /// Cada separador do navegador tem o seu disco: ninguém disputa os ficheiros.
    pub fn try_lock(&self) -> io::Result<()> {
        Ok(())
    }
}

impl Write for File {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        let mut all = read(&self.0).unwrap_or_default();
        all.extend_from_slice(bytes);
        write(&self.0, all)?;
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Só o que o programa usa: abre o ficheiro e cria-o se faltar, para acrescentar no fim.
pub struct OpenOptions;

impl OpenOptions {
    pub fn create(&mut self, _: bool) -> &mut Self {
        self
    }

    pub fn truncate(&mut self, _: bool) -> &mut Self {
        self
    }

    pub fn write(&mut self, _: bool) -> &mut Self {
        self
    }

    pub fn append(&mut self, _: bool) -> &mut Self {
        self
    }

    pub fn open(&self, path: impl AsRef<Path>) -> io::Result<File> {
        if metadata(&path).is_err() {
            write(&path, [])?;
        }
        Ok(File(clean(path.as_ref())))
    }
}

#[cfg(test)]
mod tests;
