//! Os 275 exemplos do FluidSIM de uma vez: quantos ficam completos, e se as peças deles trabalham.

use super::*;
use rustsimu_core::files::conversion::simulates;
use rustsimu_core::model::ProjectPage;
use rustsimu_core::sim::commands::sheet_commands;
use rustsimu_core::sim::rules::is_item_momentary;
use rustsimu_core::sim::solver::sensor_pairs;
use rustsimu_core::symbols::identity::is_part;

/// Objetos que não são peças do circuito: listas, gráficos, desenhos livres e ligações a outros
/// programas (lote F de `Docs/Pecas-CT-Em-Falta.md`).
const FORA_DO_CIRCUITO: [&str; 6] = [
    "group",
    "DIAGRAM",
    "DXF",
    "TERM_DIAG",
    "DDEInput",
    "DDEOutput",
];

/// O que falta a um exemplo para chegar completo: os tipos que ficam de fora ou que não simulam.
fn o_que_falta(bruto: &[u8], doc: &SchematicDocument) -> BTreeSet<String> {
    let pagina = ct_parser::Pagina::parse(&decifra_ct_bytes(bruto).unwrap().corpo).unwrap();
    let ignorados = ct_parser::adaptador::adaptar(&pagina).ignorados;
    let de_fora = (ignorados.into_iter().map(|(_, tipo)| tipo))
        .filter(|t| !FORA_DO_CIRCUITO.contains(&t.as_str()));
    let paradas = (doc.items.iter())
        .filter(|i| is_part(i) && !simulates(i))
        .map(|i| i.symbol_id_or_slug().unwrap_or("?").to_string());
    de_fora.chain(paradas).collect()
}

/// Completo: todas as peças chegam à folha e entram na simulação. Com `--nocapture` diz o que falta
/// aos outros.
#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn quantos_exemplos_ficam_completos() {
    let mut completos = 0;
    let mut faltam: BTreeMap<String, usize> = BTreeMap::new();
    let ficheiros = ficheiros_ct(&pasta(), true);
    for caminho in &ficheiros {
        let bruto = std::fs::read(caminho).unwrap();
        let falta = o_que_falta(&bruto, &importa(&bruto));
        completos += usize::from(falta.is_empty());
        falta
            .into_iter()
            .for_each(|t| *faltam.entry(t).or_default() += 1);
    }
    let total = ficheiros.len();
    println!("{completos} completos de {total}; exemplos a que falta cada tipo: {faltam:#?}");
    assert!(
        completos >= 183,
        "{completos} completos de {total}: {faltam:?}"
    );
}

/// O que se vê de uma peça: ligada, onde está, para que lado roda, quanto brilha e a tensão que o
/// sensor dá (centésimos de volt).
type AVista = (i32, bool, i32, i8, u8, i64);

fn a_vista(doc: &SchematicDocument) -> Vec<AVista> {
    let volts = |id: &i32| doc.sim.sensors.get(id).and_then(|s| s.volts).unwrap_or(0.0);
    (doc.items.iter().filter(|i| is_part(i)))
        .map(|i| {
            (
                i.id,
                doc.sim.get(i.id),
                (volts(&i.id) * 100.0).round() as i64,
            )
        })
        .map(|(id, s, v)| {
            let onde = s.actuator_pos_permille;
            (id, s.active, onde, s.motor_dir, s.glow[0], v)
        })
        .collect()
}

/// Corre `passos` de 100 ms e diz se alguma peça mexeu, sem contar as de `menos`.
fn mexe(doc: &mut SchematicDocument, passos: usize, menos: &[i32]) -> bool {
    let conta = |doc: &SchematicDocument| -> Vec<AVista> {
        let todas = a_vista(doc).into_iter();
        todas.filter(|p| !menos.contains(&p.0)).collect()
    };
    let mut mexeu = false;
    for _ in 0..passos {
        let antes = conta(doc);
        step_simulation(doc, 100);
        mexeu |= antes != conta(doc);
    }
    mexeu
}

/// Aciona os comandos ao mesmo tempo, durante 2 s. Os de pressão soltam-se; os outros ficam.
fn aciona(doc: &mut SchematicDocument, comandos: &[&SchematicItem]) -> bool {
    let ids: Vec<i32> = comandos.iter().map(|c| c.id).collect();
    ids.iter().for_each(|&id| press_component_on_sim(doc, id));
    let serviu = mexe(doc, 20, &ids);
    for c in comandos.iter().filter(|c| is_item_momentary(c)) {
        release_component_on_sim(doc, c.id);
    }
    mexe(doc, 10, &ids);
    serviu
}

/// Experimenta um exemplo como quem o abre: deixa-o correr, aciona cada comando duas vezes, depois
/// dois a dois (uma válvula de duas pressões pede os dois), e no fim abre as reguladoras que vêm a
/// zero. Diz se ele fez alguma coisa.
fn experimenta(doc: &mut SchematicDocument) -> bool {
    let sozinho = mexe(doc, 30, &[]);
    let comandos: Vec<SchematicItem> = sheet_commands(doc).0.into_iter().cloned().collect();
    let mut acionou = false;
    for c in comandos.iter().chain(&comandos) {
        acionou |= aciona(doc, &[c]);
    }
    for (k, a) in comandos.iter().enumerate() {
        for b in comandos.iter().skip(k + 1) {
            if !acionou {
                acionou = aciona(doc, &[a, b]);
            }
        }
    }
    let fechada =
        |i: &SchematicItem| i.symbol_id_or_slug() == Some("PPE2") && i.pneu_pressure_kpa() == 0;
    if !acionou && doc.items.iter().any(fechada) {
        for i in doc.items.iter_mut().filter(|i| fechada(i)) {
            (i.pins[1], i.pins[2]) = ("bar".to_string(), "4".to_string());
        }
        acionou = mexe(doc, 30, &[]);
    }
    acionou || (comandos.is_empty() && sozinho)
}

/// Os exemplos completos correm do princípio ao fim, e todos respondem a quem os experimenta.
#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn os_exemplos_completos_trabalham() {
    const PARTES: usize = 6;
    let ficheiros = ficheiros_ct(&pasta(), true);
    let parte = |k: usize| -> Vec<(String, bool)> {
        let mut vistos = Vec::new();
        for caminho in ficheiros.iter().skip(k).step_by(PARTES) {
            let bruto = std::fs::read(caminho).unwrap();
            let mut doc = importa(&bruto);
            if o_que_falta(&bruto, &doc).is_empty() {
                vistos.push((caminho.display().to_string(), experimenta(&mut doc)));
            }
        }
        vistos
    };
    let vistos: Vec<(String, bool)> = std::thread::scope(|s| {
        let correm: Vec<_> = (0..PARTES).map(|k| s.spawn(move || parte(k))).collect();
        let acabam = correm.into_iter().map(|c| c.join().expect("parou a meio"));
        acabam.flatten().collect()
    });
    let mudos: Vec<&String> = vistos.iter().filter(|v| !v.1).map(|v| &v.0).collect();
    assert!(vistos.len() >= 183, "{}", vistos.len());
    assert!(mudos.is_empty(), "{mudos:#?}");
}

/// Nenhuma reguladora dá ar por si, e todas entregam o que recebem até à pressão do ficheiro. Cada
/// detetor de cilindro tem o cilindro que o atua.
#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn as_reguladoras_e_os_detetores_dos_exemplos_trabalham() {
    let (mut reguladoras, mut com_ar, mut detetores) = (0, 0, 0);
    for caminho in ficheiros_ct(&pasta(), true) {
        let nome = caminho.display().to_string();
        let mut doc = importa(&std::fs::read(&caminho).unwrap());
        for item in doc.items.iter().filter(|i| i.tipo == 7512) {
            let atua = |r: &&SchematicItem| {
                (regua::marcas(r).iter()).any(|m| m.nome == item.tag.trim())
                    && regua::cilindro_de(&doc.items, r).is_some()
            };
            assert!(doc.items.iter().any(|c| atua(&c)), "{nome}: {}", item.tag);
            detetores += 1;
        }
        let regula = |i: &&SchematicItem| {
            (i.symbol_id_or_slug()).is_some_and(|c| ["PPE2", "PRV", "PVP1"].contains(&c))
        };
        let pecas: Vec<SchematicItem> = doc.items.iter().filter(regula).cloned().collect();
        if pecas.is_empty() {
            continue;
        }
        // O que as válvulas do exemplo encherem demora um pouco a chegar à pressão toda.
        for _ in 0..30 {
            step_simulation(&mut doc, 100);
        }
        let grafo = build_network_graph(&doc.items, 0);
        let proporcional = (doc.items.iter()).any(|i| i.symbol_id_or_slug() == Some("PVPR"));
        for peca in pecas {
            let nos: Vec<u32> = (item_pin_points(&peca).iter())
                .map(|&(x, y)| grafo.node_at(x, y).expect("borne na rede") as u32)
                .collect();
            // Na reguladora sozinha a porta 1 do ficheiro é a saída.
            let le = |doc: &SchematicDocument| {
                let kpa = [0, 1].map(|k| doc.sim.fluids.pressao_kpa(nos[k]));
                match peca.symbol_id_or_slug() {
                    Some("PVP1") => (kpa[1], kpa[0]),
                    _ => (kpa[0], kpa[1]),
                }
            };
            let certa = |entra: u32| entra.min(peca.pneu_pressure_kpa());
            let (entra, mut sai) = le(&doc);
            // Uma malha com uma válvula proporcional gasta ar sem parar, e a reguladora cede
            // enquanto o dá: em 3 s nunca passa do ajuste, e chega a menos de 1 % dele.
            if proporcional {
                for _ in 0..30 {
                    step_simulation(&mut doc, 100);
                    let (entra, agora) = le(&doc);
                    assert!(agora <= certa(entra), "{nome}: {agora} de {entra}");
                    sai = sai.max(agora);
                }
            }
            let falta = if proporcional { certa(entra) / 100 } else { 0 };
            let topo = if proporcional {
                peca.pneu_pressure_kpa()
            } else {
                certa(entra)
            };
            let serve = certa(entra) - falta..=topo;
            assert!(serve.contains(&sai), "{nome}: {sai} de {entra}");
            reguladoras += 1;
            com_ar += usize::from(sai > 0);
        }
    }
    assert_eq!((reguladoras, detetores), (60, 76));
    assert!(com_ar >= 50, "{com_ar}");
}

/// Cada parte elétrica de um sensor dos exemplos encontra a peça que mede, e com a simulação a correr
/// as que têm alimentação dão uma tensão da escala.
#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn os_sensores_dos_exemplos_leem_a_peca_que_mede() {
    let (mut todos, mut alimentados, mut sem_par) = (0, 0, Vec::new());
    for caminho in ficheiros_ct(&pasta(), true) {
        let doc = importa(&std::fs::read(&caminho).unwrap());
        let mut folhas = [ProjectPage::new(0, "Folha", doc)];
        let pares = sensor_pairs(&folhas);
        if pares.is_empty() {
            continue;
        }
        for _ in 0..30 {
            step_simulation(&mut folhas[0].doc, 100);
        }
        for par in pares {
            todos += 1;
            if par.body.is_err() {
                sem_par.push(format!("{}: {par:?}", caminho.display()));
                continue;
            }
            let sensor = &folhas[0].doc.sim.sensors[&par.unit.1];
            alimentados += usize::from(sensor.powered);
            assert!((0.0..=10.0).contains(&sensor.volts.unwrap()), "{par:?}");
        }
    }
    assert_eq!((todos, alimentados, sem_par), (25, 25, Vec::new()));
}

/// Cada válvula proporcional dos exemplos encontra o amplificador dela, que está alimentado e a leva
/// para onde pede.
#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn as_proporcionais_dos_exemplos_seguem_o_pedido() {
    let mut todas = 0;
    for caminho in ficheiros_ct(&pasta(), true) {
        let mut doc = importa(&std::fs::read(&caminho).unwrap());
        let is = |i: &&SchematicItem| i.symbol_id_or_slug() == Some("PVPR");
        let pecas: Vec<SchematicItem> = doc.items.iter().filter(is).cloned().collect();
        if pecas.is_empty() {
            continue;
        }
        let mut longe = vec![0.0_f64; pecas.len()];
        for _ in 0..30 {
            step_simulation(&mut doc, 100);
            for (longe, p) in longe.iter_mut().zip(&pecas) {
                let mut todos = doc.sim.fluids.carreteis_continuos(p.id as u32);
                *longe = longe.max(todos.next().unwrap().posicao().abs());
            }
        }
        for (longe, p) in longe.iter().zip(&pecas) {
            let amplificador = (doc.items.iter())
                .find(|i| i.tipo == 1158 && i.tag.trim_matches('-') == p.fluid_links()[0].trim());
            let pede = amplificador.and_then(|a| doc.sim.drives.get(&a.tag.trim().to_uppercase()));
            assert!(pede.is_some(), "{}: {}", caminho.display(), p.tag);
            assert!(*longe > 0.05, "{}: {longe}", caminho.display());
            todas += 1;
        }
    }
    assert_eq!(todas, 16);
}

/// As listas de peças dos exemplos vêm todas, cada uma com linhas e sem tapar nenhuma peça.
#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn as_listas_de_pecas_dos_exemplos_vem_para_a_folha() {
    let mut listas = 0;
    for caminho in ficheiros_ct(&pasta(), true) {
        let nome = caminho.display().to_string();
        let doc = importa(&std::fs::read(&caminho).unwrap());
        for lista in doc.items.iter().filter(|i| i.is_parts_table()) {
            listas += 1;
            let linhas = &doc.tables.get(lista.id).expect("desenhada").labels;
            assert!(linhas.len() > 4, "{nome}: vazia");
            let tapada = (doc.items.iter().filter(|i| is_part(i))).find(|i| {
                (lista.x1..lista.x2).contains(&i.x1) && (lista.y1..lista.y2).contains(&i.y1)
            });
            assert!(
                tapada.is_none(),
                "{nome}: por cima de {:?}",
                tapada.map(|i| &i.tag)
            );
        }
    }
    assert_eq!(listas, 75);
}

/// Cada pressostato eletrónico tem na folha o pressostato de ar que o comuta.
#[test]
#[ignore = "precisa dos exemplos do FluidSIM: RUSTSIMU_CT=<pasta>"]
fn os_pressostatos_eletronicos_dos_exemplos_tem_par() {
    let mut achados = 0;
    for caminho in ficheiros_ct(&pasta(), true) {
        let doc = importa(&std::fs::read(&caminho).unwrap());
        for item in doc.items.iter().filter(|i| i.tipo == 7577) {
            let par =
                |c: &SchematicItem| c.symbol_id_or_slug() == Some("PSW1") && c.tag == item.tag;
            assert!(doc.items.iter().any(par), "{caminho:?}: {}", item.tag);
            achados += 1;
        }
    }
    assert_eq!(achados, 5);
}
