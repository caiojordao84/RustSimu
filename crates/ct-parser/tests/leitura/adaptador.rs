//! Uma página `.ct` passa a ser um esquema nosso, com as mesmas ligações.

use ct_parser::adaptador::{adaptar, classe_de_objeto, PASSO_PX};
use ct_parser::dicionario::por_classe;
use ct_parser::eh_conexao;
use ct_parser::esquema::ItemEsquema;
use ct_parser::{Objeto, Pagina, Rede};

fn tp101() -> Pagina {
    let bytes = include_bytes!("../fixtures/TP101_17.ct.corpo.txt");
    Pagina::parse(bytes).expect("TP101_17")
}

/// Classe de um objeto deste tipo, sem mais nada escrito.
fn classe(tipo: &str) -> Option<&'static str> {
    classe_de_objeto(&Objeto {
        id: 0,
        tipo: tipo.into(),
        bbox: [0; 4],
        flag: 0,
        angulo: 0,
        cor: 0,
        props: Vec::new(),
        linhas: Vec::new(),
    })
}

/// Confere se as portas de uma peça são as que a rede do ficheiro lhe dá.
fn topologia_bate(itens: &[ItemEsquema], rede: &Rede, id: u32) -> bool {
    let item = itens.iter().find(|i| i.id == id).expect("peça");
    let mut a: Vec<(u32, u32)> = item.portas.iter().map(|p| (p.numero, p.no)).collect();
    let mut b: Vec<(u32, u32)> = rede
        .arestas
        .iter()
        .filter(|ar| ar.componente == id)
        .map(|ar| (ar.porta, ar.no))
        .collect();
    a.sort_unstable();
    b.sort_unstable();
    !a.is_empty() && a == b
}

#[test]
fn mapeamento_tipos_ct() {
    assert_eq!(classe("WV_5"), Some("PVWM8"));
    assert_eq!(classe("WV_3"), Some("PVWM1"));
    assert_eq!(classe("CylDGPPAB"), Some("PAL2"));
    assert_eq!(classe("PPE1"), Some("PPE1"));
    assert_eq!(classe("PVS2"), Some("PVS2"));
    assert!(por_classe("PVS4").is_some());
    assert!(por_classe("PVS4").unwrap().simular);
    assert_eq!(classe("PVS4"), Some("PVS4"));
}

#[test]
fn tp101_itens_v1_e_ignorados() {
    let pag = tp101();
    let ad = adaptar(&pag);

    let conceitos: Vec<_> = ad.esquema.itens.iter().map(|i| i.concept_id).collect();
    assert!(conceitos.contains(&"pneu.valve.5_2"));
    assert!(conceitos.contains(&"pneu.cylinder.double"));
    assert!(conceitos.contains(&"pneu.source.air"));
    assert!(conceitos.contains(&"pneu.logic.and"));
    assert!(conceitos.contains(&"pneu.valve.quick_exhaust"));
    assert!(conceitos.contains(&"pneu.valve.3_2"));

    // Junções e conexões nunca são itens.
    assert!(ad.esquema.itens.iter().all(|i| !eh_conexao(i.concept_id)));

    assert!(conceitos.contains(&"pneu.valve.check")); // PVS4

    let ign: Vec<_> = ad.ignorados.iter().map(|(_, t)| t.as_str()).collect();
    // R_SCHALT / PVS4 agora importam como item visual (dicionário).
    assert!(!ign.contains(&"PVS4"));
    assert!(!ign.contains(&"R_SCHALT"));
    assert!(ad
        .esquema
        .itens
        .iter()
        .any(|i| i.concept_id.contains("position") || i.concept_id.contains("sensor")));
    assert!(conceitos.contains(&"pneu.timer.nc"));
    assert!(!ign.contains(&"TimerClosedP"));
    assert!(!ign.contains(&"text"));
    assert!(!ad.textos.is_empty());
    assert!(!ign.iter().any(|t| eh_conexao(t)));
}

#[test]
fn tp101_topologia_preservada() {
    let pag = tp101();
    let rede = pag.rede();
    let ad = adaptar(&pag);

    // Válvula 5/2 (O0), PVS2 (O58), cilindro (O12) e fonte de ar (O43).
    let itens = &ad.esquema.itens;
    for id in [0, 58, 12, 43] {
        assert!(topologia_bate(itens, &rede, id), "O{id}");
    }

    // Porta 1 da WV_5 e porta 1 da PVS2 no mesmo nó.
    let no_da_porta_1 = |id: u32| {
        let item = itens.iter().find(|i| i.id == id).expect("peça");
        item.portas.iter().find(|p| p.numero == 1).map(|p| p.no)
    };
    assert_eq!(no_da_porta_1(0), no_da_porta_1(58));
    assert!(no_da_porta_1(0).is_some());
}

#[test]
fn tudo_cai_na_grelha_do_fluidsim_sem_diagonais() {
    let pag = tp101();
    let ad = adaptar(&pag);
    for item in &ad.esquema.itens {
        assert!((0..=7).contains(&item.orientacao));
        for p in item.portas.iter().filter(|p| p.ligada) {
            assert_eq!(p.x % PASSO_PX, 0, "porta {} de {}", p.numero, item.id);
            assert_eq!(p.y % PASSO_PX, 0, "porta {} de {}", p.numero, item.id);
        }
    }
    let condutores = &ad.esquema.condutores;
    assert!(
        condutores.len() > pag.cons.len(),
        "um tubo com cantos são vários troços: {} tubos, {} troços",
        pag.cons.len(),
        condutores.len()
    );
    for c in condutores {
        assert!(c.x1 == c.x2 || c.y1 == c.y2, "na diagonal: {c:?}");
        assert!([c.x1, c.y1, c.x2, c.y2].iter().all(|v| v % PASSO_PX == 0));
    }
}

#[test]
fn os_tubos_acabam_nas_portas() {
    let ad = adaptar(&tp101());
    let pontas: Vec<(u32, i32, i32)> = (ad.esquema.condutores.iter())
        .flat_map(|c| [(c.no, c.x1, c.y1), (c.no, c.x2, c.y2)])
        .collect();
    for item in &ad.esquema.itens {
        for p in item.portas.iter().filter(|p| p.ligada) {
            assert!(
                pontas.contains(&(p.no, p.x, p.y)),
                "porta {} de O{} sem tubo",
                p.numero,
                item.id
            );
        }
    }
}

#[test]
fn as_ligacoes_contam_as_pecas_pela_ordem_no_ficheiro() {
    // Uma folha editada guarda os `O` antigos: as ligações é que mandam.
    let texto = include_bytes!("../fixtures/TP101_17.ct.corpo.txt").to_vec();
    let antes = b"PVS2 O58 ";
    let i = (texto.windows(antes.len()).position(|w| w == antes)).expect("PVS2");
    let mut editado = texto.clone();
    editado.splice(i..i + antes.len(), *b"PVS2 O777 ");
    let editada = Pagina::parse(&editado).expect("TP101_17 editado");
    assert_eq!(editada.objetos[&58].tipo, "PVS2");
    assert_eq!(adaptar(&editada).esquema, adaptar(&tp101()).esquema);
}

#[test]
fn textos_do_ct_sao_importados() {
    let ad = adaptar(&tp101());
    assert!(
        ad.textos.len() >= 5,
        "TP101_17 tem vários `text`; got {}",
        ad.textos.len()
    );
    assert!(ad
        .textos
        .iter()
        .any(|t| t.conteudo.contains('V') || t.conteudo.contains('A')));
}
