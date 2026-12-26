//! Retrato do programa: tudo o que ele produz, em ficheiros de texto que se comparam.
//!
//! Serve para arrumar o código sem mudar o que ele faz. Tira-se um antes e compara-se depois:
//!
//! ```text
//! cargo run --release -p rustsimu-app --example retrato -- tirar .retrato
//! cargo run --release -p rustsimu-app --example retrato -- comparar .retrato
//! ```
//!
//! O retrato guarda também os projetos de onde partiu, em `entrada/`: mudar `Projetos/` de sítio
//! não conta como diferença. As datas de hoje saem como `HOJE`.

mod album;
mod edicao;
mod pecas;
mod projetos;
mod simulacao;

use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use album::Album;

/// Uma parte do retrato. Cada uma corre por si, em paralelo com as outras.
type Tarefa<'a> = (String, Box<dyn Fn(&Album) + Send + Sync + 'a>);

/// Tamanho mínimo da pilha de cada linha de execução: a leitura dos SVG é recursiva.
const PILHA: usize = 32 << 20;

fn main() -> ExitCode {
    let pedido: Vec<String> = std::env::args().skip(1).collect();
    let (modo, pasta) = match &pedido[..] {
        [modo, pasta] => (modo.as_str(), PathBuf::from(pasta)),
        _ => ("", PathBuf::new()),
    };
    match modo {
        "tirar" if pasta.join("entrada").exists() => {
            eprintln!(
                "Já há um retrato em {}: apague-o primeiro.",
                pasta.display()
            );
            ExitCode::FAILURE
        }
        "tirar" => {
            prepara(&pasta.join("entrada")).expect("copiar os projetos");
            let album = tira(&pasta.join("entrada"));
            album.grava(&pasta.join("saida")).expect("gravar o retrato");
            println!("{} ficheiros em {}", album.len(), pasta.display());
            ExitCode::SUCCESS
        }
        "comparar" if pasta.join("entrada").exists() => {
            let album = tira(&pasta.join("entrada"));
            let mudou = album
                .compara(&pasta.join("saida"), &pasta.join("agora"))
                .expect("ler o retrato");
            if mudou.is_empty() {
                println!("Nada mudou: {} ficheiros iguais.", album.len());
                return ExitCode::SUCCESS;
            }
            println!("{} de {} ficheiros mudaram:", mudou.len(), album.len());
            for linha in &mudou {
                println!("  {linha}");
            }
            println!("Os novos ficaram em {}", pasta.join("agora").display());
            ExitCode::FAILURE
        }
        _ => {
            eprintln!("uso: retrato tirar|comparar PASTA");
            ExitCode::FAILURE
        }
    }
}

fn raiz() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

/// Copia para dentro do retrato os projetos e as chaves dos textos de que ele parte.
fn prepara(entrada: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(entrada)?;
    let ensaios = "crates/rustsimu-core/tests/fixtures";
    for pasta in ["Projetos", ensaios, &format!("{ensaios}/projetos")] {
        for ficheiro in std::fs::read_dir(raiz().join(pasta))? {
            let ficheiro = ficheiro?.path();
            if let (true, Some(nome)) = (ficheiro.is_file(), ficheiro.file_name()) {
                std::fs::copy(&ficheiro, entrada.join(nome))?;
            }
        }
    }
    std::fs::write(entrada.join(pecas::CHAVES), pecas::chaves(&raiz())?)
}

fn tira(entrada: &Path) -> Album {
    let inicio = Instant::now();
    let mut tarefas: Vec<Tarefa> = Vec::new();
    // As mais demoradas primeiro, para as últimas não ficarem à espera de uma só.
    edicao::tarefas(entrada, &mut tarefas);
    simulacao::tarefas(entrada, &mut tarefas);
    projetos::tarefas(entrada, &mut tarefas);
    pecas::tarefas(entrada, &mut tarefas);
    let album = Album::default();
    let seguinte = AtomicUsize::new(0);
    let linhas = std::thread::available_parallelism().map_or(4, |n| n.get());
    std::thread::scope(|s| {
        for _ in 0..linhas {
            let trabalha = || {
                while let Some((nome, faz)) = tarefas.get(seguinte.fetch_add(1, Ordering::Relaxed))
                {
                    let comeco = Instant::now();
                    faz(&album);
                    let segundos = comeco.elapsed().as_secs_f32();
                    if segundos > 10.0 {
                        eprintln!("{nome}: {segundos:.0} s");
                    }
                }
            };
            let linha = std::thread::Builder::new().stack_size(PILHA);
            linha.spawn_scoped(s, trabalha).expect("linha de execução");
        }
    });
    eprintln!(
        "{} partes em {:.0} s",
        tarefas.len(),
        inicio.elapsed().as_secs_f32()
    );
    album
}
