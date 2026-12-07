//! Testes de corpus: paridade exata com o `parse_ct.py` validado (4/4 corpus).

use std::collections::BTreeMap;

fn tp101() -> ct_parser::Pagina {
    let bytes = include_bytes!("fixtures/TP101_17.ct.corpo.txt");
    ct_parser::Pagina::parse(bytes).expect("TP101_17 deve decodificar")
}

fn d23() -> ct_parser::Pagina {
    let bytes = include_bytes!("fixtures/d_23.ct.corpo.txt");
    ct_parser::Pagina::parse(bytes).expect("d_23 deve decodificar")
}

fn digi001() -> ct_parser::Pagina {
    let bytes = include_bytes!("fixtures/digi001.ct.corpo.txt");
    ct_parser::Pagina::parse(bytes).expect("digi001 deve decodificar")
}

fn re1() -> ct_parser::Pagina {
    let bytes = include_bytes!("fixtures/re1.ct.corpo.txt");
    ct_parser::Pagina::parse(bytes).expect("re1 deve decodificar")
}

/// Contadores consolidados por corpus: (objetos, gates, cons, syms, separadores,
/// nós de rede, componentes com portas, gates órfãos).
const ESPERADO: &[(&str, [usize; 8])] = &[
    ("TP101_17", [94, 67, 19, 8, 1, 39, 12, 0]),
    ("d_23", [107, 78, 29, 17, 1, 37, 17, 0]),
    ("digi001", [2, 1, 0, 1, 1, 1, 1, 0]),
    ("re1", [5, 4, 0, 0, 1, 4, 1, 0]),
];

fn resumo(pag: &ct_parser::Pagina) -> [usize; 8] {
    let rede = pag.rede();
    let mut graus: BTreeMap<u32, usize> = BTreeMap::new();
    for a in &rede.arestas {
        *graus.entry(a.componente).or_default() += 1;
    }
    [
        pag.objetos.len(),
        pag.gates.len(),
        pag.cons.len(),
        pag.syms.len(),
        pag.separadores as usize,
        rede.nos.len(),
        graus.len(),
        rede.gates_orfaos as usize,
    ]
}

#[test]
fn corpus_batem_com_o_python() {
    let paginas = [
        ("TP101_17", tp101()),
        ("d_23", d23()),
        ("digi001", digi001()),
        ("re1", re1()),
    ];
    for (nome, esperado) in ESPERADO {
        let pag = &paginas.iter().find(|(n, _)| n == nome).unwrap().1;
        let obtido = resumo(pag);
        assert_eq!(
            (nome, &obtido[..]),
            (nome, &esperado[..]),
            "contadores divergem do parse_ct.py"
        );
    }
}

#[test]
fn tp101_portas_por_componente() {
    let pag = tp101();
    let rede = pag.rede();
    let mut graus: BTreeMap<u32, usize> = BTreeMap::new();
    for a in &rede.arestas {
        *graus.entry(a.componente).or_default() += 1;
    }
    // Contagem confere com o símbolo (NOTAS.md): WV_5=11, WV_3=9, CylDGPPAB=2, PVS3=3...
    // // RE: junções (PTriconnection) fazem parte da infraestrutura de linhas e
    // // RE: NÃO geram arestas — seus gates costuram nós (v. juncoes_costuram_pelo_gate).
    let esperados: &[(u32, usize)] = &[
        (0, 11), // WV_5
        (12, 2), // CylDGPPAB
        (16, 9), // WV_3
        (26, 3), // PVS3
        (30, 9), // WV_3
        (40, 2), // PVP1
        (43, 1), // PPE1
        (45, 2), // PVS4
        (48, 9), // WV_3
        (58, 2), // PVS2
        (90, 3), // TimerClosedP
    ];
    for (id, portas) in esperados {
        assert_eq!((*id, graus[id]), (*id, *portas));
    }
    assert!(
        !graus.contains_key(&63) && !graus.contains_key(&77),
        "junções (PTriconnection) não geram arestas"
    );
}

#[test]
fn tp101_rede_cruza_porta_1_da_valvula_com_pvs2() {
    // Verificação real: porta 1 da WV_5 (O0) e porta 1 da PVS2 (O58) no mesmo nó
    // {O1, O59}, unidos por `CON PLine 1 59`.
    let pag = tp101();
    let rede = pag.rede();
    let no_valvula = rede
        .arestas
        .iter()
        .find(|a| a.componente == 0 && a.porta == 1)
        .unwrap();
    let no_pvs2 = rede
        .arestas
        .iter()
        .find(|a| a.componente == 58 && a.porta == 1)
        .unwrap();
    assert_eq!(
        no_valvula.no, no_pvs2.no,
        "as duas portas 1 devem ir ao mesmo nó"
    );
    assert_eq!(no_valvula.conn, 1);
    assert_eq!(no_pvs2.conn, 59);
    // o mesmo nó tem exatamente as duas linhas-objeto
    let membros = rede.nos.get(&no_valvula.no).unwrap();
    assert_eq!(membros, &[1, 59]);
    assert_eq!(
        rede.no_da_conexao(59),
        Some(no_valvula.no),
        "no_da_conexao deve devolver o nó da Connection 59"
    );
}

#[test]
fn d23_portas_logicas_digitais() {
    let pag = d23();
    let rede = pag.rede();
    let mut graus: BTreeMap<u32, usize> = BTreeMap::new();
    for a in &rede.arestas {
        *graus.entry(a.componente).or_default() += 1;
    }
    assert_eq!(graus[&0], 2, "NotD1"); // O0
    assert_eq!(graus[&3], 4, "AndD1"); // O3
    assert_eq!(graus[&15], 4, "OrD1"); // O15
    assert_eq!(graus[&89], 5, "OutputQD1"); // O89
    let estilo = pag.cons[0].estilo.clone();
    assert_eq!(estilo, "DLine", "domínio digital usa DLine");
}

#[test]
fn portes_propriedades_lisp_do_objeto_wv5() {
    let pag = tp101();
    let o0 = pag.objetos.get(&0).unwrap();
    assert_eq!(o0.tipo, "WV_5");
    assert_eq!(o0.props.len(), 77);
    assert_eq!(
        o0.prop("description"),
        Some("5/2-Wege-Pneumatik-Impulsventil")
    );
    assert_eq!(o0.prop("BODY_COUNT"), Some("2"));
    assert_eq!(o0.prop("NN_FLOW"), Some("500"));
    // prop F tem contexto
    let f = o0
        .props
        .iter()
        .find(|p| p.contexto.as_deref() == Some("con_descr1"));
    assert!(f.is_some(), "esperava propriedade F con_descr1");
    assert_eq!(f.unwrap().nome, "x_offset");
}

#[test]
fn preview_ler_n_bytes_e_rodape() {
    for bytes in [
        &include_bytes!("fixtures/TP101_17.ct.corpo.txt")[..],
        &include_bytes!("fixtures/d_23.ct.corpo.txt")[..],
        &include_bytes!("fixtures/digi001.ct.corpo.txt")[..],
        &include_bytes!("fixtures/re1.ct.corpo.txt")[..],
    ] {
        let pag = ct_parser::Pagina::parse(bytes).unwrap();
        assert_eq!(pag.preview_tam, 2142_u32);
        assert_eq!(pag.preview.len(), 2142, "bitmap cru n bytes");
    }
    // d_23 tem COPREVIEW 65536 anunciado (comprimido LZ modo hash)
    let d = d23();
    assert_eq!(d.copreview.len(), 65536);
}

#[test]
fn prims7_sao_texto_rotulado() {
    let d = d23();
    let textos: Vec<&str> = d
        .syms
        .values()
        .flat_map(|s| &s.primitivas)
        .filter(|p| p.tipo == 7)
        .map(|p| p.texto.as_str())
        .collect();
    for esperado in ["&", "RS", ">", "-", "1"] {
        assert!(
            textos.contains(&esperado),
            "texto rotulado {esperado} deve aparecer (operador lógico/rótulo de porta)"
        );
    }
    // 7 números fixos por primitiva de texto
    for p in d
        .syms
        .values()
        .flat_map(|s| &s.primitivas)
        .filter(|p| p.tipo == 7)
    {
        assert_eq!(p.nums.len(), 7, "x y tam f1..f4");
    }
}

#[test]
fn syms_do_tp101_sao_os_8_estados_da_valvula() {
    let pag = tp101();
    let nums: Vec<u32> = pag.syms.keys().copied().collect();
    assert_eq!(nums, (0..8u32).collect::<Vec<_>>());
    let total_prims: usize = pag.syms.values().map(|s| s.primitivas.len()).sum();
    assert_eq!(
        total_prims,
        186 + 8 + 30 + 2,
        "186 linhas + 8 polilinhas + 30 curvas + 2 textos"
    );
}

#[test]
fn ids_contiguos_e_manometro() {
    // TP101 inclui O61 (manômetro Festo 152841) e tem rede conexa sem gates órfãos.
    let pag = tp101();
    assert!(pag.objetos.contains_key(&60));
    assert!(pag.objetos.contains_key(&61));
    assert_eq!(pag.objetos.get(&61).unwrap().tipo, "152841");
    assert!(pag.objetos.contains_key(&62));
    let rede = pag.rede();
    assert_eq!(rede.gates_orfaos, 0);
    assert!(
        rede.arestas
            .iter()
            .all(|a| pag.objetos.contains_key(&a.componente)),
        "arestas só referenciam componentes existentes"
    );
}

#[test]
fn juncoes_costuram_pelo_gate() {
    // `*Triconnection` (O63) tem gates gate1 # 63 64 / gate2 # 63 65 / gate3 # 63 66:
    // os três segmentos O64/O65/O66 e as linhas ligadas (O13, O60, O62) colapsam
    // em UM nó, com raiz O63. Paridade exata com o `parse_ct.py` corrigido.
    let pag = tp101();
    let rede = pag.rede();
    let aresta = rede
        .arestas
        .iter()
        .find(|a| a.componente == 58 && a.conn == 60)
        .expect("PVS2 porta 2 deve existir");
    assert_eq!(aresta.porta, 2);
    let no = aresta.no;
    let membros = rede.nos.get(&no).map(|m| m.as_slice());
    assert_eq!(
        membros,
        Some(&[13, 60, 62, 63, 64, 65, 66][..]),
        "nó da porta 2 do PVS2 = junção O63 + 3 segmentos + linhas ligadas"
    );
    let membros = rede.nos.get(&no).unwrap();
    for esperado in [63, 64, 65, 66] {
        assert!(
            membros.contains(&esperado),
            "O{esperado} entra no nó via Triconnection O63 (gate{gate} # 63 {esperado})",
            gate = esperado - 62
        );
    }
    // a porta 1 do PVS2 (O59) continua em nó próprio {1, 59}
    let porta1 = rede
        .arestas
        .iter()
        .find(|a| a.componente == 58 && a.porta == 1)
        .unwrap();
    assert_eq!(
        rede.nos.get(&porta1.no).map(|m| m.as_slice()),
        Some(&[1, 59][..])
    );
    // junções restantes também existem como membros de nós
    for (&id, _) in pag
        .objetos
        .iter()
        .filter(|(_, o)| o.tipo.contains("Triconnection"))
    {
        assert!(
            rede.nos.iter().any(|(_, m)| m.binary_search(&id).is_ok()),
            "O{id} deve ser membro do nó que costura"
        );
    }
}

#[test]
fn json_sai_valido_para_as_fixtures() {
    for (nome, pag) in [
        ("TP101_17", tp101()),
        ("d_23", d23()),
        ("digi001", digi001()),
        ("re1", re1()),
    ] {
        let j = ct_parser::pagina_json(&pag, nome);
        // balanço de aspas: pares fechados e escape aplicado
        assert_eq!(
            j.matches('"').count() % 2,
            0,
            "aspas devem balancear no JSON de {nome}"
        );
        assert!(j.starts_with("{\"arquivo\": \""));
        assert!(j.ends_with("}\n"));
        // esquema do parse_ct.py
        for chave in [
            "\"objetos\": [",
            "\"gates\": [",
            "\"cons\": [",
            "\"rede\": {\"num_nos\": ",
            "\"syms\": {",
        ] {
            assert!(j.contains(chave), "{nome}: falta chave {chave}");
        }
    }
}
