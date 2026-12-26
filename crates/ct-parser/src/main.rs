//! O leitor na linha de comandos: lê um corpo `.ct` decifrado e escreve o resumo.
//!
//! Uso: `ct-parser <corpo.txt> [--json <saida>]`
//!      `ct-parser --pic <PIC.BIN> [--svg <dir>]`
//!      `ct-parser --sym <corpo.txt> [--svg <dir>]`
//! O corpo é a saída de `decifra_ct.py` (arquivo `*.ct.corpo.txt`); o PIC.BIN é
//! o catálogo de símbolos vetoriais (bin/PIC.BIN).
//!
//! // RE: o corpo analógico do Python `analise/scripts/parse_ct.py` (4/4 corpus validados)
//! // RE: o modo --pic espelha o Python `analise/scripts/parse_pic.py` (galeria validada)
//! // RE: o modo --sym espelha o Python `analise/scripts/parse_sym.py` (galeria validada)

use std::io::Write;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 || args.iter().any(|a| a == "-h" || a == "--help") {
        eprintln!("uso: ct-parser <corpo.txt> [--json <saida>]");
        eprintln!("     ct-parser --pic <PIC.BIN> [--svg <dir>]");
        eprintln!("     ct-parser --sym <corpo.txt> [--svg <dir>]");
        std::process::exit(2);
    }
    if let Some(p) = args.iter().position(|a| a == "--pic") {
        executa_pic(&args[p + 1..], svg_dir(&args));
        return;
    }
    if let Some(p) = args.iter().position(|a| a == "--sym") {
        executa_sym(&args[p + 1..], svg_dir(&args));
        return;
    }
    let caminho = args[1].clone();
    let saida_json = args
        .iter()
        .position(|a| a == "--json")
        .and_then(|p| args.get(p + 1).cloned());

    let corpo = match std::fs::read(&caminho) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("falha ao ler {}: {e}", caminho);
            std::process::exit(1);
        }
    };
    let nome = std::path::Path::new(&caminho)
        .file_name()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or(caminho.clone());

    match ct_parser::Pagina::parse(&corpo) {
        Ok(pag) => {
            let rede = pag.rede();
            let mut graus: std::collections::BTreeMap<u32, usize> = Default::default();
            for a in &rede.arestas {
                *graus.entry(a.componente).or_default() += 1;
            }
            println!(
                "objetos: {} | gates: {} | CONs: {} | syms: {} | separadores: {}",
                pag.objetos.len(),
                pag.gates.len(),
                pag.cons.len(),
                pag.syms.len(),
                pag.separadores
            );
            println!(
                "nos de rede: {} | componentes com portas: {} | gates orfaos: {}",
                rede.nos.len(),
                graus.len(),
                rede.gates_orfaos
            );
            for (id, portas) in graus {
                if let Some(o) = pag.objetos.get(&id) {
                    println!(
                        "  O{0:<3} {1:<16} portas={2} ang={3}",
                        id, o.tipo, portas, o.angulo
                    );
                }
            }
            if let Some(destino) = saida_json {
                match std::fs::File::create(&destino) {
                    Ok(mut f) => {
                        let _ = f.write_all(ct_parser::pagina_json(&pag, &nome).as_bytes());
                        println!("json: {destino}");
                    }
                    Err(e) => {
                        eprintln!("falha ao gravar {destino}: {e}");
                        std::process::exit(1);
                    }
                }
            }
        }
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    }
}

/// Diretorio da opcao `--svg <dir>` (opcional).
fn svg_dir(args: &[String]) -> Option<String> {
    args.iter()
        .position(|a| a == "--svg")
        .and_then(|p| args.get(p + 1).cloned())
}

/// Modo `--pic`: imprime o resumo do catalogo e, se pedido, renderiza os SVGs.
fn executa_pic(resto: &[String], dir_svg: Option<String>) {
    let Some(caminho) = resto.first() else {
        eprintln!("--pic exige o caminho do PIC.BIN");
        std::process::exit(2);
    };
    let dados = match std::fs::read(caminho) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("falha ao ler {caminho}: {e}");
            std::process::exit(1);
        }
    };
    let regs = match ct_parser::pic::parse_pic_bin(&dados) {
        Ok(r) => r,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let total: usize = regs.iter().map(|r| r.n as usize).sum();
    println!("records: {} | comandos: {}", regs.len(), total);
    for r in &regs {
        println!(
            "  {0:<12} n={1:<4} W={2:<7} H={3:<7} X0={4:<7} Y0={5}",
            r.nome, r.n, r.w, r.h, r.x0, r.y0
        );
    }
    if let Some(dir) = dir_svg {
        if let Err(e) = std::fs::create_dir_all(&dir) {
            eprintln!("falha ao criar {dir}: {e}");
            std::process::exit(1);
        }
        let mut n = 0;
        for r in &regs {
            let nome = r.nome.trim_end_matches(".PIC");
            let arq = format!("{dir}/{nome}.svg");
            if let Err(e) = std::fs::File::create(&arq).and_then(|mut f| {
                f.write_all(ct_parser::pic::render_svg(r, 256.0, false).as_bytes())
            }) {
                eprintln!("falha ao gravar {arq}: {e}");
                std::process::exit(1);
            }
            n += 1;
        }
        println!("svg: {n} arquivos em {dir}");
    }
}

/// Modo `--sym`: imprime o resumo dos SYMs do corpo e, se pedido, renderiza os
/// SVGs por objeto (com o frame do bbox) e o circuito inteiro — espelho do
/// `parse_sym.py` (galeria `decifrados/syms_svg/`).
fn executa_sym(resto: &[String], dir_svg: Option<String>) {
    let Some(caminho) = resto.first() else {
        eprintln!("--sym exige o caminho do corpo .ct decifrado");
        std::process::exit(2);
    };
    let dados = match std::fs::read(caminho) {
        Ok(d) => d,
        Err(e) => {
            eprintln!("falha ao ler {caminho}: {e}");
            std::process::exit(1);
        }
    };
    let pag = match ct_parser::Pagina::parse(&dados) {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };
    let mut com_sym = 0;
    let mut variantes = 0;
    for o in pag.objetos.values() {
        let lista = ct_parser::sym::syms_do_objeto(o, &pag.syms);
        if !lista.is_empty() {
            com_sym += 1;
            variantes += lista.len();
        }
    }
    println!(
        "objetos: {} | syms: {} | objetos com simbolo: {} | variantes: {}",
        pag.objetos.len(),
        pag.syms.len(),
        com_sym,
        variantes
    );
    for o in pag.objetos.values() {
        for (variante, nsym, _) in ct_parser::sym::syms_do_objeto(o, &pag.syms) {
            println!(
                "  O{0:<3} {1:<24} {2:<8} SYM {3}",
                o.id, o.tipo, variante, nsym
            );
        }
    }
    if let Some(dir) = dir_svg {
        if let Err(e) = std::fs::create_dir_all(&dir) {
            eprintln!("falha ao criar {dir}: {e}");
            std::process::exit(1);
        }
        let mut n = 0;
        for o in pag.objetos.values() {
            for (_, nsym, sim) in ct_parser::sym::syms_do_objeto(o, &pag.syms) {
                let arq = format!("{dir}/O{}_{}_sym{}.svg", o.id, o.tipo, nsym);
                if let Err(e) = std::fs::File::create(&arq).and_then(|mut f| {
                    f.write_all(ct_parser::sym::svg_objeto(o, sim, true).as_bytes())
                }) {
                    eprintln!("falha ao gravar {arq}: {e}");
                    std::process::exit(1);
                }
                n += 1;
            }
        }
        let arq = format!("{dir}/circuito.svg");
        if let Err(e) = std::fs::File::create(&arq)
            .and_then(|mut f| f.write_all(ct_parser::sym::svg_circuito(&pag).as_bytes()))
        {
            eprintln!("falha ao gravar {arq}: {e}");
            std::process::exit(1);
        }
        println!("svg: {n} + circuito em {dir}");
    }
}
