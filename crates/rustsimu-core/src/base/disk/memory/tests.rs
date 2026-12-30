//! O disco em memória: o mesmo que o do sistema faria, o aviso das mudanças e o pacote da página.

use super::*;

/// Uma pasta só deste teste: o disco é um para todos.
fn folder(name: &str) -> PathBuf {
    let dir = Path::new("/ensaio").join(name);
    create_dir_all(&dir).unwrap();
    dir
}

fn names(dir: &Path) -> Vec<String> {
    let entries = read_dir(dir).unwrap().flatten();
    let names = entries.map(|e| e.file_name().to_string_lossy().into_owned());
    names.collect()
}

#[test]
fn guarda_le_e_apaga() {
    let dir = folder("guarda");
    let file = dir.join("a.toml");
    write(&file, "um").unwrap();
    assert_eq!(read_to_string(&file).unwrap(), "um");
    assert!(metadata(&file).unwrap().is_file());
    assert_eq!(metadata(&file).unwrap().len(), 2);
    remove_file(&file).unwrap();
    assert_eq!(read(&file).unwrap_err().kind(), io::ErrorKind::NotFound);
    assert!(remove_file(&file).is_err());
}

#[test]
fn uma_pasta_so_mostra_o_que_esta_logo_dentro_dela() {
    let dir = folder("lista");
    write(dir.join("b.toml"), "").unwrap();
    create_dir_all(dir.join("dentro/mais")).unwrap();
    write(dir.join("dentro/c.toml"), "").unwrap();
    // Um nome que começa igual não é da pasta.
    write("/ensaio/lista-2.toml", "").unwrap();
    assert_eq!(names(&dir), ["b.toml", "dentro"]);
    assert!(read_dir(dir.join("b.toml")).is_err());
    assert!(remove_dir(&dir).is_err(), "não está vazia");
    remove_dir_all(&dir).unwrap();
    assert!(metadata(&dir).is_err());
    assert!(metadata("/ensaio/lista-2.toml").is_ok());
}

#[test]
fn os_caminhos_com_pontos_dao_ao_mesmo_ficheiro() {
    let dir = folder("pontos");
    write(dir.join("x/../a.toml"), "um").unwrap();
    assert_eq!(read_to_string(dir.join("./a.toml")).unwrap(), "um");
    let real = canonicalize(dir.join("x/../a.toml")).unwrap();
    assert_eq!(real, dir.join("a.toml"));
}

#[test]
fn escreve_se_um_ficheiro_aos_bocados() {
    let file = folder("bocados").join("a.txt");
    let mut open = File::create(&file).unwrap();
    open.write_all(b"um ").unwrap();
    open.write_all(b"dois").unwrap();
    assert_eq!(read_to_string(&file).unwrap(), "um dois");
    let mut more = File::options().append(true).open(&file).unwrap();
    more.write_all(b" tres").unwrap();
    assert_eq!(read_to_string(&file).unwrap(), "um dois tres");
}

static SEEN: Mutex<Vec<String>> = Mutex::new(Vec::new());

/// O único teste que põe quem ouve: há um para todo o disco.
#[test]
fn avisa_do_que_muda_e_nao_do_que_se_repoe() {
    let dir = folder("avisos");
    on_change(|path, now| {
        if path.starts_with("/ensaio/avisos") {
            let name = path.file_name().unwrap().to_string_lossy();
            let now = now.map(|(b, _)| String::from_utf8_lossy(b).into_owned());
            let line = format!("{name}={}", now.as_deref().unwrap_or("-"));
            SEEN.lock().unwrap().push(line);
        }
    });
    let old = SystemTime::UNIX_EPOCH;
    put_back(&dir.join("velha/z"), Some((b"0".to_vec(), old)));
    assert_eq!(read(dir.join("velha/z")).unwrap(), b"0");
    let time = metadata(dir.join("velha/z")).unwrap().modified().unwrap();
    assert_eq!(time, old, "fica com a hora com que foi guardado");
    assert!(metadata(dir.join("velha")).unwrap().is_dir());
    put_back(&dir.join("velha/z"), None);
    assert!(metadata(dir.join("velha/z")).is_err());
    assert!(SEEN.lock().unwrap().is_empty());

    write(dir.join("a"), "1").unwrap();
    rename(dir.join("a"), dir.join("b")).unwrap();
    copy(dir.join("b"), dir.join("c")).unwrap();
    remove_file(dir.join("b")).unwrap();
    assert!(remove_file(dir.join("b")).is_err());
    let seen = std::mem::take(&mut *SEEN.lock().unwrap());
    assert_eq!(seen, ["a=1", "a=-", "b=1", "c=1", "b=-"]);
}

fn packed(files: &[(&str, &[u8])]) -> Vec<u8> {
    let mut all = Vec::new();
    for (name, bytes) in files {
        for part in [name.as_bytes(), bytes] {
            all.extend((part.len() as u32).to_le_bytes());
            all.extend(part);
        }
    }
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(&all).unwrap();
    gz.finish().unwrap()
}

#[test]
fn abre_o_pacote_da_pagina() {
    let dir = folder("pacote");
    let files: [(&str, &[u8]); 2] = [("simbolos/IEC/a.svg", b"<svg/>"), ("Projetos/b.toml", b"")];
    assert_eq!(unpack(&packed(&files), &dir).unwrap(), 2);
    assert_eq!(read(dir.join("simbolos/IEC/a.svg")).unwrap(), b"<svg/>");
    assert_eq!(names(&dir), ["Projetos", "simbolos"]);

    let whole = packed(&files);
    let mut all = Vec::new();
    flate2::read::GzDecoder::new(whole.as_slice())
        .read_to_end(&mut all)
        .unwrap();
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast());
    gz.write_all(&all[..all.len() - 6]).unwrap();
    let cut = gz.finish().unwrap();
    assert!(unpack(&cut, &dir).is_err(), "um pacote cortado não abre");
}
